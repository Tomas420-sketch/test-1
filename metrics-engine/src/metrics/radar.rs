//! §9 A1Radar Composite Score — 5 trục, chuẩn hoá theo percentile TRONG
//! LỊCH SỬ CỦA CHÍNH TOKEN ĐÓ (không so token A với token B).

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct RadarAxes {
    pub bullish: f64,
    pub accumulation: f64,
    pub risk: f64,
    pub overheating: f64,
    pub sustainable: f64,
}

/// Percentile rank của `value` trong `history` — history là chuỗi giá trị
/// RAW (bullish_raw, accumulation_raw, ...) của CHÍNH token đó theo thời
/// gian, không lẫn dữ liệu từ token khác.
/// None nếu history rỗng.
pub fn percentile_rank(history: &[f64], value: f64) -> Option<f64> {
    if history.is_empty() {
        return None;
    }
    let count_le = history.iter().filter(|&&h| h <= value).count();
    Some(count_le as f64 / history.len() as f64 * 100.0)
}

/// TODO: 5 hàm *_raw (bullish_raw, accumulation_raw, risk_raw,
/// overheating_raw, sustainable_raw) là tổ hợp tuyến tính có trọng số của
/// các metric §1-§8 đã có — cần bảng trọng số cụ thể (đọc từ config, xem
/// METRICSREFERENCE.md §9) trước khi implement, tránh bịa trọng số.
pub fn compute_radar_axes(
    _bullish_history: &[f64],
    _accumulation_history: &[f64],
    _risk_history: &[f64],
    _overheating_history: &[f64],
    _sustainable_history: &[f64],
    _today_raw: (f64, f64, f64, f64, f64),
) -> RadarAxes {
    todo!("cắm 5 hàm *_raw theo trọng số cụ thể trước khi tính percentile_rank cho từng trục")
}
