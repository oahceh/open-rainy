use clap::{Parser, Subcommand};
use open_rainy_core::{
    parse_color, rgb_to_hex, ConnectionKind, DynamicEffectPatch, KeyboardStatus, Rainy75Controller,
    RainyError, EFFECTS,
};
use std::collections::BTreeMap;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "open-rainy",
    version,
    about = "Open Rainy - Rainy75 V2 灯光控制命令行工具 (支持纯色常亮、动态灯效、亮度调节)"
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
    /// 列出全部 34 种内置动态灯效编号
    Effects,
    /// 设置全键单色常亮 (支持 #FFFFFF、255,228,181、纯白、冰蓝等)
    Solid {
        /// 目标颜色 (#RRGGBB / R,G,B / 颜色名)
        color: String,
        /// 可选同时设置亮度 (0..100)
        #[arg(short, long)]
        brightness: Option<u8>,
    },
    /// 切换到内置动态灯效 (1..34)
    Dynamic {
        /// 灯效编号 (1..34)
        mode: u8,
        /// 单色灯效颜色
        #[arg(short, long)]
        color: Option<String>,
        /// 使用七彩模式
        #[arg(long)]
        rainbow: bool,
        /// 亮度 (0..100)
        #[arg(short, long)]
        brightness: Option<u8>,
        /// 速度 (0..100)
        #[arg(short, long)]
        speed: Option<u8>,
        /// 方向 (0=左, 1=右)
        #[arg(long)]
        dir: Option<u8>,
        /// 保留现有逐键静态覆盖
        #[arg(long)]
        keep_static: bool,
    },
    /// 清除全部逐键静态覆盖，恢复当前动态灯效
    ClearStatic,
    /// 设置整体背光亮度 (0..100)
    Brightness {
        /// 亮度百分比 (0..100)
        value: u8,
    },
    /// 开启键盘背光
    On,
    /// 关闭键盘背光
    Off,
}

fn print_status(st: &KeyboardStatus) {
    let conn = match st.connection {
        ConnectionKind::Wireless24G => "2.4G 无线",
        ConnectionKind::Usb => "USB 有线",
    };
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
        st.product_name, conn, st.profile, bat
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

fn run(cli: Cli) -> Result<(), RainyError> {
    if matches!(cli.command, Commands::Effects) {
        if cli.json {
            let json = serde_json::to_string_pretty(&EFFECTS.to_vec())
                .map_err(|e| RainyError::Protocol(e.to_string()))?;
            println!("{json}");
        } else {
            print_effects();
        }
        return Ok(());
    }

    let ctrl = Rainy75Controller::new();
    let st = match cli.command {
        Commands::Effects => unreachable!(),
        Commands::Status => ctrl.read_status()?,
        Commands::Solid { color, brightness } => {
            let (r, g, b) = parse_color(&color)?;
            let st = ctrl.set_solid_color(r, g, b, brightness)?;
            if !cli.json {
                println!("已设置全键纯色常亮: {}", rgb_to_hex(r, g, b));
            }
            st
        }
        Commands::Dynamic {
            mode,
            color,
            rainbow,
            brightness,
            speed,
            dir,
            keep_static,
        } => {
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
            if !cli.json {
                println!("已切换动态灯效 #{} ({})", st.mode, st.mode_name);
            }
            st
        }
        Commands::ClearStatic => {
            let st = ctrl.clear_static(None)?;
            if !cli.json {
                println!("已清除全部逐键静态覆盖");
            }
            st
        }
        Commands::Brightness { value } => {
            let st = ctrl.set_brightness(value)?;
            if !cli.json {
                println!("已设置亮度: {}%", st.brightness_pct);
            }
            st
        }
        Commands::On => {
            let st = ctrl.set_power(true)?;
            if !cli.json {
                println!("背光已开启");
            }
            st
        }
        Commands::Off => {
            let st = ctrl.set_power(false)?;
            if !cli.json {
                println!("背光已关闭");
            }
            st
        }
    };

    if cli.json {
        let json = serde_json::to_string_pretty(&st)
            .map_err(|e| RainyError::Protocol(e.to_string()))?;
        println!("{json}");
    } else {
        print_status(&st);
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
