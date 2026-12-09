import {
  invoke,
  openInputModal,
  runBusy,
  setStatus,
  state,
} from "../state.js";
import { renderKeyboard } from "../keyboard.js";
import { tr } from "../i18n.js";

const lightUi = {
  subTab: "solid",
  solidHex: "#ffffff",
  solidBri: 100,
  perKeyHex: "#00d4ff",
  selectedKeys: new Set(),
  dynMode: 9,
  dynColorMode: 1,
  dynHex: "#00e676",
  dynBri: 100,
  dynSpeed: 50,
  dynDir: 0,
  dynClearStatic: true,
  syncedStatusRef: null,
  selectedMatrix: new Set(),
  matrixHex: "#2d60ff",
  matrixMode: 1,
};

function syncFromStatus() {
  if (!state.status || state.status === lightUi.syncedStatusRef) return;
  lightUi.syncedStatusRef = state.status;
  lightUi.solidBri = state.status.brightness_pct ?? 100;
  if (state.status.is_full_solid && state.status.key_colors?.[0]) {
    lightUi.solidHex = state.status.key_colors[0];
  }
  lightUi.dynMode = state.status.mode || 9;
  lightUi.dynColorMode = state.status.color_mode ?? 1;
  lightUi.dynBri = state.status.brightness_pct ?? 100;
  lightUi.dynSpeed = state.status.speed_pct ?? 50;
  lightUi.dynDir = state.status.direction ?? 0;
  if (state.status.hex_color) lightUi.dynHex = state.status.hex_color;
}

export function renderLighting(container) {
  syncFromStatus();
  const en = state.lang === "en";
  const busy = state.busy;
  container.innerHTML = "";

  const wrap = document.createElement("div");
  wrap.className = "stack";

  // Sub-tabs
  const tabs = document.createElement("div");
  tabs.className = "subtabs";
  const items = [
    ["solid", en ? "Solid Color" : "全键纯色常亮"],
    ["perkey", en ? "Per-Key Painter" : "逐键画板"],
    ["dynamic", en ? "Dynamic (34)" : "动态灯效 (34)"],
    ["matrix", en ? "7×7 Matrix (Optional)" : "7×7 点阵 (可选)"],
  ];
  for (const [id, label] of items) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `subtab-btn ${lightUi.subTab === id ? "active" : ""}`;
    b.textContent = label;
    b.addEventListener("click", async () => {
      lightUi.subTab = id;
      if (id === "matrix" && !state.matrix) {
        const mx = await runBusy(() => invoke("get_matrix"));
        if (mx) state.matrix = mx;
      }
      renderLighting(container);
    });
    tabs.appendChild(b);
  }
  wrap.appendChild(tabs);

  if (lightUi.subTab === "solid") wrap.appendChild(buildSolidPane(en, busy, container));
  else if (lightUi.subTab === "perkey") wrap.appendChild(buildPerKeyPane(en, busy, container));
  else if (lightUi.subTab === "dynamic") wrap.appendChild(buildDynamicPane(en, busy, container));
  else wrap.appendChild(buildMatrixPane(en, busy, container));

  container.appendChild(wrap);
}

