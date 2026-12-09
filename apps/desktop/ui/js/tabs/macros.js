import {
  browserCodeToHid,
  invoke,
  isReservedKey,
  keycodeLabel,
  openConfirmModal,
  runBusy,
  state,
} from "../state.js";

const macroUi = {
  selectedMacro: 0,
  enabled: true,
  draftActions: [],
  loadedForMacro: -1,
  recording: false,
  lastTs: 0,
  addKeycode: 4,
  bindLayer: 0,
  bindKeyIndex: 31, // Q
  bindStopType: 0,
  bindRepeat: 1,
};

let recKeyDown = null;
let recKeyUp = null;

function stopRecorder() {
  macroUi.recording = false;
  if (recKeyDown) window.removeEventListener("keydown", recKeyDown, true);
  if (recKeyUp) window.removeEventListener("keyup", recKeyUp, true);
  recKeyDown = null;
  recKeyUp = null;
}

function isMacroAllowedCode(code) {
  return (
    (code >= -8 && code <= -1) ||
    (code >= 4 && code <= 49) ||
    (code >= 51 && code <= 99) ||
    code === 101 ||
    (code >= 104 && code <= 115) ||
    code === 118 ||
    (code >= 251 && code <= 255)
  );
}

function unclosedPresses(actions) {
  const down = [];
  for (const a of actions) {
    if (a.state === 1) {
      if (!down.includes(a.keycode)) down.push(a.keycode);
    } else if (a.state === 0) {
      const idx = down.indexOf(a.keycode);
      if (idx >= 0) down.splice(idx, 1);
    }
  }
  return down;
}

