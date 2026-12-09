const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const I18N = {
  zh: {
    subtitle: "Rainy75 V2 开源灯光驱动",
    detecting: "检测设备中...",
    refresh: "刷新",
    hideTray: "最小化托盘",
    tabSolid: "纯色常亮",
    tabPerKey: "逐键画板",
    tabDynamic: "动态灯效 (34)",
    quickSwatches: "常用纯色一键切换",
    savedPresets: "我的自定义预设",
    noPresets: "暂无自定义预设，可在右侧调色后点击「保存为预设」",
    solidNote: "Rainy75 V2 内置灯效均为动态模式。本工具通过全键静态 RGB 覆盖（含 Caps Lock 双灯位同步）写入板载配置，实现零闪烁、断电记忆的单色常亮。",
    customSolid: "自定义纯色 & 亮度",
    brightness: "整体亮度",
    applySolid: "一键应用全键纯色常亮",
    savePreset: "保存为预设",
    selAll: "全选",
    selNone: "取消",
    selInvert: "反选",
    selAlphas: "字母区",
    selArrows: "方向键",
    selFn: "F区",
    selNums: "数字行",
    selNav: "功能列",
    paintSel: "涂色选中",
    paintAll: "全键涂色",
    restoreSel: "选中恢复动态",
    clearAll: "全部恢复动态",
    saveLayoutPreset: "保存配色",
    perKeyNote: "提示：单击或按住鼠标拖动框选键帽；右上角绿点表示「静态常亮」，灰点表示跟随「动态灯效」。",
    dynParams: "灯效参数设置",
    singleColor: "单色模式",
    rainbowColor: "七彩模式",
    brightnessShort: "亮度",
    speed: "速度",
    directionLabel: "方向：",
    dirLeft: "向左",
    dirRight: "向右",
    autoClearStatic: "应用时自动清除逐键静态覆盖 (推荐)",
    applyDyn: "应用动态灯效",
    cancel: "取消",
    confirm: "确定",
    disconnected: "未连接键盘",
    conn24g: "2.4G 无线",
    connUsb: "USB 有线",
    battery: "电量",
    profile: "配置",
    lightsOn: "背光: 已开启",
    lightsOff: "背光: 已关闭",
    fullSolidPrefix: "全键纯色常亮",
    staticMixPrefix: "静态",
    dynamicPrefix: "动态",
    refreshed: "状态已刷新",
    appliedSolid: "已切换纯色常亮",
    appliedPerKey: "已更新逐键静态颜色",
    restoredSel: "选中按键已恢复动态灯效",
    clearedAll: "已清除全部静态覆盖，恢复动态灯效",
    appliedDyn: "已应用动态灯效",
    selectFirst: "请先点击或拖动选择按键",
    noStaticToSave: "当前没有静态常亮按键可保存",
    promptSolidTitle: "保存纯色预设",
    promptLayoutTitle: "保存逐键配色预设",
    savedToast: "预设已保存",
    deletedToast: "预设已删除",
  },
  en: {
    subtitle: "Open-Source Rainy75 V2 Driver",
    detecting: "Detecting...",
    refresh: "Refresh",
    hideTray: "Hide to Tray",
    tabSolid: "Solid Color",
    tabPerKey: "Per-Key Studio",
    tabDynamic: "Dynamic Effects (34)",
    quickSwatches: "One-Click Solid Colors",
    savedPresets: "Custom Presets",
    noPresets: "No custom presets yet. Pick a color and click Save Preset.",
    solidNote: "Rainy75 V2 built-in effects are all animated. Open Rainy writes full 82-LED static RGB overrides (syncing dual Caps Lock LEDs) directly to onboard flash for flicker-free solid color.",
    customSolid: "Custom Solid Color & Brightness",
    brightness: "Brightness",
    applySolid: "Apply Solid Color to All Keys",
    savePreset: "Save Preset",
    selAll: "All",
    selNone: "Clear",
    selInvert: "Invert",
    selAlphas: "Alphas",
    selArrows: "Arrows",
    selFn: "F-Row",
    selNums: "Numbers",
    selNav: "Nav",
    paintSel: "Paint Selected",
    paintAll: "Paint All",
    restoreSel: "Restore Dynamic",
    clearAll: "Clear All Static",
    saveLayoutPreset: "Save Layout",
    perKeyNote: "Tip: Click or drag across keys to select. Green dot = static color, gray dot = dynamic effect.",
    dynParams: "Effect Parameters",
    singleColor: "Single Color",
    rainbowColor: "Rainbow",
    brightnessShort: "Brightness",
    speed: "Speed",
    directionLabel: "Direction:",
    dirLeft: "Left",
    dirRight: "Right",
    autoClearStatic: "Auto-clear static per-key overrides (recommended)",
    applyDyn: "Apply Dynamic Effect",
    cancel: "Cancel",
    confirm: "Save",
    disconnected: "Disconnected",
    conn24g: "2.4G Wireless",
    connUsb: "USB Wired",
    battery: "Battery",
    profile: "Profile",
    lightsOn: "Backlight: ON",
    lightsOff: "Backlight: OFF",
    fullSolidPrefix: "Solid",
    staticMixPrefix: "Static",
    dynamicPrefix: "Dynamic",
    refreshed: "Status refreshed",
    appliedSolid: "Applied solid color",
    appliedPerKey: "Updated per-key colors",
    restoredSel: "Selected keys restored to dynamic",
    clearedAll: "Cleared all static overrides",
    appliedDyn: "Applied dynamic effect",
    selectFirst: "Select one or more keys first",
    noStaticToSave: "No static keys active to save",
    promptSolidTitle: "Save Solid Color Preset",
    promptLayoutTitle: "Save Per-Key Layout Preset",
    savedToast: "Preset saved",
    deletedToast: "Preset deleted",
  },
};

