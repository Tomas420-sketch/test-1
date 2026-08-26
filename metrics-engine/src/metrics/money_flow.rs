//! §8 Money Flow Index (MFI) + Spike Detection. Xem
//! METRICSREFERENCE.md §8. Chưa gồm 7 loại "money_flow_signals" (cần thêm
//! ngữ cảnh phân loại tổ hợp — bổ sung khi có ví dụ cụ thể cho từng loại).

use serde::Serialize;

#[derive(Debug, Clone, Copy)]
pub struct OnchainCandle {
    pub timestamp: i64,
    pub buy_volume_usd: f64,
    pub sell_volume_usd: f64,
}

/// Biến thể on-chain của MFI — dùng buy/sell volume thực tế thay vì suy ra
/// từ biến động giá (chính xác hơn, không cần giả định hướng giao dịch).
/// `window` = số nến gần nhất dùng để tính (N trong công thức §8).
/// None nếu không đủ dữ liệu (candles.len() < window).
pub fn onchain_mfi(candles: &[OnchainCandle], window: usize) -> Option<f64> {
    if candles.len() < window || window == 0 {
        return None;
    }
    let recent = &candles[candles.len() - window..];

    let positive_flow: f64 = recent
        .iter()
        .map(|c| c.buy_volume_usd)
        .filter(|v| *v > 0.0)
        .sum();
    let negative_flow: f64 = recent
        .iter()
        .map(|c| c.sell_volume_usd)
        .filter(|v| *v > 0.0)
        .sum();

    if negative_flow == 0.0 {
        // Không có dòng bán trong cửa sổ — MFI tiệm cận 100, nhưng tránh
        // chia 0: trả thẳng 100 khi có dòng mua, None nếu cả 2 đều 0.
        return if positive_flow > 0.0 { Some(100.0) } else { None };
    }

    let money_flow_ratio = positive_flow / negative_flow;
    Some(100.0 - (100.0 / (1.0 + money_flow_ratio)))
}

/// Spike detection dùng MEDIAN (không dùng mean — mean bị kéo lệch bởi
/// chính các spike trong quá khứ). None nếu không đủ dữ liệu trong window.
pub fn spike_multiplier(raw_flow_usd: &[f64], window: usize) -> Option<f64> {
    if raw_flow_usd.len() < window + 1 || window == 0 {
        return None;
    }
    let current = *raw_flow_usd.last().unwrap();
    let mut history: Vec<f64> = raw_flow_usd[raw_flow_usd.len() - 1 - window..raw_flow_usd.len() - 1].to_vec();
    history.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let median = if history.len() % 2 == 0 {
        let mid = history.len() / 2;
        (history[mid - 1] + history[mid]) / 2.0
    } else {
        history[history.len() / 2]
    };

    if median == 0.0 {
        return None;
    }
    Some(current / median)
}

#[derive(Debug, Clone, Serialize)]
pub struct MoneyFlowSignal {
    pub label: String,
    /// 🔮 — đây là suy luận diễn giải, không phải fact quan sát trực tiếp.
    pub is_inference: bool,
}

/// TODO: 7 loại tín hiệu cụ thể (§8) cần bảng phân loại tổ hợp
/// (spike_multiplier, MFI level, flow direction) — bổ sung khi có ví dụ
/// ngưỡng cụ thể từ dữ liệu thật.
pub fn money_flow_signals(_mfi: f64, _spike: f64, _buy_gt_sell: bool) -> Vec<MoneyFlowSignal> {
    vec![]
}
