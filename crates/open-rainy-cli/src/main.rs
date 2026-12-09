use clap::{Parser, Subcommand};
use open_rainy_core::{
    is_reserved_key, keycode_label, parse_color, rgb_to_hex, AdvancedKeyRecord, ConnectionKind,
    DeviceOverview, DynamicEffectPatch, KeyboardStatus, ProfileBackup, Rainy75Controller,
    RainyError, EFFECTS, KEYCODES, KEYS, KNOB_ACTIONS,
};
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "open-rainy",
    version,
    about = "Open Rainy - Rainy75 V2 开源驱动命令行工具 (灯光 / 改键 / 高级键 / 宏 / 系统设置 / 配置备份)"
)]
struct Cli {
    /// 以 JSON 格式输出状态与结果
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 查看键盘连接、电量与当前灯光状态
    Status,
    /// 查看完整设备概览（配置/固件/回报率/休眠/消抖/Win锁/Mac模式/寿命统计）
    Info,
    /// 列出全部 34 种内置动态灯效编号
    Effects,
    /// 设置全键单色常亮 (支持 #FFFFFF、255,228,181、纯白、冰蓝等)
    Solid {
        color: String,
        #[arg(short, long)]
        brightness: Option<u8>,
    },
    /// 切换到内置动态灯效 (1..34)
    #[command(visible_alias = "effect")]
    Dynamic {
        mode: u8,
        #[arg(short, long)]
        color: Option<String>,
        #[arg(long)]
        rainbow: bool,
        #[arg(short, long)]
        brightness: Option<u8>,
        #[arg(short, long)]
        speed: Option<u8>,
        #[arg(long)]
        dir: Option<u8>,
        #[arg(long)]
        keep_static: bool,
    },
    /// 清除全部逐键静态覆盖，恢复当前动态灯效
    ClearStatic,
    /// 设置整体背光亮度 (0..100)
    Brightness { value: u8 },
    /// 开启键盘背光
    On,
    /// 关闭键盘背光
    Off,
    /// 切换板载配置 (1..4)
    Profile { slot: u8 },
    /// 设置回报率 (8000 / 4000 / 2000 / 1000 或 8k/4k/2k/1k)
    Rate { hz: String },
    /// 设置按键消抖时间 (ms，可选指定按键列表)
    Debounce {
        #[arg(long)]
        press: Option<u8>,
        #[arg(long)]
        release: Option<u8>,
        /// 可选逗号分隔按键索引或名称 (例如 W,A,S,D 或 32,46,47,48)；不传则为全局设置
        #[arg(long, value_delimiter = ',')]
        keys: Option<Vec<String>>,
    },
    /// 设置浅休眠/深休眠超时时间 (分钟 0..60, 0=永不)
    Sleep {
        #[arg(long)]
        light: u16,
        #[arg(long)]
        deep: u16,
    },
    /// 开关 Win 锁 (on / off)
    WinLock { state: String },
    /// 开关 Mac 模式 (on / off)
    MacMode { state: String },
    /// 查看指定层 (0..5) 当前键位映射
    Keymap {
        #[arg(short, long, default_value_t = 0)]
        layer: u8,
    },
    /// 修改指定层的单个按键或旋钮动作键值
    Remap {
        #[arg(short, long)]
        layer: u8,
        /// 按键索引 (0..83) 或键帽名称 (如 Caps / Q / KnobPress)
        #[arg(short, long)]
        key: String,
        /// 目标键码数字 (如 -8 / 44 / 204) 或名称 (如 L-Ctrl / Space)
        #[arg(short, long)]
        code: String,
    },
    /// 一键设置双键 SOCD (支持 1..39 槽位，不指定则自动分配空闲槽)
    Socd {
        #[arg(short, long, default_value_t = 0)]
        layer: u8,
        #[arg(long)]
        key1: String,
        #[arg(long)]
        key2: String,
        /// 策略: last(0) / key1(1) / key2(2) / neutral(3) / first(4)
        #[arg(short, long, default_value = "last")]
        mode: String,
        #[arg(short, long)]
        slot: Option<u8>,
    },
    /// 列出已配置的高级键规则 (MT / TGL / SOCD / Override)
    AdvancedList,
    /// 删除指定用户高级键槽位 (1..39)
    AdvancedDel { slot: u8 },
    /// 导出当前板载配置为 JSON 备份文件
    BackupExport { path: PathBuf },
    /// 从 JSON 备份文件导入并恢复当前配置
    BackupImport { path: PathBuf },
}