const state = {
  lang: "zh",
  layout: null,
  status: null,
  presets: [],
  busy: false,
  selectedLeds: new Set(),
  dragSelectMode: null,
  selectedDynMode: 27,
  dynColorMode: 0,
  dynDirection: 1,
};

const $ = (id) => document.getElementById(id);
const t = (key) => I18N[state.lang][key] || key;

function showToast(msg, kind = "ok") {
  const el = $("toast");
  el.textContent = msg;
  el.className = "toast show " + kind;
  clearTimeout(el._timer);
  el._timer = setTimeout(() => { el.className = "toast"; }, 3200);
}

function setBusy(flag) {
  state.busy = flag;
  document.querySelectorAll("button").forEach((b) => {
    if (b.id !== "trayBtn" && b.id !== "langBtn" && !b.classList.contains("tab-btn")) {
      b.disabled = flag;
    }
  });
}

function applyTranslations() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  if (state.layout) {
    renderBuiltinSwatches();
    renderDynamicEffectsList();
  }
  renderCustomPresets();
  updateStatusUI(state.status);
}

function askName(title, defaultValue) {
  return new Promise((resolve) => {
    const modal = $("nameModal");
    $("modalTitle").textContent = title;
    const inp = $("modalInput");
    inp.value = defaultValue;
    modal.classList.remove("hidden");
    inp.focus();
    inp.select();

    const finish = (val) => {
      modal.classList.add("hidden");
      $("modalOk").onclick = null;
      $("modalCancel").onclick = null;
      inp.onkeydown = null;
      resolve(val);
    };
    $("modalOk").onclick = () => finish(inp.value.trim() || null);
    $("modalCancel").onclick = () => finish(null);
    inp.onkeydown = (e) => {
      if (e.key === "Enter") finish(inp.value.trim() || null);
      if (e.key === "Escape") finish(null);
    };
  });
}

function rgbToHex(r, g, b) {
  return "#" + [r, g, b].map((v) => Math.max(0, Math.min(255, Number(v) || 0)).toString(16).padStart(2, "0")).join("");
}

