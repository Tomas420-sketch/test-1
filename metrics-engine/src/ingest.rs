//! Ghi batch DecodedTransfer (từ HyperSync) xuống Postgres — cập nhật
//! balance cộng dồn đúng 1 lần cho mỗi transfer (dùng ON CONFLICT DO
//! NOTHING RETURNING để biết dòng nào MỚI thật sự được ghi, tránh cộng
//! balance 2 lần nếu backfill cùng khoảng block nhiều lần — vd user bấm
//! Run lại cho cùng 1 token).

use crate::hypersync::DecodedTransfer;
use sqlx::types::BigDecimal;
use sqlx::PgPool;
use std::str::FromStr;

pub async fn ingest_transfers(pool: &PgPool, transfers: &[DecodedTransfer]) -> anyhow::Result<()> {
    let mut sorted: Vec<&DecodedTransfer> = transfers.iter().collect();
    sorted.sort_by_key(|t| (t.block_number, t.log_index));

    for t in sorted {
        let id = format!("{}-{}-{}", t.chain_id, t.tx_hash, t.log_index);
        let value = BigDecimal::from_str(&t.value_raw).unwrap_or_default();

        let inserted: Option<(String,)> = sqlx::query_as(
            r#"
            INSERT INTO token_transfers
                (id, chain_id, token_address, from_address, to_address,
                 value_raw, block_number, "timestamp", tx_hash, log_index)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (id) DO NOTHING
            RETURNING id
            "#,
        )
        .bind(&id)
        .bind(t.chain_id as i64)
        .bind(&t.token_address)
        .bind(&t.from_address)
        .bind(&t.to_address)
        .bind(&value)
        .bind(t.block_number as i64)
        .bind(t.timestamp)
        .bind(&t.tx_hash)
        .bind(t.log_index as i64)
        .fetch_optional(pool)
        .await?;

        // Nếu dòng đã tồn tại từ lần backfill trước (ON CONFLICT DO NOTHING
        // không trả row), KHÔNG cộng lại balance — tránh tính trùng.
        if inserted.is_none() {
            continue;
        }

        let ts = t.timestamp.unwrap_or(0);

        // Trừ balance "from" — bỏ qua nếu from = zero address (mint).
        if t.from_address != "0x0000000000000000000000000000000000000000" {
            upsert_account_delta(pool, t.chain_id, &t.token_address, &t.from_address, &(-&value), ts)
                .await?;
        }
        // Cộng balance "to" — bỏ qua nếu to = zero address (burn).
        if t.to_address != "0x0000000000000000000000000000000000000000" {
            upsert_account_delta(pool, t.chain_id, &t.token_address, &t.to_address, &value, ts)
                .await?;
        }
    }

    Ok(())
}

async fn upsert_account_delta(
    pool: &PgPool,
    chain_id: u64,
    token_address: &str,
    address: &str,
    delta: &BigDecimal,
    ts: i64,
) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        INSERT INTO token_accounts
            (chain_id, token_address, address, balance, first_seen_at, last_activity_at, transfer_count)
        VALUES ($1, $2, $3, $4, $5, $5, 1)
        ON CONFLICT (chain_id, token_address, address) DO UPDATE SET
            balance = token_accounts.balance + EXCLUDED.balance,
            last_activity_at = GREATEST(token_accounts.last_activity_at, EXCLUDED.last_activity_at),
            transfer_count = token_accounts.transfer_count + 1
        "#,
    )
    .bind(chain_id as i64)
    .bind(token_address)
    .bind(address)
    .bind(delta)
    .bind(ts)
    .execute(pool)
    .await?;
    Ok(())
}

/// Ghi/cập nhật trạng thái backfill của 1 token — job hàng ngày sau này
/// đọc `last_synced_block` để biết bắt đầu incremental từ đâu.
pub async fn upsert_token_state(
    pool: &PgPool,
    chain_id: u64,
    token_address: &str,
    backfill_from_block: u64,
    last_synced_block: u64,
) -> anyhow::Result<()> {
    let now = chrono::Utc::now().timestamp();
    sqlx::query(
        r#"
        INSERT INTO tokens (chain_id, address, first_backfill_at, last_synced_block, backfill_from_block)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (chain_id, address) DO UPDATE SET
            last_synced_block = GREATEST(tokens.last_synced_block, EXCLUDED.last_synced_block)
        "#,
    )
    .bind(chain_id as i64)
    .bind(token_address)
    .bind(now)
    .bind(last_synced_block as i64)
    .bind(backfill_from_block as i64)
    .execute(pool)
    .await?;
    Ok(())
}