fn conn_label(kind: ConnectionKind) -> &'static str {
    match kind {
        ConnectionKind::Wireless24G => "2.4G 无线",
        ConnectionKind::Usb => "USB 有线",
    }
}

fn print_status(st: &KeyboardStatus) {
    let bat = st
        .battery
        .map(|b| format!("{b}%"))
        .unwrap_or_else(|| "未知/充电中".into());
    let pwr = if st.enabled { "开启" } else { "关闭" };
    let mode_desc = if st.is_full_solid {
        format!("全键纯色常亮 ({})", st.key_colors[0])
    } else if st.static_count > 0 {
        format!(
            "动态 #{} {} + {}/82 个静态按键",
            st.mode, st.mode_name, st.static_count
        )
    } else {
        format!("动态 #{} {} ({})", st.mode, st.mode_name, st.mode_category)
    };
    println!(
        "设备: {} [{}] | 配置: {} | 电量: {}",
        st.product_name,
        conn_label(st.connection),
        st.profile,
        bat
    );
    println!("灯光开关: {pwr} | 当前效果: {mode_desc}");
    println!(
        "灯效颜色: {} ({}) | 亮度: {}% | 速度: {}%",
        st.hex_color,
        if st.color_mode != 0 { "七彩" } else { "单色" },
        st.brightness_pct,
        st.speed_pct
    );
}

fn print_overview(ov: &DeviceOverview) {
    print_status(&ov.lighting);
    let active_name = ov
        .profile_names
        .get(ov.active_profile as usize)
        .map(String::as_str)
        .unwrap_or("?");
    let fw = ov
        .firmware_version
        .as_ref()
        .map(|v| v.iter().map(|b| b.to_string()).collect::<Vec<_>>().join("."))
        .unwrap_or_else(|| "未知".into());
    let rx_fw = ov
        .receiver_version
        .as_ref()
        .map(|v| v.iter().map(|b| b.to_string()).collect::<Vec<_>>().join("."))
        .unwrap_or_else(|| "无/有线".into());
    let (mac, win) = match &ov.input_mode {
        Some(m) => (
            if m.mac_mode { "开启" } else { "关闭" },
            if m.win_locked { "已锁定" } else { "未锁定" },
        ),
        None => ("不可用", "不可用"),
    };
    let p_min = ov.debounce_press.first().copied().unwrap_or(0);
    let r_min = ov.debounce_release.first().copied().unwrap_or(0);
    println!(
        "当前配置: #{} ({}) | 回报率: {} Hz | 低电阈值: {}%",
        ov.active_profile + 1,
        active_name,
        ov.report_rate_hz,
        ov.low_battery_threshold
    );
    println!(
        "休眠: 浅 {}s ({}m) / 深 {}s ({}m) | 消抖(首键): 按下 {}ms / 抬起 {}ms",
        ov.sleep_light_seconds,
        ov.sleep_light_seconds / 60,
        ov.sleep_deep_seconds,
        ov.sleep_deep_seconds / 60,
        p_min,
        r_min
    );
    println!(
        "系统模式: Mac={mac} | Win锁={win} | 固件: {fw} | 接收器: {rx_fw} | 模块: {}",
        ov.module_type.map(|m| m.to_string()).unwrap_or_else(|| "未知".into())
    );
    println!(
        "寿命统计: 累计按键 {} 次 | 累计运行 {} 分钟",
        ov.total_keypresses,
        ov.total_uptime_seconds / 60
    );
}

fn print_effects() {
    let mut grouped: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for eff in EFFECTS {
        grouped.entry(eff.category).or_default().push(eff);
    }
    for (cat, items) in grouped {
        println!("\n[{cat}]");
        for item in items {
            println!("  {:2}. {} ({}) - {}", item.id, item.name, item.name_en, item.description);
        }
    }
}

fn parse_bool_state(s: &str) -> Result<bool, RainyError> {
    match s.trim().to_ascii_lowercase().as_str() {
        "on" | "1" | "true" | "enable" | "开" | "开启" => Ok(true),
        "off" | "0" | "false" | "disable" | "关" | "关闭" => Ok(false),
        _ => Err(RainyError::InvalidInput(format!("无效状态值: {s} (请使用 on 或 off)"))),
    }
}