function hexToRgb(hex) {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function setSolidColorUI(hex) {
  const rgb = hexToRgb(hex);
  if (!rgb) return;
  const norm = rgbToHex(...rgb);
  $("solidPreview").style.background = norm;
  $("solidPicker").value = norm;
  $("solidHex").value = norm.toUpperCase();
  $("rRange").value = rgb[0]; $("rVal").textContent = rgb[0];
  $("gRange").value = rgb[1]; $("gVal").textContent = rgb[1];
  $("bRange").value = rgb[2]; $("bVal").textContent = rgb[2];
}

function updateStatusUI(st) {
  state.status = st;
  if (!st || !st.connected) {
    $("connBadge").textContent = t("disconnected");
    $("connBadge").className = "badge err";
    $("modeBadge").textContent = "-";
    $("profileBadge").textContent = "-";
    $("powerBtn").textContent = "-";
    return;
  }
  const connText = st.connection === "2.4g" ? t("conn24g") : t("connUsb");
  const batText = st.battery !== null && st.battery !== undefined ? ` · ${t("battery")} ${st.battery}%` : "";
  $("connBadge").textContent = `${connText}${batText}`;
  $("connBadge").className = "badge ok";
  $("profileBadge").textContent = `${t("profile")} ${st.profile}`;
  $("powerBtn").textContent = st.enabled ? t("lightsOn") : t("lightsOff");

  const effName = state.lang === "en" ? st.mode_name_en : st.mode_name;
  if (st.is_full_solid) {
    $("modeBadge").textContent = `${t("fullSolidPrefix")} (${st.key_colors[0].toUpperCase()})`;
    $("brandDot").style.background = st.key_colors[0];
    $("brandDot").style.boxShadow = `0 0 12px ${st.key_colors[0]}`;
    setSolidColorUI(st.key_colors[0]);
  } else if (st.static_count > 0) {
    $("modeBadge").textContent = `${t("staticMixPrefix")} ${st.static_count}/82 + ${effName}`;
  } else {
    $("modeBadge").textContent = `${t("dynamicPrefix")} #${st.mode} ${effName}`;
  }

  $("solidBriRange").value = st.brightness_pct;
  $("solidBriVal").textContent = st.brightness_pct + "%";

  state.selectedDynMode = st.mode;
  state.dynColorMode = st.color_mode;
  state.dynDirection = st.direction;
  $("dynPicker").value = st.hex_color;
  $("dynBriRange").value = st.brightness_pct;
  $("dynBriVal").textContent = st.brightness_pct + "%";
  $("dynSpeedRange").value = st.speed_pct;
  $("dynSpeedVal").textContent = st.speed_pct + "%";
  renderDynamicControls();
  renderKeyboard();
}

function renderBuiltinSwatches() {
  const box = $("builtinSwatches");
  box.innerHTML = "";
  for (const item of state.layout.builtinSolidPresets) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "swatch-card";
    const label = state.lang === "en" ? item.nameEn : item.name;
    btn.innerHTML = `<span class="swatch-color" style="background:${item.hex}"></span><span>${label}</span>`;
    btn.onclick = () => applySolidColor(item.hex, Number($("solidBriRange").value));
    box.appendChild(btn);
  }
}

function renderCustomPresets() {
  const box = $("customPresets");
  box.innerHTML = "";
  if (!state.presets.length) {
    box.innerHTML = `<span style="font-size:12px;color:var(--muted);">${t("noPresets")}</span>`;
    return;
  }
  for (const p of state.presets) {
    const pill = document.createElement("div");
    pill.className = "preset-pill";
    const dotColor = p.type === "solid" ? p.hex : "#60a5fa";
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "preset-apply";
    btn.innerHTML = `<span class="swatch-color" style="width:16px;height:16px;border-radius:5px;background:${dotColor}"></span><span>${p.name}</span>`;
    btn.onclick = async () => {
      if (p.type === "solid") {
        await applySolidColor(p.hex, p.brightness_pct);
      } else if (p.type === "per_key") {
        await applyPerKeyMap(p.led_map, true);
      }
    };
    const del = document.createElement("button");
    del.type = "button";
    del.className = "preset-del";
    del.textContent = "×";
    del.onclick = async () => {
      try {
        state.presets = await invoke("delete_preset", { id: p.id });
        renderCustomPresets();
        showToast(t("deletedToast"));
      } catch (e) {
        showToast(String(e), "err");
      }
    };
    pill.append(btn, del);
    box.appendChild(pill);
  }
}

