// ============================================================
// KHÔNG CÓ DỮ LIỆU GIẢ TRONG FILE NÀY.
// Toàn bộ số liệu lấy từ GraphQL local do `envio dev` sinh ra
// (Hasura, http://localhost:8080/v1/graphql). Nếu chưa chạy
// `npm run dev` trong F:\wallettrack, app sẽ hiển thị lỗi kết nối
// rõ ràng thay vì bịa số.
//
// ⚠️ Tên field GraphQL bên dưới (Account, Transfer, chainId, from,
// to, address, balance, value, timestamp, txHash) suy ra trực tiếp
// từ schema.graphql — CHƯA thể verify 100% vì tôi không truy cập
// được máy bạn để chạy thử. Nếu query lỗi "field không tồn tại",
// mở http://localhost:8080 (Hasura console, password "testing") →
// tab API → xem đúng tên field thật rồi sửa các query bên dưới.
// ============================================================

const CONFIG = {
  GRAPHQL_URL: "http://localhost:8080/v1/graphql",
  ADMIN_SECRET: "testing", // mặc định local dev của envio — KHÔNG dùng cho production
};

const CHAINS = {
  1: { label: "Ethereum", color: "#f0883e", dim: "#f0883e22" },
  56: { label: "BSC", color: "#f3ba2f", dim: "#f3ba2f22" },
  8453: { label: "Base", color: "#5b9cf0", dim: "#5b9cf022" },
};

const TOKEN_DECIMALS = 6; // USDC

function formatToken(rawValue) {
  try {
    const n = Number(BigInt(rawValue)) / 10 ** TOKEN_DECIMALS;
    return n.toLocaleString("en-US", { maximumFractionDigits: 2 });
  } catch {
    return "?";
  }
}

function shortAddr(addr) {
  if (!addr) return "?";
  return addr.slice(0, 6) + "..." + addr.slice(-4);
}

async function graphqlQuery(query, variables) {
  const res = await fetch(CONFIG.GRAPHQL_URL, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "x-hasura-admin-secret": CONFIG.ADMIN_SECRET,
    },
    body: JSON.stringify({ query, variables }),
  });
  if (!res.ok) {
    throw new Error(`GraphQL HTTP ${res.status} — endpoint có đang chạy không? (npm run dev)`);
  }
  const json = await res.json();
  if (json.errors) {
    throw new Error("GraphQL error: " + json.errors.map((e) => e.message).join("; "));
  }
  return json.data;
}

// ============================================================
// CONNECTION STATUS
// ============================================================
async function checkConnection() {
  const el = document.getElementById("connStatus");
  try {
    await graphqlQuery(`query { __typename }`, {});
    el.innerHTML = `<span class="status-dot" style="background:var(--orange);"></span>Đã kết nối GraphQL local`;
  } catch (e) {
    el.innerHTML = `<span class="status-dot" style="background:var(--red);"></span>Chưa kết nối — chạy "npm run dev" trong F:\\wallettrack`;
  }
}

// ============================================================
// TAB NAVIGATION
// ============================================================
document.querySelectorAll(".tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((t) => t.classList.remove("active"));
    document.querySelectorAll(".page").forEach((p) => p.classList.remove("active"));
    tab.classList.add("active");
    document.getElementById("page-" + tab.dataset.page).classList.add("active");
  });
});

// ============================================================
// STATE — kết quả track ví thật, gộp trên các chain đã index
// ============================================================
let trackedAddress = null;
let allTransfers = []; // gộp cả 3 chain, mỗi item có field .chainId
let accountsByChain = {}; // chainId -> Account row | null

async function fetchAccountAndTransfers(chainId, address) {
  const id = `${chainId}-${address.toLowerCase()}`;

  const accountData = await graphqlQuery(
    `query($id: String!) {
      Account(where: { id: { _eq: $id } }, limit: 1) {
        id chainId address balance firstSeenAt lastActivityAt transferCount
      }
    }`,
    { id }
  );

  const transferData = await graphqlQuery(
    `query($chainId: Int!, $addr: String!) {
      Transfer(
        where: { chainId: { _eq: $chainId }, _or: [ { from: { address: { _eq: $addr } } }, { to: { address: { _eq: $addr } } } ] }
        order_by: { timestamp: desc }
        limit: 50
      ) {
        id chainId value timestamp txHash
        from { address }
        to { address }
      }
    }`,
    { chainId, addr: address.toLowerCase() }
  );

  return {
    account: accountData.Account && accountData.Account[0] ? accountData.Account[0] : null,
    transfers: transferData.Transfer || [],
  };
}

