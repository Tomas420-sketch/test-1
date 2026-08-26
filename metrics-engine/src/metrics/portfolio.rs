//! §11 Portfolio — HHI Diversification & Concentration. Xem
//! METRICSREFERENCE.md §11.

use serde::Serialize;

#[derive(Debug, Clone)]
pub struct PortfolioHolding {
    pub token: String,
    pub balance: f64,
    pub price_usd: Option<f64>,
    pub value_usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortfolioResult {
    /// None nếu KHÔNG holding nào có giá.
    pub total_value_usd: Option<f64>,
    pub allocations: Vec<(String, f64)>, // (token, pct) — chỉ token có giá
    /// None nếu total_value_usd = None.
    pub diversification_score: Option<f64>, // 0-100
    pub concentration_warning: Option<String>,
}

pub fn analyze_portfolio(holdings: &[PortfolioHolding], concentration_threshold_pct: f64) -> PortfolioResult {
    let priced: Vec<&PortfolioHolding> = holdings
        .iter()
        .filter(|h| h.value_usd.is_some())
        .collect();

    let total_value_usd: Option<f64> = if priced.is_empty() {
        None
    } else {
        Some(priced.iter().map(|h| h.value_usd.unwrap()).sum())
    };

    let Some(total) = total_value_usd else {
        return PortfolioResult {
            total_value_usd: None,
            allocations: vec![],
            diversification_score: None,
            concentration_warning: None,
        };
    };

    let allocations: Vec<(String, f64)> = priced
        .iter()
        .map(|h| (h.token.clone(), h.value_usd.unwrap() / total * 100.0))
        .collect();

    let hhi_raw: f64 = allocations.iter().map(|(_, pct)| (pct / 100.0).powi(2)).sum();
    let diversification_score = (1.0 - hhi_raw) * 100.0;

    let top = allocations
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    let concentration_warning = top.and_then(|(token, pct)| {
        if *pct > concentration_threshold_pct {
            Some(format!(
                "{} chiếm {:.1}%, vượt ngưỡng {:.0}%",
                token, pct, concentration_threshold_pct
            ))
        } else {
            None
        }
    });

    PortfolioResult {
        total_value_usd: Some(total),
        allocations,
        diversification_score: Some(diversification_score),
        concentration_warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(token: &str, value: f64) -> PortfolioHolding {
        PortfolioHolding {
            token: token.to_string(),
            balance: 0.0,
            price_usd: Some(1.0),
            value_usd: Some(value),
        }
    }

    #[test]
    fn single_token_concentration_is_zero_diversification() {
        let r = analyze_portfolio(&[h("A", 100.0)], 25.0);
        assert_eq!(r.diversification_score, Some(0.0));
    }

    #[test]
    fn four_equal_tokens_score_75() {
        let r = analyze_portfolio(&[h("A", 25.0), h("B", 25.0), h("C", 25.0), h("D", 25.0)], 25.0);
        assert!((r.diversification_score.unwrap() - 75.0).abs() < 1e-9);
    }

    #[test]
    fn no_priced_holdings_returns_none() {
        let holding = PortfolioHolding { token: "X".into(), balance: 5.0, price_usd: None, value_usd: None };
        let r = analyze_portfolio(&[holding], 25.0);
        assert_eq!(r.total_value_usd, None);
        assert_eq!(r.diversification_score, None);
    }
}
