import {
  invoke,
  openConfirmModal,
  runBusy,
  setOverview,
  state,
} from "../state.js";
import { renderKeyboard } from "../keyboard.js";

const perfUi = {
  lightMin: 2,
  deepMin: 5,
  sleepSyncedRef: null,
  debSelected: new Set(),
  debGlobal: true,
  debPress: 25,
  debRelease: 25,
};

export function renderPerformance(container) {
  const en = state.lang === "en";
  const busy = state.busy;
  const ov = state.overview;
  container.innerHTML = "";

  if (ov && ov !== perfUi.sleepSyncedRef) {
    perfUi.sleepSyncedRef = ov;
    perfUi.lightMin = Math.round(ov.sleepLightSeconds / 60);
    perfUi.deepMin = Math.round(ov.sleepDeepSeconds / 60);
    if (ov.debouncePress?.length) perfUi.debPress = ov.debouncePress[0];
    if (ov.debounceRelease?.length) perfUi.debRelease = ov.debounceRelease[0];
  }

  const wrap = document.createElement("div");
  wrap.className = "stack";

  // 1. Report Rate Cards (8K / 4K / 2K / 1K)
  const rateCard = document.createElement("div");
  rateCard.className = "card stack";
  rateCard.innerHTML = `<div class="card-title"><span>${en ? "Polling / Report Rate" : "USB / 2.4G 回报率设置"}</span></div>`;
  const rGrid = document.createElement("div");
  rGrid.className = "grid-4";
  for (const r of state.layout?.reportRates || []) {
    const active = ov?.reportRateIndex === r.index;
    const b = document.createElement("button");
    b.type = "button";
    b.className = `profile-card ${active ? "active" : ""}`;
    b.style.cursor = "pointer";
    b.disabled = busy || !ov;
    b.innerHTML = `<div class="row-between"><strong>${r.label}</strong><span class="badge ${active ? "accent" : ""}">${en ? r.badgeEn : r.badge}</span></div>`;
    b.addEventListener("click", async () => {
      const next = await runBusy(
        () => invoke("set_report_rate", { rateIndex: r.index }),
        `${r.label}`
      );
      if (next) setOverview(next);
    });
    rGrid.appendChild(b);
  }
  rateCard.appendChild(rGrid);
  wrap.appendChild(rateCard);

  // 2. Input Behavior (Win Lock + Mac Mode) & Sleep Timers
  const mid = document.createElement("div");
  mid.className = "grid-2";

  const sysCard = document.createElement("div");
  sysCard.className = "card stack";
  sysCard.innerHTML = `<div class="card-title"><span>${en ? "OS Mode & Win Key Lock (Param 135)" : "系统切换与 Win 键锁 (参数 135)"}</span></div>`;
  const im = ov?.inputMode;
  if (!im) {
    const info = document.createElement("div");
    info.className = "note-box";
    info.textContent = en
      ? "Param 135 is not exposed on this firmware/connection state."
      : "当前连接状态或固件未返回参数 135，请在按键映射/Fn 层查看 Win/Mac 与 Win 锁状态。";
    sysCard.appendChild(info);
  } else {
    const mkToggle = (title, desc, checked, onChange) => {
      const row = document.createElement("div");
      row.className = "switch-row";
      row.innerHTML = `<div><div style="font-weight:700;font-size:13px;"></div><div class="muted-small"></div></div>`;
      row.children[0].children[0].textContent = title;
      row.children[0].children[1].textContent = desc;
      const b = document.createElement("button");
      b.type = "button";
      b.className = `btn sm ${checked ? "primary" : ""}`;
      b.disabled = busy;
      b.textContent = checked ? (en ? "ON" : "已开启") : (en ? "OFF" : "已关闭");
      b.addEventListener("click", () => onChange(!checked));
      row.appendChild(b);
      return row;
    };
    sysCard.append(
      mkToggle(
        en ? "Mac Mode" : "Mac 模式",
        en ? "Swaps Win/Alt modifiers for macOS layout." : "交换 Win 与 Alt 键位以适配 macOS 布局。",
        im.macMode,
        async (val) => {
          const next = await runBusy(() => invoke("set_input_mode", { macMode: val, winLocked: null }));
          if (next) setOverview(next);
        }
      ),
      mkToggle(
        en ? "Win Key Lock" : "锁定 Win 键",
        en ? "Prevents accidental Windows key presses during gaming." : "游戏防误触：临时禁用左 Win 键输出。",
        im.winLocked,
        async (val) => {
          const next = await runBusy(() => invoke("set_input_mode", { macMode: null, winLocked: val }));
          if (next) setOverview(next);
        }
      )
    );
  }

  const sleepCard = document.createElement("div");
  sleepCard.className = "card stack";
  sleepCard.innerHTML = `<div class="card-title"><span>${en ? "Wireless Sleep Timers (0 = Never)" : "无线休眠时间 (分钟, 0=永不)"}</span></div>`;
  const makeSleepRow = (label, curVal, presets, onSet) => {
    const r = document.createElement("div");
    r.className = "stack";
    r.style.gap = "6px";
    const head = document.createElement("div");
    head.className = "row-between";
    head.innerHTML = `<span style="font-size:13px;font-weight:700;">${label}</span><span class="badge">${curVal === 0 ? (en ? "Never" : "永不") : `${curVal}m`}</span>`;
    const btnRow = document.createElement("div");
    btnRow.className = "row";
    for (const m of presets) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `btn sm ${curVal === m ? "primary" : ""}`;
      b.textContent = m === 0 ? (en ? "Never" : "永不") : `${m}m`;
      b.addEventListener("click", () => {
        onSet(m);
        renderPerformance(container);
      });
      btnRow.appendChild(b);
    }
    const customIn = document.createElement("input");
    customIn.type = "number";
    customIn.className = "num-input";
    customIn.style.width = "70px";
    customIn.min = 0;
    customIn.max = 60;
    customIn.value = curVal;
    customIn.addEventListener("change", () => {
      onSet(Math.max(0, Math.min(60, Number(customIn.value) || 0)));
      renderPerformance(container);
    });
    btnRow.appendChild(customIn);
    r.append(head, btnRow);
    return r;
  };
  const applySleepBtn = document.createElement("button");
  applySleepBtn.type = "button";
  applySleepBtn.className = "btn sm primary";
  const invalidSleep = perfUi.lightMin > 0 && perfUi.deepMin > 0 && perfUi.lightMin > perfUi.deepMin;
  applySleepBtn.disabled = busy || !ov || invalidSleep;
  applySleepBtn.textContent = invalidSleep
    ? (en ? "Light sleep must be <= Deep sleep" : "浅休眠时间不能大于深休眠")
    : (en ? "Apply Sleep Settings" : "保存休眠设置");
  applySleepBtn.addEventListener("click", async () => {
    const next = await runBusy(
      () => invoke("set_sleep_minutes", { lightMinutes: perfUi.lightMin, deepMinutes: perfUi.deepMin }),
      en ? "Sleep timers saved" : "休眠设置已写入"
    );
    if (next) setOverview(next);
  });

  sleepCard.append(
    makeSleepRow(en ? "Light Sleep (LED Off)" : "一级浅休眠 (关闭灯效)", perfUi.lightMin, [0, 1, 2, 5, 10, 30], (v) => (perfUi.lightMin = v)),
    makeSleepRow(en ? "Deep Sleep" : "二级深度休眠", perfUi.deepMin, [0, 5, 10, 15, 30, 60], (v) => (perfUi.deepMin = v)),
    applySleepBtn
  );

  mid.append(sysCard, sleepCard);
  wrap.appendChild(mid);

  // 3. Per-Key & Global Debounce
  const debCard = document.createElement("div");
  debCard.className = "card stack";
  const debHead = document.createElement("div");
  debHead.className = "row-between";
  debHead.innerHTML = `<div class="card-title" style="margin:0;"><span>${en ? "Debounce Filter (ms · Press / Release)" : "按键消抖设置 (ms · 按下 / 抬起)"}</span></div>`;
  const scopeBtns = document.createElement("div");
  scopeBtns.className = "row";
  const gBtn = document.createElement("button");
  gBtn.type = "button";
  gBtn.className = `btn sm ${perfUi.debGlobal ? "active" : ""}`;
  gBtn.textContent = en ? "All 81 Keys" : "全部 81 键";
  gBtn.addEventListener("click", () => { perfUi.debGlobal = true; renderPerformance(container); });
  const kBtn = document.createElement("button");
  kBtn.type = "button";
  kBtn.className = `btn sm ${!perfUi.debGlobal ? "active" : ""}`;
  kBtn.textContent = `${en ? "Selected Keys" : "仅选中按键"} (${perfUi.debSelected.size})`;
  kBtn.addEventListener("click", () => { perfUi.debGlobal = false; renderPerformance(container); });
  scopeBtns.append(gBtn, kBtn);
  debHead.appendChild(scopeBtns);

  const kbShell = document.createElement("div");
  kbShell.className = "keyboard-shell";
  renderKeyboard(kbShell, state.layout, {
    mode: "debounce",
    lang: state.lang,
    debouncePress: ov?.debouncePress || [],
    debounceRelease: ov?.debounceRelease || [],
    selectedKeys: perfUi.debSelected,
    dragSelect: true,
    onSelectKey: (k, add) => {
      perfUi.debGlobal = false;
      if (add) perfUi.debSelected.add(k.keyIndex);
      else perfUi.debSelected.delete(k.keyIndex);
      gBtn.classList.remove("active");
      kBtn.classList.add("active");
      kBtn.textContent = `${en ? "Selected Keys" : "仅选中按键"} (${perfUi.debSelected.size})`;
      applyDebBtn.disabled = state.busy || !ov || perfUi.debSelected.size === 0;
    },
  });

  const debCtrl = document.createElement("div");
  debCtrl.className = "row";
  const mkNum = (lbl, val, cb) => {
    const d = document.createElement("label");
    d.className = "row muted-small";
    const i = document.createElement("input");
    i.type = "number";
    i.className = "num-input";
    i.style.width = "74px";
    i.min = 0;
    i.max = 255;
    i.value = val;
    i.addEventListener("change", () => cb(Math.max(0, Math.min(255, Number(i.value) || 0))));
    d.append(document.createTextNode(lbl), i);
    return d;
  };
  const applyDebBtn = document.createElement("button");
  applyDebBtn.type = "button";
  applyDebBtn.className = "btn sm primary";
  applyDebBtn.disabled = busy || !ov || (!perfUi.debGlobal && perfUi.debSelected.size === 0);
  applyDebBtn.textContent = en ? "Apply Debounce" : "应用消抖参数";
  applyDebBtn.addEventListener("click", async () => {
    const keys = perfUi.debGlobal ? null : Array.from(perfUi.debSelected);
    const next = await runBusy(
      () => invoke("set_debounce", { pressMs: perfUi.debPress, releaseMs: perfUi.debRelease, keyIndices: keys }),
      en ? "Debounce updated" : "消抖设置已保存"
    );
    if (next) setOverview(next);
  });

  debCtrl.append(
    mkNum(en ? "Press (ms):" : "按下消抖 (ms):", perfUi.debPress, (v) => (perfUi.debPress = v)),
    mkNum(en ? "Release (ms):" : "抬起消抖 (ms):", perfUi.debRelease, (v) => (perfUi.debRelease = v)),
    applyDebBtn
  );
  debCard.append(debHead, kbShell, debCtrl);
  wrap.appendChild(debCard);

  // 4. Danger Zone: Two-step Factory Reset
  const dangerCard = document.createElement("div");
  dangerCard.className = "card row-between";
  dangerCard.style.borderColor = "rgba(239, 68, 68, 0.35)";
  dangerCard.innerHTML = `<div><strong style="color:#fca5a5;">${en ? "Danger Zone — Factory Reset" : "危险操作 — 恢复出厂设置"}</strong>
    <div class="muted-small">${en ? "Resets all onboard profiles, lighting, keymaps, macros, and system timers back to factory defaults." : "清除当前设备上的全部自定义灯光、改键、宏与系统设置并恢复出厂状态。"}</div></div>`;
  const resetBtn = document.createElement("button");
  resetBtn.type = "button";
  resetBtn.className = "btn sm danger";
  resetBtn.disabled = busy || !ov;
  resetBtn.textContent = en ? "Factory Reset" : "恢复出厂设置";
  resetBtn.addEventListener("click", async () => {
    const ok1 = await openConfirmModal({
      title: en ? "Factory Reset Keyboard?" : "确认恢复出厂设置？",
      body: en
        ? "This will erase onboard custom lighting, keymaps, advanced keys, and settings. Export a JSON backup first if needed."
        : "此操作将恢复板载出厂设置，建议先在「概览与配置」导出 JSON 备份。确定继续？",
    });
    if (!ok1) return;
    await runBusy(
      () => invoke("factory_reset", { confirm: true }),
      en ? "Factory reset command completed" : "恢复出厂设置指令已执行"
    );
    const fresh = await runBusy(() => invoke("get_overview"));
    if (fresh) {
      setOverview(fresh);
      state.keymaps = null;
      state.advanced = null;
      state.macros = null;
    }
  });
  dangerCard.appendChild(resetBtn);
  wrap.appendChild(dangerCard);

  container.appendChild(wrap);
}
