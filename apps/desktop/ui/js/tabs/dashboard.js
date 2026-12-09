import {
  invoke,
  openInputModal,
  profileDisplayName,
  runBusy,
  setOverview,
  setStatus,
  showToast,
  state,
} from "../state.js";
import { tr } from "../i18n.js";

export function renderDashboard(container, onNavigate) {
  const en = state.lang === "en";
  const ov = state.overview;
  const st = state.status;
  const busy = state.busy;

  container.innerHTML = "";
  const root = document.createElement("div");
  root.className = "stack";

  // 1. Hardware Telemetry Summary
  const statsGrid = document.createElement("div");
  statsGrid.className = "grid-4";

  const connTxt = !st
    ? tr(state.lang, "offline")
    : st.connection === "wireless_24g"
      ? tr(state.lang, "connected24g")
      : tr(state.lang, "connectedUsb");
  const batTxt = st?.battery != null ? `${st.battery}%${st.charge_state === 2 ? " ⚡" : ""}` : "—";
  const uptimeHours = ov ? (ov.totalUptimeSeconds / 3600).toFixed(1) : "—";
  const keysCount = ov ? ov.totalKeypresses.toLocaleString() : "—";
  const fwTxt = ov?.firmwareVersion ? ov.firmwareVersion.join(".") : "—";
  const rxTxt = ov?.receiverVersion ? ov.receiverVersion.join(".") : en ? "None / USB" : "无 / 有线";

  const stats = [
    {
      label: en ? "Connection & Battery" : "连接与电量",
      value: connTxt,
      sub: en ? `Battery: ${batTxt}` : `当前电量: ${batTxt}`,
    },
    {
      label: en ? "Report Rate & Sleep" : "回报率与休眠",
      value: ov ? `${ov.reportRateHz} Hz` : "— Hz",
      sub: ov
        ? en
          ? `Sleep ${Math.round(ov.sleepLightSeconds / 60)}m / ${Math.round(ov.sleepDeepSeconds / 60)}m`
          : `浅休 ${Math.round(ov.sleepLightSeconds / 60)}m / 深休 ${Math.round(ov.sleepDeepSeconds / 60)}m`
        : "—",
    },
    {
      label: en ? "Lifetime Usage" : "累计寿命统计",
      value: keysCount,
      sub: en ? `${uptimeHours} hrs uptime` : `累计运行 ${uptimeHours} 小时`,
    },
    {
      label: en ? "Firmware Versions" : "固件版本信息",
      value: `FW ${fwTxt}`,
      sub: `${en ? "Receiver" : "接收器"}: ${rxTxt}`,
    },
  ];
  for (const s of stats) {
    const c = document.createElement("div");
    c.className = "stat-card";
    c.innerHTML = `<div class="stat-label"></div><div class="stat-value"></div><div class="stat-sub"></div>`;
    c.children[0].textContent = s.label;
    c.children[1].textContent = s.value;
    c.children[2].textContent = s.sub;
    statsGrid.appendChild(c);
  }
  root.appendChild(statsGrid);

  // 2. Profiles 1..4 Switcher + Local Rename
  const profCard = document.createElement("div");
  profCard.className = "card";
  profCard.innerHTML = `
    <div class="card-title">
      <span>${en ? "Onboard Profiles (1–4)" : "板载配置管理 (配置 1–4)"}</span>
      <span class="muted-small">${en ? "Profiles 3 & 4 auto-enable on switch" : "切换到配置 3 / 4 时自动启用额外配置槽"}</span>
    </div>
  `;
  const profGrid = document.createElement("div");
  profGrid.className = "grid-4";
  for (let i = 0; i < 4; i++) {
    const active = ov ? ov.activeProfile === i : st?.profile === i + 1;
    const card = document.createElement("div");
    card.className = `profile-card ${active ? "active" : ""}`;

    const head = document.createElement("div");
    head.className = "row-between";
    const nameEl = document.createElement("strong");
    nameEl.style.fontSize = "14px";
    nameEl.textContent = profileDisplayName(i);
    const badge = document.createElement("span");
    badge.className = `badge ${active ? "accent" : ""}`;
    badge.textContent = active ? (en ? "ACTIVE" : "当前") : `P${i + 1}`;
    head.append(nameEl, badge);

    const fwName = document.createElement("div");
    fwName.className = "muted-small";
    fwName.textContent = `FW: ${ov?.profileNames?.[i] || `Profile ${i + 1}`}`;

    const actions = document.createElement("div");
    actions.className = "row";
    const switchBtn = document.createElement("button");
    switchBtn.type = "button";
    switchBtn.className = `btn sm ${active ? "primary" : ""}`;
    switchBtn.textContent = en ? (active ? "Active" : "Switch") : active ? "使用中" : "切换";
    switchBtn.disabled = busy || active;
    switchBtn.addEventListener("click", async () => {
      const next = await runBusy(
        () => invoke("switch_profile", { profileIdx: i }),
        en ? `Switched to Profile ${i + 1}` : `已切换到配置 ${i + 1}`
      );
      if (next) {
        setOverview(next);
        state.keymaps = null;
        state.advanced = null;
      }
    });

    const aliasBtn = document.createElement("button");
    aliasBtn.type = "button";
    aliasBtn.className = "btn sm";
    aliasBtn.textContent = en ? "Rename" : "备注别名";
    aliasBtn.disabled = busy;
    aliasBtn.addEventListener("click", async () => {
      const res = await openInputModal({
        title: tr(state.lang, "promptAliasTitle"),
        desc: tr(state.lang, "promptAliasDesc"),
        defaultValue: state.aliases?.[i] || "",
      });
      if (res === null) return;
      const aliases = await runBusy(
        () => invoke("set_profile_alias", { slot: i, alias: res }),
        en ? "Alias updated" : "配置别名已保存"
      );
      if (aliases) state.aliases = aliases;
    });

    actions.append(switchBtn, aliasBtn);
    card.append(head, fwName, actions);
    profGrid.appendChild(card);
  }
  profCard.appendChild(profGrid);
  root.appendChild(profCard);

  // 3. Bottom Two Cards: Quick Lighting & Profile Backup
  const bottom = document.createElement("div");
  bottom.className = "grid-2";

  const quickLight = document.createElement("div");
  quickLight.className = "card stack";
  quickLight.innerHTML = `<div class="card-title"><span>${en ? "Quick Lighting" : "常用灯光快捷入口"}</span></div>`;
  const swatchRow = document.createElement("div");
  swatchRow.className = "row";
  const picks = state.layout?.builtinSolidPresets?.slice(0, 6) || [];
  for (const p of picks) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "swatch-card";
    btn.disabled = busy;
    btn.innerHTML = `<span class="swatch-color"></span><span></span>`;
    btn.children[0].style.background = p.hex;
    btn.children[1].textContent = en ? p.nameEn : p.name;
    btn.addEventListener("click", async () => {
      const next = await runBusy(
        () => invoke("set_solid_color", { hex: p.hex, brightnessPct: null }),
        `${en ? p.nameEn : p.name} (${p.hex})`
      );
      if (next) setStatus(next);
    });
    swatchRow.appendChild(btn);
  }
  const quickActions = document.createElement("div");
  quickActions.className = "row";
  const rainbowBtn = document.createElement("button");
  rainbowBtn.type = "button";
  rainbowBtn.className = "btn sm";
  rainbowBtn.textContent = en ? "Rainbow Wave" : "🌈 彩虹横流";
  rainbowBtn.disabled = busy;
  rainbowBtn.addEventListener("click", async () => {
    const next = await runBusy(
      () =>
        invoke("set_dynamic_effect", {
          patch: { mode: 9, color_mode: 1, clear_static: true },
        }),
      en ? "Rainbow enabled" : "已切换为彩虹横流"
    );
    if (next) setStatus(next);
  });
  const studioBtn = document.createElement("button");
  studioBtn.type = "button";
  studioBtn.className = "btn sm primary";
  studioBtn.textContent = en ? "Open Lighting Studio →" : "前往灯光工作台 →";
  studioBtn.addEventListener("click", () => onNavigate("lighting"));
  quickActions.append(rainbowBtn, studioBtn);
  quickLight.append(swatchRow, quickActions);

  const backupCard = document.createElement("div");
  backupCard.className = "card stack";
  backupCard.innerHTML = `<div class="card-title"><span>${en ? "Profile Backup & Restore" : "整套配置导入 / 导出 (JSON)"}</span></div>`;
  const note = document.createElement("div");
  note.className = "note-box";
  note.textContent = en
    ? "Exports onboard lighting, 6-layer keymaps, advanced keys, polling rate, sleep & debounce into a portable JSON file."
    : "导出当前配置的完整灯光、6 层改键、高级键规则、回报率、休眠和消抖参数；导入时会自动保护固件保留键位与槽位 0。";

  const bakRow = document.createElement("div");
  bakRow.className = "row";
  const exportBtn = document.createElement("button");
  exportBtn.type = "button";
  exportBtn.className = "btn sm primary";
  exportBtn.textContent = en ? "Export JSON Backup" : "导出配置 JSON";
  exportBtn.disabled = busy;
  exportBtn.addEventListener("click", async () => {
    const bak = await runBusy(() => invoke("export_profile_backup"));
    if (!bak) return;
    const blob = new Blob([JSON.stringify(bak, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `rainy75-profile-${bak.activeProfile + 1}.json`;
    a.click();
    URL.revokeObjectURL(url);
    showToast(tr(state.lang, "savedBackup"), "ok");
  });

  const fileInput = document.createElement("input");
  fileInput.type = "file";
  fileInput.accept = ".json,application/json";
  fileInput.className = "hidden";
  fileInput.addEventListener("change", async () => {
    const file = fileInput.files?.[0];
    fileInput.value = "";
    if (!file) return;
    try {
      const parsed = JSON.parse(await file.text());
      const next = await runBusy(
        () => invoke("import_profile_backup", { backup: parsed }),
        tr(state.lang, "importedBackup")
      );
      if (next) {
        setOverview(next);
        state.keymaps = null;
        state.advanced = null;
      }
    } catch (e) {
      showToast(String(e), "err");
    }
  });

  const importBtn = document.createElement("button");
  importBtn.type = "button";
  importBtn.className = "btn sm";
  importBtn.textContent = en ? "Import JSON Backup" : "导入 JSON 恢复";
  importBtn.disabled = busy;
  importBtn.addEventListener("click", () => fileInput.click());

  bakRow.append(exportBtn, importBtn, fileInput);
  backupCard.append(note, bakRow);

  bottom.append(quickLight, backupCard);
  root.appendChild(bottom);

  container.appendChild(root);
}