async function trackWallet() {
  const address = document.getElementById("addressInput").value.trim();
  const dashEl = document.getElementById("dashboardContent");

  if (!/^0x[a-fA-F0-9]{40}$/.test(address)) {
    dashEl.innerHTML = `<div class="notice">Địa chỉ ví không hợp lệ — cần đúng định dạng 0x + 40 ký tự hex.</div>`;
    return;
  }

  dashEl.innerHTML = `<div class="notice">Đang tải dữ liệu thật từ GraphQL cho cả 3 chain...</div>`;
  trackedAddress = address;
  allTransfers = [];
  accountsByChain = {};

  const chainIds = [1, 56, 8453];
  let anyError = null;

  await Promise.all(
    chainIds.map(async (chainId) => {
      try {
        const { account, transfers } = await fetchAccountAndTransfers(chainId, address);
        accountsByChain[chainId] = account;
        allTransfers.push(...transfers);
      } catch (e) {
        anyError = e;
        accountsByChain[chainId] = null;
      }
    })
  );

  allTransfers.sort((a, b) => Number(b.timestamp) - Number(a.timestamp));

  if (anyError) {
    dashEl.innerHTML = `<div class="notice">Lỗi khi tải dữ liệu: ${anyError.message}</div>`;
  }

  renderDashboard();
  renderHistory();
  renderDetail();
}

document.getElementById("trackBtn").addEventListener("click", trackWallet);

// ============================================================
// DASHBOARD
// ============================================================
function renderDashboard() {
  const dashEl = document.getElementById("dashboardContent");
  const hasAnyAccount = Object.values(accountsByChain).some((a) => a);

  if (!hasAnyAccount) {
    dashEl.innerHTML = `<div class="notice">Không tìm thấy dữ liệu cho địa chỉ này trên 3 chain đã index (Ethereum/BSC/Base, token USDC). Có thể ví này chưa từng giao dịch USDC trong khoảng block đã index (xem start_block trong config.yaml), hoặc indexer chưa sync xong.</div>`;
    return;
  }

  let totalBalance = 0n;
  let totalTx = 0;
  let earliestSeen = null;

  Object.values(accountsByChain).forEach((a) => {
    if (!a) return;
    totalBalance += BigInt(a.balance);
    totalTx += a.transferCount;
    const seen = Number(a.firstSeenAt);
    if (earliestSeen === null || seen < earliestSeen) earliestSeen = seen;
  });

  const firstSeenStr = earliestSeen ? new Date(earliestSeen * 1000).toLocaleDateString("vi-VN") : "?";

  dashEl.innerHTML = `
    <div class="cards-row">
      <div class="card">
        <div class="label">Balance (tổng 3 chain)</div>
        <div class="value">${formatToken(totalBalance.toString())} <span style="font-size:12px;color:var(--text-dim);">USDC</span></div>
        <div class="sub">Số dư thật tính từ Transfer đã index</div>
      </div>
      <div class="card">
        <div class="label">Total Transactions</div>
        <div class="value">${totalTx}</div>
        <div class="sub">Tổng transferCount trên các chain có dữ liệu</div>
      </div>
      <div class="card">
        <div class="label">First Seen</div>
        <div class="value" style="font-size:20px;">${firstSeenStr}</div>
        <div class="sub">Trong phạm vi block đã index (không phải toàn bộ lịch sử chain)</div>
      </div>
    </div>
    <div class="panel">
      <div class="panel-title">Recent Activity (thật, mới nhất trước)</div>
      <div id="recentActivity"></div>
    </div>
  `;

  const recentEl = document.getElementById("recentActivity");
  if (allTransfers.length === 0) {
    recentEl.innerHTML = `<div class="notice">Chưa có giao dịch nào trong phạm vi đã index.</div>`;
    return;
  }
  recentEl.innerHTML = allTransfers
    .slice(0, 8)
    .map((t) => {
      const isIn = t.to.address.toLowerCase() === trackedAddress.toLowerCase();
      const c = CHAINS[t.chainId];
      const counterparty = isIn ? t.from.address : t.to.address;
      const date = new Date(Number(t.timestamp) * 1000).toLocaleString("vi-VN");
      return `<div class="activity-row">
        <div class="pill" style="background:${isIn ? "var(--orange-dim)" : "var(--blue-dim)"};color:${isIn ? "var(--orange)" : "var(--blue)"};">${isIn ? "↓" : "↑"}</div>
        <div style="flex-grow:1;">
          <span class="chain-badge" style="background:${c.dim};color:${c.color};">${c.label}</span>
          ${isIn ? "Nhận từ" : "Gửi tới"} <span class="mono" style="color:var(--text-dim);">${shortAddr(counterparty)}</span>
          <div style="font-size:11px;color:var(--text-faint);margin-top:2px;">${date}</div>
        </div>
        <div class="mono" style="font-weight:600;color:${isIn ? "var(--orange)" : "var(--blue)"};">${isIn ? "+" : "-"}${formatToken(t.value)} USDC</div>
      </div>`;
    })
    .join("");
}

