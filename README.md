# WalletTrack Indexer (Envio HyperIndex)

Indexer đa chain (Ethereum, BSC, Base) cho token ERC-20 — ghi lại toàn bộ
sự kiện `Transfer` và số dư từng ví theo từng chain, làm nền cho app
Wallet Tracker (Dashboard, History, Wallet Detail, Metric).

## Việc cần làm trước khi chạy

1. **Thay địa chỉ contract** trong `config.yaml` — hiện đang là placeholder
   `0xTOKEN_ADDRESS_ETHEREUM` / `_BSC` / `_BASE`. Nếu chưa deploy contract
   thật, xoá bớt các chain chưa cần và giữ 1 chain để test trước.
2. Cài dependency:
   ```
   npm install
   ```
3. Chạy local dev (cần Docker Desktop đang mở — Envio dùng Postgres qua
   Docker cho môi trường dev):
   ```
   npm run dev
   ```
   Envio sẽ tự sinh code trong `generated/`, chạy indexer local, và mở
   Hasura console để bạn xem dữ liệu/GraphQL trực tiếp.
4. Khi ổn, push code lên branch `envio` (branch đã cấu hình deploy trên
   Envio Hosted Service, gói Development/free) để tự động deploy:
   ```
   git checkout -b envio
   git push -u origin envio
   ```

## Cấu trúc

- `config.yaml` — khai báo chain, contract, event cần index
- `schema.graphql` — định nghĩa entity `Account` (số dư/ví) và `Transfer`
  (fact giao dịch)
- `src/EventHandlers.ts` — logic xử lý sự kiện Transfer, chỉ ghi fact
  (không suy luận) — đúng nguyên tắc trong `METRICSREFERENCE.md`

## Bước tiếp theo (sau khi indexer chạy được)

- Các metric nâng cao (Cost Basis, URPD, Gini, Clustering, MFI, A1Radar...)
  sẽ là 1 lớp tính toán RIÊNG, đọc dữ liệu `Transfer`/`Account` này làm
  input — chưa nằm trong handler này. Sẽ bổ sung khi có skill/hướng dẫn
  công thức chi tiết.
- Whale Alert realtime (giao dịch stablecoin lớn) là 1 service riêng biệt,
  không nằm trong indexer này — sẽ thiết kế sau.
