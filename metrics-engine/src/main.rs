use wallettrack_metrics::metrics::positioning::compute_positioning;
use wallettrack_metrics::{db, repo};
use tracing::{info, warn};

/// Entry point cho metrics engine — service Rust RIÊNG, đọc dữ liệu
/// Transfer/Account đã được HyperIndex (TypeScript, thư mục gốc project)
/// ghi vào Postgres local, tính các metric §1-§10 trong
/// METRICSREFERENCE.md, rồi lưu snapshot để frontend đọc.
///
/// Hiện tại pipeline chạy được cho 2 metric có đủ dữ liệu từ HyperIndex:
///   - Gini Coefficient (§4) — chỉ cần balance
///   - Smart Positioning (§6) — cần balance + lần nhận gần nhất
///
/// Cost Basis (§1), URPD (§3), MFI (§8), Clustering (§7), A1Radar (§9)
/// CHƯA chạy được — cần thêm price feed và/hoặc decode sự kiện Swap DEX,
/// hiện indexer chỉ bắt Transfer của chính token đang theo dõi. Xem
/// README "Việc cần làm tiếp".
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    info!("wallettrack-metrics: kết nối Postgres local (Envio HyperIndex dev)...");
    let pool = db::connect().await?;
    info!("Kết nối thành công.");

    // TODO: đọc danh sách chain_id thật từ config.yaml thay vì hard-code.
    // Khớp với config.yaml: 1 = Ethereum, 56 = BSC, 8453 = Base.
    let chain_ids = [1, 56, 8453];

    for chain_id in chain_ids {
        match repo::compute_gini_for_chain(&pool, chain_id).await {
            Ok(Some(gini)) => info!(chain_id, gini, "Gini coefficient"),
            Ok(None) => warn!(chain_id, "Chưa đủ dữ liệu để tính Gini (chưa có account nào)"),
            Err(e) => warn!(chain_id, error = %e, "Lỗi khi tính Gini — kiểm tra tên bảng/cột trong repo.rs"),
        }

        match repo::build_positions_for_chain(&pool, chain_id).await {
            Ok(positions) if !positions.is_empty() => {
                let now = chrono::Utc::now().timestamp();
                let result = compute_positioning(&positions, now);
                for cohort in &result.cohorts {
                    info!(
                        chain_id,
                        cohort = cohort.age_bucket,
                        wallet_count = cohort.wallet_count,
                        pct_of_supply = format!("{:.2}%", cohort.pct_of_supply),
                        "Positioning cohort"
                    );
                }
            }
            Ok(_) => warn!(chain_id, "Chưa có vị thế nào để tính Positioning"),
            Err(e) => warn!(chain_id, error = %e, "Lỗi khi tính Positioning — kiểm tra tên bảng/cột trong repo.rs"),
        }
    }

    // TODO: pipeline chạy theo lịch (vd mỗi 6h cho clustering theo §14.1):
    //   1. Đọc Transfer/Account mới từ Postgres kể từ lần chạy trước
    //   2. Gọi các hàm trong metrics::* tương ứng
    //   3. Ghi kết quả vào bảng snapshot (tự định nghĩa, có computed_at)
    //   4. Frontend/API đọc snapshot, KHÔNG tính lại mỗi request UI

    info!("Chạy xong 1 lượt. Xem README.md để biết bước tiếp theo (snapshot storage, scheduler).");
    Ok(())
}