fn resolve_key_index(token: &str, allow_knob: bool) -> Result<u8, RainyError> {
    let trimmed = token.trim();
    if let Ok(idx) = trimmed.parse::<u8>() {
        let limit = if allow_knob { 83 } else { 80 };
        if idx <= limit {
            return Ok(idx);
        }
        return Err(RainyError::InvalidInput(format!("按键索引超出范围 (0..{limit}): {idx}")));
    }
    let lower = trimmed.to_ascii_lowercase();
    for k in KEYS {
        if k.name.to_ascii_lowercase() == lower {
            return Ok(k.key_index);
        }
    }
    if allow_knob {
        match lower.as_str() {
            "knob" | "knobpress" | "knob_press" | "旋钮按下" => return Ok(81),
            "knobcw" | "knob_cw" | "旋钮顺时针" => return Ok(82),
            "knobccw" | "knob_ccw" | "旋钮逆时针" => return Ok(83),
            _ => {}
        }
    }
    Err(RainyError::InvalidInput(format!("未识别按键名称或索引: {token}")))
}

fn resolve_keycode(token: &str) -> Result<i16, RainyError> {
    let trimmed = token.trim();
    if let Ok(code) = trimmed.parse::<i16>() {
        return Ok(code);
    }
    let lower = trimmed.to_ascii_lowercase();
    for kc in KEYCODES {
        if kc.label.to_ascii_lowercase() == lower || kc.label_en.to_ascii_lowercase() == lower {
            return Ok(kc.code);
        }
    }
    Err(RainyError::InvalidInput(format!("未识别键码或键名: {token}")))
}

fn parse_socd_mode(s: &str) -> Result<u8, RainyError> {
    match s.trim().to_ascii_lowercase().as_str() {
        "0" | "last" | "后按优先" => Ok(0),
        "1" | "key1" | "k1" | "键1优先" => Ok(1),
        "2" | "key2" | "k2" | "键2优先" => Ok(2),
        "3" | "neutral" | "中立" => Ok(3),
        "4" | "first" | "先按优先" => Ok(4),
        _ => Err(RainyError::InvalidInput(format!(
            "无效 SOCD 策略: {s} (支持 last/key1/key2/neutral/first 或 0..4)"
        ))),
    }
}

fn adv_mode_name(mode: u8) -> &'static str {
    match mode {
        1 => "MT 长短按",
        2 => "TGL 切换",
        3 => "SOCD",
        4 => "Override",
        _ => "未知",
    }
}

macro_rules! print_json {
    ($val:expr) => {{
        let json =
            serde_json::to_string_pretty($val).map_err(|e| RainyError::Protocol(e.to_string()))?;
        println!("{json}");
    }};
}

