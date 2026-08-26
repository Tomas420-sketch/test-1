//! Expose API cho app Tauri gọi qua `#[tauri::command]` (pivot 26/08/2026
//! — xem HANDOFF.md). Đây là entry point duy nhất Tauri cần biết:
//! `run_token_backfill`.

pub mod db;
pub mod hypersync;
pub mod ingest;
pub mod metrics;
pub mod repo;
pub mod schema;

use hypersync::BackfillSummary;
use sqlx::PgPool;

/// Backfill on-demand 1 token: tính from_block theo số ngày yêu cầu, gọi
/// HyperSync, ghi Postgres, cập nhật trạng thái token. Gọi lại nhiều lần
/// (vd user bấm Run lại) sẽ AN TOÀN — transfer đã có không bị cộng lại
/// balance 2 lần (xem ingest.rs).
pub async fn run_token_backfill(
    pool: &PgPool,
    chain_id: u64,
    token_address: &str,
    days_back: u64,
) -> anyhow::Result<BackfillSummary> {
    schema::ensure_schema(pool).await?;

    let tip = hypersync::get_chain_height(chain_id).await?;
    let sec_per_block = hypersync::seconds_per_block(chain_id)?;
    let blocks_back = ((days_back as f64) * 86400.0 / sec_per_block) as u64;
    let from_block = tip.saturating_sub(blocks_back);

    // Ghi Postgres NGAY sau mỗi trang HyperSync (xem hypersync.rs) — tắt
    // app giữa chừng chỉ mất phần chưa fetch, không mất toàn bộ.
    let transfers_found =
        hypersync::backfill_erc20_transfers(pool, chain_id, token_address, from_block, Some(tip))
            .await?;

    Ok(BackfillSummary {
        chain_id,
        token_address: token_address.to_string(),
        from_block,
        to_block: tip,
        transfers_found,
    })
}

/// Kết nối Postgres — dùng chung connection string với `db::connect()`
/// hiện có (ENVIO_DATABASE_URL hoặc default local).
pub async fn connect_db() -> anyhow::Result<PgPool> {
    db::connect().await
}