function renderKeyboard() {
  const canvas = $("kbCanvas");
  if (!state.layout) return;
  if (!canvas.childElementCount) {
    const unit = 56;
    const gap = 4;
    for (const k of state.layout.keys) {
      const el = document.createElement("div");
      el.className = "keycap is-dyn";
      el.dataset.led = String(k.lightIndex);
      el.style.left = (k.x * unit) + "px";
      el.style.top = (k.y * unit) + "px";
      el.style.width = (k.w * unit - gap) + "px";
      el.style.height = (k.h * unit - gap) + "px";
      el.innerHTML = `<span class="k-dot"></span><span>${k.name}</span>`;
      el.addEventListener("mousedown", (ev) => {
        ev.preventDefault();
        const led = k.lightIndex;
        const willSelect = !state.selectedLeds.has(led);
        state.dragSelectMode = willSelect ? "add" : "remove";
        if (willSelect) state.selectedLeds.add(led);
        else state.selectedLeds.delete(led);
        syncKeyboardSelectionStyles();
      });
      el.addEventListener("mouseenter", () => {
        if (!state.dragSelectMode) return;
        const led = k.lightIndex;
        if (state.dragSelectMode === "add") state.selectedLeds.add(led);
        else state.selectedLeds.delete(led);
        syncKeyboardSelectionStyles();
      });
      canvas.appendChild(el);
    }
    window.addEventListener("mouseup", () => { state.dragSelectMode = null; });
  }
  const st = state.status;
  canvas.querySelectorAll(".keycap").forEach((el) => {
    const led = Number(el.dataset.led);
    const isStatic = st && st.static_flags && st.static_flags[led] === 1;
    const color = st && st.key_colors ? st.key_colors[led] : "#1b202c";
    el.classList.toggle("is-static", Boolean(isStatic));
    el.classList.toggle("is-dyn", !isStatic);
    el.style.background = isStatic
      ? `linear-gradient(165deg, ${color}cc, ${color}88)`
      : "#1b202c";
  });
  syncKeyboardSelectionStyles();
}

function syncKeyboardSelectionStyles() {
  $("pkSelCount").textContent = String(state.selectedLeds.size);
  $("kbCanvas").querySelectorAll(".keycap").forEach((el) => {
    const led = Number(el.dataset.led);
    el.classList.toggle("selected", state.selectedLeds.has(led));
  });
}

function renderDynamicEffectsList() {
  const container = $("effectsContainer");
  container.innerHTML = "";
  const groups = new Map();
  for (const eff of state.layout.effects) {
    const cat = state.lang === "en" ? eff.categoryEn : eff.category;
    if (!groups.has(cat)) groups.set(cat, []);
    groups.get(cat).push(eff);
  }
  for (const [cat, items] of groups.entries()) {
    const blk = document.createElement("div");
    blk.className = "cat-block";
    blk.innerHTML = `<div class="cat-title">${cat}</div>`;
    const grid = document.createElement("div");
    grid.className = "effect-grid";
    for (const eff of items) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "effect-btn" + (state.selectedDynMode === eff.id ? " active" : "");
      btn.dataset.modeId = String(eff.id);
      const name = state.lang === "en" ? eff.nameEn : eff.name;
      const desc = state.lang === "en" ? eff.descriptionEn : eff.description;
      btn.innerHTML = `<span class="e-name">${eff.id}. ${name}</span><span class="e-desc">${desc}</span>`;
      btn.onclick = () => {
        state.selectedDynMode = eff.id;
        renderDynamicControls();
      };
      grid.appendChild(btn);
    }
    blk.appendChild(grid);
    container.appendChild(blk);
  }
}