// ============================================================
// HISTORY
// ============================================================
function renderHistory() {
  const body = document.getElementById("historyBody");
  if (!trackedAddress) {
    body.innerHTML = `<tr class="empty-row"><td colspan="7">Chưa track ví nào — quay lại tab Dashboard</td></tr>`;
    return;
  }

  const chainF = document.getElementById("filterChain").value;
  const typeF = document.getElementById("filterType").value;

  const rows = allTransfers.filter((t) => {
    if (chainF !== "ALL" && String(t.chainId) !== chainF) return false;
    const isIn = t.to.address.toLowerCase() === trackedAddress.toLowerCase();
    if (typeF === "IN" && !isIn) return false;
    if (typeF === "OUT" && isIn) return false;
    return true;
  });

  if (rows.length === 0) {
    body.innerHTML = `<tr class="empty-row"><td colspan="7">Không có giao dịch nào khớp bộ lọc</td></tr>`;
    return;
  }

  body.innerHTML = rows
    .map((t) => {
      const c = CHAINS[t.chainId];
      const isIn = t.to.address.toLowerCase() === trackedAddress.toLowerCase();
      const date = new Date(Number(t.timestamp) * 1000).toLocaleString("vi-VN");
      return `<tr>
        <td style="color:var(--text-dim);">${date}</td>
        <td><span class="chain-badge" style="background:${c.dim};color:${c.color};">${c.label}</span></td>
        <td class="mono">${shortAddr(t.from.address)}</td>
        <td class="mono">${shortAddr(t.to.address)}</td>
        <td class="mono" style="font-weight:600;color:${isIn ? "var(--orange)" : "var(--blue)"};">${isIn ? "+" : "-"}${formatToken(t.value)}</td>
        <td><span class="badge" style="background:${isIn ? "var(--orange-dim)" : "var(--blue-dim)"};color:${isIn ? "var(--orange)" : "var(--blue)"};">${isIn ? "IN" : "OUT"}</span></td>
        <td class="mono"><a href="#" title="${t.txHash}">${shortAddr(t.txHash)}</a></td>
      </tr>`;
    })
    .join("");
}

document.getElementById("filterChain").addEventListener("change", renderHistory);
document.getElementById("filterType").addEventListener("change", renderHistory);

// ============================================================
// WALLET DETAIL — top counterparties tính từ transfer đã fetch
// (KHÔNG phải toàn bộ lịch sử — chỉ trong 50 giao dịch gần nhất/chain)
// ============================================================
function renderDetail() {
  document.getElementById("detailAddress").textContent = trackedAddress
    ? `${trackedAddress} · dữ liệu thật, giới hạn trong các giao dịch đã fetch`
    : "Chưa track ví nào";

  const el = document.getElementById("topFlows");
  if (!trackedAddress || allTransfers.length === 0) {
    el.innerHTML = `<div class="notice">Chưa có dữ liệu.</div>`;
    return;
  }

  const inflows = {};
  const outflows = {};
  allTransfers.forEach((t) => {
    const isIn = t.to.address.toLowerCase() === trackedAddress.toLowerCase();
    const counterparty = isIn ? t.from.address : t.to.address;
    const amount = Number(BigInt(t.value)) / 10 ** TOKEN_DECIMALS;
    const bucket = isIn ? inflows : outflows;
    bucket[counterparty] = (bucket[counterparty] || 0) + amount;
  });

  const topN = (obj) =>
    Object.entries(obj)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 5);

  const senders = topN(inflows);
  const receivers = topN(outflows);
  const maxSend = senders.length ? senders[0][1] : 1;
  const maxRecv = receivers.length ? receivers[0][1] : 1;

  const row = (title, items, max, color) => `
    <div style="font-size:13px;font-weight:600;margin:${title === "Top Senders (nhận từ)" ? "0" : "16px"} 0 10px;">${title}</div>
    ${
      items.length === 0
        ? `<div style="font-size:12px;color:var(--text-faint);">Không có</div>`
        : items
            .map(
              ([addr, amt]) => `<div style="display:flex;align-items:center;gap:12px;margin-bottom:10px;">
        <div class="mono" style="font-size:13px;flex-grow:1;">${shortAddr(addr)}</div>
        <div style="width:100px;height:6px;background:var(--surface-2);border-radius:3px;overflow:hidden;"><div style="width:${(amt / max) * 100}%;height:100%;background:${color};"></div></div>
        <div class="mono" style="font-size:12px;color:var(--text-dim);width:90px;text-align:right;">${amt.toLocaleString(undefined, { maximumFractionDigits: 2 })}</div>
      </div>`
            )
            .join("")
    }`;

  el.innerHTML = row("Top Senders (nhận từ)", senders, maxSend, "var(--orange)") + row("Top Receivers (gửi tới)", receivers, maxRecv, "var(--blue)");
}

