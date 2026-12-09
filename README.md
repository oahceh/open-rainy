# Open Rainy (`v0.2.0`)

**WOBKEY Rainy75 V2 全功能原生开源驱动（Rust + Tauri v2 + HID）** — 不依赖浏览器 WebHID，彻底重制并超越官方 `WOBHub Driver 2.0`，提供桌面客户端与完整 CLI 工具。

## 核心亮点与针对官方驱动痛点的优化

- **一键全键纯色常亮**：官方网页驱动内置 34 种灯效均为动态动画，缺少「纯色常亮」入口。Open Rainy 直接同步写入全键 82 颗静态灯位（自动联动 Caps Lock 主/副双灯位），实现零闪烁、断电记忆的纯色背光。
- **双模式工作流（2.4G 无线 / USB 有线）**：内置无线分包队列、防并发互斥锁、丢包重试及休眠唤醒状态检测，在 2.4G 无线状态下也能稳定配置全部参数。
- **全功能板载控制**：
  - **概览与配置（Profiles 1–4）**：一键切换配置（自动激活 P3/P4 额外配置槽），支持配置自定义本地别名、寿命统计（累计按键次数 / 运行小时）及 **整套配置 JSON 导入 / 导出**。
  - **灯光工作台**：全键纯色常亮、常用颜色预设与自定义保存、交互式框选逐键画板、全部 34 种动态灯效，以及可选 7×7 点阵灯板扩展支持。
  - **6 层全键改键 & 多功能旋钮**：完整读取与编辑 Layer 0–5 全键映射 + 旋钮（按下/顺时针/逆时针），自动锁定保护固件保留按键与 Fn 层系统组合。
  - **一键 FPS 急停 / 高级键**：针对 FPS 玩家提供 **一键启用 A+D / W+S Snap Tap (SOCD 后按优先)**；完整支持 **MT 长短按**、**TGL 切换开关**、**SOCD 五种策略** 与 **Override 修饰键替换**（严格只读保护固件槽位 0）。
  - **全局宏与触发绑定**：20 组全局宏槽位（含浏览器事件实时按键录制、步骤延迟微调与按/放平衡校验）+ 40 个按键触发绑定槽（单次 / 循环 / 次数等 5 种触发模式）。
  - **性能与系统设置**：8000 / 4000 / 2000 / 1000 Hz 回报率切换、全局与单键按下/抬起消抖（ms）、一级/二级休眠时间调节（0–60 分钟 / 永不）、Win 锁与 Mac 模式、双重确认恢复出厂设置。
  - **实时按键测试器**：零硬件写入的本地实时按键高亮与 NKRO 全键无冲诊断。
  - **常驻系统托盘**：托盘菜单支持快速切换板载配置 P1–P4、常用纯色常亮、彩虹横流与背光开关，关闭窗口最小化到托盘。

## 项目结构

```text
open-rainy/
├── crates/
│   ├── open-rainy-core/   # HID 协议编解码、状态机、全套控制器与布局定义
│   └── open-rainy-cli/    # 命令行工具 `open-rainy`
└── apps/
    └── desktop/           # Tauri v2 原生桌面应用与零构建器模块化 Web UI
```

## 快速构建与运行

Windows 下在安装有 MSVC 工具链与 Rust 的环境中执行：

```powershell
# 运行全部单元测试（含离线协议与本地存储测试）
cargo test --workspace

# 编译 Release 版本
cargo build --release --workspace
```

产物位于 `target\release\`：
- `open-rainy-desktop.exe`（图形界面桌面驱动 + 系统托盘）
- `open-rainy.exe`（命令行工具）

## 命令行 (`open-rainy`) 常用示例

```powershell
# 查看完整设备信息（连接/电量/配置/固件/回报率/休眠/消抖/寿命）
open-rainy.exe info

# 一键设置全键单色常亮（支持 HEX、RGB 或中英文颜色名）
open-rainy.exe solid "#FFE4B5" -b 100
open-rainy.exe solid 冰蓝

# 切换到动态灯效（1..34）或恢复
open-rainy.exe dynamic 9 --rainbow -s 60
open-rainy.exe clear-static

# 切换配置 (1..4)、设置回报率与休眠时间
open-rainy.exe profile 2
open-rainy.exe rate 4000
open-rainy.exe sleep --light 2 --deep 5
open-rainy.exe debounce --press 10 --release 15 --keys W,A,S,D
open-rainy.exe win-lock on

# 查看第 0 层键位与修改按键 / 一键开启 FPS SOCD
open-rainy.exe keymap --layer 0
open-rainy.exe remap --layer 0 --key Caps --code L-Ctrl
open-rainy.exe socd --layer 0 --key1 A --key2 D --mode last
open-rainy.exe advanced-list

# 导出与导入 JSON 配置备份
open-rainy.exe backup-export rainy75-backup.json
open-rainy.exe backup-import rainy75-backup.json
```

## 硬件集成测试（连接真实 Rainy75 V2 时）

```powershell
# 包含灯光与休眠时间无损往返验证（测试结束自动还原原始状态）
cargo test -p open-rainy-core -- --ignored --nocapture
```

## License

MIT
