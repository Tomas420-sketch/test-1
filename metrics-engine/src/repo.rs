//! Đọc dữ liệu fact (Account/Transfer) từ Postgres do HyperIndex ghi.
//!
//! ⚠️ TÊN BẢNG/CỘT DƯỚI ĐÂY LÀ SUY ĐOÁN CÓ CĂN CỨ (theo field trong
//! `schema.graphql` gốc + convention snake_case chuẩn của Hasura/Envio),
//! CHƯA được xác nhận với schema Postgres thật vì tôi không truy cập được
//! máy bạn để kiểm tra. Sau khi chạy `npm run dev` lần đầu, xác nhận lại:
//!
//!   psql "postgres://postgres:testing@localhost:5433/envio-dev"
//!   \dt                     -- liệt kê bảng
//!   \d "Account"            -- xem đúng tên cột thật
//!   \d "Transfer"
//!
//! Nếu tên khác (vd bảng viết thường "account", cột "chainid" không có
//! gạch dưới...), SỬA LẠI hằng số bên dưới cho khớp — đừng đoán tiếp,
//! lấy từ `\d` thật.

use crate::metrics::holder_flow::gini_coefficient;
use crate::metrics::positioning::Position;
use anyhow::Result;
use sqlx::PgPool;
use sqlx::Row;

pub struct AccountRow {
    pub id: String,
    pub chain_id: i32,
    pub address: String,
    pub balance: f64,
    pub first_seen_at: i64,
    pub last_activity_at: i64,
}

/// Đọc toàn bộ Account của 1 chain — dùng cho Gini (§4) và làm input thô
/// cho Positioning (§6) khi kết hợp với `last_acquisition_times`.
pub async fn fetch_accounts(pool: &PgPool, chain_id: i32) -> Result<Vec<AccountRow>> {
    let rows = sqlx::query(
        r#"
        SELECT id, "chainId" AS chain_id, address, balance::float8 AS balance,
               "firstSeenAt"::bigint AS first_seen_at,
               "lastActivityAt"::bigint AS last_activity_at
        FROM "Account"
        WHERE "chainId" = $1
        "#,
    )
    .bind(chain_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| AccountRow {
            id: r.get("id"),
            chain_id: r.get("chain_id"),
            address: r.get("address"),
            balance: r.get("balance"),
            first_seen_at: r.get("first_seen_at"),
            last_activity_at: r.get("last_activity_at"),
        })
        .collect())
}

/// Thời điểm NHẬN (incoming transfer) gần nhất cho mỗi account — đây mới
/// đúng là "lần mua/nhận GẦN NHẤT" theo định nghĩa §6 Smart Positioning
/// (không phải firstSeenAt, vì đó là lần đầu tiên xuất hiện chứ không
/// phải lần gần nhất).
pub async fn fetch_last_incoming_transfer_times(
    pool: &PgPool,
    chain_id: i32,
) -> Result<std::collections::HashMap<String, i64>> {
    let rows = sqlx::query(
        r#"
        SELECT "to_id" AS account_id, MAX(timestamp::bigint) AS last_in
        FROM "Transfer"
        WHERE "chainId" = $1
        GROUP BY "to_id"
        "#,
    )
    .bind(chain_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| (r.get::<String, _>("account_id"), r.get::<i64, _>("last_in")))
        .collect())
}

/// Gini Coefficient (§4) trên toàn bộ balance của 1 chain.
pub async fn compute_gini_for_chain(pool: &PgPool, chain_id: i32) -> Result<Option<f64>> {
    let accounts = fetch_accounts(pool, chain_id).await?;
    let balances: Vec<f64> = accounts.iter().map(|a| a.balance).collect();
    Ok(gini_coefficient(&balances))
}

/// Smart Positioning (§6): kết hợp balance hiện tại + lần nhận gần nhất.
/// Account nào chưa từng NHẬN (chỉ gửi đi, vd chỉ mint cho người khác rồi
/// tự balance âm — hiếm) sẽ bị loại khỏi kết quả thay vì bịa acquired_at.
pub async fn build_positions_for_chain(pool: &PgPool, chain_id: i32) -> Result<Vec<Position>> {
    let accounts = fetch_accounts(pool, chain_id).await?;
    let last_in = fetch_last_incoming_transfer_times(pool, chain_id).await?;

    Ok(accounts
        .into_iter()
        .filter(|a| a.balance > 0.0) // chỉ vị thế đang mở
        .filter_map(|a| {
            last_in.get(&a.id).map(|&acquired_at| Position {
                quantity: a.balance,
                acquired_at,
            })
        })
        .collect())
}
