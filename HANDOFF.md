# HANDOFF — Wallet Tracker (Ledgerline) — đọc file này trước khi làm gì

Dự án được thiết kế qua Claude (Cowork, chạy trên cloud, không có quyền
chạy lệnh trên máy Windows này). Giờ chuyển sang Claude Code (chạy local)
để tiếp tục — vì cần chạy `npm`, `docker`, `cargo tauri build` thật.

## Mục tiêu app

**Ledgerline** — app desktop (Tauri) theo dõi ví crypto đa chain
(Ethereum, BSC, Base), gồm 4 tab: Dashboard, Transaction History (filter
theo chain + chiều giao dịch), Wallet Detail, Metric (deep-dive 1 token
theo các chỉ số on-chain nâng cao). Có thêm Whale Alert realtime (chưa
build) cho giao dịch stablecoin lớn đa chain.

## Kiến trúc đã chốt

1. **Indexer**: Envio HyperIndex, gói Development (free), chạy **LOCAL**
   qua `envio dev` (không deploy lên Envio Hosted) — để tránh giới hạn
   auto-xoá sau 30 ngày/20GB của gói Hosted free. Postgres local do Docker
   quản lý qua **named volume** (`db_data`) — ĐÃ THỬ bind-mount thẳng vào
   `F:\wallettrack\data\postgres` và THẤT BẠI (Postgres không chmod được
   thư mục trên ổ Windows qua WSL2 drvfs → crash loop). Thay vào đó dùng
   `pg_dump` backup định kỳ ra `F:\wallettrack\data\postgres-backup\` —
   xem chi tiết + lệnh thật trong `DATA-PERSISTENCE.md` (đã cập nhật
   25/08/2026).
2. **Dữ liệu index**: USDC thật (không phải token tự deploy) trên 3 chain
   — địa chỉ đã verify qua Etherscan/BscScan/BaseScan, xem `config.yaml`.
3. **Metrics Engine**: Rust riêng (`metrics-engine/`), đọc thẳng Postgres
   local (không qua GraphQL) để tính các chỉ số nâng cao trong
   `METRICSREFERENCE.md` (Cost Basis, Gini, Holder Flow, Positioning,
   Clustering Louvain, MFI, A1Radar, Discovery).
4. **App desktop**: Tauri v2 (`app/`), frontend HTML/CSS/JS tĩnh (không
   framework), gọi GraphQL local thật (`http://localhost:8080/v1/graphql`,
   admin secret local mặc định `testing`) — **KHÔNG còn dữ liệu giả** kể
   từ lần sửa gần nhất.

## Trạng thái từng phần (tính đến lúc handoff)

### ✅ Đã có, đã compile/kiểm tra được từ phía cloud
- `config.yaml`, `schema.graphql`, `src/EventHandlers.ts`, `package.json`
  — chưa chạy thử thật (`npm install` / `npm run dev` CHƯA được xác nhận
  chạy thành công trên máy bạn)
- `metrics-engine/` — Rust, **đã `cargo build` thành công** (compile sạch,
  chỉ warning "unused"). Đã implement đầy đủ + unit test: Cost Basis,
  Gini, Holder Flow series/heatmap, Positioning, Portfolio HHI, Money Flow
  Index. Đã stub (chưa xong) URPD, Clustering Louvain, A1Radar, Discovery
  §10.2 whale firehose — lý do: cần thêm price feed / entity labels / dữ
  liệu counterparty thật chưa có.
- `app/` (Tauri) — code đã viết, **CHƯA build thử** (cần Rust MSVC
  toolchain + Tauri CLI trên máy này, chưa xác nhận đã cài).

### ⚠️ CHƯA XÁC MINH — việc đầu tiên Claude Code cần làm
1. `repo.rs` trong `metrics-engine/` đoán tên bảng/cột Postgres
   (`"Account"`, `"Transfer"`, `"chainId"`...) theo `schema.graphql` —
   CHƯA xác nhận với schema thật. Sau khi `npm run dev` chạy lần đầu, mở
   `psql` (`\d "Account"`, `\d "Transfer"`) hoặc Hasura console
   (`http://localhost:8080`, password `testing`) để xác nhận, sửa
   `repo.rs` nếu khác.