function buildSolidPane(en, busy, host) {
  const card = document.createElement("div");
  card.className = "card grid-2";

  // Left: built-in swatches & custom presets
  const left = document.createElement("div");
  left.className = "stack";
  const t1 = document.createElement("div");
  t1.className = "card-title";
  t1.textContent = en ? "1-Click Built-in Colors" : "常用纯色一键应用";
  const swGrid = document.createElement("div");
  swGrid.className = "swatch-grid";
  for (const p of state.layout?.builtinSolidPresets || []) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "swatch-card";
    b.disabled = busy;
    b.innerHTML = `<span class="swatch-color"></span><span></span>`;
    b.children[0].style.background = p.hex;
    b.children[1].textContent = en ? p.nameEn : p.name;
    b.addEventListener("click", async () => {
      lightUi.solidHex = p.hex;
      const st = await runBusy(
        () => invoke("set_solid_color", { hex: p.hex, brightnessPct: lightUi.solidBri }),
        `${en ? p.nameEn : p.name} (${p.hex})`
      );
      if (st) setStatus(st);
    });
    swGrid.appendChild(b);
  }

  const t2 = document.createElement("div");
  t2.className = "card-title";
  t2.textContent = en ? "Saved Custom Presets" : "我的自定义预设";
  const presetsRow = document.createElement("div");
  presetsRow.className = "row";
  if (!state.presets?.length) {
    const empty = document.createElement("span");
    empty.className = "muted-small";
    empty.textContent = tr(state.lang, "noCustomPresets");
    presetsRow.appendChild(empty);
  } else {
    for (const p of state.presets) {
      const pill = document.createElement("div");
      pill.className = "preset-pill";
      const applyBtn = document.createElement("button");
      applyBtn.type = "button";
      applyBtn.className = "preset-apply";
      applyBtn.disabled = busy;
      if (p.type === "solid") {
        applyBtn.innerHTML = `<span class="swatch-color" style="width:14px;height:14px;"></span><span></span>`;
        applyBtn.children[0].style.background = p.hex;
        applyBtn.children[1].textContent = p.name;
        applyBtn.addEventListener("click", async () => {
          lightUi.solidHex = p.hex;
          if (p.brightness_pct != null) lightUi.solidBri = p.brightness_pct;
          const st = await runBusy(
            () => invoke("set_solid_color", { hex: p.hex, brightnessPct: p.brightness_pct ?? null }),
            `${p.name}`
          );
          if (st) setStatus(st);
        });
      } else {
        applyBtn.textContent = `⌨ ${p.name} (${Object.keys(p.led_map || {}).length})`;
        applyBtn.addEventListener("click", async () => {
          const st = await runBusy(
            () => invoke("set_per_key_colors", { ledMap: p.led_map, clearOthers: true }),
            `${p.name}`
          );
          if (st) setStatus(st);
        });
      }
      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "preset-del";
      delBtn.textContent = "×";
      delBtn.addEventListener("click", async () => {
        const next = await runBusy(
          () => invoke("delete_preset", { id: p.id }),
          tr(state.lang, "presetDeleted")
        );
        if (next) state.presets = next;
      });
      pill.append(applyBtn, delBtn);
      presetsRow.appendChild(pill);
    }
  }

  const note = document.createElement("div");
  note.className = "note-box";
  note.textContent = en
    ? "Synchronizes all 82 onboard static RGB slots (including dual Caps Lock LEDs) for zero-flicker persistent solid lighting."
    : "通过写入全部 82 个静态灯位（含 Caps Lock 双灯位同步），实现官方驱动所缺失的零闪烁、断电记忆单色常亮。";

  left.append(t1, swGrid, t2, presetsRow, note);

  // Right: RGB / HEX / Brightness editor
  const right = document.createElement("div");
  right.className = "stack";
  const rTitle = document.createElement("div");
  rTitle.className = "card-title";
  rTitle.textContent = en ? "Custom Color & Brightness" : "自定义颜色与整体亮度";

  const previewRow = document.createElement("div");
  previewRow.className = "row";
  const preview = document.createElement("div");
  preview.className = "preview-box";
  preview.style.background = lightUi.solidHex;
  const picker = document.createElement("input");
  picker.type = "color";
  picker.value = lightUi.solidHex;
  const hexIn = document.createElement("input");
  hexIn.type = "text";
  hexIn.className = "hex-input";
  hexIn.value = lightUi.solidHex.toUpperCase();
  hexIn.maxLength = 7;

  const rVal = parseInt(lightUi.solidHex.slice(1, 3), 16) || 255;
  const gVal = parseInt(lightUi.solidHex.slice(3, 5), 16) || 255;
  const bVal = parseInt(lightUi.solidHex.slice(5, 7), 16) || 255;

  const syncRgbUi = (r, g, b) => {
    const hex = "#" + [r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("");
    lightUi.solidHex = hex;
    preview.style.background = hex;
    picker.value = hex;
    hexIn.value = hex.toUpperCase();
    rRow.range.value = r;
    rRow.val.textContent = r;
    gRow.range.value = g;
    gRow.val.textContent = g;
    bRow.range.value = b;
    bRow.val.textContent = b;
  };

  const makeSlider = (label, min, max, initial, onInput, suffix = "") => {
    const row = document.createElement("div");
    row.className = "slider-row";
    const lbl = document.createElement("span");
    lbl.textContent = label;
    const range = document.createElement("input");
    range.type = "range";
    range.min = min;
    range.max = max;
    range.value = initial;
    const val = document.createElement("span");
    val.className = "slider-val";
    val.textContent = `${initial}${suffix}`;
    range.addEventListener("input", () => {
      val.textContent = `${range.value}${suffix}`;
      onInput(Number(range.value));
    });
    row.append(lbl, range, val);
    return { row, range, val };
  };

  const rRow = makeSlider("R", 0, 255, rVal, () =>
    syncRgbUi(Number(rRow.range.value), Number(gRow.range.value), Number(bRow.range.value))
  );
  const gRow = makeSlider("G", 0, 255, gVal, () =>
    syncRgbUi(Number(rRow.range.value), Number(gRow.range.value), Number(bRow.range.value))
  );
  const bRow = makeSlider("B", 0, 255, bVal, () =>
    syncRgbUi(Number(rRow.range.value), Number(gRow.range.value), Number(bRow.range.value))
  );
  const briRow = makeSlider(
    en ? "Brightness" : "整体亮度",
    0,
    100,
    lightUi.solidBri,
    (v) => {
      lightUi.solidBri = v;
    },
    "%"
  );

  picker.addEventListener("input", () => {
    const v = picker.value;
    syncRgbUi(parseInt(v.slice(1, 3), 16), parseInt(v.slice(3, 5), 16), parseInt(v.slice(5, 7), 16));
  });
  hexIn.addEventListener("change", () => {
    let v = hexIn.value.trim();
    if (!v.startsWith("#")) v = `#${v}`;
    if (/^#[0-9a-fA-F]{6}$/.test(v)) {
      syncRgbUi(parseInt(v.slice(1, 3), 16), parseInt(v.slice(3, 5), 16), parseInt(v.slice(5, 7), 16));
    }
  });

  previewRow.append(preview, picker, hexIn);

  const cta = document.createElement("div");
  cta.className = "row";
  const applyBtn = document.createElement("button");
  applyBtn.type = "button";
  applyBtn.className = "btn primary lg";
  applyBtn.disabled = busy;
  applyBtn.textContent = en ? "Apply Full Solid Color" : "一键应用全键纯色常亮";
  applyBtn.addEventListener("click", async () => {
    const st = await runBusy(
      () => invoke("set_solid_color", { hex: lightUi.solidHex, brightnessPct: lightUi.solidBri }),
      `${lightUi.solidHex.toUpperCase()} (${lightUi.solidBri}%)`
    );
    if (st) setStatus(st);
  });

  const saveBtn = document.createElement("button");
  saveBtn.type = "button";
  saveBtn.className = "btn lg";
  saveBtn.disabled = busy;
  saveBtn.textContent = en ? "Save Preset" : "保存为预设";
  saveBtn.addEventListener("click", async () => {
    const name = await openInputModal({
      title: tr(state.lang, "promptPresetTitle"),
      desc: tr(state.lang, "promptPresetDesc"),
      defaultValue: lightUi.solidHex.toUpperCase(),
    });
    if (!name?.trim()) return;
    const next = await runBusy(
      () =>
        invoke("save_preset", {
          preset: {
            type: "solid",
            name: name.trim(),
            hex: lightUi.solidHex,
            brightness_pct: lightUi.solidBri,
          },
        }),
      tr(state.lang, "presetSaved")
    );
    if (next) state.presets = next;
  });

  cta.append(applyBtn, saveBtn);
  right.append(rTitle, previewRow, rRow.row, gRow.row, bRow.row, briRow.row, cta);
  card.append(left, right);
  return card;
}