function renderDynamicControls() {
  document.querySelectorAll(".effect-btn").forEach((b) => {
    b.classList.toggle("active", Number(b.dataset.modeId) === state.selectedDynMode);
  });
  $("dynColorSingleBtn").classList.toggle("primary", state.dynColorMode === 0);
  $("dynColorRainbowBtn").classList.toggle("primary", state.dynColorMode === 1);
  $("dynDir0Btn").classList.toggle("primary", state.dynDirection === 0);
  $("dynDir1Btn").classList.toggle("primary", state.dynDirection === 1);
}

async function refreshStatus(silent = false) {
  setBusy(true);
  try {
    const st = await invoke("get_status");
    updateStatusUI(st);
    if (!silent) showToast(t("refreshed"));
  } catch (e) {
    updateStatusUI(null);
    showToast(String(e), "err");
  } finally {
    setBusy(false);
  }
}

async function applySolidColor(hex, brightnessPct = null) {
  setBusy(true);
  try {
    setSolidColorUI(hex);
    const st = await invoke("set_solid_color", {
      hex,
      brightnessPct: brightnessPct === null || brightnessPct === undefined ? null : Number(brightnessPct),
    });
    updateStatusUI(st);
    showToast(`${t("appliedSolid")} ${hex.toUpperCase()}`);
  } catch (e) {
    showToast(String(e), "err");
  } finally {
    setBusy(false);
  }
}

async function applyPerKeyMap(ledMap, clearOthers = false) {
  setBusy(true);
  try {
    const st = await invoke("set_per_key_colors", { ledMap, clearOthers });
    updateStatusUI(st);
    showToast(t("appliedPerKey"));
  } catch (e) {
    showToast(String(e), "err");
  } finally {
    setBusy(false);
  }
}

