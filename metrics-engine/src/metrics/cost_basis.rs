//! §1 Cost Basis — giá vốn bình quân gia quyền (weighted-average, KHÔNG
//! phải FIFO/LIFO). Xem METRICSREFERENCE.md §1 cho đặc tả đầy đủ.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy)]
pub struct TradeEvent {
    pub timestamp: i64,
    pub amount: f64,
    pub price_usd: f64,
    pub side: Side,
}

#[derive(Debug, Clone, Serialize)]
pub struct CostBasisResult {
    pub quantity: f64,
    /// None nếu quantity == 0 (không chia cho 0, không bịa avg_cost = 0)
    pub avg_cost: Option<f64>,
    pub realized_pnl: f64,
    /// None nếu quantity == 0 (không còn vị thế mở → không có unrealized)
    pub unrealized_pnl: Option<f64>,
}

/// Xử lý tuần tự theo thời gian — `events` PHẢI đã sort tăng dần theo
/// timestamp trước khi gọi hàm này (không tự sort ở đây để tránh chi phí
/// sort lặp lại khi hàm được gọi nhiều lần trên cùng 1 dataset).
pub fn compute_cost_basis(events: &[TradeEvent], current_price: Option<f64>) -> CostBasisResult {
    let mut quantity = 0.0_f64;
    let mut avg_cost: Option<f64> = None;
    let mut realized_pnl = 0.0_f64;

    for ev in events {
        match ev.side {
            Side::Buy => {
                let total_cost_before = quantity * avg_cost.unwrap_or(0.0);
                let total_cost_after = total_cost_before + ev.amount * ev.price_usd;
                quantity += ev.amount;
                avg_cost = if quantity == 0.0 {
                    None
                } else {
                    Some(total_cost_after / quantity)
                };
            }
            Side::Sell => {
                // avg_cost KHÔNG đổi khi bán — chỉ ảnh hưởng phần còn lại
                // của vị thế nếu có avg_cost xác định. Ví chưa từng Buy mà
                // đã Sell (vd nhận airdrop rồi bán) → avg_cost vẫn None,
                // KHÔNG giả định = 0.
                if let Some(cost) = avg_cost {
                    realized_pnl += ev.amount * (ev.price_usd - cost);
                }
                quantity -= ev.amount;
            }
        }
    }

    let unrealized_pnl = match (avg_cost, current_price) {
        (Some(cost), Some(price)) if quantity != 0.0 => Some(quantity * (price - cost)),
        _ => None,
    };

    CostBasisResult {
        quantity,
        avg_cost,
        realized_pnl,
        unrealized_pnl,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buy_then_sell_weighted_average() {
        let events = vec![
            TradeEvent { timestamp: 1, amount: 10.0, price_usd: 1.0, side: Side::Buy },
            TradeEvent { timestamp: 2, amount: 10.0, price_usd: 3.0, side: Side::Buy },
            TradeEvent { timestamp: 3, amount: 5.0, price_usd: 4.0, side: Side::Sell },
        ];
        let r = compute_cost_basis(&events, Some(5.0));
        assert_eq!(r.quantity, 15.0);
        assert_eq!(r.avg_cost, Some(2.0)); // (10*1 + 10*3) / 20 = 2.0
        assert_eq!(r.realized_pnl, 10.0); // 5 * (4 - 2)
        assert_eq!(r.unrealized_pnl, Some(45.0)); // 15 * (5 - 2)
    }

    #[test]
    fn sell_without_prior_buy_has_no_avg_cost() {
        let events = vec![TradeEvent { timestamp: 1, amount: 5.0, price_usd: 2.0, side: Side::Sell }];
        let r = compute_cost_basis(&events, Some(3.0));
        assert_eq!(r.avg_cost, None);
        assert_eq!(r.realized_pnl, 0.0); // không bịa cost = 0
        assert_eq!(r.unrealized_pnl, None); // quantity < 0, không có vị thế mở hợp lệ
    }

    #[test]
    fn empty_events_no_data() {
        let r = compute_cost_basis(&[], Some(1.0));
        assert_eq!(r.quantity, 0.0);
        assert_eq!(r.avg_cost, None);
        assert_eq!(r.unrealized_pnl, None);
    }
}
