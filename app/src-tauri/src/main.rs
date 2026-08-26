#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Pivot 26/08/2026 (xem HANDOFF.md): tab Metric giờ gọi thẳng
// `#[tauri::command] run_backfill` xuống `metrics-engine` (HyperSync
// trực tiếp, on-demand theo token user search) — không còn phụ thuộc
// `envio dev`/GraphQL cho phần Metric nữa. Dashboard/History/Wallet
// Detail (USDC 90 ngày cũ) vẫn đọc GraphQL như trước, không đổi.

use serde::Serialize;

#[derive(Debug, Serialize)]
struct BackfillResult {
    chain_id: u64,
    token_address: String,
    from_block: u64,
    to_block: u64,
    transfers_found: usize,
}

#[tauri::command]
async fn run_backfill(
    chain_id: u64,
    token_address: String,
    days_back: u64,
) -> Result<BackfillResult, String> {
    let pool = wallettrack_metrics::connect_db()
        .await
        .map_err(|e| format!("Không kết nối được Postgres: {e}"))?;

    let summary =
        wallettrack_metrics::run_token_backfill(&pool, chain_id, &token_address, days_back)
            .await
            .map_err(|e| format!("Backfill thất bại: {e}"))?;

    Ok(BackfillResult {
        chain_id: summary.chain_id,
        token_address: summary.token_address,
        from_block: summary.from_block,
        to_block: summary.to_block,
        transfers_found: summary.transfers_found,
    })
}

fn main() {
    // Nạp .env ở root project (chứa ENVIO_API_TOKEN) — cwd lúc `cargo
    // tauri dev/build` thường là app/src-tauri, nên trỏ tương đối lên 2
    // cấp. Không báo lỗi nếu thiếu file — để lỗi thật hiện ra rõ ràng lúc
    // gọi run_backfill (thiếu ENVIO_API_TOKEN) thay vì crash lúc khởi động.
    let _ = dotenvy::from_path("../../.env");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![run_backfill])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
