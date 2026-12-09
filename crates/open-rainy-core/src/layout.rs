use serde::Serialize;
use std::collections::BTreeMap;

pub const VID: u16 = 0x36B0;
pub const PID_USB: u16 = 0x3075;
pub const PID_WIRELESS: u16 = 0x3071;
pub const USAGE_PAGE: u16 = 0xFF60;
pub const USAGE: u16 = 0x0061;
pub const REPORT_SIZE: usize = 257;

pub const TOTAL_LEDS: usize = 82;
pub const CAPS_PRIMARY_LED: usize = 45;
pub const CAPS_COMPANION_LED: usize = 46;
pub const MAX_BRIGHTNESS_RAW: u8 = 240;

pub const PARAM_KEY_RGB: u8 = 48;
pub const PARAM_KEY_STATIC_FLAGS: u8 = 49;
pub const PARAM_LIGHT_MODE: u8 = 50;
pub const PARAM_CURRENT_PROFILE: u8 = 69;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyDef {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub key_index: u8,
    pub light_index: u8,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectDef {
    pub id: u8,
    pub name: &'static str,
    pub name_en: &'static str,
    pub description: &'static str,
    pub description_en: &'static str,
    pub category: &'static str,
    pub category_en: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SolidPresetDef {
    pub id: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub hex: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutInfo {
    pub keys: Vec<KeyDef>,
    pub effects: Vec<EffectDef>,
    pub builtin_solid_presets: Vec<SolidPresetDef>,
    pub groups: BTreeMap<String, Vec<u8>>,
}

pub const KEYS: [KeyDef; 81] = [
    KeyDef { name: "Esc", x: 0.0, y: 0.0, w: 1.0, h: 1.0, key_index: 0, light_index: 0 },
    KeyDef { name: "F1", x: 1.25, y: 0.0, w: 1.0, h: 1.0, key_index: 1, light_index: 1 },
    KeyDef { name: "F2", x: 2.25, y: 0.0, w: 1.0, h: 1.0, key_index: 2, light_index: 2 },
    KeyDef { name: "F3", x: 3.25, y: 0.0, w: 1.0, h: 1.0, key_index: 3, light_index: 3 },
    KeyDef { name: "F4", x: 4.25, y: 0.0, w: 1.0, h: 1.0, key_index: 4, light_index: 4 },
    KeyDef { name: "F5", x: 5.5, y: 0.0, w: 1.0, h: 1.0, key_index: 5, light_index: 5 },
    KeyDef { name: "F6", x: 6.5, y: 0.0, w: 1.0, h: 1.0, key_index: 6, light_index: 6 },
    KeyDef { name: "F7", x: 7.5, y: 0.0, w: 1.0, h: 1.0, key_index: 7, light_index: 7 },
    KeyDef { name: "F8", x: 8.5, y: 0.0, w: 1.0, h: 1.0, key_index: 8, light_index: 8 },
    KeyDef { name: "F9", x: 9.75, y: 0.0, w: 1.0, h: 1.0, key_index: 9, light_index: 9 },
    KeyDef { name: "F10", x: 10.75, y: 0.0, w: 1.0, h: 1.0, key_index: 10, light_index: 10 },
    KeyDef { name: "F11", x: 11.75, y: 0.0, w: 1.0, h: 1.0, key_index: 11, light_index: 11 },
    KeyDef { name: "F12", x: 12.75, y: 0.0, w: 1.0, h: 1.0, key_index: 12, light_index: 12 },
    KeyDef { name: "Home", x: 14.0, y: 0.0, w: 1.0, h: 1.0, key_index: 13, light_index: 13 },
    KeyDef { name: "End", x: 15.0, y: 0.0, w: 1.0, h: 1.0, key_index: 14, light_index: 14 },
    KeyDef { name: "~", x: 0.0, y: 1.25, w: 1.0, h: 1.0, key_index: 15, light_index: 15 },
    KeyDef { name: "1", x: 1.0, y: 1.25, w: 1.0, h: 1.0, key_index: 16, light_index: 16 },
    KeyDef { name: "2", x: 2.0, y: 1.25, w: 1.0, h: 1.0, key_index: 17, light_index: 17 },
    KeyDef { name: "3", x: 3.0, y: 1.25, w: 1.0, h: 1.0, key_index: 18, light_index: 18 },
    KeyDef { name: "4", x: 4.0, y: 1.25, w: 1.0, h: 1.0, key_index: 19, light_index: 19 },
    KeyDef { name: "5", x: 5.0, y: 1.25, w: 1.0, h: 1.0, key_index: 20, light_index: 20 },
    KeyDef { name: "6", x: 6.0, y: 1.25, w: 1.0, h: 1.0, key_index: 21, light_index: 21 },
    KeyDef { name: "7", x: 7.0, y: 1.25, w: 1.0, h: 1.0, key_index: 22, light_index: 22 },
    KeyDef { name: "8", x: 8.0, y: 1.25, w: 1.0, h: 1.0, key_index: 23, light_index: 23 },
    KeyDef { name: "9", x: 9.0, y: 1.25, w: 1.0, h: 1.0, key_index: 24, light_index: 24 },
    KeyDef { name: "0", x: 10.0, y: 1.25, w: 1.0, h: 1.0, key_index: 25, light_index: 25 },
    KeyDef { name: "-", x: 11.0, y: 1.25, w: 1.0, h: 1.0, key_index: 26, light_index: 26 },
    KeyDef { name: "+", x: 12.0, y: 1.25, w: 1.0, h: 1.0, key_index: 27, light_index: 27 },
    KeyDef { name: "Backspace", x: 13.0, y: 1.25, w: 2.0, h: 1.0, key_index: 28, light_index: 28 },
    KeyDef { name: "Delete", x: 15.0, y: 1.25, w: 1.0, h: 1.0, key_index: 29, light_index: 29 },
    KeyDef { name: "Tab", x: 0.0, y: 2.25, w: 1.5, h: 1.0, key_index: 30, light_index: 30 },
    KeyDef { name: "Q", x: 1.5, y: 2.25, w: 1.0, h: 1.0, key_index: 31, light_index: 31 },
    KeyDef { name: "W", x: 2.5, y: 2.25, w: 1.0, h: 1.0, key_index: 32, light_index: 32 },
    KeyDef { name: "E", x: 3.5, y: 2.25, w: 1.0, h: 1.0, key_index: 33, light_index: 33 },
    KeyDef { name: "R", x: 4.5, y: 2.25, w: 1.0, h: 1.0, key_index: 34, light_index: 34 },
    KeyDef { name: "T", x: 5.5, y: 2.25, w: 1.0, h: 1.0, key_index: 35, light_index: 35 },
    KeyDef { name: "Y", x: 6.5, y: 2.25, w: 1.0, h: 1.0, key_index: 36, light_index: 36 },
    KeyDef { name: "U", x: 7.5, y: 2.25, w: 1.0, h: 1.0, key_index: 37, light_index: 37 },
    KeyDef { name: "I", x: 8.5, y: 2.25, w: 1.0, h: 1.0, key_index: 38, light_index: 38 },
    KeyDef { name: "O", x: 9.5, y: 2.25, w: 1.0, h: 1.0, key_index: 39, light_index: 39 },
    KeyDef { name: "P", x: 10.5, y: 2.25, w: 1.0, h: 1.0, key_index: 40, light_index: 40 },
    KeyDef { name: "[", x: 11.5, y: 2.25, w: 1.0, h: 1.0, key_index: 41, light_index: 41 },
    KeyDef { name: "]", x: 12.5, y: 2.25, w: 1.0, h: 1.0, key_index: 42, light_index: 42 },
    KeyDef { name: "\\", x: 13.5, y: 2.25, w: 1.5, h: 1.0, key_index: 43, light_index: 43 },
    KeyDef { name: "PgUp", x: 15.0, y: 2.25, w: 1.0, h: 1.0, key_index: 44, light_index: 44 },
    KeyDef { name: "Caps", x: 0.0, y: 3.25, w: 1.75, h: 1.0, key_index: 45, light_index: 45 },
    KeyDef { name: "A", x: 1.75, y: 3.25, w: 1.0, h: 1.0, key_index: 46, light_index: 47 },
    KeyDef { name: "S", x: 2.75, y: 3.25, w: 1.0, h: 1.0, key_index: 47, light_index: 48 },
    KeyDef { name: "D", x: 3.75, y: 3.25, w: 1.0, h: 1.0, key_index: 48, light_index: 49 },
    KeyDef { name: "F", x: 4.75, y: 3.25, w: 1.0, h: 1.0, key_index: 49, light_index: 50 },
    KeyDef { name: "G", x: 5.75, y: 3.25, w: 1.0, h: 1.0, key_index: 50, light_index: 51 },
    KeyDef { name: "H", x: 6.75, y: 3.25, w: 1.0, h: 1.0, key_index: 51, light_index: 52 },
    KeyDef { name: "J", x: 7.75, y: 3.25, w: 1.0, h: 1.0, key_index: 52, light_index: 53 },
    KeyDef { name: "K", x: 8.75, y: 3.25, w: 1.0, h: 1.0, key_index: 53, light_index: 54 },
    KeyDef { name: "L", x: 9.75, y: 3.25, w: 1.0, h: 1.0, key_index: 54, light_index: 55 },
    KeyDef { name: ";", x: 10.75, y: 3.25, w: 1.0, h: 1.0, key_index: 55, light_index: 56 },
    KeyDef { name: "'", x: 11.75, y: 3.25, w: 1.0, h: 1.0, key_index: 56, light_index: 57 },
    KeyDef { name: "Enter", x: 12.75, y: 3.25, w: 2.25, h: 1.0, key_index: 57, light_index: 58 },
    KeyDef { name: "PgDn", x: 15.0, y: 3.25, w: 1.0, h: 1.0, key_index: 58, light_index: 59 },
    KeyDef { name: "L-Shift", x: 0.0, y: 4.25, w: 2.25, h: 1.0, key_index: 59, light_index: 60 },
    KeyDef { name: "Z", x: 2.25, y: 4.25, w: 1.0, h: 1.0, key_index: 60, light_index: 61 },
    KeyDef { name: "X", x: 3.25, y: 4.25, w: 1.0, h: 1.0, key_index: 61, light_index: 62 },
    KeyDef { name: "C", x: 4.25, y: 4.25, w: 1.0, h: 1.0, key_index: 62, light_index: 63 },
    KeyDef { name: "V", x: 5.25, y: 4.25, w: 1.0, h: 1.0, key_index: 63, light_index: 64 },
    KeyDef { name: "B", x: 6.25, y: 4.25, w: 1.0, h: 1.0, key_index: 64, light_index: 65 },
    KeyDef { name: "N", x: 7.25, y: 4.25, w: 1.0, h: 1.0, key_index: 65, light_index: 66 },
    KeyDef { name: "M", x: 8.25, y: 4.25, w: 1.0, h: 1.0, key_index: 66, light_index: 67 },
    KeyDef { name: "<", x: 9.25, y: 4.25, w: 1.0, h: 1.0, key_index: 67, light_index: 68 },
    KeyDef { name: ">", x: 10.25, y: 4.25, w: 1.0, h: 1.0, key_index: 68, light_index: 69 },
    KeyDef { name: "?", x: 11.25, y: 4.25, w: 1.0, h: 1.0, key_index: 69, light_index: 70 },
    KeyDef { name: "R-Shift", x: 12.25, y: 4.25, w: 1.75, h: 1.0, key_index: 70, light_index: 71 },
    KeyDef { name: "↑", x: 14.0, y: 4.25, w: 1.0, h: 1.0, key_index: 71, light_index: 72 },
    KeyDef { name: "L-Ctrl", x: 0.0, y: 5.25, w: 1.25, h: 1.0, key_index: 72, light_index: 73 },
    KeyDef { name: "L-Win", x: 1.25, y: 5.25, w: 1.25, h: 1.0, key_index: 73, light_index: 74 },
    KeyDef { name: "L-Alt", x: 2.5, y: 5.25, w: 1.25, h: 1.0, key_index: 74, light_index: 75 },
    KeyDef { name: "Space", x: 3.75, y: 5.25, w: 6.25, h: 1.0, key_index: 75, light_index: 76 },
    KeyDef { name: "Fn", x: 10.0, y: 5.25, w: 1.25, h: 1.0, key_index: 76, light_index: 77 },
    KeyDef { name: "R-Ctrl", x: 11.25, y: 5.25, w: 1.25, h: 1.0, key_index: 77, light_index: 78 },
    KeyDef { name: "←", x: 13.0, y: 5.25, w: 1.0, h: 1.0, key_index: 78, light_index: 79 },
    KeyDef { name: "↓", x: 14.0, y: 5.25, w: 1.0, h: 1.0, key_index: 79, light_index: 80 },
    KeyDef { name: "→", x: 15.0, y: 5.25, w: 1.0, h: 1.0, key_index: 80, light_index: 81 },
];

pub const EFFECTS: [EffectDef; 34] = [
    EffectDef { id: 1, name: "呼吸", name_en: "Breathing", description: "单色整体明暗呼吸", description_en: "Single-color smooth breathing", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 2, name: "常亮浪潮", name_en: "Steady Wave", description: "常亮状态下涌现浪潮", description_en: "Wave emerging over lit keys", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 3, name: "黑夜浪潮", name_en: "Night Wave", description: "黑夜状态下涌现浪潮", description_en: "Wave emerging from dark", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 4, name: "常亮风车", name_en: "Steady Pinwheel", description: "常亮状态下三叶风车旋转", description_en: "Spinning pinwheel over lit keys", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 5, name: "黑夜风车", name_en: "Night Pinwheel", description: "黑夜状态下三叶风车旋转", description_en: "Spinning pinwheel from dark", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 6, name: "浓淡漩涡", name_en: "Steady Vortex", description: "常亮状态下螺旋旋转", description_en: "Spiral gradient over lit keys", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 7, name: "明暗漩涡", name_en: "Night Vortex", description: "黑夜状态下螺旋旋转", description_en: "Spiral gradient from dark", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 34, name: "潺潺溪流", name_en: "Flowing Stream", description: "按位置偏移的河流感", description_en: "Positional flowing shimmer", category: "单色系", category_en: "Monochrome" },
    EffectDef { id: 8, name: "色相轮转", name_en: "Hue Cycle", description: "全局单色循环流转", description_en: "Global smooth hue rotation", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 9, name: "彩虹横流", name_en: "Horizontal Rainbow", description: "彩虹渐变自左向右", description_en: "Rainbow wave left to right", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 10, name: "彩虹倾泻", name_en: "Vertical Rainbow", description: "彩虹渐变自上而下", description_en: "Rainbow cascade top to bottom", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 11, name: "箭羽流光", name_en: "Chevron Flow", description: "箭头光带滚动", description_en: "Scrolling chevron bands", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 12, name: "彩虹归心", name_en: "Rainbow Converge", description: "彩虹由外向内收拢", description_en: "Rainbow rings converging inward", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 13, name: "双虹聚心", name_en: "Dual Rainbow", description: "双彩虹对冲聚合", description_en: "Dual opposing rainbow convergence", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 14, name: "彩虹风车", name_en: "Rainbow Pinwheel", description: "彩虹风车绕中心旋转", description_en: "Rotating rainbow pinwheel", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 15, name: "彩虹漩涡", name_en: "Rainbow Vortex", description: "彩虹螺旋绕中心旋转", description_en: "Rotating rainbow spiral", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 16, name: "双生风车", name_en: "Twin Pinwheels", description: "左右半区各自转风车", description_en: "Twin pinwheels on left/right halves", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 17, name: "繁花盛开", name_en: "Blossom", description: "双向对冲如花开", description_en: "Bidirectional blooming gradient", category: "彩虹系", category_en: "Rainbow" },
    EffectDef { id: 18, name: "星雨慢闪", name_en: "Soft Raindrops", description: "随机单键变色的雨滴", description_en: "Gentle random color raindrops", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 19, name: "彩豆雨落", name_en: "Prism Rain", description: "随机变色兼亮浓淡", description_en: "Varied brightness color drops", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 20, name: "色相摇摆", name_en: "Hue Pendulum", description: "色相左右钟摆推移", description_en: "Pendulum hue swing", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 21, name: "色相波涛", name_en: "Hue Surge", description: "色相波浪回涌", description_en: "Surging hue waves", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 22, name: "像素落雨", name_en: "Pixel Rain", description: "随机点亮随机色", description_en: "Random pixel drops", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 23, name: "逐点流光", name_en: "Matrix Trail", description: "沿灯带走线脉冲", description_en: "Sequential LED strip pulse", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 24, name: "分形脉冲", name_en: "Fractal Pulse", description: "分形填充向外脉冲", description_en: "Outward fractal pulse", category: "灵动系", category_en: "Ambient" },
    EffectDef { id: 25, name: "热力键图", name_en: "Heatmap", description: "按下按键小范围亮起", description_en: "Local glow around pressed keys", category: "游戏系", category_en: "Gaming" },
    EffectDef { id: 26, name: "弹无虚发", name_en: "Whack-a-Mole", description: "打靶精准度反馈（点击熄灭）", description_en: "Hit target keys to extinguish", category: "游戏系", category_en: "Gaming" },
    EffectDef { id: 27, name: "指尖微光", name_en: "Reactive Fade", description: "单色轻触即亮渐隐", description_en: "Key lights on press and fades", category: "响应系", category_en: "Reactive" },
    EffectDef { id: 28, name: "一触即发", name_en: "Reactive Shift", description: "单色响应并色相偏移", description_en: "Reactive press with hue shift", category: "响应系", category_en: "Reactive" },
    EffectDef { id: 29, name: "十字追光", name_en: "Crosshair", description: "同列同行十字响应", description_en: "Row & column crosshair flash", category: "响应系", category_en: "Reactive" },
    EffectDef { id: 30, name: "彩浪飞溅", name_en: "Color Splash", description: "全彩由按键溅开", description_en: "Full-color splash from keypress", category: "响应系", category_en: "Reactive" },
    EffectDef { id: 31, name: "繁星点点", name_en: "Starlight", description: "随机星闪保持设定色", description_en: "Twinkling stars in set hue", category: "星光系", category_en: "Starlight" },
    EffectDef { id: 32, name: "双色星语", name_en: "Dual Starlight", description: "双色相随机星闪", description_en: "Dual-hue random starlight", category: "星光系", category_en: "Starlight" },
    EffectDef { id: 33, name: "常亮星语", name_en: "Steady Starlight", description: "常亮状态下随机星闪", description_en: "Starlight twinkle over lit base", category: "星光系", category_en: "Starlight" },
];

pub const BUILTIN_SOLID_PRESETS: [SolidPresetDef; 10] = [
    SolidPresetDef { id: "solid-white", name: "纯白", name_en: "Pure White", hex: "#ffffff" },
    SolidPresetDef { id: "solid-warm", name: "暖白", name_en: "Warm White", hex: "#ffe4b5" },
    SolidPresetDef { id: "solid-ice", name: "冰蓝", name_en: "Ice Blue", hex: "#00d4ff" },
    SolidPresetDef { id: "solid-sea", name: "海蓝", name_en: "Royal Blue", hex: "#2d60ff" },
    SolidPresetDef { id: "solid-emerald", name: "翡翠绿", name_en: "Emerald", hex: "#00e676" },
    SolidPresetDef { id: "solid-mint", name: "薄荷青", name_en: "Mint", hex: "#2ee6c5" },
    SolidPresetDef { id: "solid-amber", name: "琥珀橙", name_en: "Amber", hex: "#ff9100" },
    SolidPresetDef { id: "solid-sakura", name: "樱花粉", name_en: "Sakura", hex: "#ff5c8a" },
    SolidPresetDef { id: "solid-violet", name: "紫罗兰", name_en: "Violet", hex: "#a855f7" },
    SolidPresetDef { id: "solid-red", name: "烈焰红", name_en: "Crimson", hex: "#ff2a2a" },
];

pub fn effect_by_id(id: u8) -> Option<&'static EffectDef> {
    EFFECTS.iter().find(|e| e.id == id)
}

fn find_light_index(name: &str) -> u8 {
    KEYS.iter()
        .find(|k| k.name == name)
        .map(|k| k.light_index)
        .expect("known key name in KEYS")
}

pub fn key_groups() -> BTreeMap<String, Vec<u8>> {
    let mut groups = BTreeMap::new();
    groups.insert("all".to_string(), (0..TOTAL_LEDS as u8).collect());

    let alphas = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
        .chars()
        .map(|c| {
            let mut buf = [0u8; 4];
            let s = c.encode_utf8(&mut buf);
            find_light_index(s)
        })
        .collect();
    groups.insert("alphas".to_string(), alphas);

    groups.insert(
        "wasd".to_string(),
        ["W", "A", "S", "D"].iter().map(|n| find_light_index(n)).collect(),
    );
    groups.insert(
        "arrows".to_string(),
        ["↑", "←", "↓", "→"].iter().map(|n| find_light_index(n)).collect(),
    );
    groups.insert(
        "fn_row".to_string(),
        (1..=12).map(|i| find_light_index(&format!("F{i}"))).collect(),
    );
    groups.insert(
        "numbers".to_string(),
        ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "+"]
            .iter()
            .map(|n| find_light_index(n))
            .collect(),
    );
    groups.insert(
        "nav".to_string(),
        ["Home", "End", "Delete", "PgUp", "PgDn"]
            .iter()
            .map(|n| find_light_index(n))
            .collect(),
    );
    groups
}

pub fn layout_info() -> LayoutInfo {
    LayoutInfo {
        keys: KEYS.to_vec(),
        effects: EFFECTS.to_vec(),
        builtin_solid_presets: BUILTIN_SOLID_PRESETS.to_vec(),
        groups: key_groups(),
    }
}
