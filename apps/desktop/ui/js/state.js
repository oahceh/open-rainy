export const state = {
  lang: localStorage.getItem("open_rainy_lang") || "zh",
  activeTab: "dashboard",
  busy: false,
  layout: null,
  overview: null,
  status: null,
  keymaps: null,
  advanced: null,
  macros: null,
  matrix: null,
  presets: [],
  aliases: ["", "", "", ""],
};

const listeners = new Set();

export function subscribe(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

export function notify() {
  for (const fn of listeners) {
    try {
      fn(state);
    } catch (e) {
      console.error("Subscriber error:", e);
    }
  }
}

export function invoke(cmd, args = {}) {
  const core = window.__TAURI__?.core;
  if (!core?.invoke) {
    return Promise.reject(new Error("Tauri IPC unavailable"));
  }
  return core.invoke(cmd, args);
}

export function listenEvent(name, handler) {
  const evt = window.__TAURI__?.event;
  if (evt?.listen) {
    return evt.listen(name, handler);
  }
  return Promise.resolve(() => {});
}

let toastTimer = null;
export function showToast(msg, type = "ok") {
  const el = document.getElementById("toast");
  if (!el) return;
  el.textContent = String(msg);
  el.className = `toast show ${type}`;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    el.className = "toast";
  }, 3400);
}

export async function runBusy(fn, okMessage = null) {
  if (state.busy) return null;
  state.busy = true;
  document.body.style.cursor = "progress";
  notify();
  try {
    const res = await fn();
    if (okMessage) showToast(okMessage, "ok");
    return res;
  } catch (err) {
    showToast(err?.message || String(err), "err");
    return null;
  } finally {
    state.busy = false;
    document.body.style.cursor = "";
    notify();
  }
}

export function setOverview(ov) {
  state.overview = ov;
  if (ov?.lighting) state.status = ov.lighting;
}

export function setStatus(st) {
  state.status = st;
  if (state.overview) {
    state.overview = {
      ...state.overview,
      lighting: st,
      activeProfile: Math.max(0, (st.profile || 1) - 1),
    };
  }
}

export function openInputModal({ title, desc = "", placeholder = "", defaultValue = "" }) {
  return new Promise((resolve) => {
    const backdrop = document.getElementById("inputModal");
    const titleEl = document.getElementById("modalTitle");
    const descEl = document.getElementById("modalDesc");
    const input = document.getElementById("modalInput");
    const okBtn = document.getElementById("modalOk");
    const cancelBtn = document.getElementById("modalCancel");

    titleEl.textContent = title;
    if (desc) {
      descEl.textContent = desc;
      descEl.classList.remove("hidden");
    } else {
      descEl.classList.add("hidden");
    }
    input.value = defaultValue;
    input.placeholder = placeholder;
    backdrop.classList.remove("hidden");
    setTimeout(() => {
      input.focus();
      input.select();
    }, 10);

    const cleanup = () => {
      backdrop.classList.add("hidden");
      okBtn.removeEventListener("click", onOk);
      cancelBtn.removeEventListener("click", onCancel);
      input.removeEventListener("keydown", onKey);
    };
    const onOk = () => {
      const val = input.value;
      cleanup();
      resolve(val);
    };
    const onCancel = () => {
      cleanup();
      resolve(null);
    };
    const onKey = (e) => {
      if (e.key === "Enter") onOk();
      if (e.key === "Escape") onCancel();
    };
    okBtn.addEventListener("click", onOk);
    cancelBtn.addEventListener("click", onCancel);
    input.addEventListener("keydown", onKey);
  });
}

export function openConfirmModal({ title, body }) {
  return new Promise((resolve) => {
    const backdrop = document.getElementById("confirmModal");
    const titleEl = document.getElementById("confirmTitle");
    const bodyEl = document.getElementById("confirmBody");
    const okBtn = document.getElementById("confirmOk");
    const cancelBtn = document.getElementById("confirmCancel");

    titleEl.textContent = title;
    bodyEl.textContent = body;
    backdrop.classList.remove("hidden");

    const cleanup = () => {
      backdrop.classList.add("hidden");
      okBtn.removeEventListener("click", onOk);
      cancelBtn.removeEventListener("click", onCancel);
    };
    const onOk = () => {
      cleanup();
      resolve(true);
    };
    const onCancel = () => {
      cleanup();
      resolve(false);
    };
    okBtn.addEventListener("click", onOk);
    cancelBtn.addEventListener("click", onCancel);
  });
}

