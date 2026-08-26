//! §2 Average Entry Price Distribution + §3 Entity-Adjusted URPD.
//! STUB — cần thêm nguồn nhãn entity (exchange/bridge/burn/contract/wallet)
//! trước khi implement đầy đủ. Xem METRICSREFERENCE.md §2-§3.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityType {
    Exchange,
    Bridge,
    Burn,
    Contract,
    Wallet,
}

#[derive(Debug, Clone, Copy)]
pub struct HolderPosition {
    pub quantity: f64,
    pub avg_cost: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UrpdBin {
    pub price_low: f64,
    pub price_high: f64,
    pub total_quantity: f64,
    pub holder_count: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct UrpdResult {
    pub bins: Vec<UrpdBin>,
}

/// §3 — bucket theo log-space, LOẠI TRỪ address có entity_type ∈
/// {Exchange, Bridge, Burn} TRƯỚC khi bucket hoá (số dư sàn/bridge là
/// custody trung chuyển, không phản ánh nhà đầu tư thật).
///
/// TODO: implement log-space bucketing khi có price_min/price_max thật
/// của token (cần lấy từ price feed lịch sử, chưa có nguồn trong app này).
pub fn entity_adjusted_urpd(
    _positions: &[(HolderPosition, EntityType)],
    _bucket_count: usize,
) -> UrpdResult {
    todo!("cần price feed lịch sử để xác định log-space range trước khi bucket hoá — xem §3")
}

/// §2 — bucket TUYẾN TÍNH (khác URPD dùng log), phạm vi hẹp hơn vì chỉ
/// trải trên các avg_entry_price hiện có, không toàn bộ lịch sử giá.
pub fn average_entry_distribution(
    _positions: &[HolderPosition],
    _bucket_count: usize,
) -> UrpdResult {
    todo!("implement linear bucketing theo §2 khi có dữ liệu vị thế mở thật")
}
