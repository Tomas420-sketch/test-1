//! Gọi thẳng HyperSync (bỏ qua HyperIndex/`envio dev`) để backfill on-demand
//! 1 token bất kỳ, kích hoạt khi user search + bấm "Run" trên UI.
//!
//! Quyết định kiến trúc 26/08/2026 (xem HANDOFF.md "PIVOT kiến trúc lớn"):
//! HyperIndex chỉ index được token khai báo TRƯỚC trong config.yaml, không
//! hỗ trợ thêm token lúc runtime. HyperSync tự nó là API query linh hoạt,
//! nhận thẳng address + block range — đúng công cụ cho tính năng on-demand.
//!
//! API thật của crate `hypersync-client` (đã đọc source thật trong cargo
//! registry, KHÔNG đoán): `Client::builder().chain_id(id).api_token(tok)`,
//! `Query { from_block, to_block, logs, field_selection, .. }`,
//! `client.get(&query).await` trả `QueryResponse<ResponseData>` với
//! `data.logs: Vec<Vec<Log>>` và `data.blocks: Vec<Vec<Block>>`.

use crate::ingest;
use anyhow::{Context, Result};
use hypersync_client::net_types::{
    BlockField, FieldSelection, LogField, LogFilter, LogSelection, Query, TransactionField,
};
use hypersync_client::simple_types::{Block, Log};
use hypersync_client::{format::Address, Client};
use sqlx::PgPool;
use std::collections::{BTreeSet, HashMap};
use std::str::FromStr;

/// Chữ ký chuẩn ERC-20 Transfer — topic0 = keccak256("Transfer(address,address,uint256)").
const TRANSFER_TOPIC0: &str =
    "0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef";

/// 1 dòng Transfer đã decode, sẵn sàng ghi Postgres — KHÔNG có field nào bịa,
/// nếu HyperSync không trả timestamp (log không map được với block) thì để
/// `None`, không tự gán giờ hiện tại.
#[derive(Debug, Clone)]
pub struct DecodedTransfer {
    pub chain_id: u64,
    pub token_address: String,
    pub from_address: String,
    pub to_address: String,
    /// Giá trị raw (chưa chia decimals) dạng string thập phân — tránh mất
    /// độ chính xác so với f64/i64 cho token decimals lớn.
    pub value_raw: String,
    pub block_number: u64,
    pub timestamp: Option<i64>,
    pub tx_hash: String,
    pub log_index: u64,
}

/// Kết quả 1 lượt backfill — trả về để UI hiện tiến độ, KHÔNG bịa số nếu
/// HyperSync trả về rỗng (token chưa từng giao dịch trong khoảng block).
#[derive(Debug, Clone, serde::Serialize)]
pub struct BackfillSummary {
    pub chain_id: u64,
    pub token_address: String,
    pub from_block: u64,
    pub to_block: u64,
    pub transfers_found: usize,
}

/// Ước tính block time trung bình (giây/block) — dùng để tính from_block
/// cho backfill N ngày. Chỉ hỗ trợ hệ Ethereum (Mainnet + L2 phổ biến)
/// theo phạm vi user yêu cầu (ENA/ONDO/token nhỏ hệ ETH), KHÔNG đoán cho
/// chain chưa liệt kê — trả lỗi rõ ràng thay vì number sai.
pub fn seconds_per_block(chain_id: u64) -> Result<f64> {
    match chain_id {
        1 => Ok(12.0),      // Ethereum mainnet
        8453 => Ok(2.0),    // Base
        42161 => Ok(0.25),  // Arbitrum One
        10 => Ok(2.0),      // Optimism
        56 => Ok(2.0),      // BSC (đã dùng ở pipeline cũ)
        _ => anyhow::bail!(
            "Chưa biết block time trung bình cho chain_id {chain_id} — thêm vào seconds_per_block() trước khi dùng, đừng đoán."
        ),
    }
}

/// Lấy block tip hiện tại của chain qua HyperSync (không qua RPC ngoài).
pub async fn get_chain_height(chain_id: u64) -> Result<u64> {
    let client = build_client(chain_id)?;
    client.get_height().await.context("get_height thất bại")
}

fn build_client(chain_id: u64) -> Result<Client> {
    let api_token = std::env::var("ENVIO_API_TOKEN")
        .context("Thiếu ENVIO_API_TOKEN — cần set trong .env (xem HANDOFF.md)")?;
    Client::builder()
        .chain_id(chain_id)
        .api_token(api_token)
        .build()
        .context("Khởi tạo HyperSync client thất bại")
}