export function renderMacros(container) {
  const en = state.lang === "en";
  const busy = state.busy;
  container.innerHTML = "";
  const wrap = document.createElement("div");
  wrap.className = "stack";

  if (!state.macros) {
    stopRecorder();
    const loadCard = document.createElement("div");
    loadCard.className = "card row-between";
    loadCard.innerHTML = `<span class="muted-small">${en ? "Macros & trigger bindings not loaded yet." : "尚未读取 20 组全局宏与 40 个触发绑定槽位。"}</span>`;
    const loadBtn = document.createElement("button");
    loadBtn.type = "button";
    loadBtn.className = "btn sm primary";
    loadBtn.textContent = en ? "Load Macros" : "读取宏列表与绑定";
    loadBtn.disabled = busy;
    loadBtn.addEventListener("click", async () => {
      const m = await runBusy(() => invoke("get_macros"));
      if (m) {
        state.macros = m;
        macroUi.loadedForMacro = -1;
      }
    });
    loadCard.appendChild(loadBtn);
    wrap.appendChild(loadCard);
    container.appendChild(wrap);
    return;
  }

  const entry = state.macros.macros[macroUi.selectedMacro];
  if (macroUi.loadedForMacro !== macroUi.selectedMacro && entry) {
    macroUi.loadedForMacro = macroUi.selectedMacro;
    macroUi.enabled = entry.enabled;
    macroUi.draftActions = entry.actions.map((a) => ({ ...a }));
  }

  const grid = document.createElement("div");
  grid.className = "grid-2";

  // Left Column: 20 Global Macros + Buffer Meter
  const leftCard = document.createElement("div");
  leftCard.className = "card stack";
  leftCard.innerHTML = `<div class="card-title"><span>${en ? "Global Macro Slots (1–20)" : "全局宏槽位 (1–20)"}</span>
    <span class="badge">${en ? "Free" : "剩余"}: ${state.macros.freeBytes} / 6556 B</span></div>`;
  const slotGrid = document.createElement("div");
  slotGrid.className = "grid-2";
  for (const m of state.macros.macros) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `btn sm ${macroUi.selectedMacro === m.index ? "primary" : ""}`;
    const stateTag = m.actionCount > 0 ? `${m.actionCount} steps${m.enabled ? "" : " (Off)"}` : en ? "Empty" : "空闲";
    b.textContent = `${en ? "Macro" : "宏"} ${m.index + 1} · ${stateTag}`;
    b.addEventListener("click", () => {
      stopRecorder();
      macroUi.selectedMacro = m.index;
      macroUi.loadedForMacro = -1;
      renderMacros(container);
    });
    slotGrid.appendChild(b);
  }
  leftCard.appendChild(slotGrid);

  // Right Column: Recorder + Step Editor + Save
  const rightCard = document.createElement("div");
  rightCard.className = "card stack";
  const rHead = document.createElement("div");
  rHead.className = "row-between";
  rHead.innerHTML = `<strong>${en ? "Editing Macro" : "正在编辑"} #${macroUi.selectedMacro + 1}</strong>`;

  const recBtn = document.createElement("button");
  recBtn.type = "button";
  recBtn.className = `btn sm ${macroUi.recording ? "danger" : "primary"}`;
  recBtn.textContent = macroUi.recording ? (en ? "⏹ Stop Recording" : "⏹ 停止录制") : en ? "⏺ Record Keystrokes" : "⏺ 录制键盘按键";
  recBtn.addEventListener("click", () => {
    if (macroUi.recording) {
      stopRecorder();
      renderMacros(container);
    } else {
      macroUi.recording = true;
      macroUi.lastTs = performance.now();
      recKeyDown = (e) => {
        if (state.activeTab !== "macros") { stopRecorder(); return; }
        if (e.repeat) return;
        const hid = browserCodeToHid(e.code);
        if (hid === null) return;
        e.preventDefault();
        const now = performance.now();
        const delay = Math.max(5, Math.min(5000, Math.round(now - macroUi.lastTs)));
        macroUi.lastTs = now;
        if (!unclosedPresses(macroUi.draftActions).includes(hid)) {
          macroUi.draftActions.push({ keycode: hid, state: 1, delayMs: delay });
        }
        renderMacros(container);
      };
      recKeyUp = (e) => {
        if (state.activeTab !== "macros") { stopRecorder(); return; }
        const hid = browserCodeToHid(e.code);
        if (hid === null) return;
        e.preventDefault();
        const now = performance.now();
        const delay = Math.max(5, Math.min(5000, Math.round(now - macroUi.lastTs)));
        macroUi.lastTs = now;
        if (unclosedPresses(macroUi.draftActions).includes(hid)) {
          macroUi.draftActions.push({ keycode: hid, state: 0, delayMs: delay });
        }
        renderMacros(container);
      };
      window.addEventListener("keydown", recKeyDown, true);
      window.addEventListener("keyup", recKeyUp, true);
      renderMacros(container);
    }
  });
  rHead.appendChild(recBtn);
  rightCard.appendChild(rHead);

  // Manual step insertion row
  const insertRow = document.createElement("div");
  insertRow.className = "row";
  const kcSel = document.createElement("select");
  kcSel.className = "select-input";
  for (const kc of (state.layout?.keycodes || []).filter((k) => isMacroAllowedCode(k.code))) {
    const opt = document.createElement("option");
    opt.value = kc.code;
    opt.textContent = en ? kc.labelEn : kc.label;
    opt.selected = macroUi.addKeycode === kc.code;
    kcSel.appendChild(opt);
  }
  kcSel.addEventListener("change", () => {
    macroUi.addKeycode = Number(kcSel.value);
  });
  const addPairBtn = document.createElement("button");
  addPairBtn.type = "button";
  addPairBtn.className = "btn sm";
  addPairBtn.textContent = en ? "+ Add Tap (Down+Up)" : "+ 插入一次按键 (按下+抬起)";
  addPairBtn.addEventListener("click", () => {
    macroUi.draftActions.push({ keycode: macroUi.addKeycode, state: 1, delayMs: 25 });
    macroUi.draftActions.push({ keycode: macroUi.addKeycode, state: 0, delayMs: 25 });
    renderMacros(container);
  });
  const clrStepsBtn = document.createElement("button");
  clrStepsBtn.type = "button";
  clrStepsBtn.className = "btn sm danger";
  clrStepsBtn.textContent = en ? "Clear" : "清空列表";
  clrStepsBtn.addEventListener("click", () => {
    macroUi.draftActions = [];
    renderMacros(container);
  });
  insertRow.append(kcSel, addPairBtn, clrStepsBtn);
  rightCard.appendChild(insertRow);

  // Actions Table
  const tblWrap = document.createElement("div");
  tblWrap.style.maxHeight = "230px";
  tblWrap.style.overflowY = "auto";
  const tbl = document.createElement("table");
  tbl.className = "table-list";
  tbl.innerHTML = `<thead><tr><th>#</th><th>${en ? "Key" : "键名"}</th><th>${en ? "Event" : "动作"}</th><th>${en ? "Delay (ms)" : "延迟 (ms)"}</th><th></th></tr></thead><tbody></tbody>`;
  const tbody = tbl.querySelector("tbody");
  macroUi.draftActions.forEach((act, idx) => {
    const trEl = document.createElement("tr");
    trEl.innerHTML = `<td>${idx + 1}</td><td></td><td></td><td></td><td></td>`;
    trEl.children[1].textContent = keycodeLabel(act.keycode, state.lang);
    trEl.children[2].textContent = act.state === 1 ? (en ? "↓ Down" : "↓ 按下") : (en ? "↑ Up" : "↑ 释放");
    const delayIn = document.createElement("input");
    delayIn.type = "number";
    delayIn.className = "num-input";
    delayIn.style.width = "74px";
    delayIn.min = 0;
    delayIn.max = 65535;
    delayIn.value = act.delayMs;
    delayIn.addEventListener("change", () => {
      act.delayMs = Math.max(0, Math.min(65535, Number(delayIn.value) || 0));
    });
    const delB = document.createElement("button");
    delB.type = "button";
    delB.className = "btn sm danger";
    delB.textContent = "×";
    delB.addEventListener("click", () => {
      macroUi.draftActions.splice(idx, 1);
      renderMacros(container);
    });
    trEl.children[3].appendChild(delayIn);
    trEl.children[4].appendChild(delB);
    tbody.appendChild(trEl);
  });
  tblWrap.appendChild(tbl);
  rightCard.appendChild(tblWrap);

  const dangling = unclosedPresses(macroUi.draftActions);
  if (dangling.length > 0) {
    const fixRow = document.createElement("div");
    fixRow.className = "warn-box row-between";
    fixRow.innerHTML = `<span>${en ? "Missing key-up for:" : "检测到未配对释放的按键:"} ${dangling.map((c) => keycodeLabel(c, state.lang)).join(", ")}</span>`;
    const fixBtn = document.createElement("button");
    fixBtn.type = "button";
    fixBtn.className = "btn sm";
    fixBtn.textContent = en ? "Auto-Add Releases" : "自动补全释放";
    fixBtn.addEventListener("click", () => {
      for (const c of [...dangling].reverse()) {
        macroUi.draftActions.push({ keycode: c, state: 0, delayMs: 20 });
      }
      renderMacros(container);
    });
    fixRow.appendChild(fixBtn);
    rightCard.appendChild(fixRow);
  }

  const saveRow = document.createElement("div");
  saveRow.className = "row-between";
  const enLbl = document.createElement("label");
  enLbl.className = "row muted-small";
  const enChk = document.createElement("input");
  enChk.type = "checkbox";
  enChk.checked = macroUi.enabled;
  enChk.addEventListener("change", () => { macroUi.enabled = enChk.checked; });
  enLbl.append(enChk, document.createTextNode(en ? "Macro Enabled" : "启用该宏"));

  const saveBtn = document.createElement("button");
  saveBtn.type = "button";
  saveBtn.className = "btn sm primary";
  saveBtn.disabled = busy || macroUi.draftActions.length === 0 || dangling.length > 0;
  saveBtn.textContent = en ? `Save Macro #${macroUi.selectedMacro + 1}` : `保存宏 #${macroUi.selectedMacro + 1} 到键盘`;
  saveBtn.addEventListener("click", async () => {
    stopRecorder();
    const res = await runBusy(
      () =>
        invoke("save_macro", {
          macroIndex: macroUi.selectedMacro,
          enabled: macroUi.enabled,
          actions: macroUi.draftActions,
        }),
      en ? `Macro #${macroUi.selectedMacro + 1} saved` : `宏 #${macroUi.selectedMacro + 1} 已保存`
    );
    if (res) state.macros = res;
  });
  saveRow.append(enLbl, saveBtn);
  rightCard.appendChild(saveRow);

  grid.append(leftCard, rightCard);
  wrap.appendChild(grid);

  // Trigger Bindings Section (40 Slots)
  const bindCard = document.createElement("div");
  bindCard.className = "card stack";
  bindCard.innerHTML = `<div class="card-title"><span>${en ? "Macro Trigger Bindings (40 Slots)" : "按键触发宏绑定 (最多 40 组)"}</span></div>`;

  const bindForm = document.createElement("div");
  bindForm.className = "row";

  const lSel = document.createElement("select");
  lSel.className = "select-input";
  for (let l = 0; l < 6; l++) {
    const opt = document.createElement("option");
    opt.value = l;
    opt.textContent = `${en ? "Layer" : "层"} ${l}`;
    opt.selected = macroUi.bindLayer === l;
    lSel.appendChild(opt);
  }
  lSel.addEventListener("change", () => { macroUi.bindLayer = Number(lSel.value); renderMacros(container); });

  const kSel = document.createElement("select");
  kSel.className = "select-input";
  for (const k of state.layout?.keys || []) {
    if (isReservedKey(macroUi.bindLayer, k.keyIndex)) continue;
    const opt = document.createElement("option");
    opt.value = k.keyIndex;
    opt.textContent = `${k.name} (#${k.keyIndex})`;
    opt.selected = macroUi.bindKeyIndex === k.keyIndex;
    kSel.appendChild(opt);
  }
  kSel.addEventListener("change", () => { macroUi.bindKeyIndex = Number(kSel.value); });

  const sSel = document.createElement("select");
  sSel.className = "select-input";
  const stopNames = en
    ? ["Run Once", "Stop on Next Release", "Stop on Next Press", "Hold to Loop", "Fixed Repeat Count"]
    : ["单次执行", "再次释放停止", "再次按下停止", "按住循环释放停", "指定重复次数"];
  stopNames.forEach((lbl, idx) => {
    const opt = document.createElement("option");
    opt.value = idx;
    opt.textContent = lbl;
    opt.selected = macroUi.bindStopType === idx;
    sSel.appendChild(opt);
  });
  sSel.addEventListener("change", () => { macroUi.bindStopType = Number(sSel.value); renderMacros(container); });

  const repIn = document.createElement("input");
  repIn.type = "number";
  repIn.className = "num-input";
  repIn.min = 1;
  repIn.max = 9999;
  repIn.style.width = "82px";
  repIn.value = macroUi.bindRepeat;
  repIn.classList.toggle("hidden", macroUi.bindStopType !== 4);
  repIn.addEventListener("change", () => { macroUi.bindRepeat = Math.max(1, Number(repIn.value) || 1); });

  const bindBtn = document.createElement("button");
  bindBtn.type = "button";
  bindBtn.className = "btn sm primary";
  bindBtn.disabled = busy || !entry || entry.actionCount === 0;
  bindBtn.textContent = en ? `Bind Macro #${macroUi.selectedMacro + 1} to Key` : `绑定宏 #${macroUi.selectedMacro + 1} 到此键`;
  bindBtn.addEventListener("click", async () => {
    const usedSlots = new Set(state.macros.bindings.map((b) => b.slot));
    let freeSlot = -1;
    for (let s = 0; s < 40; s++) {
      if (!usedSlots.has(s)) { freeSlot = s; break; }
    }
    if (freeSlot < 0) return;
    const res = await runBusy(
      () =>
        invoke("bind_macro", {
          binding: {
            slot: freeSlot,
            keyIndex: macroUi.bindKeyIndex,
            layer: macroUi.bindLayer,
            stopType: macroUi.bindStopType,
            macroIndex: macroUi.selectedMacro,
            repeatCount: macroUi.bindRepeat,
          },
        }),
      en ? `Macro bound on Slot #${freeSlot}` : `宏绑定成功 (槽位 #${freeSlot})`
    );
    if (res) {
      state.macros = res;
      state.keymaps = null;
    }
  });
  bindForm.append(lSel, kSel, sSel, repIn, bindBtn);
  bindCard.appendChild(bindForm);

  // Active Bindings Table
  if (state.macros.bindings.length > 0) {
    const bt = document.createElement("table");
    bt.className = "table-list";
    bt.innerHTML = `<thead><tr><th>Slot</th><th>${en ? "Layer" : "层"}</th><th>${en ? "Key" : "按键"}</th><th>${en ? "Macro" : "宏"}</th><th>${en ? "Mode" : "触发方式"}</th><th></th></tr></thead><tbody></tbody>`;
    const bbody = bt.querySelector("tbody");
    for (const b of state.macros.bindings) {
      const kName = state.layout?.keys?.find((k) => k.keyIndex === b.keyIndex)?.name || `#${b.keyIndex}`;
      const trEl = document.createElement("tr");
      trEl.innerHTML = `<td>#${b.slot}</td><td>L${b.layer}</td><td></td><td>#${b.macroIndex + 1}</td><td>${stopNames[b.stopType] || b.stopType}</td><td></td>`;
      trEl.children[2].textContent = `${kName} (#${b.keyIndex})`;
      const unbBtn = document.createElement("button");
      unbBtn.type = "button";
      unbBtn.className = "btn sm danger";
      unbBtn.disabled = busy;
      unbBtn.textContent = en ? "Unbind" : "解绑";
      unbBtn.addEventListener("click", async () => {
        const ok = await openConfirmModal({
          title: en ? `Unbind Slot #${b.slot}?` : `确认解除绑定 #${b.slot}？`,
          body: `${kName} (L${b.layer}) -> Macro #${b.macroIndex + 1}`,
        });
        if (!ok) return;
        const res = await runBusy(
          () => invoke("unbind_macro", { slot: b.slot, restoreKeycode: null }),
          en ? "Macro unbound & key restored" : "已解除宏绑定并恢复原键"
        );
        if (res) {
          state.macros = res;
          state.keymaps = null;
        }
      });
      trEl.children[5].appendChild(unbBtn);
      bbody.appendChild(trEl);
    }
    bindCard.appendChild(bt);
  }

  wrap.appendChild(bindCard);
  container.appendChild(wrap);
}
