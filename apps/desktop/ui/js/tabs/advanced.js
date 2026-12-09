import {
  invoke,
  isReservedKey,
  keycodeLabel,
  openConfirmModal,
  runBusy,
  state,
} from "../state.js";
import { renderKeyboard } from "../keyboard.js";

const advUi = {
  mode: 3, // 1=MT, 2=TGL, 3=SOCD, 4=Override
  layer: 0,
  key1: 46, // A
  key2: 48, // D
  pickingField: "key1",
  outputKeycode: 41, // Esc
  holdMs: 200,
  socdMode: 0,
  inputMask: 0,
  outputMask: 0,
};

function isValidAdvOutput(mode, code) {
  const macroAllowed =
    (code >= -8 && code <= -1) ||
    (code >= 4 && code <= 49) ||
    (code >= 51 && code <= 99) ||
    code === 101 ||
    (code >= 104 && code <= 115) ||
    code === 118 ||
    (code >= 251 && code <= 255);
  return macroAllowed || (code >= 201 && code <= 224) || code === 1000 || (mode === 2 && code >= 401 && code <= 405);
}

export function renderAdvanced(container) {
  const en = state.lang === "en";
  const busy = state.busy;
  container.innerHTML = "";
  const wrap = document.createElement("div");
  wrap.className = "stack";

  if (!state.advanced) {
    const loadCard = document.createElement("div");
    loadCard.className = "card row-between";
    loadCard.innerHTML = `<span class="muted-small">${en ? "Advanced key rules not loaded yet." : "尚未读取高级键规则（SOCD / MT / TGL / Override）。"}</span>`;
    const loadBtn = document.createElement("button");
    loadBtn.type = "button";
    loadBtn.className = "btn sm primary";
    loadBtn.textContent = en ? "Load Advanced Rules" : "读取高级键规则";
    loadBtn.disabled = busy;
    loadBtn.addEventListener("click", async () => {
      const adv = await runBusy(() => invoke("get_advanced_keys"));
      if (adv) state.advanced = adv;
    });
    loadCard.appendChild(loadBtn);
    wrap.appendChild(loadCard);
    container.appendChild(wrap);
    return;
  }

  // 1-Click FPS Snap Tap Presets (Major UX Improvement!)
  const snapCard = document.createElement("div");
  snapCard.className = "card row-between";
  const snapInfo = document.createElement("div");
  snapInfo.innerHTML = `<div style="font-weight:700;font-size:14px;">${en ? "⚡ 1-Click FPS Snap Tap (SOCD Last-Input Priority)" : "⚡ 一键 FPS 急停 / Snap Tap (SOCD 后按优先)"}</div>
    <div class="muted-small">${en ? "Auto-allocates a free slot (1–39) on Layer 0 with Last-Input Priority." : "自动分配空闲槽位（1–39），无需繁琐手动选槽，一键畅玩 CS2 / Valorant 急停。"}</div>`;
  const snapBtns = document.createElement("div");
  snapBtns.className = "row";

  const addQuickSocd = (label, k1, k2) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "btn sm primary";
    b.disabled = busy || !(state.advanced?.freeUserSlots?.length);
    b.textContent = label;
    b.addEventListener("click", async () => {
      const freeSlot = state.advanced.freeUserSlots[0];
      const res = await runBusy(
        () =>
          invoke("set_advanced_key", {
            record: {
              slot: freeSlot,
              mode: 3,
              layer: 0,
              key1: k1,
              key2: k2,
              outputKeycode: 0,
              holdMs: 0,
              socdMode: 0,
              inputModifiers: 0,
              outputModifiers: 0,
              readonly: false,
            },
          }),
        `${label} (Slot #${freeSlot})`
      );
      if (res) state.advanced = res;
    });
    snapBtns.appendChild(b);
  };
  addQuickSocd(en ? "⚡ Enable A + D Snap Tap" : "⚡ 开启 A + D 左右急停", 46, 48);
  addQuickSocd(en ? "⚡ Enable W + S Snap Tap" : "⚡ 开启 W + S 前后急停", 32, 47);
  snapCard.append(snapInfo, snapBtns);
  wrap.appendChild(snapCard);

  // Rule Builder + Keyboard Picker
  const builderCard = document.createElement("div");
  builderCard.className = "card stack";

  const modeRow = document.createElement("div");
  modeRow.className = "row-between";
  const modesDiv = document.createElement("div");
  modesDiv.className = "row";
  const modeDefs = [
    [3, "SOCD 双键优先", "SOCD"],
    [1, "MT 长短按", "Mod-Tap (MT)"],
    [2, "TGL 切换开关", "Toggle (TGL)"],
    [4, "Override 修饰替换", "Override"],
  ];
  for (const [m, zh, enL] of modeDefs) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = `btn sm ${advUi.mode === m ? "active" : ""}`;
    b.textContent = en ? enL : zh;
    b.addEventListener("click", () => {
      advUi.mode = m;
      if (m !== 3) advUi.pickingField = "key1";
      renderAdvanced(container);
    });
    modesDiv.appendChild(b);
  }

  const layerSel = document.createElement("select");
  layerSel.className = "select-input";
  for (let l = 0; l < 6; l++) {
    const opt = document.createElement("option");
    opt.value = l;
    opt.textContent = `${en ? "Layer" : "层"} ${l}`;
    opt.selected = advUi.layer === l;
    layerSel.appendChild(opt);
  }
  layerSel.addEventListener("change", () => {
    advUi.layer = Number(layerSel.value);
    renderAdvanced(container);
  });
  modeRow.append(modesDiv, layerSel);

  const kbShell = document.createElement("div");
  kbShell.className = "keyboard-shell";
  const selSet = new Set([advUi.key1]);
  if (advUi.mode === 3) selSet.add(advUi.key2);
  renderKeyboard(kbShell, state.layout, {
    mode: "advanced",
    lang: state.lang,
    layer: advUi.layer,
    advRecords: state.advanced.records || [],
    selectedKeys: selSet,
    onSelectKey: (k) => {
      if (advUi.mode === 3 && advUi.pickingField === "key2") {
        advUi.key2 = k.keyIndex;
      } else {
        advUi.key1 = k.keyIndex;
      }
      renderAdvanced(container);
    },
  });

  // Parameter Controls Row
  const cfgRow = document.createElement("div");
  cfgRow.className = "row";

  const kName = (idx) => state.layout?.keys?.find((k) => k.keyIndex === idx)?.name || `#${idx}`;
  const pick1Btn = document.createElement("button");
  pick1Btn.type = "button";
  pick1Btn.className = `btn sm ${advUi.pickingField === "key1" ? "primary" : ""}`;
  pick1Btn.textContent = `${en ? "Key 1" : "主按键"}: ${kName(advUi.key1)} (#${advUi.key1})`;
  pick1Btn.addEventListener("click", () => {
    advUi.pickingField = "key1";
    renderAdvanced(container);
  });
  cfgRow.appendChild(pick1Btn);

  if (advUi.mode === 3) {
    const pick2Btn = document.createElement("button");
    pick2Btn.type = "button";
    pick2Btn.className = `btn sm ${advUi.pickingField === "key2" ? "primary" : ""}`;
    pick2Btn.textContent = `${en ? "Key 2" : "配对键"}: ${kName(advUi.key2)} (#${advUi.key2})`;
    pick2Btn.addEventListener("click", () => {
      advUi.pickingField = "key2";
      renderAdvanced(container);
    });
    const socdSel = document.createElement("select");
    socdSel.className = "select-input";
    const socdOpts = [
      [0, "后按优先 (Last)", "Last Priority (Snap Tap)"],
      [1, "键 1 优先", "Key 1 Priority"],
      [2, "键 2 优先", "Key 2 Priority"],
      [3, "中立 (同时无效)", "Neutral"],
      [4, "先按优先 (First)", "First Priority"],
    ];
    for (const [val, zh, enT] of socdOpts) {
      const opt = document.createElement("option");
      opt.value = val;
      opt.textContent = en ? enT : zh;
      opt.selected = advUi.socdMode === val;
      socdSel.appendChild(opt);
    }
    socdSel.addEventListener("change", () => {
      advUi.socdMode = Number(socdSel.value);
    });
    cfgRow.append(pick2Btn, socdSel);
  } else {
    const outSel = document.createElement("select");
    outSel.className = "select-input";
    for (const kc of (state.layout?.keycodes || []).filter((k) => isValidAdvOutput(advUi.mode, k.code))) {
      const opt = document.createElement("option");
      opt.value = kc.code;
      opt.textContent = `${en ? kc.labelEn : kc.label} (${kc.code})`;
      opt.selected = advUi.outputKeycode === kc.code;
      outSel.appendChild(opt);
    }
    outSel.addEventListener("change", () => {
      advUi.outputKeycode = Number(outSel.value);
    });
    cfgRow.appendChild(outSel);

    if (advUi.mode === 1 || advUi.mode === 2) {
      const msIn = document.createElement("input");
      msIn.type = "number";
      msIn.className = "num-input";
      msIn.min = 10;
      msIn.max = 2550;
      msIn.step = 10;
      msIn.style.width = "100px";
      msIn.value = advUi.holdMs;
      msIn.addEventListener("change", () => {
        advUi.holdMs = Math.max(10, Math.min(2550, Math.round(Number(msIn.value) / 10) * 10));
        msIn.value = advUi.holdMs;
      });
      const msLbl = document.createElement("span");
      msLbl.className = "muted-small";
      msLbl.textContent = en ? "Hold (ms, step 10):" : "触发时间 (ms, 10步进):";
      cfgRow.append(msLbl, msIn);
    } else if (advUi.mode === 4) {
      const makeMask = (label, cur, onChange) => {
        const box = document.createElement("div");
        box.className = "row";
        const l = document.createElement("span");
        l.className = "muted-small";
        l.textContent = label;
        box.appendChild(l);
        (state.layout?.modifierNames || []).forEach((mName, bit) => {
          const chkL = document.createElement("label");
          chkL.className = "muted-small";
          const cb = document.createElement("input");
          cb.type = "checkbox";
          cb.checked = !!(cur & (1 << bit));
          cb.addEventListener("change", () => {
            onChange(cb.checked ? cur | (1 << bit) : cur & ~(1 << bit));
            renderAdvanced(container);
          });
          chkL.append(cb, document.createTextNode(mName));
          box.appendChild(chkL);
        });
        return box;
      };
      builderCard.append(
        makeMask(en ? "Input Modifiers:" : "触发修饰条件:", advUi.inputMask, (v) => (advUi.inputMask = v)),
        makeMask(en ? "Output Modifiers:" : "输出修饰键:", advUi.outputMask, (v) => (advUi.outputMask = v))
      );
    }
  }

  const writeBtn = document.createElement("button");
  writeBtn.type = "button";
  writeBtn.className = "btn sm primary";
  writeBtn.disabled =
    busy ||
    !(state.advanced?.freeUserSlots?.length) ||
    isReservedKey(advUi.layer, advUi.key1);
  writeBtn.textContent = en ? "Write Rule to Free Slot" : "写入空闲高级槽位";
  writeBtn.addEventListener("click", async () => {
    const slot = state.advanced.freeUserSlots[0];
    const res = await runBusy(
      () =>
        invoke("set_advanced_key", {
          record: {
            slot,
            mode: advUi.mode,
            layer: advUi.layer,
            key1: advUi.key1,
            key2: advUi.mode === 3 ? advUi.key2 : 255,
            outputKeycode: advUi.mode === 3 ? 0 : advUi.outputKeycode,
            holdMs: advUi.mode === 1 || advUi.mode === 2 ? advUi.holdMs : 0,
            socdMode: advUi.mode === 3 ? advUi.socdMode : 0,
            inputModifiers: advUi.mode === 4 ? advUi.inputMask : 0,
            outputModifiers: advUi.mode === 4 ? advUi.outputMask : 0,
            readonly: false,
          },
        }),
      en ? `Rule saved in Slot #${slot}` : `规则已写入高级键槽 #${slot}`
    );
    if (res) state.advanced = res;
  });
  cfgRow.appendChild(writeBtn);

  builderCard.append(modeRow, kbShell, cfgRow);
  wrap.appendChild(builderCard);

  // Active Rules Table
  const tblCard = document.createElement("div");
  tblCard.className = "card stack";
  tblCard.innerHTML = `<div class="card-title"><span>${en ? "Active Hardware Rules" : "当前硬件高级键规则"} (${state.advanced.records.length}/40)</span>
    <span class="muted-small">${en ? "Free user slots" : "剩余用户槽"}: ${state.advanced.freeUserSlots.length}</span></div>`;
  const table = document.createElement("table");
  table.className = "table-list";
  table.innerHTML = `<thead><tr>
    <th>Slot</th><th>${en ? "Type" : "模式"}</th><th>${en ? "Layer" : "层"}</th>
    <th>${en ? "Keys" : "按键"}</th><th>${en ? "Details" : "详情"}</th><th></th>
  </tr></thead><tbody></tbody>`;
  const tbody = table.querySelector("tbody");
  for (const r of state.advanced.records) {
    const trEl = document.createElement("tr");
    const typeName = ["Off", "MT", "TGL", "SOCD", "Override"][r.mode] || "?";
    const keyDesc = r.mode === 3 ? `${kName(r.key1)} + ${kName(r.key2)}` : kName(r.key1);
    let detail = "";
    if (r.mode === 1 || r.mode === 2) detail = `→ ${keycodeLabel(r.outputKeycode, state.lang)} (${r.holdMs}ms)`;
    else if (r.mode === 3) detail = ["Last", "Key1", "Key2", "Neutral", "First"][r.socdMode] || String(r.socdMode);
    else if (r.mode === 4) detail = `→ ${keycodeLabel(r.outputKeycode, state.lang)} (in:${r.inputModifiers}, out:${r.outputModifiers})`;

    trEl.innerHTML = `<td>#${r.slot}</td><td><span class="badge">${typeName}</span></td><td>L${r.layer}</td><td></td><td></td><td></td>`;
    trEl.children[3].textContent = keyDesc;
    trEl.children[4].textContent = detail;
    if (r.readonly || r.slot === 0) {
      const lock = document.createElement("span");
      lock.className = "badge warn";
      lock.textContent = en ? "FW Readonly" : "固件只读";
      trEl.children[5].appendChild(lock);
    } else {
      const del = document.createElement("button");
      del.type = "button";
      del.className = "btn sm danger";
      del.disabled = busy;
      del.textContent = en ? "Delete" : "删除";
      del.addEventListener("click", async () => {
        const ok = await openConfirmModal({
          title: en ? `Delete Slot #${r.slot}?` : `确认删除槽位 #${r.slot}？`,
          body: `${typeName} (${keyDesc})`,
        });
        if (!ok) return;
        const res = await runBusy(
          () => invoke("delete_advanced_key", { slot: r.slot }),
          en ? `Deleted Slot #${r.slot}` : `已删除槽位 #${r.slot}`
        );
        if (res) state.advanced = res;
      });
      trEl.children[5].appendChild(del);
    }
    tbody.appendChild(trEl);
  }
  tblCard.appendChild(table);
  wrap.appendChild(tblCard);
  container.appendChild(wrap);
}