/// Query + GHI POSTGRES NGAY sau mỗi trang HyperSync trả về (thay vì gom
/// hết vào RAM rồi ghi 1 lần ở cuối) — để tắt app giữa chừng chỉ mất phần
/// CHƯA fetch, không mất toàn bộ tiến trình của lần Run đó. Cập nhật
/// `tokens.last_synced_block` sau mỗi trang để lần Run sau biết resume từ
/// đâu (dù hiện tại UI luôn gọi lại từ from_block gốc — resume thật sự
/// dùng cho job cập nhật hàng ngày sau này).
pub async fn backfill_erc20_transfers(
    pool: &PgPool,
    chain_id: u64,
    token_address: &str,
    from_block: u64,
    to_block: Option<u64>,
) -> Result<usize> {
    let client = build_client(chain_id)?;
    let address = Address::from_str(token_address)
        .with_context(|| format!("Địa chỉ token không hợp lệ: {token_address}"))?;
    let topic0 = hypersync_client::format::LogArgument::from_str(TRANSFER_TOPIC0)
        .context("parse topic0 Transfer thất bại")?;

    let mut log_fields = BTreeSet::new();
    log_fields.insert(LogField::Data);
    log_fields.insert(LogField::Topic0);
    log_fields.insert(LogField::Topic1);
    log_fields.insert(LogField::Topic2);
    log_fields.insert(LogField::Address);
    log_fields.insert(LogField::BlockNumber);
    log_fields.insert(LogField::TransactionHash);
    log_fields.insert(LogField::LogIndex);

    let mut block_fields = BTreeSet::new();
    block_fields.insert(BlockField::Number);
    block_fields.insert(BlockField::Timestamp);

    let query = Query {
        from_block,
        to_block,
        logs: vec![LogSelection::from(LogFilter {
            address: vec![address],
            topics: [vec![topic0], vec![], vec![], vec![]].into(),
            ..Default::default()
        })],
        transactions: vec![],
        field_selection: FieldSelection {
            log: log_fields,
            block: block_fields,
            transaction: BTreeSet::<TransactionField>::new(),
            trace: Default::default(),
        },
        ..Default::default()
    };

    let mut next_from = from_block;
    let mut total_written = 0usize;

    loop {
        let mut q = query.clone();
        q.from_block = next_from;
        let response = client.get(&q).await.context("HyperSync query thất bại")?;

        let mut page_logs: Vec<Log> = Vec::new();
        for batch in response.data.logs {
            page_logs.extend(batch);
        }
        let mut blocks_by_number: HashMap<u64, Block> = HashMap::new();
        for batch in response.data.blocks {
            for b in batch {
                if let Some(n) = b.number {
                    blocks_by_number.insert(n, b);
                }
            }
        }

        let page_transfers: Vec<DecodedTransfer> = page_logs
            .into_iter()
            .filter_map(|log| decode_transfer_log(chain_id, &log, &blocks_by_number))
            .collect();

        // Ghi ngay — an toàn nếu bị tắt app sau bước này, chỉ mất trang kế
        // tiếp chưa fetch, không mất trang vừa ghi.
        total_written += page_transfers.len();
        ingest::ingest_transfers(pool, &page_transfers).await?;
        ingest::upsert_token_state(pool, chain_id, token_address, from_block, response.next_block)
            .await?;

        let reached_target = match to_block {
            Some(tb) => response.next_block >= tb,
            None => response.archive_height.map_or(true, |h| response.next_block >= h),
        };
        if reached_target || response.next_block <= next_from {
            break;
        }
        next_from = response.next_block;
    }

    Ok(total_written)
}