function buildPerKeyPane(en, busy, host) {
  const card = document.createElement("div");
  card.className = "card stack";

  const toolbar = document.createElement("div");
  toolbar.className = "row-between";

  const selGrp = document.createElement("div");
  selGrp.className = "row";
  const groupDefs = [
    ["all", en ? "All" : "全选"],
    ["none", en ? "None" : "取消"],
    ["invert", en ? "Invert" : "反选"],
    ["alphas", en ? "Alphas" : "字母区"],
    ["wasd", "WASD"],
    ["arrows", en ? "Arrows" : "方向键"],
    ["fn_row", en ? "F-Row" : "F 区"],
    ["numbers", en ? "Numbers" : "数字行"],
  ];
  for (const [grp, label] of groupDefs) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "btn sm";
    b.textContent = label;
    b.addEventListener("click", () => {
      if (grp === "none") lightUi.selectedKeys.clear();
      else if (grp === "all") {
        for (const k of state.layout.keys) lightUi.selectedKeys.add(k.lightIndex);
      } else if (grp === "invert") {
        for (const k of state.layout.keys) {
          if (lightUi.selectedKeys.has(k.lightIndex)) lightUi.selectedKeys.delete(k.lightIndex);
          else lightUi.selectedKeys.add(k.lightIndex);
        }
      } else {
        for (const idx of state.layout.groups?.[grp] || []) lightUi.selectedKeys.add(idx);
      }
      renderLighting(host);
    });
    selGrp.appendChild(b);
  }

  const paintGrp = document.createElement("div");
  paintGrp.className = "row";
  const picker = document.createElement("input");
  picker.type = "color";
  picker.value = lightUi.perKeyHex;
  picker.addEventListener("input", () => {
    lightUi.perKeyHex = picker.value;
  });

  const paintSelBtn = document.createElement("button");
  paintSelBtn.type = "button";
  paintSelBtn.className = "btn sm primary";
  paintSelBtn.disabled = busy || lightUi.selectedKeys.size === 0;
  paintSelBtn.textContent = `${en ? "Paint Selected" : "涂色选中"} (${lightUi.selectedKeys.size})`;
  paintSelBtn.addEventListener("click", async () => {
    const ledMap = {};
    for (const idx of lightUi.selectedKeys) ledMap[idx] = lightUi.perKeyHex;
    const st = await runBusy(
      () => invoke("set_per_key_colors", { ledMap, clearOthers: false }),
      en ? "Selected keys painted" : "已完成选中键涂色"
    );
    if (st) setStatus(st);
  });

  const restoreSelBtn = document.createElement("button");
  restoreSelBtn.type = "button";
  restoreSelBtn.className = "btn sm";
  restoreSelBtn.disabled = busy || lightUi.selectedKeys.size === 0;
  restoreSelBtn.textContent = en ? "Restore Selected Dynamic" : "选中恢复动态";
  restoreSelBtn.addEventListener("click", async () => {
    const st = await runBusy(
      () => invoke("clear_static", { ledIndices: Array.from(lightUi.selectedKeys) }),
      en ? "Selected restored to dynamic" : "已清除选中键静态覆盖"
    );
    if (st) setStatus(st);
  });

  const clearAllBtn = document.createElement("button");
  clearAllBtn.type = "button";
  clearAllBtn.className = "btn sm danger";
  clearAllBtn.disabled = busy;
  clearAllBtn.textContent = en ? "Clear All Static" : "全部恢复动态";
  clearAllBtn.addEventListener("click", async () => {
    const st = await runBusy(
      () => invoke("clear_static", { ledIndices: null }),
      en ? "All restored to dynamic" : "已清除全部静态覆盖"
    );
    if (st) setStatus(st);
  });

  const saveLayoutBtn = document.createElement("button");
  saveLayoutBtn.type = "button";
  saveLayoutBtn.className = "btn sm";
  saveLayoutBtn.disabled = busy;
  saveLayoutBtn.textContent = en ? "Save Layout" : "保存配色";
  saveLayoutBtn.addEventListener("click", async () => {
    const st = state.status;
    if (!st) return;
    const ledMap = {};
    for (let i = 0; i < (st.static_flags?.length || 0); i++) {
      if (st.static_flags[i] !== 0 && st.key_colors?.[i]) ledMap[i] = st.key_colors[i];
    }
    if (!Object.keys(ledMap).length) return;
    const name = await openInputModal({
      title: tr(state.lang, "promptPresetTitle"),
      desc: tr(state.lang, "promptPresetDesc"),
    });
    if (!name?.trim()) return;
    const next = await runBusy(
      () => invoke("save_preset", { preset: { type: "per_key", name: name.trim(), led_map: ledMap } }),
      tr(state.lang, "presetSaved")
    );
    if (next) state.presets = next;
  });

  paintGrp.append(picker, paintSelBtn, restoreSelBtn, clearAllBtn, saveLayoutBtn);
  toolbar.append(selGrp, paintGrp);

  const kbShell = document.createElement("div");
  kbShell.className = "keyboard-shell";
  renderKeyboard(kbShell, state.layout, {
    mode: "lighting",
    lang: state.lang,
    status: state.status,
    selectedKeys: lightUi.selectedKeys,
    dragSelect: true,
    onSelectKey: (k, add) => {
      if (add) lightUi.selectedKeys.add(k.lightIndex);
      else lightUi.selectedKeys.delete(k.lightIndex);
      paintSelBtn.disabled = state.busy || lightUi.selectedKeys.size === 0;
      restoreSelBtn.disabled = state.busy || lightUi.selectedKeys.size === 0;
      paintSelBtn.textContent = `${en ? "Paint Selected" : "涂色选中"} (${lightUi.selectedKeys.size})`;
    },
  });

  const note = document.createElement("div");
  note.className = "note-box";
  note.textContent = en
    ? "Click or drag across keys to select; green dot = static override, gray dot = dynamic effect."
    : "按住鼠标左键滑动可快速框选多个键帽；右上角绿点代表「静态常亮」，灰点代表「跟随动态灯效」。";

  card.append(toolbar, kbShell, note);
  return card;
}

