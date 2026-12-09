import {
  invoke,
  isReservedKey,
  keycodeLabel,
  openConfirmModal,
  runBusy,
  state,
} from "../state.js";
import { renderKeyboard } from "../keyboard.js";

const kmUi = {
  layer: 0,
  selectedKey: 45, // Caps by default
  group: "ALL",
  search: "",
};

export function renderKeymap(container) {
  const en = state.lang === "en";
  const busy = state.busy;
  container.innerHTML = "";

  const wrap = document.createElement("div");
  wrap.className = "stack";

  if (!state.keymaps) {
    const loadCard = document.createElement("div");
    loadCard.className = "card row-between";
    loadCard.innerHTML = `<span class="muted-small">${en ? "Keymaps not loaded yet." : "尚未读取设备键位映射，点击右侧加载全部 6 层数据。"}</span>`;
    const loadBtn = document.createElement("button");
    loadBtn.type = "button";
    loadBtn.className = "btn sm primary";
    loadBtn.textContent = en ? "Read Keymaps" : "读取 6 层键位";
    loadBtn.disabled = busy;
    loadBtn.addEventListener("click", async () => {
      const km = await runBusy(() => invoke("get_keymaps"));
      if (km) state.keymaps = km;
    });
    loadCard.appendChild(loadBtn);
    wrap.appendChild(loadCard);
    container.appendChild(wrap);
    return;
  }

  const codes = state.keymaps.layers?.[kmUi.layer] || [];

  // Layer Switcher + Reset Layer
  const topCard = document.createElement("div");
  topCard.className = "card row-between";
  const layerRow = document.createElement("div");
  layerRow.className = "row";
  const layerNames = en
    ? ["Layer 0 (Base)", "Layer 1 (Fn1)", "Layer 2 (Fn2)", "Layer 3 (Fn3)", "Layer 4 (Fn4)", "Layer 5 (Fn5)"]
    : ["第 0 层 (标准)", "第 1 层 (Fn1)", "第 2 层 (Fn2)", "第 3 层 (Fn3)", "第 4 层 (Fn4)", "第 5 层 (Fn5)"];
  layerNames.forEach((name, idx) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `btn sm ${kmUi.layer === idx ? "primary" : ""}`;
    b.textContent = name;
    b.addEventListener("click", () => {
      kmUi.layer = idx;
      if (isReservedKey(idx, kmUi.selectedKey)) {
        kmUi.selectedKey = 31; // fallback Q
      }
      renderKeymap(container);
    });
    layerRow.appendChild(b);
  });

  const resetBtn = document.createElement("button");
  resetBtn.type = "button";
  resetBtn.className = "btn sm danger";
  resetBtn.disabled = busy;
  resetBtn.textContent = en ? `Reset Layer ${kmUi.layer}` : `重置第 ${kmUi.layer} 层为默认`;
  resetBtn.addEventListener("click", async () => {
    const ok = await openConfirmModal({
      title: en ? "Reset Keymap Layer?" : "确认重置当前层？",
      body: en
        ? `Layer ${kmUi.layer} editable keys will be restored to firmware defaults (reserved keys untouched).`
        : `将把第 ${kmUi.layer} 层所有可编辑键位恢复为默认键值（固件保留按键自动跳过）。`,
    });
    if (!ok) return;
    const km = await runBusy(
      () => invoke("reset_keymap_layer", { layer: kmUi.layer }),
      en ? `Layer ${kmUi.layer} reset` : `已重置第 ${kmUi.layer} 层`
    );
    if (km) state.keymaps = km;
  });
  topCard.append(layerRow, resetBtn);
  wrap.appendChild(topCard);

  // Interactive Keyboard + Knob Actions
  const kbCard = document.createElement("div");
  kbCard.className = "card stack";
  const kbShell = document.createElement("div");
  kbShell.className = "keyboard-shell";
  renderKeyboard(kbShell, state.layout, {
    mode: "keymap",
    lang: state.lang,
    layer: kmUi.layer,
    keyCodes: codes,
    advRecords: state.advanced?.records || [],
    macroBindings: state.macros?.bindings || [],
    selectedKeys: new Set([kmUi.selectedKey]),
    onSelectKey: (k) => {
      kmUi.selectedKey = k.keyIndex;
      renderKeymap(container);
    },
  });

  const knobBar = document.createElement("div");
  knobBar.className = "row-between";
  const knobBtns = document.createElement("div");
  knobBtns.className = "row";
  const knobLbl = document.createElement("span");
  knobLbl.className = "muted-small";
  knobLbl.textContent = en ? "Rotary Knob:" : "多功能旋钮 (81–83):";
  knobBtns.appendChild(knobLbl);
  for (const knob of state.layout?.knobActions || []) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `btn sm ${kmUi.selectedKey === knob.keyIndex ? "primary" : ""}`;
    b.textContent = `${en ? knob.nameEn : knob.name}: ${keycodeLabel(codes[knob.keyIndex], state.lang)}`;
    b.addEventListener("click", () => {
      kmUi.selectedKey = knob.keyIndex;
      renderKeymap(container);
    });
    knobBtns.appendChild(b);
  }
  const selInfo = document.createElement("span");
  selInfo.className = "badge accent";
  const selDef = state.layout?.keys?.find((k) => k.keyIndex === kmUi.selectedKey) ||
    state.layout?.knobActions?.find((k) => k.keyIndex === kmUi.selectedKey);
  const selName = selDef ? (en && selDef.nameEn ? selDef.nameEn : selDef.name) : `#${kmUi.selectedKey}`;
  selInfo.textContent = `${selName} (#${kmUi.selectedKey}) → ${keycodeLabel(codes[kmUi.selectedKey], state.lang)} (${codes[kmUi.selectedKey]})`;
  knobBar.append(knobBtns, selInfo);

  kbCard.append(kbShell, knobBar);
  wrap.appendChild(kbCard);

  // Keycode Picker Palette
  const palCard = document.createElement("div");
  palCard.className = "card stack";

  const palHead = document.createElement("div");
  palHead.className = "row-between";
  const grpTabs = document.createElement("div");
  grpTabs.className = "row";
  const allGroups = ["ALL", ...new Set((state.layout?.keycodes || []).map((k) => (en ? k.groupEn : k.group)))];
  for (const grp of allGroups) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `btn sm ${kmUi.group === grp ? "active" : ""}`;
    b.textContent = grp === "ALL" ? (en ? "All" : "全部") : grp;
    b.addEventListener("click", () => {
      kmUi.group = grp;
      renderKeymap(container);
    });
    grpTabs.appendChild(b);
  }

  const searchIn = document.createElement("input");
  searchIn.type = "search";
  searchIn.className = "text-input";
  searchIn.placeholder = en ? "Filter keycodes..." : "搜索键值...";
  searchIn.value = kmUi.search;
  searchIn.addEventListener("input", () => {
    kmUi.search = searchIn.value.trim().toLowerCase();
    renderKeycodeItems(paletteDiv, en, busy);
  });
  palHead.append(grpTabs, searchIn);

  const paletteDiv = document.createElement("div");
  paletteDiv.className = "keycode-palette";
  renderKeycodeItems(paletteDiv, en, busy);

  palCard.append(palHead, paletteDiv);
  wrap.appendChild(palCard);
  container.appendChild(wrap);
}

function renderKeycodeItems(paletteDiv, en, busy) {
  paletteDiv.innerHTML = "";
  const list = state.layout?.keycodes || [];
  for (const kc of list) {
    const grp = en ? kc.groupEn : kc.group;
    if (kmUi.group !== "ALL" && grp !== kmUi.group) continue;
    const label = en ? kc.labelEn : kc.label;
    if (kmUi.search && !label.toLowerCase().includes(kmUi.search) && !String(kc.code).includes(kmUi.search)) {
      continue;
    }
    const b = document.createElement("button");
    b.type = "button";
    b.className = "btn sm";
    b.disabled = busy || isReservedKey(kmUi.layer, kmUi.selectedKey);
    b.textContent = label;
    b.title = `${label} (${kc.code})`;
    b.addEventListener("click", async () => {
      const km = await runBusy(
        () =>
          invoke("set_keymap_entry", {
            layer: kmUi.layer,
            keyIndex: kmUi.selectedKey,
            keycode: kc.code,
          }),
        `${label} (${kc.code})`
      );
      if (km) state.keymaps = km;
    });
    paletteDiv.appendChild(b);
  }
}