2. `app/frontend/app.js` cũng đoán tên field GraphQL tương tự (`Account`,
   `Transfer`, quan hệ `from`/`to`) — cùng lý do, cùng cách xác nhận.
3. `config.yaml` — `start_block` của **BSC (chain id 56)** là số ước
   lượng CHƯA xác minh (ghi rõ trong file) — cần mở bscscan.com lấy block
   hiện tại rồi sửa lại trước khi chạy `npm run dev`.
4. `DATA-PERSISTENCE.md` hướng dẫn sửa `generated/docker-compose.yaml`
   để bind-mount Postgres — file đó CHƯA tồn tại (chỉ sinh ra sau
   `npm run codegen`), nội dung mẫu trong hướng dẫn CHƯA đối chiếu với
   file thật.

### ❌ Chưa làm
- Whale Alert realtime service (§10.2 trong `METRICSREFERENCE.md`) — cần
  service Rust riêng, WSS subscribe Transfer log stablecoin, decode swap
  qua transaction receipt. Hiện tại UI chỉ hiện thông báo tĩnh "chưa kết
  nối".
- Nối `metrics-engine` vào `app/` (Tauri commands) — hiện 2 phần tách
  rời, Metric tab trên UI chỉ là placeholder mô tả module, chưa có số.
- File `.exe` cài đặt thật — chưa build lần nào (`cargo tauri build`).

## Việc cần làm tiếp theo, ĐÚNG THỨ TỰ

1. Xác nhận `npm install` chạy sạch trong `F:\wallettrack` (Node version
   đã sửa về 22 LTS ở bước trước, `allow-scripts` đã set cho `envio`,
   `esbuild` — nếu npm báo thiếu package nào khác trong danh sách
   allow-scripts, thêm vào).
