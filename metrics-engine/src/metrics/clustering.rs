//! §7 Coordinated Wallet Clustering — Louvain community detection.
//! STUB có sẵn kiểu dữ liệu + chữ ký hàm đúng theo đặc tả; phần thân
//! Louvain (local-moving + aggregation, xem §7.3) cần petgraph và sẽ
//! implement khi có dữ liệu counterparty/hoạt động thật để test.
//!
//! ⚠️ Nhắc lại §14.1: KHÔNG chạy đồng bộ mỗi request UI — chạy theo lịch
//! (vd mỗi 6h), lưu snapshot, UI chỉ đọc.

use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize)]
pub struct WalletCluster {
    pub addresses: Vec<String>,
    pub net_flow_usd: f64,
    pub direction: String, // "Buy" | "Sell" — không có nhãn "neutral"
}

#[derive(Debug, Clone, Serialize)]
pub struct ClusterSnapshot {
    pub clusters: Vec<WalletCluster>,
    pub computed_at: i64,
}

pub struct WalletSignals {
    pub address: String,
    /// Set các bucket 5 phút có hoạt động — dùng cho S_time (Jaccard)
    pub active_time_buckets: HashSet<u64>,
    /// Set địa chỉ counterparty đã giao dịch cùng — dùng cho S_cp (Jaccard)
    pub counterparties: HashSet<String>,
    /// Mẫu kích thước giao dịch — dùng cho S_size
    pub trade_sizes: Vec<f64>,
    /// Đã từng chuyển khoản trực tiếp cho ví X chưa — dùng cho S_direct
    pub direct_transfers_to: HashSet<String>,
}

pub struct ClusteringWeights {
    pub w_time: f64,
    pub w_cp: f64,
    pub w_size: f64,
    pub w_direct: f64,
    pub min_edge_weight: f64,
    pub min_cluster_usd: f64,
}

impl Default for ClusteringWeights {
    fn default() -> Self {
        Self { w_time: 0.40, w_cp: 0.30, w_size: 0.15, w_direct: 0.15, min_edge_weight: 0.2, min_cluster_usd: 10_000.0 }
    }
}

fn jaccard<T: Eq + std::hash::Hash>(a: &HashSet<T>, b: &HashSet<T>) -> f64 {
    let intersection = a.intersection(b).count() as f64;
    let union = a.union(b).count() as f64;
    if union == 0.0 { 0.0 } else { intersection / union }
}

/// §7.2 — trọng số cạnh giữa 2 ví. S_size dùng khoảng cách thống kê đơn
/// giản (1 - normalized mean absolute diff) làm placeholder — thay bằng
/// KS-test hoặc phân phối thật nếu cần chính xác hơn.
pub fn edge_weight(a: &WalletSignals, b: &WalletSignals, w: &ClusteringWeights) -> f64 {
    let s_time = jaccard(&a.active_time_buckets, &b.active_time_buckets);
    let s_cp = jaccard(&a.counterparties, &b.counterparties);
    let s_direct = if a.direct_transfers_to.contains(&b.address) || b.direct_transfers_to.contains(&a.address) {
        1.0
    } else {
        0.0
    };

    let s_size = {
        let avg_a: f64 = if a.trade_sizes.is_empty() { 0.0 } else { a.trade_sizes.iter().sum::<f64>() / a.trade_sizes.len() as f64 };
        let avg_b: f64 = if b.trade_sizes.is_empty() { 0.0 } else { b.trade_sizes.iter().sum::<f64>() / b.trade_sizes.len() as f64 };
        let max_avg = avg_a.max(avg_b).max(1e-9);
        1.0 - ((avg_a - avg_b).abs() / max_avg).min(1.0)
    };

    w.w_time * s_time + w.w_cp * s_cp + w.w_size * s_size + w.w_direct * s_direct
}

/// TODO: build graph (petgraph::graphmap::UnGraphMap) từ edge_weight, cắt
/// cạnh < min_edge_weight, chạy Louvain 2 pha (local-moving + aggregation,
/// dừng khi ΔQ ≤ 1e-6 hoặc chạm 1000 vòng) — xem §7.3. Cần dữ liệu
/// counterparty/thời gian hoạt động thật từ Postgres để test đúng.
pub fn run_louvain_clustering(
    _wallets: &[WalletSignals],
    _weights: &ClusteringWeights,
) -> ClusterSnapshot {
    todo!("implement Louvain theo §7.3 khi có dữ liệu hoạt động ví thật để viết test")
}