export function keycodeLabel(code, lang = state.lang) {
  if (code === undefined || code === null) return "—";
  if (code >= 151 && code <= 170) {
    const idx = code - 150;
    return lang === "en" ? `Macro ${idx}` : `宏 ${idx}`;
  }
  const hit = state.layout?.keycodes?.find((k) => k.code === code);
  if (hit) return lang === "en" ? hit.labelEn : hit.label;
  return lang === "en" ? `Code ${code}` : `键码 ${code}`;
}

export function isReservedKey(layer, keyIndex) {
  if (layer === 0) return keyIndex === 76;
  if (layer === 1) {
    return [0, 16, 17, 18, 19, 20, 28, 29, 43, 46, 47, 51, 57, 71, 73, 78, 79, 80].includes(keyIndex);
  }
  if (layer === 3) {
    return [23, 24, 25, 37, 38, 39, 40, 52, 53, 54, 55, 57, 65, 66, 67, 68, 69].includes(keyIndex);
  }
  return false;
}

export function profileDisplayName(idx) {
  const alias = state.aliases?.[idx]?.trim();
  if (alias) return alias;
  const hw = state.overview?.profileNames?.[idx]?.trim();
  if (hw) return hw;
  return state.lang === "en" ? `Profile ${idx + 1}` : `配置 ${idx + 1}`;
}

export function hexBrightnessText(hex) {
  if (!hex || !hex.startsWith("#") || hex.length !== 7) return "#f3f4f6";
  const r = parseInt(hex.slice(1, 3), 16);
  const g = parseInt(hex.slice(3, 5), 16);
  const b = parseInt(hex.slice(5, 7), 16);
  const luma = 0.299 * r + 0.587 * g + 0.114 * b;
  return luma > 155 ? "#111827" : "#f9fafb";
}

const BROWSER_CODE_MAP = {
  Escape: [41, 0], F1: [58, 1], F2: [59, 2], F3: [60, 3], F4: [61, 4],
  F5: [62, 5], F6: [63, 6], F7: [64, 7], F8: [65, 8], F9: [66, 9],
  F10: [67, 10], F11: [68, 11], F12: [69, 12], Home: [74, 13], End: [77, 14],
  Backquote: [53, 15], Digit1: [30, 16], Digit2: [31, 17], Digit3: [32, 18],
  Digit4: [33, 19], Digit5: [34, 20], Digit6: [35, 21], Digit7: [36, 22],
  Digit8: [37, 23], Digit9: [38, 24], Digit0: [39, 25], Minus: [45, 26],
  Equal: [46, 27], Backspace: [42, 28], Delete: [76, 29],
  Tab: [43, 30], KeyQ: [20, 31], KeyW: [26, 32], KeyE: [8, 33], KeyR: [21, 34],
  KeyT: [23, 35], KeyY: [28, 36], KeyU: [24, 37], KeyI: [12, 38], KeyO: [18, 39],
  KeyP: [19, 40], BracketLeft: [47, 41], BracketRight: [48, 42], Backslash: [49, 43],
  PageUp: [75, 44], CapsLock: [57, 45], KeyA: [4, 46], KeyS: [22, 47], KeyD: [7, 48],
  KeyF: [9, 49], KeyG: [10, 50], KeyH: [11, 51], KeyJ: [13, 52], KeyK: [14, 53],
  KeyL: [15, 54], Semicolon: [51, 55], Quote: [52, 56], Enter: [40, 57], PageDown: [78, 58],
  ShiftLeft: [-7, 59], KeyZ: [29, 60], KeyX: [27, 61], KeyC: [6, 62], KeyV: [25, 63],
  KeyB: [5, 64], KeyN: [17, 65], KeyM: [16, 66], Comma: [54, 67], Period: [55, 68],
  Slash: [56, 69], ShiftRight: [-3, 70], ArrowUp: [82, 71],
  ControlLeft: [-8, 72], MetaLeft: [-5, 73], AltLeft: [-6, 74], Space: [44, 75],
  ControlRight: [-4, 77], ArrowLeft: [80, 78], ArrowDown: [81, 79], ArrowRight: [79, 80],
  AltRight: [-2, 77], MetaRight: [-1, 73], PrintScreen: [70, 13], ScrollLock: [71, 14],
  Pause: [72, 14], Insert: [73, 13],
};

export function browserCodeToHid(code) {
  return BROWSER_CODE_MAP[code]?.[0] ?? null;
}

export function browserCodeToKeyIndex(code) {
  return BROWSER_CODE_MAP[code]?.[1] ?? null;
}