function buildDynamicPane(en, busy, host) {
  const wrap = document.createElement("div");
  wrap.className = "grid-2";

  const left = document.createElement("div");
  left.className = "card stack";
  const byCat = new Map();
  for (const eff of state.layout?.effects || []) {
    const cat = en ? eff.categoryEn : eff.category;
    if (!byCat.has(cat)) byCat.set(cat, []);
    byCat.get(cat).push(eff);
  }
  for (const [cat, items] of byCat.entries()) {
    const title = document.createElement("div");
    title.className = "card-title";
    title.textContent = cat;
    const grid = document.createElement("div");
    grid.className = "effect-grid";
    for (const eff of items) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `effect-btn ${lightUi.dynMode === eff.id ? "active" : ""}`;
      b.innerHTML = `<span class="e-name"></span><span class="e-desc"></span>`;
      b.children[0].textContent = `#${eff.id} ${en ? eff.nameEn : eff.name}`;
      b.children[1].textContent = en ? eff.descriptionEn : eff.description;
      b.addEventListener("click", () => {
        lightUi.dynMode = eff.id;
        renderLighting(host);
      });
      grid.appendChild(b);
    }
    left.append(title, grid);
  }

  const right = document.createElement("div");
  right.className = "card stack";
  right.innerHTML = `<div class="card-title"><span>${en ? "Effect Parameters" : "灯效参数调节"}</span></div>`;

  const modeRow = document.createElement("div");
  modeRow.className = "row";
  const sBtn = document.createElement("button");
  sBtn.type = "button";
  sBtn.className = `btn sm ${lightUi.dynColorMode === 0 ? "active" : ""}`;
  sBtn.textContent = en ? "Single Color" : "单色模式";
  sBtn.addEventListener("click", () => {
    lightUi.dynColorMode = 0;
    renderLighting(host);
  });
  const rBtn = document.createElement("button");
  rBtn.type = "button";
  rBtn.className = `btn sm ${lightUi.dynColorMode === 1 ? "active" : ""}`;
  rBtn.textContent = en ? "Rainbow" : "七彩模式";
  rBtn.addEventListener("click", () => {
    lightUi.dynColorMode = 1;
    renderLighting(host);
  });
  const picker = document.createElement("input");
  picker.type = "color";
  picker.value = lightUi.dynHex;
  picker.addEventListener("input", () => {
    lightUi.dynHex = picker.value;
    lightUi.dynColorMode = 0;
  });
  modeRow.append(sBtn, rBtn, picker);

  const briRow = document.createElement("div");
  briRow.className = "slider-row";
  briRow.innerHTML = `<span>${en ? "Brightness" : "亮度"}</span><input type="range" min="0" max="100" value="${lightUi.dynBri}" /><span class="slider-val">${lightUi.dynBri}%</span>`;
  briRow.children[1].addEventListener("input", (e) => {
    lightUi.dynBri = Number(e.target.value);
    briRow.children[2].textContent = `${lightUi.dynBri}%`;
  });

  const spdRow = document.createElement("div");
  spdRow.className = "slider-row";
  spdRow.innerHTML = `<span>${en ? "Speed" : "速度"}</span><input type="range" min="0" max="100" value="${lightUi.dynSpeed}" /><span class="slider-val">${lightUi.dynSpeed}%</span>`;
  spdRow.children[1].addEventListener("input", (e) => {
    lightUi.dynSpeed = Number(e.target.value);
    spdRow.children[2].textContent = `${lightUi.dynSpeed}%`;
  });

  const dirRow = document.createElement("div");
  dirRow.className = "row";
  const d0 = document.createElement("button");
  d0.type = "button";
  d0.className = `btn sm ${lightUi.dynDir === 0 ? "active" : ""}`;
  d0.textContent = en ? "Left" : "方向: 向左";
  d0.addEventListener("click", () => {
    lightUi.dynDir = 0;
    renderLighting(host);
  });
  const d1 = document.createElement("button");
  d1.type = "button";
  d1.className = `btn sm ${lightUi.dynDir === 1 ? "active" : ""}`;
  d1.textContent = en ? "Right" : "方向: 向右";
  d1.addEventListener("click", () => {
    lightUi.dynDir = 1;
    renderLighting(host);
  });
  dirRow.append(d0, d1);

  const chkLabel = document.createElement("label");
  chkLabel.className = "row muted-small";
  const chk = document.createElement("input");
  chk.type = "checkbox";
  chk.checked = lightUi.dynClearStatic;
  chk.addEventListener("change", () => {
    lightUi.dynClearStatic = chk.checked;
  });
  chkLabel.append(chk, document.createTextNode(en ? "Auto clear static override (Recommended)" : "应用时清除逐键静态覆盖 (推荐)"));

  const applyBtn = document.createElement("button");
  applyBtn.type = "button";
  applyBtn.className = "btn primary lg";
  applyBtn.disabled = busy;
  applyBtn.textContent = en ? "Apply Dynamic Effect" : "应用动态灯效";
  applyBtn.addEventListener("click", async () => {
    const st = await runBusy(
      () =>
        invoke("set_dynamic_effect", {
          patch: {
            mode: lightUi.dynMode,
            enabled: true,
            hex_color: lightUi.dynColorMode === 0 ? lightUi.dynHex : null,
            brightness_pct: lightUi.dynBri,
            speed_pct: lightUi.dynSpeed,
            direction: lightUi.dynDir,
            color_mode: lightUi.dynColorMode,
            clear_static: lightUi.dynClearStatic,
          },
        }),
      en ? `Dynamic #${lightUi.dynMode} applied` : `已应用动态灯效 #${lightUi.dynMode}`
    );
    if (st) setStatus(st);
  });

  right.append(modeRow, briRow, spdRow, dirRow, chkLabel, applyBtn);
  wrap.append(left, right);
  return wrap;
}

