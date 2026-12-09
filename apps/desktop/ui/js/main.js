import { applyStaticI18n, tr } from "./i18n.js";
import {
  invoke,
  listenEvent,
  profileDisplayName,
  runBusy,
  setOverview,
  setStatus,
  showToast,
  state,
  subscribe,
} from "./state.js";
import { renderDashboard } from "./tabs/dashboard.js";
import { renderLighting } from "./tabs/lighting.js";
import { renderKeymap } from "./tabs/keymap.js";
import { renderAdvanced } from "./tabs/advanced.js";
import { renderMacros } from "./tabs/macros.js";
import { renderPerformance } from "./tabs/performance.js";
import { renderTester } from "./tabs/tester.js";

const TAB_META = {
  dashboard: ["navDashboard", "subDashboard"],
  lighting: ["navLighting", "subLighting"],
  keymap: ["navKeymap", "subKeymap"],
  advanced: ["navAdvanced", "subAdvanced"],
  macros: ["navMacros", "subMacros"],
  performance: ["navPerformance", "subPerformance"],
  tester: ["navTester", "subTester"],
};

function renderHeaderAndSidebar() {
  const st = state.status;
  const ov = state.overview;
  const connBadge = document.getElementById("connBadge");
  const connDetail = document.getElementById("connDetail");
  const profileBadge = document.getElementById("profileBadge");
  const rateBadge = document.getElementById("rateBadge");
  const modeBadge = document.getElementById("modeBadge");
  const powerBtn = document.getElementById("powerBtn");
  const brandDot = document.getElementById("brandDot");

  if (!st) {
    connBadge.textContent = tr(state.lang, "offline");
    connBadge.className = "badge err";
    connDetail.textContent = "Rainy75 V2";
    profileBadge.textContent = "P-";
    rateBadge.textContent = "- Hz";
    modeBadge.textContent = "-";
    powerBtn.textContent = tr(state.lang, "powerOff");
    powerBtn.disabled = true;
    return;
  }

  const connTxt =
    st.connection === "wireless_24g" ? tr(state.lang, "connected24g") : tr(state.lang, "connectedUsb");
  const batTxt = st.battery != null ? ` · ${st.battery}%` : "";
  connBadge.textContent = `${connTxt}${batTxt}`;
  connBadge.className = "badge ok";
  connDetail.textContent = st.product_name || "Rainy75 V2";

  const activeIdx = Math.max(0, (st.profile || 1) - 1);
  profileBadge.textContent = `P${activeIdx + 1}: ${profileDisplayName(activeIdx)}`;
  rateBadge.textContent = ov ? `${ov.reportRateHz} Hz` : "- Hz";

  if (st.is_full_solid) {
    modeBadge.textContent = `${tr(state.lang, "solidMode")} ${st.key_colors?.[0]?.toUpperCase() || ""} · ${st.brightness_pct}%`;
    brandDot.style.background = st.key_colors?.[0] || "var(--accent)";
  } else {
    const modeLabel = state.lang === "en" ? st.mode_name_en : st.mode_name;
    modeBadge.textContent = `${modeLabel} · ${st.brightness_pct}%`;
    brandDot.style.background = st.hex_color || "var(--accent)";
  }
  brandDot.style.boxShadow = `0 0 12px ${brandDot.style.background}`;

  powerBtn.textContent = st.enabled ? tr(state.lang, "powerOn") : tr(state.lang, "powerOff");
  powerBtn.disabled = state.busy;

  const [tKey, sKey] = TAB_META[state.activeTab];
  document.getElementById("pageTitle").textContent = tr(state.lang, tKey);
  document.getElementById("pageSub").textContent = tr(state.lang, sKey);
}

function renderActiveTab() {
  for (const id of Object.keys(TAB_META)) {
    const panel = document.getElementById(`panel-${id}`);
    const btn = document.querySelector(`.nav-btn[data-tab="${id}"]`);
    const active = state.activeTab === id;
    if (panel) panel.classList.toggle("hidden", !active);
    if (btn) btn.classList.toggle("active", active);
  }

  const target = document.getElementById(`panel-${state.activeTab}`);
  if (!target || !state.layout) return;

  switch (state.activeTab) {
    case "dashboard":
      renderDashboard(target, switchTab);
      break;
    case "lighting":
      renderLighting(target);
      break;
    case "keymap":
      renderKeymap(target);
      break;
    case "advanced":
      renderAdvanced(target);
      break;
    case "macros":
      renderMacros(target);
      break;
    case "performance":
      renderPerformance(target);
      break;
    case "tester":
      renderTester(target);
      break;
  }
}

function renderAll() {
  applyStaticI18n(state.lang);
  renderHeaderAndSidebar();
  renderActiveTab();
}

async function lazyFetchTabData(tabId) {
  if (!state.status) return;
  if (tabId === "keymap" && !state.keymaps) {
    const km = await runBusy(() => invoke("get_keymaps"));
    if (km) state.keymaps = km;
  } else if (tabId === "advanced" && !state.advanced) {
    const adv = await runBusy(() => invoke("get_advanced_keys"));
    if (adv) state.advanced = adv;
  } else if (tabId === "macros") {
    if (!state.macros) {
      const m = await runBusy(() => invoke("get_macros"));
      if (m) state.macros = m;
    }
  }
}

export function switchTab(tabId) {
  if (!TAB_META[tabId]) return;
  state.activeTab = tabId;
  renderAll();
  lazyFetchTabData(tabId);
}

async function refreshDevice(showOkToast = true) {
  const ov = await runBusy(
    () => invoke("get_overview"),
    showOkToast ? tr(state.lang, "refreshed") : null
  );
  if (ov) {
    setOverview(ov);
    state.keymaps = null;
    state.advanced = null;
    state.macros = null;
    state.matrix = null;
    if (state.activeTab !== "dashboard") {
      await lazyFetchTabData(state.activeTab);
    }
  }
}

async function init() {
  subscribe(renderAll);

  for (const btn of document.querySelectorAll(".nav-btn[data-tab]")) {
    btn.addEventListener("click", () => switchTab(btn.getAttribute("data-tab")));
  }

  document.getElementById("langBtn").addEventListener("click", () => {
    state.lang = state.lang === "zh" ? "en" : "zh";
    localStorage.setItem("open_rainy_lang", state.lang);
    renderAll();
  });

  document.getElementById("refreshBtn").addEventListener("click", () => refreshDevice(true));
  document.getElementById("trayBtn").addEventListener("click", () => invoke("hide_to_tray"));
  document.getElementById("powerBtn").addEventListener("click", async () => {
    if (!state.status) return;
    const next = await runBusy(() => invoke("set_power", { enabled: !state.status.enabled }));
    if (next) setStatus(next);
  });

  await listenEvent("status-updated", (ev) => {
    if (ev?.payload) {
      setStatus(ev.payload);
      renderAll();
    }
  });
  await listenEvent("overview-updated", (ev) => {
    if (ev?.payload) {
      setOverview(ev.payload);
      state.keymaps = null;
      state.advanced = null;
      renderAll();
    }
  });

  try {
    state.layout = await invoke("get_layout");
    state.presets = await invoke("list_presets");
    state.aliases = await invoke("get_profile_aliases");
  } catch (e) {
    showToast(String(e), "err");
  }

  renderAll();
  await refreshDevice(false);
}

window.addEventListener("DOMContentLoaded", init);