2. Sửa `start_block` BSC trong `config.yaml` theo hướng dẫn trong file.
3. Làm theo `DATA-PERSISTENCE.md` để bind-mount Postgres.
4. `npm run dev` — cần Docker Desktop đang chạy. Đợi sync xong.
5. Xác minh schema GraphQL thật (mục "⚠️ CHƯA XÁC MINH" #1, #2 ở trên),
   sửa `metrics-engine/src/repo.rs` và `app/frontend/app.js` nếu tên
   field khác.
6. `cd metrics-engine && cargo run` — kiểm tra Gini/Positioning in ra số
   thật, không lỗi.
7. Cài Tauri CLI (`cargo install tauri-cli --version "^2.0.0"`), cần
   Visual Studio C++ Build Tools nếu chưa có.
8. `cd app/src-tauri && cargo tauri dev` — mở app, nhập 1 địa chỉ ví có
   giao dịch USDC thật để test Dashboard/History/Wallet Detail.
9. `cargo tauri build` — ra file `.exe` installer thật tại
   `app/src-tauri/target/release/bundle/nsis/`.
10. (Sau khi ổn định) — build Whale Alert service + nối metrics-engine
    vào Tauri app qua `#[tauri::command]`.

## Cập nhật 26/08/2026 — PIVOT kiến trúc lớn: bỏ envio dev, gọi thẳng HyperSync on-demand

### Lý do pivot
Envio HyperIndex (`config.yaml` + `envio dev`) là mô hình khai báo TĨNH —
phải biết trước token/địa chỉ, chạy `codegen` + restart cả indexer mỗi khi
thêm token mới. Không khớp với yêu cầu thật: user search 1 token bất kỳ
trong tab Metric, bấm nút "Run" → backfill on-demand ngay, xong tự hiện
metric, sau đó giữ realtime (cập nhật mỗi ngày) cho các token đã Run.

Đã xác nhận qua `node_modules/envio/index.d.ts` (đọc trực tiếp): package
`envio` (HyperIndex) chỉ export `experimental_createEffect` (helper viết
logic TRONG EventHandlers.ts) + `S` (schema validate) — KHÔNG có API nào
kiểu `addContract()`/`startIndexing(address)` để thêm mục tiêu index lúc
runtime. HyperIndex là SDK để VIẾT xử lý event, không phải SDK điều khiển
động danh sách token đang index.

**Quyết định: bỏ `envio dev`/`config.yaml`/`src/EventHandlers.ts` khỏi
pipeline chính. Gọi thẳng HyperSync (API query linh hoạt, không cần khai
báo trước, free 30 RPM đã xác nhận) từ Rust, tích hợp vào
`metrics-engine`.** Dữ liệu USDC 90 ngày đã backfill trước đó (185K
Transfer, 813K Account, còn nguyên trong Postgres/Docker) vẫn giữ lại,
nhưng không cập nhật tiếp qua đường cũ.

### Kiến trúc mới
```
User search token trong tab Metric → bấm "Run"
  → Tauri command (app/src-tauri) gọi metrics-engine (Rust)
    → HyperSync client query trực tiếp theo address + block range
    → Ghi Postgres (schema có thể cần đổi: thêm cột token_address
      vào Transfer, vì giờ nhiều token chứ không chỉ USDC cố định)
    → Tính metric từ dữ liệu vừa backfill
  → Trả kết quả về UI, hiện lên tab Metric
  → Đăng ký token này vào 1 job chạy hàng ngày (chưa thiết kế chi tiết:
    cron trong Rust hay scheduled task Windows) → query incremental
    (chỉ block mới từ lần cuối) → cập nhật metric dần theo ngày
```

### Bảng thời gian backfill tối thiểu/khuyến nghị theo từng metric
(User cung cấp trực tiếp 26/08/2026 — đây là chuẩn tham chiếu chính thức,
thay cho METRICSREFERENCE.md bị thiếu)

| Metric | Thời gian tối thiểu | Thời gian khuyến nghị | Lý do |
|---|---|---|---|
| Money Flow Index / Bullish / Overheating | 14–30 ngày | 60–90 ngày | MFI chuẩn dùng cửa sổ 14 kỳ. Cần baseline lịch sử để tính spike_multiplier (so với trung bình). |
| Holder Flow / Accumulation | 30 ngày | 90–180 ngày | Theo dõi delta balance theo cohort tuổi ví. Càng dài càng thấy rõ ví "già" đang gom. |
| Gini Coefficient / Portfolio HHI / Risk | Snapshot hiện tại | Snapshot + 30–90 ngày | Gini/HHI tính realtime được từ balance hiện tại. Lịch sử giúp xem xu hướng tập trung tăng/giảm. |
| Cost Basis / URPD | Từ lúc token ra mắt hoặc ít nhất 180 ngày | Toàn bộ lịch sử (1–2 năm) | Cần biết giá lúc mỗi Transfer xảy ra để gán cost basis từng "lot". URPD là phân phối cost basis hiện tại. |
| Wallet Clustering (Louvain) | 60–90 ngày | 180 ngày+ | Graph transfer càng dài càng ổn định. |
| Smart Positioning / Sustainable | — | 90–180 ngày | Metric phái sinh, lấy từ các metric trên. |

⚠️ **Hệ quả cần xử lý đúng nguyên tắc "không bịa dữ liệu"**: backfill mặc
định (dự kiến 90 ngày cho lần "Run" đầu) sẽ ĐỦ cho MFI/Holder
Flow/Gini/HHI, nhưng KHÔNG ĐỦ cho Cost Basis/URPD (cần 180 ngày–vài năm).
UI phải hiện rõ "dữ liệu chưa đủ, cần backfill sâu hơn" cho 2 metric đó
thay vì tính ra số sai từ dữ liệu thiếu — CHƯA quyết định cơ chế cho user
chọn backfill sâu hơn (checkbox? mặc định luôn tối đa cho phép trong giới
hạn 30 RPM?).

### ❌ Chưa làm (việc tiếp theo, đúng thứ tự)
1. Viết HyperSync client trong Rust (`metrics-engine`) — query theo
   address + block range, decode log Transfer, ghi Postgres.
2. Đổi schema Postgres: thêm `token_address` (và có thể `token_symbol`,
   `token_decimals`) vào bảng Transfer/Account — vì giờ đa token, không
   còn cố định USDC.
3. Thiết kế bảng theo dõi "token nào đã Run, backfill tới đâu rồi, lần
   update gần nhất khi nào" — để job hàng ngày biết cập nhật incremental
   từ đâu.
4. `#[tauri::command]` cho action "Run" — gọi metrics-engine, trả kết quả
   về `app/frontend`.
5. Sửa UI tab Metric: ô search token + nút Run + trạng thái
   loading/backfilling + hiện metric sau khi xong.
6. Job cập nhật hàng ngày cho token đã Run (cơ chế lịch chạy — chưa chọn).
7. Test qua ENA/ONDO (Ethereum) — theo đề xuất ban đầu của user, dữ liệu
   nhẹ hơn USDC nhiều để test nhanh trước khi mở rộng.

### 💡 Ý mở rộng SAU khi MVP chạy ổn (user đề xuất 26/08/2026, chưa làm)
Kết hợp 2 nguồn: (1) HyperSync trực tiếp cho lần "Run" đầu tiên của 1
token (nhanh, on-demand, nhưng bị 30 RPM cá nhân), (2) sau khi 1 token đã
được "Run" thành công, TỰ ĐỘNG thêm token đó vào 1 `config.yaml` riêng và
deploy lên Envio Cloud (Hosted) để duy trì cập nhật liên tục — Hosted có
"Unlimited HyperSync access" cho chính indexer nó chạy (khác với việc gọi
API bằng token cá nhân, xem giải thích trong hội thoại) — rồi định kỳ kéo
dữ liệu qua GraphQL của Hosted về Postgres local, backup trước khi Envio
tự xoá sau 30 ngày/20GB. Cần thiết kế: tự sinh config.yaml theo danh sách
token đã active, cách gọi Envio CLI để deploy chương trình hoá được (chưa
tra cứu), job kéo + backup định kỳ.

## Cập nhật 25/08/2026 — phiên làm việc Claude Code đầu tiên

### Đã xác minh / sửa xong (khác giả định ban đầu ở trên)
- Node.js, npm, Docker Desktop **đã cài** qua winget (Node bị cài hỏng lúc
  đầu, đã gỡ cài lại sạch — `node -v` = v24.19.0).
- `package.json`: `"generated": "link:generated"` **là lỗi thật**, không
  phải do thiếu môi trường — `link:` là cú pháp Yarn, npm không hỗ trợ. Đã
  sửa thành `"file:generated"`. `npm install` chạy sạch (đã approve script
  postinstall của `rescript` qua `npm approve-scripts`).
- `start_block` 3 chain đã verify qua RPC công khai thật (không đoán) và
  sửa lại theo quyết định retention 90 ngày (xem mục dưới) — số cũ trong
  file đã lỗi thời, đừng dùng lại.
- `metrics-engine`: `cargo build` + `cargo test` chạy sạch, **9/9 test
  pass** — xác nhận đúng claim cũ.
- `app/` (Tauri): **đã build ra `.exe` thật thành công** —
  `cargo tauri build` chạy OK, file tại
  `app/src-tauri/target/release/bundle/nsis/Ledgerline_0.1.0_x64-setup.exe`.
  Không cần WSL/Docker để build phần này.
- `app/frontend/app.js` đối chiếu tĩnh với `schema.graphql`: **khớp hoàn
  toàn** tên field (Account/Transfer/chainId/from/to/...) — rủi ro còn lại
  chỉ lộ ra được khi có DB thật.

### ⚠️ PHÁT HIỆN QUAN TRỌNG — Envio không hỗ trợ Windows native
`envio` 2.21.5 chỉ có optionalDependencies cho
`envio-linux-x64/arm64`, `envio-darwin-x64/arm64` — **không có
`envio-windows-x64`**. Tài liệu chính thức Envio xác nhận: Windows user
bắt buộc chạy qua **WSL** (docs.envio.dev/docs/HyperIndex/getting-started,
mục "Additionally for Windows Users"). Nghĩa là toàn bộ `npm run codegen` /
`npm run dev` phải chạy **trong WSL/Ubuntu**, không phải PowerShell.

- WSL **chưa cài** trên máy này. `wsl --install` cần quyền Admin (Claude
  Code không có), user phải tự chạy trong PowerShell Admin rồi restart máy.
- Sau khi có WSL: project ở `F:\wallettrack` sẽ truy cập trong WSL qua
  `/mnt/f/wallettrack`. Cần cài lại Node/npm **trong WSL riêng** (bản
  Windows vừa cài không dùng được cho phần indexer). Docker Desktop cần
  bật "WSL integration" cho distro Ubuntu trong Settings.
- `metrics-engine` (Rust) và `app/` (Tauri) **không bị ảnh hưởng** — build
  native Windows bình thường, không cần WSL.

### ⚠️ PHÁT HIỆN THÊM — HyperSync giờ bắt buộc API token
Theo docs.envio.dev/docs/HyperSync/api-tokens: "API tokens will be required
from 3 November 2025" — mốc này đã qua ~10 tháng tính đến 25/08/2026, nên
gần như chắc chắn **hiện tại bắt buộc phải có token**, kể cả chạy local
qua `envio dev` (chỉ deploy lên Envio Cloud mới có quyền đặc biệt không
cần token riêng). Docs công khai không ghi rõ số — **xác nhận qua dashboard
thật (envio.dev/app/api-tokens) 25/08/2026: gói Free = $0/mo, 30 RPM, giới
hạn 1 token**. Đã tạo "Token 1", never expires, đang có nhãn
**"Boosted · 26:07 left"** (ưu đãi tăng tốc tạm thời ~26h kể từ lúc tạo —
sau đó có thể giảm về đúng 30 RPM nền, docs không nói rõ mức boost là bao
nhiêu, chạy log lúc `npm run dev` sẽ biết). Với block range 90 ngày x 3
chain, backfill lần đầu có thể mất một khoảng thời gian đáng kể sau khi
hết boost (chưa biết chính xác vì không rõ mỗi request trả về bao nhiêu
block/log). Nếu thấy backfill quá chậm, cân nhắc thu hẹp lại 90 ngày hoặc
kiểm tra plan trả phí của Envio.

**Việc cần làm TRƯỚC `npm run dev` (bổ sung vào bước 3 phía dưới):**
1. Lấy token miễn phí tại `https://envio.dev/app/api-tokens` (cần đăng
   nhập tài khoản Envio).
2. Tạo file `F:\wallettrack\.env` (đã có sẵn trong `.gitignore`, không bị
   commit) với nội dung:
   ```
   ENVIO_API_TOKEN=<token-vừa-lấy>
   ```
3. Nếu thiếu bước này, `npm run dev` sẽ báo lỗi
   `ENVIO_API_TOKEN must be set` hoặc bị rate-limit ngay từ đầu.

### Quyết định kiến trúc mới chốt trong phiên này (thay đổi so với bản gốc)
1. **Retention thống nhất 90 ngày** cho mọi thứ (lịch sử ví hiển thị lẫn
   input cho metric engine) — không phải 2 năm/1 năm như thảo luận ban đầu,
   vì dung lượng Postgres local sẽ quá lớn (USDC transfer rất nhiều,
   ước tính 2 năm x 3 chain có thể tới hàng trăm triệu dòng).
2. **Chỉ log Transfer trong ngưỡng giá trị 100,000–100,000,000 USDC** —
   đã sửa trong `src/EventHandlers.ts` (`MIN_LOGGED_VALUE`/
   `MAX_LOGGED_VALUE`). Balance của Account vẫn cộng/trừ đúng cho MỌI
   transfer bất kể ngưỡng (không được bỏ qua, nếu không balance sẽ sai) —
   chỉ dòng log Transfer chi tiết là bị lọc theo ngưỡng.
   - Hệ quả đã biết và chấp nhận: khi build Cost Basis/URPD (hiện đang
     stub) cho các ví có giao dịch nhỏ ngoài ngưỡng, dữ liệu sẽ KHÔNG đầy
     đủ — bắt buộc trả rõ "dữ liệu không đầy đủ", không suy diễn (đúng
     nguyên tắc METRICSREFERENCE.md).
3. **Whale Alert = service riêng, không phải phần mở rộng của
   history browsing.** Không cần backfill sâu — chỉ theo dõi Transfer mới
   phát sinh ≥ ngưỡng, giữ rolling window ngắn cho feed thông báo. Vẫn
   CHƯA build (đúng như trạng thái cũ trong mục "❌ Chưa làm" bên dưới).
4. **CHƯA LÀM — 2 việc cần code thêm, phải có DB thật (qua WSL) mới build/
   test được, KHÔNG thể làm trước khi có WSL:**
   a. Cronjob/scheduled task xoá Transfer cũ hơn 90 ngày (theo
      `timestamp`, tính từ block time — rolling window, không phải xoá
      một lần).
   b. Rule: khi `Account.balance` của 1 ví về ~0 (đã chuyển hết USDC ngoài
      ngưỡng theo dõi đi nơi khác), xoá các dòng Transfer liên quan đến ví
      đó nhưng **giữ lại row Account** (địa chỉ ví) để vẫn track được nếu
      ví đó nhận lại giao dịch lớn sau này — quyết định chốt trực tiếp với
      user 25/08/2026, không phải suy đoán.

### Việc cần làm tiếp theo, ĐÚNG THỨ TỰ (thay thế mục cũ bên dưới)
1. User tự chạy `wsl --install` (PowerShell Admin) + restart máy.
2. Trong WSL/Ubuntu: cài Node 22/24 LTS + Docker Desktop WSL integration.
3. `cd /mnt/f/wallettrack && npm install && npm run codegen` — sinh
   `generated/docker-compose.yaml`.
4. Làm theo `DATA-PERSISTENCE.md` để bind-mount Postgres vào
   `F:\wallettrack\data\postgres`.
5. `npm run dev` — đợi backfill 90 ngày x 3 chain xong (có thể mất thời
   gian đáng kể do đây không còn là "vài ngày" như bản gốc).
6. Verify schema Postgres thật (`\d "Account"`, `\d "Transfer"`), sửa
   `metrics-engine/src/repo.rs` nếu khác — comment trong file đã ghi rõ
   cách làm.
7. Code 2 việc "CHƯA LÀM" ở mục 4a/4b trên.
8. Build Whale Alert service (Rust riêng, WSS subscribe).
9. Nối `metrics-engine` vào Tauri qua `#[tauri::command]`.

## Nguyên tắc bắt buộc giữ xuyên suốt (từ METRICSREFERENCE.md của user)

- KHÔNG bịa dữ liệu thiếu — thiếu thì trả rõ "chưa có dữ liệu", không trả
  0 hay số giả.
- KHÔNG nhìn-trước-tương-lai khi tính rank/cohort theo thời gian.
- Metric suy luận phải gắn nhãn phân biệt rõ với fact quan sát trực tiếp.
- Phép tính nặng (Clustering §7) chạy theo lịch + cache snapshot, không
  tính lại đồng bộ mỗi request UI.
