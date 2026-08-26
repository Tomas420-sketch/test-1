//! Schema Postgres RIÊNG cho pipeline HyperSync trực tiếp (pivot 26/08/2026)
//! — KHÔNG dùng chung bảng `Account`/`Transfer` do `envio dev` sinh ra (dữ
//! liệu USDC cũ vẫn giữ nguyên trong 2 bảng đó, không đụng tới). Đa token
//! nên cần cột `token_address`, và có bảng theo dõi trạng thái backfill
//! từng token để job cập nhật hàng ngày biết bắt đầu từ đâu.

use sqlx::PgPool;

pub async fn ensure_schema(pool: &PgPool) -> anyhow::Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tokens (
            chain_id BIGINT NOT NULL,
            address TEXT NOT NULL,
            symbol TEXT,
            decimals INT,
            first_backfill_at BIGINT,
            last_synced_block BIGINT,
            backfill_from_block BIGINT,
            PRIMARY KEY (chain_id, address)
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS token_transfers (
            id TEXT PRIMARY KEY,
            chain_id BIGINT NOT NULL,
            token_address TEXT NOT NULL,
            from_address TEXT NOT NULL,
            to_address TEXT NOT NULL,
            value_raw NUMERIC NOT NULL,
            block_number BIGINT NOT NULL,
            "timestamp" BIGINT,
            tx_hash TEXT NOT NULL,
            log_index BIGINT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_token_transfers_token
            ON token_transfers (chain_id, token_address)
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS token_accounts (
            chain_id BIGINT NOT NULL,
            token_address TEXT NOT NULL,
            address TEXT NOT NULL,
            balance NUMERIC NOT NULL DEFAULT 0,
            first_seen_at BIGINT,
            last_activity_at BIGINT,
            transfer_count INT NOT NULL DEFAULT 0,
            PRIMARY KEY (chain_id, token_address, address)
        )
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