fn run(cli: Cli) -> Result<(), RainyError> {
    if matches!(cli.command, Commands::Effects) {
        if cli.json {
            print_json!(&EFFECTS.to_vec());
            return Ok(());
        }
        print_effects();
        return Ok(());
    }

    let ctrl = Rainy75Controller::new();
    let json_mode = cli.json;

    match cli.command {
        Commands::Effects => unreachable!(),
        Commands::Status => {
            let st = ctrl.read_status()?;
            if json_mode { print_json!(&st); } else { print_status(&st); }
        }
        Commands::Info => {
            let ov = ctrl.read_overview()?;
            if json_mode { print_json!(&ov); } else { print_overview(&ov); }
        }
        Commands::Solid { color, brightness } => {
            let (r, g, b) = parse_color(&color)?;
            let st = ctrl.set_solid_color(r, g, b, brightness)?;
            if json_mode {
                print_json!(&st);
            } else {
                println!("已设置全键纯色常亮: {}", rgb_to_hex(r, g, b));
                print_status(&st);
            }
        }
        Commands::Dynamic { mode, color, rainbow, brightness, speed, dir, keep_static } => {
            let hex_color = match color {
                Some(c) => {
                    let (r, g, b) = parse_color(&c)?;
                    Some(rgb_to_hex(r, g, b))
                }
                None => None,
            };
            let color_mode = if rainbow {
                Some(1)
            } else if hex_color.is_some() {
                Some(0)
            } else {
                None
            };
            let st = ctrl.set_dynamic_effect(&DynamicEffectPatch {
                mode: Some(mode),
                enabled: None,
                hex_color,
                h: None,
                s: None,
                brightness_pct: brightness,
                speed_pct: speed,
                direction: dir,
                color_mode,
                clear_static: !keep_static,
            })?;
            if json_mode {
                print_json!(&st);
            } else {
                println!("已切换动态灯效 #{} ({})", st.mode, st.mode_name);
                print_status(&st);
            }
        }
        Commands::ClearStatic => {
            let st = ctrl.clear_static(None)?;
            if json_mode { print_json!(&st); } else { println!("已清除全部逐键静态覆盖"); print_status(&st); }
        }
        Commands::Brightness { value } => {
            let st = ctrl.set_brightness(value)?;
            if json_mode { print_json!(&st); } else { println!("已设置亮度: {}%", st.brightness_pct); print_status(&st); }
        }
        Commands::On => {
            let st = ctrl.set_power(true)?;
            if json_mode { print_json!(&st); } else { println!("背光已开启"); print_status(&st); }
        }
        Commands::Off => {
            let st = ctrl.set_power(false)?;
            if json_mode { print_json!(&st); } else { println!("背光已关闭"); print_status(&st); }
        }
        Commands::Profile { slot } => {
            if !(1..=4).contains(&slot) {
                return Err(RainyError::InvalidInput("配置槽编号必须为 1..4".into()));
            }
            let ov = ctrl.switch_profile(slot - 1)?;
            if json_mode { print_json!(&ov); } else { println!("已切换到配置 #{slot}"); print_overview(&ov); }
        }
        Commands::Rate { hz } => {
            let idx = match hz.trim().to_ascii_lowercase().as_str() {
                "8000" | "8k" => 0,
                "4000" | "4k" => 1,
                "2000" | "2k" => 2,
                "1000" | "1k" => 3,
                _ => return Err(RainyError::InvalidInput(format!("不支持的回报率: {hz} (支持 8000/4000/2000/1000)"))),
            };
            let ov = ctrl.set_report_rate(idx)?;
            if json_mode { print_json!(&ov); } else { println!("回报率已设置为 {} Hz", ov.report_rate_hz); }
        }
        Commands::Debounce { press, release, keys } => {
            let idx_list: Option<Vec<u8>> = match keys {
                Some(tokens) => {
                    let mut out = Vec::with_capacity(tokens.len());
                    for t in tokens {
                        out.push(resolve_key_index(&t, false)?);
                    }
                    Some(out)
                }
                None => None,
            };
            let ov = ctrl.set_debounce(press, release, idx_list.as_deref())?;
            if json_mode { print_json!(&ov); } else { println!("消抖参数更新完成"); }
        }
        Commands::Sleep { light, deep } => {
            let ov = ctrl.set_sleep_minutes(light, deep)?;
            if json_mode {
                print_json!(&ov);
            } else {
                println!(
                    "休眠已设置: 浅休眠 {} 分钟 / 深休眠 {} 分钟",
                    ov.sleep_light_seconds / 60,
                    ov.sleep_deep_seconds / 60
                );
            }
        }
        Commands::WinLock { state } => {
            let val = parse_bool_state(&state)?;
            let ov = ctrl.set_input_mode(None, Some(val))?;
            if json_mode { print_json!(&ov); } else { println!("Win 锁已设置为 {}", if val { "开启" } else { "关闭" }); }
        }
        Commands::MacMode { state } => {
            let val = parse_bool_state(&state)?;
            let ov = ctrl.set_input_mode(Some(val), None)?;
            if json_mode { print_json!(&ov); } else { println!("Mac 模式已设置为 {}", if val { "开启" } else { "关闭" }); }
        }
        Commands::Keymap { layer } => {
            if layer >= 6 {
                return Err(RainyError::InvalidInput("层索引必须为 0..5".into()));
            }
            let km = ctrl.read_keymaps()?;
            if json_mode {
                print_json!(&json!({ "activeProfile": km.active_profile, "layer": layer, "codes": km.layers[layer as usize] }));
            } else {
                println!("=== 第 {layer} 层键位映射 (配置 #{}) ===", km.active_profile + 1);
                let codes = &km.layers[layer as usize];
                for k in KEYS {
                    let c = codes[k.key_index as usize];
                    let res = if is_reserved_key(layer, k.key_index) { " [保留]" } else { "" };
                    println!("  {:2} {:<9} -> {:>4} ({}){res}", k.key_index, k.name, c, keycode_label(c, false));
                }
                for knob in KNOB_ACTIONS {
                    let c = codes[knob.key_index as usize];
                    println!("  {:2} {:<9} -> {:>4} ({})", knob.key_index, knob.name, c, keycode_label(c, false));
                }
            }
        }
        Commands::Remap { layer, key, code } => {
            let key_idx = resolve_key_index(&key, true)?;
            let kc = resolve_keycode(&code)?;
            let km = ctrl.set_keymap_entry(layer, key_idx, kc)?;
            if json_mode {
                print_json!(&km);
            } else {
                println!("已将层 {layer} 按键 #{key_idx} 映射为 {} ({kc})", keycode_label(kc, false));
            }
        }
        Commands::Socd { layer, key1, key2, mode, slot } => {
            let k1 = resolve_key_index(&key1, false)?;
            let k2 = resolve_key_index(&key2, false)?;
            let socd_mode = parse_socd_mode(&mode)?;
            let target_slot = match slot {
                Some(s) => s,
                None => {
                    let adv = ctrl.read_advanced_keys()?;
                    *adv.free_user_slots.first().ok_or_else(|| {
                        RainyError::InvalidInput("无可用高级键槽位 (1..39 已满)".into())
                    })?
                }
            };
            let st = ctrl.set_advanced_key(&AdvancedKeyRecord {
                slot: target_slot,
                mode: 3,
                layer,
                key1: k1,
                key2: k2,
                output_keycode: 0,
                hold_ms: 0,
                socd_mode,
                input_modifiers: 0,
                output_modifiers: 0,
                readonly: false,
            })?;
            if json_mode {
                print_json!(&st);
            } else {
                println!("已写入 SOCD 规则 (槽位 #{target_slot}, 层 {layer}, 键 {k1}+{k2}, 策略 {socd_mode})");
            }
        }
        Commands::AdvancedList => {
            let adv = ctrl.read_advanced_keys()?;
            if json_mode {
                print_json!(&adv);
            } else if adv.records.is_empty() {
                println!("暂无已配置的高级键规则 (空闲用户槽 {} 个)", adv.free_user_slots.len());
            } else {
                for r in &adv.records {
                    let k1 = KEYS.get(r.key1 as usize).map(|k| k.name).unwrap_or("?");
                    let k2 = KEYS.get(r.key2 as usize).map(|k| k.name).unwrap_or("-");
                    let lock = if r.readonly { " [固件只读]" } else { "" };
                    println!(
                        "  槽 {:2}: [{}] 层{} {}({}), 键2={}({}), 输出={}, 触发={}ms, SOCD={}{}",
                        r.slot,
                        adv_mode_name(r.mode),
                        r.layer,
                        k1,
                        r.key1,
                        k2,
                        r.key2,
                        keycode_label(r.output_keycode, false),
                        r.hold_ms,
                        r.socd_mode,
                        lock
                    );
                }
            }
        }
        Commands::AdvancedDel { slot } => {
            let adv = ctrl.delete_advanced_key(slot)?;
            if json_mode { print_json!(&adv); } else { println!("已删除高级键槽 #{slot}"); }
        }
        Commands::BackupExport { path } => {
            let backup = ctrl.export_profile_backup()?;
            let content = serde_json::to_string_pretty(&backup)
                .map_err(|e| RainyError::Protocol(e.to_string()))?;
            fs::write(&path, content).map_err(|e| RainyError::InvalidInput(format!("写入备份失败: {e}")))?;
            if json_mode {
                print_json!(&backup);
            } else {
                println!("已导出当前配置到 {}", path.display());
            }
        }
        Commands::BackupImport { path } => {
            let text = fs::read_to_string(&path)
                .map_err(|e| RainyError::InvalidInput(format!("读取备份失败: {e}")))?;
            let backup: ProfileBackup = serde_json::from_str(&text)
                .map_err(|e| RainyError::InvalidInput(format!("解析备份 JSON 失败: {e}")))?;
            let ov = ctrl.import_profile_backup(&backup)?;
            if json_mode {
                print_json!(&ov);
            } else {
                println!("已从 {} 恢复配置:", path.display());
                print_overview(&ov);
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("错误: {err}");
            ExitCode::FAILURE
        }
    }
}