async function init() {
  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll(".tab-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      const tab = btn.dataset.tab;
      ["solid", "perkey", "dynamic"].forEach((k) => {
        $("tab-" + k).classList.toggle("hidden", k !== tab);
      });
    };
  });

  $("langBtn").onclick = () => {
    state.lang = state.lang === "zh" ? "en" : "zh";
    applyTranslations();
  };

  $("solidPicker").oninput = (e) => setSolidColorUI(e.target.value);
  $("solidHex").onchange = (e) => {
    if (hexToRgb(e.target.value)) setSolidColorUI(e.target.value);
  };
  ["r", "g", "b"].forEach((ch) => {
    $(ch + "Range").oninput = () => {
      setSolidColorUI(rgbToHex($("rRange").value, $("gRange").value, $("bRange").value));
    };
  });
  $("solidBriRange").oninput = (e) => { $("solidBriVal").textContent = e.target.value + "%"; };
  $("dynBriRange").oninput = (e) => { $("dynBriVal").textContent = e.target.value + "%"; };
  $("dynSpeedRange").oninput = (e) => { $("dynSpeedVal").textContent = e.target.value + "%"; };

  $("applySolidBtn").onclick = () => applySolidColor($("solidHex").value, Number($("solidBriRange").value));
  $("saveSolidPresetBtn").onclick = async () => {
    const hex = $("solidHex").value.toUpperCase();
    const name = await askName(t("promptSolidTitle"), `Solid ${hex}`);
    if (!name) return;
    try {
      state.presets = await invoke("save_preset", {
        preset: {
          type: "solid",
          name,
          hex,
          brightness_pct: Number($("solidBriRange").value),
        },
      });
      renderCustomPresets();
      showToast(t("savedToast"));
    } catch (e) {
      showToast(String(e), "err");
    }
  };

  document.querySelectorAll("[data-select-group]").forEach((btn) => {
    btn.onclick = () => {
      const g = btn.dataset.selectGroup;
      if (g === "none") state.selectedLeds.clear();
      else if (g === "invert") {
        for (const k of state.layout.keys) {
          if (state.selectedLeds.has(k.lightIndex)) state.selectedLeds.delete(k.lightIndex);
          else state.selectedLeds.add(k.lightIndex);
        }
      } else {
        (state.layout.groups[g] || []).forEach((idx) => state.selectedLeds.add(idx));
      }
      syncKeyboardSelectionStyles();
    };
  });

  $("pkApplySelBtn").onclick = () => {
    if (!state.selectedLeds.size) { showToast(t("selectFirst"), "err"); return; }
    const hex = $("pkPicker").value;
    const map = {};
    state.selectedLeds.forEach((led) => { map[led] = hex; });
    applyPerKeyMap(map, false);
  };
  $("pkApplyAllBtn").onclick = () => applySolidColor($("pkPicker").value, null);
  $("pkRestoreSelBtn").onclick = async () => {
    if (!state.selectedLeds.size) { showToast(t("selectFirst"), "err"); return; }
    setBusy(true);
    try {
      const st = await invoke("clear_static", { ledIndices: Array.from(state.selectedLeds) });
      updateStatusUI(st);
      showToast(t("restoredSel"));
    } catch (e) { showToast(String(e), "err"); }
    finally { setBusy(false); }
  };
  $("pkClearAllBtn").onclick = async () => {
    setBusy(true);
    try {
      const st = await invoke("clear_static", { ledIndices: null });
      updateStatusUI(st);
      showToast(t("clearedAll"));
    } catch (e) { showToast(String(e), "err"); }
    finally { setBusy(false); }
  };
  $("pkSavePresetBtn").onclick = async () => {
    if (!state.status) return;
    const ledMap = {};
    state.status.static_flags.forEach((flag, idx) => {
      if (flag === 1) ledMap[idx] = state.status.key_colors[idx];
    });
    if (!Object.keys(ledMap).length) {
      showToast(t("noStaticToSave"), "err");
      return;
    }
    const name = await askName(t("promptLayoutTitle"), "Custom Layout");
    if (!name) return;
    try {
      state.presets = await invoke("save_preset", {
        preset: { type: "per_key", name, led_map: ledMap },
      });
      renderCustomPresets();
      showToast(t("savedToast"));
    } catch (e) { showToast(String(e), "err"); }
  };

  $("dynColorSingleBtn").onclick = () => { state.dynColorMode = 0; renderDynamicControls(); };
  $("dynColorRainbowBtn").onclick = () => { state.dynColorMode = 1; renderDynamicControls(); };
  $("dynDir0Btn").onclick = () => { state.dynDirection = 0; renderDynamicControls(); };
  $("dynDir1Btn").onclick = () => { state.dynDirection = 1; renderDynamicControls(); };
  $("applyDynBtn").onclick = async () => {
    setBusy(true);
    try {
      const st = await invoke("set_dynamic_effect", {
        patch: {
          mode: state.selectedDynMode,
          hex_color: $("dynPicker").value,
          brightness_pct: Number($("dynBriRange").value),
          speed_pct: Number($("dynSpeedRange").value),
          direction: state.dynDirection,
          color_mode: state.dynColorMode,
          clear_static: $("dynClearStaticChk").checked,
        },
      });
      updateStatusUI(st);
      showToast(`${t("appliedDyn")} #${st.mode}`);
    } catch (e) { showToast(String(e), "err"); }
    finally { setBusy(false); }
  };

  $("refreshBtn").onclick = () => refreshStatus(false);
  $("powerBtn").onclick = async () => {
    if (!state.status) return;
    setBusy(true);
    try {
      const st = await invoke("set_power", { enabled: !state.status.enabled });
      updateStatusUI(st);
    } catch (e) { showToast(String(e), "err"); }
    finally { setBusy(false); }
  };
  $("trayBtn").onclick = () => invoke("hide_to_tray");

  await listen("status-updated", (event) => {
    if (event.payload) updateStatusUI(event.payload);
  });

  try {
    const [layout, presets] = await Promise.all([invoke("get_layout"), invoke("list_presets")]);
    state.layout = layout;
    state.presets = presets || [];
    applyTranslations();
    await refreshStatus(true);
  } catch (e) {
    showToast(String(e), "err");
  }
}

init();
