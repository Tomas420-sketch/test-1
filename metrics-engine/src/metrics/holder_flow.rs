//! §4 Gini Coefficient + §5 Holder Flow Series / Accumulation-Distribution
//! Heatmap. Xem METRICSREFERENCE.md §4-§5.

use serde::Serialize;
use std::collections::HashMap;

/// §4 — Gini Coefficient (mean absolute difference / mean, chuẩn hoá 0..1).
/// Triển khai rank-weighted trên mảng đã sort tăng dần — O(n log n).
/// `None` nếu `values` rỗng hoặc tổng = 0 (không chia 0, không bịa số).
pub fn gini_coefficient(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let n = sorted.len() as f64;
    let sum: f64 = sorted.iter().sum();
    if sum == 0.0 {
        return None;
    }

    let weighted_sum: f64 = sorted
        .iter()
        .enumerate()
        .map(|(i, x)| (i as f64 + 1.0) * x) // i bắt đầu từ 1
        .sum();

    let gini = (2.0 * weighted_sum) / (n * sum) - (n + 1.0) / n;
    Some(gini)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgeCohort {
    LessThan1d,
    D1To7,
    D7To30,
    D30To90,
    D90To180,
    D180To365,
    Y1To2,
    MoreThan2y,
}

#[derive(Debug, Clone)]
pub struct BalanceSnapshot {
    pub day: i64, // unix day index
    pub address: String,
    pub balance: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HolderFlowPoint {
    pub day: i64,
    pub address: String,
    pub net_flow: f64,
    /// Cohort được tra TẠI ĐÚNG NGÀY `day` — KHÔNG dùng rank/tuổi hiện tại.
    /// ⚠️ Đây là invariant chống lookahead (§0.2 + §5) — người gọi hàm này
    /// PHẢI truyền vào `rank_at(day, address)` tra cứu lịch sử, không phải
    /// rank hôm nay.
    pub cohort: Option<String>,
}

/// Tính net_flow(d, h) = balance(d, h) - balance(d-1, h) cho từng holder,
/// mỗi ngày. `snapshots` phải chứa số dư của MỌI ngày liên tiếp cần tính
/// (thiếu ngày nào → không tính được net_flow ngày đó cho holder đó, trả
/// None ở cohort thay vì suy đoán).
///
/// `rank_at`: closure tra cứu cohort của 1 address TẠI ĐÚNG ngày `day` —
/// đây là điểm bắt buộc phải cắm logic RankIndex lịch sử vào, không được
/// dùng rank hiện tại.
pub fn holder_flow_series<F>(snapshots: &[BalanceSnapshot], rank_at: F) -> Vec<HolderFlowPoint>
where
    F: Fn(i64, &str) -> Option<String>,
{
    // Group theo address để tra balance ngày trước đó.
    let mut by_address: HashMap<&str, Vec<&BalanceSnapshot>> = HashMap::new();
    for s in snapshots {
        by_address.entry(s.address.as_str()).or_default().push(s);
    }

    let mut result = Vec::new();
    for (address, mut points) in by_address {
        points.sort_by_key(|p| p.day);
        for w in points.windows(2) {
            let (prev, cur) = (w[0], w[1]);
            if cur.day != prev.day + 1 {
                // Có khoảng trống dữ liệu giữa 2 ngày — không suy đoán,
                // bỏ qua điểm này thay vì nội suy net_flow sai.
                continue;
            }
            result.push(HolderFlowPoint {
                day: cur.day,
                address: address.to_string(),
                net_flow: cur.balance - prev.balance,
                cohort: rank_at(cur.day, address),
            });
        }
    }
    result
}

#[derive(Debug, Clone, Serialize)]
pub struct HeatmapCell {
    pub day: i64,
    pub cohort: String,
    /// Đã chuẩn hoá theo percentile p95 CỦA RIÊNG BAND NÀY, không dùng max
    /// toàn cục — xem §5 vì sao (tránh 1 cá voi làm mất tương phản cả bảng).
    pub intensity: f64, // [-1, 1], âm = distribution, dương = accumulation
}

pub fn accumulation_distribution_heatmap(points: &[HolderFlowPoint]) -> Vec<HeatmapCell> {
    // Bucket theo (day, cohort)
    let mut buckets: HashMap<(i64, String), f64> = HashMap::new();
    for p in points {
        if let Some(cohort) = &p.cohort {
            *buckets.entry((p.day, cohort.clone())).or_insert(0.0) += p.net_flow;
        }
    }

    // Chuẩn hoá theo p95 TRONG-BAND (mỗi cohort tính p95 riêng trên toàn bộ
    // các ngày của chính cohort đó).
    let mut by_cohort: HashMap<String, Vec<f64>> = HashMap::new();
    for ((_, cohort), v) in &buckets {
        by_cohort.entry(cohort.clone()).or_default().push(v.abs());
    }

    let p95_of = |vals: &mut Vec<f64>| -> f64 {
        if vals.is_empty() {
            return 1.0; // tránh chia 0; không có dữ liệu thì intensity = 0 tự nhiên
        }
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let idx = ((vals.len() as f64) * 0.95).floor() as usize;
        vals[idx.min(vals.len() - 1)].max(1e-9)
    };

    let mut p95_by_cohort: HashMap<String, f64> = HashMap::new();
    for (cohort, mut vals) in by_cohort {
        p95_by_cohort.insert(cohort, p95_of(&mut vals));
    }

    buckets
        .into_iter()
        .map(|((day, cohort), net_flow)| {
            let p95 = p95_by_cohort.get(&cohort).copied().unwrap_or(1.0);
            let intensity = (net_flow / p95).clamp(-1.0, 1.0);
            HeatmapCell { day, cohort, intensity }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gini_perfect_equality_is_zero() {
        let values = vec![10.0, 10.0, 10.0, 10.0];
        let g = gini_coefficient(&values).unwrap();
        assert!((g - 0.0).abs() < 1e-9);
    }

    #[test]
    fn gini_empty_is_none() {
        assert_eq!(gini_coefficient(&[]), None);
    }

    #[test]
    fn gini_zero_sum_is_none() {
        assert_eq!(gini_coefficient(&[0.0, 0.0]), None);
    }
}
