# Ledgerline App (Tauri desktop)

App desktop dùng Tauri v2 — frontend HTML/CSS/JS tĩnh (không cần npm build,
không cần bundler), dữ liệu hiện tại là **placeholder** (xem đầu file
`frontend/app.js` — toàn bộ mock data tách riêng để dễ thay bằng dữ liệu
thật từ `../metrics-engine` sau).

Đã có sẵn:
- **Dashboard** — balance, tổng giao dịch, first seen, recent activity
- **History** — bảng giao dịch có **filter theo Chain + Label ví + Loại
  (in/out)**
- **Wallet Detail** — biểu đồ số dư (placeholder) + top senders/receivers
- **Metric** — search token + lưới 8 module chỉ số (khớp
  `METRICSREFERENCE.md`)
- **Whale Alert** — widget nổi, kéo thả tự do, 4 mức độ nghiêm trọng
  (Critical/High/Medium/Low), tự sinh cảnh báo mỗi 15s để demo

## Cài đặt lần đầu (trên máy Windows của bạn)

Cần Rust (đã cài) + Tauri CLI:

```
cargo install tauri-cli --version "^2.0.0"
```

Máy Windows cũng cần **Microsoft Visual Studio C++ Build Tools** (nếu chưa
có) — tải tại https://visualstudio.microsoft.com/visual-cpp-build-tools/,
chọn workload "Desktop development with C++". WebView2 runtime thường đã
có sẵn trên Windows 10/11.

## Mở app ngay để xem (không cần build .exe)

```
cd F:\wallettrack\app\src-tauri
cargo tauri dev
```

Cửa sổ app sẽ mở lên sau khi Rust compile xong (lần đầu có thể mất vài
phút).

## Build ra file .exe / installer thật

```
cd F:\wallettrack\app\src-tauri
cargo tauri build
```

File cài đặt (`.exe` installer NSIS) sẽ nằm ở:
```
F:\wallettrack\app\src-tauri\target\release\bundle\nsis\Ledgerline_0.1.0_x64-setup.exe
```

## Bước tiếp theo

- Thay dữ liệu placeholder trong `frontend/app.js` bằng dữ liệu thật: cần
  thêm `#[tauri::command]` trong `src-tauri/src/main.rs` gọi vào
  `../metrics-engine` (đã build sẵn các hàm tính Gini, Positioning...) rồi
  gọi từ JS qua `window.__TAURI__.invoke(...)`.
- Whale Alert hiện tự sinh dữ liệu giả mỗi 15s — sẽ nối vào service riêng
  theo §10.2 (WSS + HyperSync) khi service đó xong.
