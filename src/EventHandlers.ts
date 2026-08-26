import { ERC20Token } from "generated";

/**
 * Handler cho sự kiện Transfer — đây là FACT on-chain đã xảy ra thật,
 * không phải suy luận. Mỗi Transfer:
 *  - Trừ balance của "from" (trừ khi from = zero address, tức mint)
 *  - Cộng balance của "to" (trừ khi to = zero address, tức burn)
 *  - Cập nhật firstSeenAt / lastActivityAt / transferCount cho cả 2 account
 *
 * Ghi chú theo nguyên tắc bất biến trong METRICSREFERENCE.md:
 *  - Không bịa dữ liệu thiếu: nếu account chưa tồn tại trong store, tạo mới
 *    với giá trị khởi tạo rõ ràng (0), không suy đoán lịch sử trước đó.
 *  - Đây chỉ là lớp ghi fact (Transfer + balance hiện tại) — các metric suy
 *    luận (cost basis, URPD, clustering...) là các bước tính toán RIÊNG,
 *    chạy sau, đọc từ dữ liệu Transfer này làm input, không được trộn logic
 *    suy luận vào ngay trong handler ghi fact.
 */

const ZERO_ADDRESS = "0x0000000000000000000000000000000000000000";

// USDC có 6 decimal. Ngưỡng lưu Transfer log: chỉ giữ giao dịch 100K–100M
// USDC (quyết định chốt 25/08/2026, để giới hạn dung lượng Postgres local —
// xem HANDOFF.md). Giao dịch ngoài ngưỡng vẫn được CỘNG/TRỪ vào balance của
// Account (không bỏ qua — nếu bỏ, balance sẽ sai), chỉ KHÔNG ghi dòng
// Transfer riêng lẻ xuống DB. Hệ quả đã biết: Cost Basis/URPD sau này sẽ
// không có đủ dữ liệu giao dịch nhỏ cho các ví có hoạt động ngoài ngưỡng —
// khi build 2 metric đó, phải trả rõ "dữ liệu không đầy đủ", không suy diễn.
const MIN_LOGGED_VALUE = 100_000n * 1_000_000n; // 100,000 USDC
const MAX_LOGGED_VALUE = 100_000_000n * 1_000_000n; // 100,000,000 USDC

ERC20Token.Transfer.handler(async ({ event, context }) => {
  const chainId = event.chainId;
  const timestamp = BigInt(event.block.timestamp);
  const value = event.params.value;

  const fromId = `${chainId}-${event.params.from.toLowerCase()}`;
  const toId = `${chainId}-${event.params.to.toLowerCase()}`;

  // ---- Cập nhật/khởi tạo account "from" (trừ mint: from = zero address) ----
  if (event.params.from.toLowerCase() !== ZERO_ADDRESS) {
    const fromAccount = await context.Account.get(fromId);

    if (fromAccount) {
      context.Account.set({
        ...fromAccount,
        balance: fromAccount.balance - value,
        lastActivityAt: timestamp,
        transferCount: fromAccount.transferCount + 1,
      });
    } else {
      // Ví chưa từng xuất hiện mà đã gửi đi — dữ liệu không đầy đủ trước
      // block bắt đầu index (start_block). Vẫn tạo record để không mất fact,
      // nhưng balance có thể âm — đây là dấu hiệu cần backfill từ block sớm
      // hơn, không phải bịa số liệu.
      context.Account.set({
        id: fromId,
        chainId,
        address: event.params.from.toLowerCase(),
        balance: BigInt(0) - value,
        firstSeenAt: timestamp,
        lastActivityAt: timestamp,
        transferCount: 1,
      });
    }
  }

  // ---- Cập nhật/khởi tạo account "to" (trừ burn: to = zero address) ----
  if (event.params.to.toLowerCase() !== ZERO_ADDRESS) {
    const toAccount = await context.Account.get(toId);

    if (toAccount) {
      context.Account.set({
        ...toAccount,
        balance: toAccount.balance + value,
        lastActivityAt: timestamp,
        transferCount: toAccount.transferCount + 1,
      });
    } else {
      context.Account.set({
        id: toId,
        chainId,
        address: event.params.to.toLowerCase(),
        balance: value,
        firstSeenAt: timestamp,
        lastActivityAt: timestamp,
        transferCount: 1,
      });
    }
  }

  // ---- Ghi fact Transfer — CHỈ trong ngưỡng 100K–100M USDC ----
  // Balance ở trên đã cộng/trừ đúng bất kể ngưỡng; đoạn này chỉ quyết định
  // có lưu lại dòng log chi tiết hay không, để giới hạn dung lượng.
  if (value >= MIN_LOGGED_VALUE && value <= MAX_LOGGED_VALUE) {
    context.Transfer.set({
      id: `${chainId}-${event.transaction.hash}-${event.logIndex}`,
      chainId,
      from_id: fromId,
      to_id: toId,
      value,
      blockNumber: event.block.number,
      timestamp,
      txHash: event.transaction.hash,
      logIndex: event.logIndex,
    });
  }
});
