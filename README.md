# Open Rainy

An open-source, lightweight, cross-platform Rust + Tauri v2 lighting controller for **WOBKEY Rainy75 V2** keyboards (USB wired & 2.4GHz wireless dongle).

- Repository: <https://github.com/oahceh/open-rainy>
- Releases: <https://github.com/oahceh/open-rainy/releases>

> **Unofficial community tool**: Not affiliated with or endorsed by WOBKEY. Built cleanly from scratch via protocol analysis, with strict safety invariants (only lighting parameters `48/49/50` are written, key scanning is always restored on cleanup, and firmware-reserved keys are never touched).

---

## Features / 功能特性

- **One-Click Solid Color (纯色常亮)**: Rainy75 V2 firmware only ships animated built-in effects. Open Rainy writes full 82-LED static RGB overrides (automatically syncing the dual Caps Lock LEDs `45/46`) directly to onboard storage for flicker-free solid backlighting.
- **Per-Key Studio (逐键画板)**: Interactive 81-key layout with click-and-drag multi-selection, group shortcuts (Alphas, WASD, Arrows, F-Row, Numbers, Nav), selective static painting, and selective restore to dynamic effects.
- **All 34 Built-in Dynamic Effects (34 种动态灯效)**: Organized by category with single-color / rainbow toggle, brightness (`0–100%`), speed, direction, and auto-clear static override.
- **Native Desktop App + System Tray (Tauri v2 桌面端)**: Tiny footprint (~5–8 MB), bilingual (中文 / English) UI, custom presets saved locally, tray icon with quick color switching and 2.4G battery tooltip.
- **Fast CLI (`open-rainy`)**: Scriptable command-line tool with `--json` output for automation or hotkeys.

---

## Supported Hardware / 支持设备

| Model | Connection | VID : PID | HID Interface | Status |
| :--- | :--- | :--- | :--- | :--- |
| Rainy75 V2 | 2.4GHz Wireless Dongle | `36B0:3071` | `FF60:0061` | Verified on hardware |
| Rainy75 V2 | USB Wired | `36B0:3075` | `FF60:0061` | Supported (same protocol) |

---

## Architecture / 项目结构

```text
open-rainy/
├── crates/
│   ├── open-rainy-core/     # Reusable Rust HID protocol & Rainy75Controller library
│   └── open-rainy-cli/      # Standalone CLI binary (`open-rainy`)
└── apps/
    └── desktop/
        ├── src-tauri/       # Tauri v2 backend, async HID commands, system tray & presets
        └── ui/              # Zero-bundler HTML/CSS/JS frontend (中文 / EN)
```

---

## Build from Source / 编译指南

### Prerequisites
- Rust stable toolchain (`1.75+`)
- **Windows**: Visual Studio C++ Build Tools + WebView2 Runtime (built into Windows 10/11)
- **macOS**: Xcode Command Line Tools
- **Linux**: `libudev-dev libhidapi-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`

### Run Tests & Build Release Binaries

```bash
git clone https://github.com/oahceh/open-rainy.git
cd open-rainy

# Run workspace unit tests (mocked HID transport)
cargo test --workspace

# Build release CLI & Tauri desktop app
cargo build --release --workspace
```

Outputs:
- Desktop app: `target/release/open-rainy-desktop` (`.exe` on Windows)
- CLI binary: `target/release/open-rainy` (`.exe` on Windows)

---

## CLI Usage / 命令行用法

```bash
# Check keyboard status, 2.4G battery, and active lighting mode
open-rainy status
open-rainy status --json

# Set full-keyboard solid color (hex, R,G,B, or color name)
open-rainy solid "#FFE4B5"
open-rainy solid 冰蓝 -b 80

# List or switch among all 34 dynamic effects
open-rainy effects
open-rainy dynamic 27 -c "#00FF00" -b 100

# Clear all per-key static overrides and return to dynamic lighting
open-rainy clear-static

# Toggle power / brightness
open-rainy on
open-rainy off
open-rainy brightness 75
```

---

## Protocol Safety Invariants / 协议安全设计

1. **2.4G Session & Pacing**: Checks online status (`0x65`), opens a wireless configuration session (`0x93 0x01`), queries optional battery (`0xBB`) inside the session, enforces `>=50ms` cooldown after reads/writes, and always closes with `0x93 0x00`.
2. **Scan Restore Guard**: Pauses key scanning (`0xF7 0x00`) before `0xE3` writes and always restores scanning (`0xF7 0x01`, up to 3 attempts) even if a write fails.
3. **Reserved Fields & Dual Caps LEDs**: Always reads Parameter `50` before modifying it so reserved byte `6` stays untouched, and always mirrors RGB and static flags between Caps Lock LEDs `45` and `46`.

---

## License

MIT — see [LICENSE](LICENSE).