// ============================================================
// METRIC — module grid (mô tả tĩnh, KHÔNG phải số liệu — chưa nối
// metrics-engine thật)
// ============================================================
const METRIC_MODULES = [
  { title: "Cost Basis", desc: "Giá vốn bình quân gia quyền, PnL thực tế & chưa thực tế", color: "#f0883e", dim: "#f0883e22" },
  { title: "URPD", desc: "Phân bố khối lượng theo giá vốn (đã loại sàn/bridge)", color: "#5b9cf0", dim: "#5b9cf022" },
  { title: "Gini Coefficient", desc: "Mức độ bất bình đẳng phân bố holder", color: "#a385f0", dim: "#a385f022" },
  { title: "Holder Flow", desc: "Dòng tiền theo cohort & heatmap tích luỹ/phân phối", color: "#f0883e", dim: "#f0883e22" },
  { title: "Smart Positioning", desc: "Cơ cấu vị thế theo tuổi ví (8 cohort)", color: "#5b9cf0", dim: "#5b9cf022" },
  { title: "Wallet Clustering", desc: "Cụm ví phối hợp qua phân tích Louvain", color: "#a385f0", dim: "#a385f022" },
  { title: "Money Flow Index", desc: "MFI có trọng số volume + phát hiện spike bất thường", color: "#f0883e", dim: "#f0883e22" },
  { title: "Discovery", desc: "Đảo chiều ví mua sớm & phát hiện token mới qua whale flow", color: "#5b9cf0", dim: "#5b9cf022" },
];

// ============================================================
// METRIC — Run backfill on-demand qua Tauri command (pivot 26/08/2026,
// gọi thẳng HyperSync trong metrics-engine, không qua GraphQL/envio dev)
// ============================================================
async function runBackfill() {
  const addrRaw = document.getElementById("tokenSearch").value.trim();
  const chainId = Number(document.getElementById("tokenChain").value);
  const statusEl = document.getElementById("backfillStatus");
  const btn = document.getElementById("runBackfillBtn");

  if (!/^0x[a-fA-F0-9]{40}$/.test(addrRaw)) {
    statusEl.style.display = "block";
    statusEl.textContent = "Địa chỉ contract không hợp lệ — cần đúng định dạng 0x + 40 ký tự hex.";
    return;
  }

  if (!window.__TAURI__ || !window.__TAURI__.core) {
    statusEl.style.display = "block";
    statusEl.textContent = "Không tìm thấy Tauri runtime — chạy qua \"cargo tauri dev\", không mở thẳng file HTML.";
    return;
  }

  btn.disabled = true;
  statusEl.style.display = "block";
  statusEl.textContent = `Đang backfill ${addrRaw} trên chain ${chainId} — có thể mất vài phút tuỳ khoảng thời gian (giới hạn 30 RPM HyperSync free)...`;

  try {
    const result = await window.__TAURI__.core.invoke("run_backfill", {
      chainId,
      tokenAddress: addrRaw.toLowerCase(),
      daysBack: 90,
    });
    statusEl.textContent = `Xong — tìm thấy ${result.transfers_found} giao dịch Transfer từ block ${result.from_block} tới ${result.to_block}. Chưa nối tính metric hiển thị lên module bên dưới (bước tiếp theo).`;
  } catch (e) {
    statusEl.textContent = `Lỗi: ${e}`;
  } finally {
    btn.disabled = false;
  }
}

document.getElementById("runBackfillBtn").addEventListener("click", runBackfill);

function renderMetric() {
  const el = document.getElementById("modulesGrid");
  el.innerHTML = METRIC_MODULES.map(
    (m) => `<div class="module-card">
      <div class="icon" style="background:${m.dim};"></div>
      <div class="title">${m.title}</div>
      <div class="desc">${m.desc}</div>
      <div class="status">Rust engine đã có hàm, chưa nối UI</div>
    </div>`
  ).join("");
}

// ============================================================
// INIT
// ============================================================
checkConnection();
renderMetric();