function buildMatrixPane(en, busy, host) {
  const card = document.createElement("div");
  card.className = "card stack";
  const mx = state.matrix;

  if (!mx || !mx.supported) {
    const box = document.createElement("div");
    box.className = "warn-box";
    box.textContent = en
      ? `Optional 7×7 LED Matrix module not detected on this keyboard (Param 131 = ${mx?.moduleType ?? 0}). This section activates automatically when a 7×7 matrix module is attached.`
      : `当前键盘未检测到 7×7 点阵灯板扩展模块（硬件参数 131 = ${mx?.moduleType ?? 0}）。若安装了点阵灯板模块，此页签将自动开放 49 颗逐像素涂色与 11 种点阵动画控制。`;
    card.appendChild(box);
    return card;
  }

  const row = document.createElement("div");
  row.className = "grid-2";

  const gridWrap = document.createElement("div");
  gridWrap.className = "stack";
  const grid = document.createElement("div");
  grid.className = "matrix-grid";
  for (let i = 0; i < 49; i++) {
    const cell = document.createElement("button");
    cell.type = "button";
    cell.className = `matrix-cell ${lightUi.selectedMatrix.has(i) ? "selected" : ""}`;
    cell.style.background = mx.colors?.[i] || "#1a202d";
    cell.addEventListener("click", () => {
      if (lightUi.selectedMatrix.has(i)) lightUi.selectedMatrix.delete(i);
      else lightUi.selectedMatrix.add(i);
      renderLighting(host);
    });
    grid.appendChild(cell);
  }
  gridWrap.append(grid);

  const controls = document.createElement("div");
  controls.className = "stack";
  const effGrid = document.createElement("div");
  effGrid.className = "effect-grid";
  for (const ef of state.layout?.matrixEffects || []) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `effect-btn ${lightUi.matrixMode === ef.id ? "active" : ""}`;
    b.innerHTML = `<span class="e-name"></span><span class="e-desc"></span>`;
    b.children[0].textContent = `#${ef.id} ${en ? ef.nameEn : ef.name}`;
    b.children[1].textContent = en ? ef.descriptionEn : ef.description;
    b.addEventListener("click", async () => {
      lightUi.matrixMode = ef.id;
      const res = await runBusy(() =>
        invoke("set_matrix_effect", { patch: { mode: ef.id, enabled: true, clear_static: true } })
      );
      if (res) state.matrix = res;
    });
    effGrid.appendChild(b);
  }

  const actRow = document.createElement("div");
  actRow.className = "row";
  const p = document.createElement("input");
  p.type = "color";
  p.value = lightUi.matrixHex;
  p.addEventListener("input", () => { lightUi.matrixHex = p.value; });
  const solidBtn = document.createElement("button");
  solidBtn.type = "button";
  solidBtn.className = "btn sm primary";
  solidBtn.disabled = busy;
  solidBtn.textContent = en ? "Fill 7×7 Solid" : "全点阵纯色";
  solidBtn.addEventListener("click", async () => {
    const res = await runBusy(() => invoke("set_matrix_solid", { hex: lightUi.matrixHex, brightnessPct: null }));
    if (res) state.matrix = res;
  });
  const paintBtn = document.createElement("button");
  paintBtn.type = "button";
  paintBtn.className = "btn sm";
  paintBtn.disabled = busy || lightUi.selectedMatrix.size === 0;
  paintBtn.textContent = `${en ? "Paint Cells" : "涂色像素"} (${lightUi.selectedMatrix.size})`;
  paintBtn.addEventListener("click", async () => {
    const colors = {};
    for (const idx of lightUi.selectedMatrix) colors[idx] = lightUi.matrixHex;
    const res = await runBusy(() => invoke("set_matrix_per_key", { colors, clearOthers: false }));
    if (res) state.matrix = res;
  });
  actRow.append(p, solidBtn, paintBtn);
  controls.append(effGrid, actRow);
  row.append(gridWrap, controls);
  card.appendChild(row);
  return card;
}
