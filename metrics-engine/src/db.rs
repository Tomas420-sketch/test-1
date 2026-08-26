//! Kết nối tới Postgres LOCAL mà `envio dev` tự dựng qua Docker.
//!
//! Khi bạn chạy `npm run dev` trong thư mục indexer (HyperIndex), Envio tự
//! tạo 1 container Postgres + Hasura local. Connection string mặc định nằm
//! trong file `generated/docker-compose.yaml` của project indexer (thường
//! là postgres://postgres:testing@localhost:5433/envio-dev — LUÔN kiểm tra
//! lại file đó vì port/user/password có thể đổi theo version envio).
//!
//! Đọc trực tiếp Postgres (thay vì qua GraphQL) để metrics engine có thể
//! chạy SQL tuỳ ý — cần thiết cho các phép tính nặng như clustering (§7)
//! và holder flow theo ngày (§5), tránh giới hạn pagination của GraphQL.

use sqlx::postgres::{PgPool, PgPoolOptions};
use std::env;

pub async fn connect() -> anyhow::Result<PgPool> {
    let url = env::var("ENVIO_DATABASE_URL").unwrap_or_else(|_| {
        // Giá trị mặc định của envio local dev — SỬA nếu docker-compose.yaml
        // của bạn khác.
        "postgres://postgres:testing@localhost:5433/envio-dev".to_string()
    });

    let pool = PgPoolOptions::new()
        .max_connections(8) // pool riêng cho đọc — xem §14.2 bẫy hiệu năng
        .connect(&url)
        .await?;

    Ok(pool)
}
