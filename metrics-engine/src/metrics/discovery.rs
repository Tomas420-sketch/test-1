//! §10 Discovery — Early Wallet Reversal (§10.1) + On-chain Whale Firehose
//! (§10.2, dùng cho tab Whale Alert realtime — xem README).

use serde::Serialize;

#[derive(Debug, Clone, Copy)]
pub struct HolderFlowPoint7d {
    pub net_flow_7d: f64,
    pub window_end_day: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EarlyWalletReversal {
    pub net_flow_current_7d: f64,
    pub net_flow_previous_7d: f64,
    pub reversal_detected: bool,
}

/// §10.1 — cần ít nhất 2 cửa sổ 7 ngày liên tiếp (14 ngày dữ liệu). None
/// nếu chưa đủ.
pub fn detect_early_wallet_reversal(points: &[HolderFlowPoint7d]) -> Option<EarlyWalletReversal> {
    if points.len() < 2 {
        return None;
    }
    let mut sorted = points.to_vec();
    sorted.sort_by_key(|p| p.window_end_day);

    let current = sorted.last()?;
    let previous = sorted.get(sorted.len() - 2)?;

    Some(EarlyWalletReversal {
        net_flow_current_7d: current.net_flow_7d,
        net_flow_previous_7d: previous.net_flow_7d,
        reversal_detected: current.net_flow_7d < 0.0 && previous.net_flow_7d > 0.0,
    })
}

/// §10.2 — kết quả mổ transaction receipt để tìm CHÍNH XÁC token thứ 2
/// trong 1 cặp swap (không suy đoán từ to_address của log stablecoin gốc,
/// vì to_address thường là địa chỉ pool/router chứ không phải token).
#[derive(Debug, Clone, Serialize)]
pub struct SwapCandidate {
    pub chain_id: u64,
    pub tx_hash: String,
    pub stablecoin_address: String,
    pub stablecoin_usd_value: f64,
    /// Token thứ 2 tìm được qua log Transfer khác cùng tx_hash — None nếu
    /// không tìm thấy (vd multi-hop qua nhiều pool) → BỎ QUA, không bịa.
    pub matched_token_address: Option<String>,
}

/// TODO: đây là 1 pipeline realtime (WSS subscribe + getTransactionReceipt
/// cache vĩnh viễn), không phải hàm thuần — thuộc về Whale Alert service
/// riêng (không nằm trong metrics-engine này). Xem README phần "Whale
/// Alert realtime".
pub fn find_second_transfer_token(
    _receipt_logs: &[(String, String, String)], // (log_address, from, to) placeholder
    _stablecoin_address: &str,
    _buyer_address: &str,
) -> Option<String> {
    todo!("implement khi ráp Whale Alert service — logic thuần theo §10.2")
}
