import { hexBrightnessText, isReservedKey, keycodeLabel } from "./state.js";

const UNIT = 54;
const GAP = 4;

let dragSession = null;
window.addEventListener("pointerup", () => {
  dragSession = null;
});

export function renderKeyboard(container, layout, options = {}) {
  if (!container || !layout?.keys) return;
  const {
    mode = "lighting",
    lang = "zh",
    status = null,
    selectedKeys = new Set(),
    layer = 0,
    keyCodes = null,
    advRecords = [],
    macroBindings = [],
    debouncePress = [],
    debounceRelease = [],
    pressedKeys = new Set(),
    testedKeys = new Set(),
    dragSelect = false,
    onSelectKey = null,
  } = options;

  const canvas = document.createElement("div");
  canvas.className = "keyboard-canvas";
  const maxX = Math.max(...layout.keys.map((k) => k.x + k.w));
  const maxY = Math.max(...layout.keys.map((k) => k.y + k.h));
  canvas.style.width = `${Math.round(maxX * UNIT)}px`;
  canvas.style.height = `${Math.round(maxY * UNIT)}px`;

  for (const keyDef of layout.keys) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "keycap";
    btn.style.left = `${Math.round(keyDef.x * UNIT)}px`;
    btn.style.top = `${Math.round(keyDef.y * UNIT)}px`;
    btn.style.width = `${Math.round(keyDef.w * UNIT - GAP)}px`;
    btn.style.height = `${Math.round(keyDef.h * UNIT - GAP)}px`;

    const reserved = (mode === "keymap" || mode === "advanced" || mode === "macros") && isReservedKey(layer, keyDef.keyIndex);
    if (reserved) btn.classList.add("reserved");
    if (selectedKeys.has(keyDef.keyIndex) || (mode === "lighting" && selectedKeys.has(keyDef.lightIndex))) {
      btn.classList.add("selected");
    }

    if (mode === "lighting" && status) {
      const isStatic = (status.static_flags?.[keyDef.lightIndex] || 0) !== 0;
      const color = status.key_colors?.[keyDef.lightIndex] || "#1a202d";
      btn.classList.add(isStatic ? "is-static" : "is-dyn");
      if (isStatic) {
        btn.style.background = color;
        btn.style.color = hexBrightnessText(color);
        btn.style.textShadow = "none";
      }
      const dot = document.createElement("span");
      dot.className = "k-dot";
      btn.appendChild(dot);
    }

    if (mode === "tester") {
      if (pressedKeys.has(keyDef.keyIndex)) btn.classList.add("live-down");
      else if (testedKeys.has(keyDef.keyIndex)) btn.classList.add("live-tested");
    }

    const main = document.createElement("span");
    main.className = "k-main";
    if (mode === "keymap" && keyCodes) {
      main.textContent = keycodeLabel(keyCodes[keyDef.keyIndex], lang);
      btn.title = `${keyDef.name} (#${keyDef.keyIndex}) -> ${main.textContent}`;
    } else {
      main.textContent = keyDef.name;
      btn.title = `${keyDef.name} (#${keyDef.keyIndex})`;
    }
    btn.appendChild(main);

    const sub = document.createElement("span");
    sub.className = "k-sub";
    if (mode === "keymap") {
      const adv = advRecords.find((r) => r.mode !== 0 && r.layer === layer && (r.key1 === keyDef.keyIndex || (r.mode === 3 && r.key2 === keyDef.keyIndex)));
      const mb = macroBindings.find((b) => b.layer === layer && b.keyIndex === keyDef.keyIndex);
      if (reserved) sub.textContent = lang === "en" ? "LOCK" : "保留";
      else if (adv) sub.textContent = ["", "MT", "TGL", "SOCD", "OVR"][adv.mode] || "ADV";
      else if (mb) sub.textContent = `M${mb.macroIndex + 1}`;
      else if (keyCodes && main.textContent !== keyDef.name) sub.textContent = keyDef.name;
    } else if (mode === "advanced") {
      const adv = advRecords.find((r) => r.mode !== 0 && r.layer === layer && (r.key1 === keyDef.keyIndex || (r.mode === 3 && r.key2 === keyDef.keyIndex)));
      if (reserved) sub.textContent = lang === "en" ? "LOCK" : "保留";
      else if (adv) sub.textContent = ["", "MT", "TGL", "SOCD", "OVR"][adv.mode] || "ADV";
    } else if (mode === "debounce" && debouncePress.length > keyDef.keyIndex) {
      const p = debouncePress[keyDef.keyIndex];
      const r = debounceRelease[keyDef.keyIndex] ?? p;
      sub.textContent = `${p}/${r}`;
    }
    if (sub.textContent) btn.appendChild(sub);

    if (!reserved && onSelectKey) {
      if (dragSelect) {
        btn.addEventListener("pointerdown", (e) => {
          if (e.button !== 0) return;
          const id = mode === "lighting" ? keyDef.lightIndex : keyDef.keyIndex;
          dragSession = { add: !selectedKeys.has(id) };
          btn.classList.toggle("selected", dragSession.add);
          onSelectKey(keyDef, dragSession.add, e);
        });
        btn.addEventListener("pointerenter", (e) => {
          if (!dragSession || e.buttons !== 1) return;
          btn.classList.toggle("selected", dragSession.add);
          onSelectKey(keyDef, dragSession.add, e);
        });
      } else {
        btn.addEventListener("click", (e) => onSelectKey(keyDef, true, e));
      }
    }

    canvas.appendChild(btn);
  }

  container.replaceChildren(canvas);
}
