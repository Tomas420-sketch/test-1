//! §6 Smart Positioning — cohort theo tuổi vị thế (tính từ lần mua GẦN
//! NHẤT, không phải FIFO). Xem METRICSREFERENCE.md §6.

use serde::Serialize;

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub quantity: f64,
    /// Timestamp của lần MUA GẦN NHẤT (most-recent acquisition) — không
    /// phải lần mua đầu tiên.
    pub acquired_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeBucket {
    LessThan1d,
    D1To7,
    D7To30,
    D30To90,
    D90To180,
    D180To365,
    Y1To2,
    MoreThan2y,
}

impl AgeBucket {
    const ALL: [AgeBucket; 8] = [
        AgeBucket::LessThan1d,
        AgeBucket::D1To7,
        AgeBucket::D7To30,
        AgeBucket::D30To90,
        AgeBucket::D90To180,
        AgeBucket::D180To365,
        AgeBucket::Y1To2,
        AgeBucket::MoreThan2y,
    ];

    fn from_age_seconds(age: i64) -> AgeBucket {
        const DAY: i64 = 86_400;
        match age {
            a if a < DAY => AgeBucket::LessThan1d,
            a if a < 7 * DAY => AgeBucket::D1To7,
            a if a < 30 * DAY => AgeBucket::D7To30,
            a if a < 90 * DAY => AgeBucket::D30To90,
            a if a < 180 * DAY => AgeBucket::D90To180,
            a if a < 365 * DAY => AgeBucket::D180To365,
            a if a < 2 * 365 * DAY => AgeBucket::Y1To2,
            _ => AgeBucket::MoreThan2y,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            AgeBucket::LessThan1d => "<1d",
            AgeBucket::D1To7 => "1-7d",
            AgeBucket::D7To30 => "7-30d",
            AgeBucket::D30To90 => "30-90d",
            AgeBucket::D90To180 => "90-180d",
            AgeBucket::D180To365 => "180-365d",
            AgeBucket::Y1To2 => "1-2y",
            AgeBucket::MoreThan2y => ">2y",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PositioningCohort {
    pub age_bucket: &'static str,
    pub total_quantity: f64,
    pub wallet_count: u32,
    pub pct_of_supply: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PositioningResult {
    pub cohorts: Vec<PositioningCohort>,
}

pub fn compute_positioning(positions: &[Position], now: i64) -> PositioningResult {
    let mut totals = [0.0_f64; 8];
    let mut counts = [0_u32; 8];

    for p in positions {
        let age = (now - p.acquired_at).max(0);
        let bucket = AgeBucket::from_age_seconds(age);
        let idx = AgeBucket::ALL.iter().position(|b| *b == bucket).unwrap();
        totals[idx] += p.quantity;
        counts[idx] += 1;
    }

    let total_supply: f64 = totals.iter().sum();

    let cohorts = AgeBucket::ALL
        .iter()
        .enumerate()
        .map(|(i, bucket)| PositioningCohort {
            age_bucket: bucket.label(),
            total_quantity: totals[i],
            wallet_count: counts[i],
            pct_of_supply: if total_supply > 0.0 {
                totals[i] / total_supply * 100.0
            } else {
                0.0
            },
        })
        .collect();

    PositioningResult { cohorts }
}
