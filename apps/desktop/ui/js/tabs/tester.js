import {
  browserCodeToHid,
  browserCodeToKeyIndex,
  keycodeLabel,
  state,
} from "../state.js";
import { renderKeyboard } from "../keyboard.js";

const testUi = {
  downKeys: new Set(),
  testedKeys: new Set(),
  totalHits: 0,
  lastEvent: "—",
  history: [],
};

let listening = false;
let hostRef = null;

function ensureListeners() {
  if (listening) return;
  listening = true;

  window.addEventListener("keydown", (e) => {
    if (state.activeTab !== "tester") return;
    if (e.target && (e.target.tagName === "INPUT" || e.target.tagName === "SELECT")) return;
    const kIdx = browserCodeToKeyIndex(e.code);
    const hid = browserCodeToHid(e.code);
    if (kIdx === null && hid === null) return;
    e.preventDefault();
    if (!e.repeat) {
      testUi.totalHits += 1;
      if (kIdx !== null) {
        testUi.downKeys.add(kIdx);
        testUi.testedKeys.add(kIdx);
      }
      const txt = `${e.code} (HID ${hid ?? "?"} / Key #${kIdx ?? "?"})`;
      testUi.lastEvent = txt;
      testUi.history.unshift(`${keycodeLabel(hid ?? 0, state.lang)} · ${txt}`);
      if (testUi.history.length > 18) testUi.history.pop();
      if (hostRef) renderTester(hostRef);
    }
  });

  window.addEventListener("keyup", (e) => {
    if (state.activeTab !== "tester") return;
    const kIdx = browserCodeToKeyIndex(e.code);
    if (kIdx !== null) {
      testUi.downKeys.delete(kIdx);
      if (hostRef) renderTester(hostRef);
    }
  });

  window.addEventListener("blur", () => {
    testUi.downKeys.clear();
    if (state.activeTab === "tester" && hostRef) renderTester(hostRef);
  });
}

export function renderTester(container) {
  hostRef = container;
  ensureListeners();
  const en = state.lang === "en";
  container.innerHTML = "";

  const wrap = document.createElement("div");
  wrap.className = "stack";

  const top = document.createElement("div");
  top.className = "grid-3";

  const mkStat = (lbl, val) => {
    const c = document.createElement("div");
    c.className = "stat-card";
    c.innerHTML = `<div class="stat-label"></div><div class="stat-value"></div>`;
    c.children[0].textContent = lbl;
    c.children[1].textContent = String(val);
    return c;
  };
  top.append(
    mkStat(en ? "Keys Tested (NKRO)" : "已触发键位覆盖率", `${testUi.testedKeys.size} / 81`),
    mkStat(en ? "Currently Held / Hits" : "当前按下 / 总触发次数", `${testUi.downKeys.size} / ${testUi.totalHits}`),
    mkStat(en ? "Last Key Event" : "最近触发按键事件", testUi.lastEvent)
  );
  wrap.appendChild(top);

  const kbCard = document.createElement("div");
  kbCard.className = "card stack";
  const head = document.createElement("div");
  head.className = "row-between";
  head.innerHTML = `<span class="muted-small">${en ? "Press any keys on your keyboard to test responsiveness & rollover (blue = held, green border = tested)." : "直接敲击物理键盘即可测试响应、触发位置与全键无冲（蓝色=当前按住，绿框=已测通过，无硬件写入）。"}</span>`;
  const resetBtn = document.createElement("button");
  resetBtn.type = "button";
  resetBtn.className = "btn sm";
  resetBtn.textContent = en ? "Reset Tester" : "重置记录";
  resetBtn.addEventListener("click", () => {
    testUi.downKeys.clear();
    testUi.testedKeys.clear();
    testUi.totalHits = 0;
    testUi.lastEvent = "—";
    testUi.history = [];
    renderTester(container);
  });
  head.appendChild(resetBtn);

  const kbShell = document.createElement("div");
  kbShell.className = "keyboard-shell";
  renderKeyboard(kbShell, state.layout, {
    mode: "tester",
    lang: state.lang,
    pressedKeys: testUi.downKeys,
    testedKeys: testUi.testedKeys,
  });

  kbCard.append(head, kbShell);
  wrap.appendChild(kbCard);

  const logCard = document.createElement("div");
  logCard.className = "card stack";
  logCard.innerHTML = `<div class="card-title"><span>${en ? "Recent Key Events" : "最近按键历史"}</span></div>`;
  const tags = document.createElement("div");
  tags.className = "row";
  for (const h of testUi.history) {
    const span = document.createElement("span");
    span.className = "badge";
    span.textContent = h;
    tags.appendChild(span);
  }
  logCard.appendChild(tags);
  wrap.appendChild(logCard);

  container.appendChild(wrap);
}