/// (Giữ lại cho test/CLI thủ công) — bản KHÔNG ghi DB, gom hết vào RAM rồi
/// trả về 1 lần. Pipeline chính (Tauri command) dùng
/// `backfill_erc20_transfers` ở trên, không dùng hàm này.
#[allow(dead_code)]
pub async fn fetch_erc20_transfers(
    chain_id: u64,
    token_address: &str,
    from_block: u64,
    to_block: Option<u64>,
) -> Result<Vec<DecodedTransfer>> {
    let client = build_client(chain_id)?;
    let address = Address::from_str(token_address)
        .with_context(|| format!("Địa chỉ token không hợp lệ: {token_address}"))?;
    let topic0 = hypersync_client::format::LogArgument::from_str(TRANSFER_TOPIC0)
        .context("parse topic0 Transfer thất bại")?;

    let mut log_fields = BTreeSet::new();
    log_fields.insert(LogField::Data);
    log_fields.insert(LogField::Topic0);
    log_fields.insert(LogField::Topic1);
    log_fields.insert(LogField::Topic2);
    log_fields.insert(LogField::Address);
    log_fields.insert(LogField::BlockNumber);
    log_fields.insert(LogField::TransactionHash);
    log_fields.insert(LogField::LogIndex);

    let mut block_fields = BTreeSet::new();
    block_fields.insert(BlockField::Number);
    block_fields.insert(BlockField::Timestamp);

    let query = Query {
        from_block,
        to_block,
        logs: vec![LogSelection::from(LogFilter {
            address: vec![address],
            topics: [vec![topic0], vec![], vec![], vec![]].into(),
            ..Default::default()
        })],
        // KHÔNG dùng include_all_blocks — chỉ cần block của log đã match,
        // để không kéo thừa toàn bộ block trong khoảng (tốn RPM/bandwidth
        // vô ích khi free tier chỉ 30 RPM).
        transactions: vec![],
        field_selection: FieldSelection {
            log: log_fields,
            block: block_fields,
            transaction: BTreeSet::<TransactionField>::new(),
            trace: Default::default(),
        },
        ..Default::default()
    };

    let mut all_logs: Vec<Log> = Vec::new();
    let mut blocks_by_number: HashMap<u64, Block> = HashMap::new();
    let mut next_from = from_block;

    // HyperSync phân trang theo `next_block` — lặp tới khi hết dữ liệu
    // trong khoảng, tôn trọng rate limit 30 RPM của gói free (client tự
    // sleep khi cần nhờ `proactive_rate_limit_sleep` mặc định = true).
    loop {
        let mut q = query.clone();
        q.from_block = next_from;
        let response = client.get(&q).await.context("HyperSync query thất bại")?;

        for batch in response.data.logs {
            all_logs.extend(batch);
        }
        for batch in response.data.blocks {
            for b in batch {
                if let Some(n) = b.number {
                    blocks_by_number.insert(n, b);
                }
            }
        }

        let reached_target = match to_block {
            Some(tb) => response.next_block >= tb,
            None => response.archive_height.map_or(true, |h| response.next_block >= h),
        };
        if reached_target || response.next_block <= next_from {
            break;
        }
        next_from = response.next_block;
    }

    let out = all_logs
        .into_iter()
        .filter_map(|log| decode_transfer_log(chain_id, &log, &blocks_by_number))
        .collect();
    Ok(out)
}

fn decode_transfer_log(
    chain_id: u64,
    log: &Log,
    blocks_by_number: &HashMap<u64, Block>,
) -> Option<DecodedTransfer> {
    // Không bịa dữ liệu: thiếu field bắt buộc nào thì bỏ qua log đó thay vì
    // đoán giá trị — log lỗi nên xem lại field_selection nếu việc này xảy
    // ra thường xuyên.
    let address = log.address.clone()?;
    let block_number: u64 = log.block_number?.into();
    let tx_hash = log.transaction_hash.clone()?;
    let log_index: u64 = log.log_index?.into();
    let data = log.data.as_ref()?;

    let from_topic = log.topics.get(1)?.as_ref()?;
    let to_topic = log.topics.get(2)?.as_ref()?;
    let from_address = format!("0x{}", hex::encode(&from_topic.as_ref()[12..32]));
    let to_address = format!("0x{}", hex::encode(&to_topic.as_ref()[12..32]));

    let value_bytes = data.as_ref();
    let value_raw = if value_bytes.is_empty() {
        "0".to_string()
    } else {
        num_bigint::BigUint::from_bytes_be(value_bytes).to_string()
    };

    // Quantity = big-endian bytes tuỳ độ dài (không phải số cố định 8 byte),
    // parse thủ công thay vì "as i64".
    let timestamp = blocks_by_number
        .get(&block_number)
        .and_then(|b| b.timestamp.as_ref())
        .map(|q| {
            q.as_ref()
                .iter()
                .fold(0u64, |acc, byte| (acc << 8) | (*byte as u64)) as i64
        });

    Some(DecodedTransfer {
        chain_id,
        token_address: format!("0x{}", hex::encode(address.as_ref())),
        from_address,
        to_address,
        value_raw,
        block_number,
        timestamp,
        tx_hash: format!("0x{}", hex::encode(tx_hash.as_ref())),
        log_index,
    })
}
