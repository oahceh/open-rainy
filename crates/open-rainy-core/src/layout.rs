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

pub const TOTAL_PHYSICAL_KEYS: usize = 81;
pub const KEYMAP_SLOTS: usize = 84;
pub const LAYER_COUNT: usize = 6;
pub const PROFILE_COUNT: usize = 4;
pub const ADVANCED_SLOT_COUNT: usize = 40;
pub const MACRO_SLOT_COUNT: usize = 20;
pub const MACRO_BIND_SLOT_COUNT: usize = 40;
pub const MACRO_BUFFER_SIZE: usize = 6556;
pub const MATRIX_LED_COUNT: usize = 49;

pub const PARAM_KEYMAP_LAYER0: u8 = 2;
pub const PARAM_ADVANCED_MODES: u8 = 8;
pub const PARAM_ADVANCED_RECORDS: u8 = 9;
pub const PARAM_MACRO_BIND_KEYS: u8 = 10;
pub const PARAM_MACRO_BIND_RECORDS: u8 = 11;
pub const PARAM_KEY_RGB: u8 = 48;
pub const PARAM_KEY_STATIC_FLAGS: u8 = 49;
pub const PARAM_LIGHT_MODE: u8 = 50;
pub const PARAM_MATRIX_RGB: u8 = 54;
pub const PARAM_MATRIX_FLAGS: u8 = 55;
pub const PARAM_MATRIX_MODE: u8 = 56;
pub const PARAM_DEBOUNCE_PRESS: u8 = 65;
pub const PARAM_DEBOUNCE_RELEASE: u8 = 66;
pub const PARAM_PROFILE_NAMES: u8 = 67;
pub const PARAM_FW_VERSION: u8 = 68;
pub const PARAM_CURRENT_PROFILE: u8 = 69;
pub const PARAM_EXTRA_PROFILES: u8 = 70;
pub const PARAM_SLEEP_SECONDS: u8 = 71;
pub const PARAM_LOW_BATTERY: u8 = 72;
pub const PARAM_REPORT_RATE: u8 = 78;
pub const PARAM_MACRO_ENABLED: u8 = 80;
pub const PARAM_MACRO_COUNTS: u8 = 81;
pub const PARAM_MACRO_OFFSETS: u8 = 82;
pub const PARAM_MACRO_ACTIONS: u8 = 83;
pub const PARAM_LIFETIME_KEYS: u8 = 129;
pub const PARAM_LIFETIME_UPTIME: u8 = 130;
pub const PARAM_MODULE_TYPE: u8 = 131;
pub const PARAM_INPUT_MODE: u8 = 135;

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
pub struct KnobActionDef {
    pub key_index: u8,
    pub name: &'static str,
    pub name_en: &'static str,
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

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeycodeDef {
    pub code: i16,
    pub label: &'static str,
    pub label_en: &'static str,
    pub group: &'static str,
    pub group_en: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixEffectDef {
    pub id: u8,
    pub name: &'static str,
    pub name_en: &'static str,
    pub description: &'static str,
    pub description_en: &'static str,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportRateDef {
    pub index: u8,
    pub hz: u16,
    pub label: &'static str,
    pub badge: &'static str,
    pub badge_en: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutInfo {
    pub keys: Vec<KeyDef>,
    pub knob_actions: Vec<KnobActionDef>,
    pub effects: Vec<EffectDef>,
    pub matrix_effects: Vec<MatrixEffectDef>,
    pub builtin_solid_presets: Vec<SolidPresetDef>,
    pub keycodes: Vec<KeycodeDef>,
    pub report_rates: Vec<ReportRateDef>,
    pub modifier_names: Vec<&'static str>,
    pub groups: BTreeMap<String, Vec<u8>>,
}

pub const KEYS: [KeyDef; TOTAL_PHYSICAL_KEYS] = [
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

pub const KNOB_ACTIONS: [KnobActionDef; 3] = [
    KnobActionDef { key_index: 81, name: "旋钮按下", name_en: "Knob Press" },
    KnobActionDef { key_index: 82, name: "旋钮顺时针", name_en: "Knob CW" },
    KnobActionDef { key_index: 83, name: "旋钮逆时针", name_en: "Knob CCW" },
];

pub const MODIFIER_NAMES: [&str; 8] = [
    "L-Ctrl", "L-Shift", "L-Alt", "L-Win", "R-Ctrl", "R-Shift", "R-Alt", "R-Win",
];

pub const REPORT_RATES: [ReportRateDef; 4] = [
    ReportRateDef { index: 0, hz: 8000, label: "8000 Hz", badge: "极速", badge_en: "Ultra" },
    ReportRateDef { index: 1, hz: 4000, label: "4000 Hz", badge: "超高", badge_en: "Pro" },
    ReportRateDef { index: 2, hz: 2000, label: "2000 Hz", badge: "高速", badge_en: "Fast" },
    ReportRateDef { index: 3, hz: 1000, label: "1000 Hz", badge: "标准", badge_en: "Standard" },
];

pub const DEFAULT_LAYER0: [i16; KEYMAP_SLOTS] = [
    41, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 74, 77,
    53, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 45, 46, 42, 76,
    43, 20, 26, 8, 21, 23, 28, 24, 12, 18, 19, 47, 48, 49, 75,
    57, 4, 22, 7, 9, 10, 11, 13, 14, 15, 51, 52, 40, 78,
    -7, 29, 27, 6, 25, 5, 17, 16, 54, 55, 56, -3, 82,
    -8, -5, -6, 44, 401, -4, 80, 81, 79,
    203, 201, 202,
];

pub const DEFAULT_LAYER1: [i16; KEYMAP_SLOTS] = [
    319, 221, 220, 212, 209, 208, 219, 206, 204, 207, 203, 202, 201, 74, 77,
    53, 354, 355, 356, 357, 358, 35, 36, 37, 38, 39, 45, 46, 353, 315,
    43, 20, 26, 8, 21, 23, 28, 24, 12, 18, 19, 47, 48, 313, 75,
    57, 351, 352, 7, 9, 10, 370, 13, 14, 15, 51, 52, 322, 78,
    -7, 29, 27, 6, 25, 5, 17, 16, 54, 55, 56, -3, 311,
    -8, 316, -6, 44, 401, -4, 318, 312, 317,
    203, 201, 202,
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

pub const MATRIX_EFFECTS: [MatrixEffectDef; 11] = [
    MatrixEffectDef { id: 1, name: "键影随行", name_en: "Key Shadow", description: "按下按键在灯板亮起并渐隐", description_en: "Matrix lights up and fades on keypress" },
    MatrixEffectDef { id: 2, name: "流光字牌", name_en: "WOB Marquee", description: "WOB 字母循环点亮", description_en: "Cycling WOB letter marquee" },
    MatrixEffectDef { id: 3, name: "心动节拍", name_en: "Heartbeat", description: "心形由小到大跳动", description_en: "Beating heart animation" },
    MatrixEffectDef { id: 4, name: "心之涟漪", name_en: "Heart Ripple", description: "心形涟漪 / 渐隐四连击", description_en: "Expanding and fading heart ripples" },
    MatrixEffectDef { id: 5, name: "吃豆精灵", name_en: "Pac-Man", description: "吃豆人追豆动画", description_en: "Pac-Man chasing pellets animation" },
    MatrixEffectDef { id: 6, name: "长剑出鞘", name_en: "Sword Slash", description: "剑出鞘 → 全闪 → 涟漪 → 剑收", description_en: "Sword draw, flash, and ripple" },
    MatrixEffectDef { id: 7, name: "准星扩散", name_en: "Crosshair Pulse", description: "准星呼吸扩散", description_en: "Pulsing crosshair expansion" },
    MatrixEffectDef { id: 8, name: "准星旋转", name_en: "Crosshair Spin", description: "准星旋转 / 中心闪 / 涟漪", description_en: "Spinning crosshair with center flash" },
    MatrixEffectDef { id: 9, name: "坦克大战", name_en: "Tank Battle", description: "坦克推进＋炮弹＋爆炸", description_en: "Tank advance, projectile, and explosion" },
    MatrixEffectDef { id: 10, name: "天气万象", name_en: "Weather Icons", description: "晴 / 云 / 雨 / 雷 / 雪图标循环", description_en: "Cycling sun, cloud, rain, thunder, snow" },
    MatrixEffectDef { id: 11, name: "细雨飘落", name_en: "Gentle Rain", description: "云朵＋雨点落下", description_en: "Clouds with falling raindrops" },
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

macro_rules! kc {
    ($code:expr, $label:expr, $label_en:expr, $group:expr, $group_en:expr) => {
        KeycodeDef {
            code: $code,
            label: $label,
            label_en: $label_en,
            group: $group,
            group_en: $group_en,
        }
    };
}

pub const KEYCODES: &[KeycodeDef] = &[
    // Modifiers (-8..-1)
    kc!(-8, "L-Ctrl", "L-Ctrl", "修饰键", "Modifiers"),
    kc!(-7, "L-Shift", "L-Shift", "修饰键", "Modifiers"),
    kc!(-6, "L-Alt", "L-Alt", "修饰键", "Modifiers"),
    kc!(-5, "L-Win", "L-Win", "修饰键", "Modifiers"),
    kc!(-4, "R-Ctrl", "R-Ctrl", "修饰键", "Modifiers"),
    kc!(-3, "R-Shift", "R-Shift", "修饰键", "Modifiers"),
    kc!(-2, "R-Alt", "R-Alt", "修饰键", "Modifiers"),
    kc!(-1, "R-Win", "R-Win", "修饰键", "Modifiers"),
    // Letters (4..=29)
    kc!(4, "A", "A", "字母", "Letters"),
    kc!(5, "B", "B", "字母", "Letters"),
    kc!(6, "C", "C", "字母", "Letters"),
    kc!(7, "D", "D", "字母", "Letters"),
    kc!(8, "E", "E", "字母", "Letters"),
    kc!(9, "F", "F", "字母", "Letters"),
    kc!(10, "G", "G", "字母", "Letters"),
    kc!(11, "H", "H", "字母", "Letters"),
    kc!(12, "I", "I", "字母", "Letters"),
    kc!(13, "J", "J", "字母", "Letters"),
    kc!(14, "K", "K", "字母", "Letters"),
    kc!(15, "L", "L", "字母", "Letters"),
    kc!(16, "M", "M", "字母", "Letters"),
    kc!(17, "N", "N", "字母", "Letters"),
    kc!(18, "O", "O", "字母", "Letters"),
    kc!(19, "P", "P", "字母", "Letters"),
    kc!(20, "Q", "Q", "字母", "Letters"),
    kc!(21, "R", "R", "字母", "Letters"),
    kc!(22, "S", "S", "字母", "Letters"),
    kc!(23, "T", "T", "字母", "Letters"),
    kc!(24, "U", "U", "字母", "Letters"),
    kc!(25, "V", "V", "字母", "Letters"),
    kc!(26, "W", "W", "字母", "Letters"),
    kc!(27, "X", "X", "字母", "Letters"),
    kc!(28, "Y", "Y", "字母", "Letters"),
    kc!(29, "Z", "Z", "字母", "Letters"),
    // Numbers (30..=39)
    kc!(30, "1", "1", "数字", "Numbers"),
    kc!(31, "2", "2", "数字", "Numbers"),
    kc!(32, "3", "3", "数字", "Numbers"),
    kc!(33, "4", "4", "数字", "Numbers"),
    kc!(34, "5", "5", "数字", "Numbers"),
    kc!(35, "6", "6", "数字", "Numbers"),
    kc!(36, "7", "7", "数字", "Numbers"),
    kc!(37, "8", "8", "数字", "Numbers"),
    kc!(38, "9", "9", "数字", "Numbers"),
    kc!(39, "0", "0", "数字", "Numbers"),
    // Basic punctuation & edits (40..=49, 51..=57, 101, 118, 1000)
    kc!(40, "Enter", "Enter", "基础", "Basic"),
    kc!(41, "Esc", "Esc", "基础", "Basic"),
    kc!(42, "Backspace", "Backspace", "基础", "Basic"),
    kc!(43, "Tab", "Tab", "基础", "Basic"),
    kc!(44, "Space", "Space", "基础", "Basic"),
    kc!(45, "-", "-", "基础", "Basic"),
    kc!(46, "=", "=", "基础", "Basic"),
    kc!(47, "[", "[", "基础", "Basic"),
    kc!(48, "]", "]", "基础", "Basic"),
    kc!(49, "\\", "\\", "基础", "Basic"),
    kc!(51, ";", ";", "基础", "Basic"),
    kc!(52, "'", "'", "基础", "Basic"),
    kc!(53, "`", "`", "基础", "Basic"),
    kc!(54, ",", ",", "基础", "Basic"),
    kc!(55, ".", ".", "基础", "Basic"),
    kc!(56, "/", "/", "基础", "Basic"),
    kc!(57, "CapsLock", "CapsLock", "基础", "Basic"),
    kc!(101, "Application", "App", "基础", "Basic"),
    kc!(118, "Menu", "Menu", "基础", "Basic"),
    kc!(1000, "空键", "Empty", "基础", "Basic"),
    // F1..F24
    kc!(58, "F1", "F1", "功能键", "Function"),
    kc!(59, "F2", "F2", "功能键", "Function"),
    kc!(60, "F3", "F3", "功能键", "Function"),
    kc!(61, "F4", "F4", "功能键", "Function"),
    kc!(62, "F5", "F5", "功能键", "Function"),
    kc!(63, "F6", "F6", "功能键", "Function"),
    kc!(64, "F7", "F7", "功能键", "Function"),
    kc!(65, "F8", "F8", "功能键", "Function"),
    kc!(66, "F9", "F9", "功能键", "Function"),
    kc!(67, "F10", "F10", "功能键", "Function"),
    kc!(68, "F11", "F11", "功能键", "Function"),
    kc!(69, "F12", "F12", "功能键", "Function"),
    kc!(104, "F13", "F13", "功能键", "Function"),
    kc!(105, "F14", "F14", "功能键", "Function"),
    kc!(106, "F15", "F15", "功能键", "Function"),
    kc!(107, "F16", "F16", "功能键", "Function"),
    kc!(108, "F17", "F17", "功能键", "Function"),
    kc!(109, "F18", "F18", "功能键", "Function"),
    kc!(110, "F19", "F19", "功能键", "Function"),
    kc!(111, "F20", "F20", "功能键", "Function"),
    kc!(112, "F21", "F21", "功能键", "Function"),
    kc!(113, "F22", "F22", "功能键", "Function"),
    kc!(114, "F23", "F23", "功能键", "Function"),
    kc!(115, "F24", "F24", "功能键", "Function"),
    // Navigation (70..=82)
    kc!(70, "PrintScreen", "PrtSc", "导航", "Navigation"),
    kc!(71, "ScrollLock", "ScrLk", "导航", "Navigation"),
    kc!(72, "Pause", "Pause", "导航", "Navigation"),
    kc!(73, "Insert", "Insert", "导航", "Navigation"),
    kc!(74, "Home", "Home", "导航", "Navigation"),
    kc!(75, "PageUp", "PgUp", "导航", "Navigation"),
    kc!(76, "Delete", "Delete", "导航", "Navigation"),
    kc!(77, "End", "End", "导航", "Navigation"),
    kc!(78, "PageDown", "PgDn", "导航", "Navigation"),
    kc!(79, "→", "Right", "导航", "Navigation"),
    kc!(80, "←", "Left", "导航", "Navigation"),
    kc!(81, "↓", "Down", "导航", "Navigation"),
    kc!(82, "↑", "Up", "导航", "Navigation"),
    // Numpad (83..=99)
    kc!(83, "NumLock", "NumLock", "小键盘", "Numpad"),
    kc!(84, "Num /", "Num /", "小键盘", "Numpad"),
    kc!(85, "Num *", "Num *", "小键盘", "Numpad"),
    kc!(86, "Num -", "Num -", "小键盘", "Numpad"),
    kc!(87, "Num +", "Num +", "小键盘", "Numpad"),
    kc!(88, "Num Enter", "Num Enter", "小键盘", "Numpad"),
    kc!(89, "Num 1", "Num 1", "小键盘", "Numpad"),
    kc!(90, "Num 2", "Num 2", "小键盘", "Numpad"),
    kc!(91, "Num 3", "Num 3", "小键盘", "Numpad"),
    kc!(92, "Num 4", "Num 4", "小键盘", "Numpad"),
    kc!(93, "Num 5", "Num 5", "小键盘", "Numpad"),
    kc!(94, "Num 6", "Num 6", "小键盘", "Numpad"),
    kc!(95, "Num 7", "Num 7", "小键盘", "Numpad"),
    kc!(96, "Num 8", "Num 8", "小键盘", "Numpad"),
    kc!(97, "Num 9", "Num 9", "小键盘", "Numpad"),
    kc!(98, "Num 0", "Num 0", "小键盘", "Numpad"),
    kc!(99, "Num .", "Num .", "小键盘", "Numpad"),
    // Media & System (201..=224)
    kc!(201, "音量 +", "Vol +", "媒体与系统", "Media & System"),
    kc!(202, "音量 -", "Vol -", "媒体与系统", "Media & System"),
    kc!(203, "静音", "Mute", "媒体与系统", "Media & System"),
    kc!(204, "播放 / 暂停", "Play / Pause", "媒体与系统", "Media & System"),
    kc!(205, "停止播放", "Stop", "媒体与系统", "Media & System"),
    kc!(206, "上一曲", "Prev Track", "媒体与系统", "Media & System"),
    kc!(207, "下一曲", "Next Track", "媒体与系统", "Media & System"),
    kc!(208, "计算器", "Calculator", "媒体与系统", "Media & System"),
    kc!(209, "邮件", "Mail", "媒体与系统", "Media & System"),
    kc!(210, "Explorer", "Explorer", "媒体与系统", "Media & System"),
    kc!(211, "浏览器搜索", "Web Search", "媒体与系统", "Media & System"),
    kc!(212, "浏览器主页", "Web Home", "媒体与系统", "Media & System"),
    kc!(213, "浏览器后退", "Web Back", "媒体与系统", "Media & System"),
    kc!(214, "浏览器停止", "Web Stop", "媒体与系统", "Media & System"),
    kc!(215, "浏览器前进", "Web Forward", "媒体与系统", "Media & System"),
    kc!(216, "浏览器刷新", "Web Refresh", "媒体与系统", "Media & System"),
    kc!(217, "浏览器书签", "Web Bookmarks", "媒体与系统", "Media & System"),
    kc!(218, "控制面板", "Control Panel", "媒体与系统", "Media & System"),
    kc!(219, "媒体播放器", "Media Player", "媒体与系统", "Media & System"),
    kc!(220, "屏幕亮度 +", "Screen Bright +", "媒体与系统", "Media & System"),
    kc!(221, "屏幕亮度 -", "Screen Bright -", "媒体与系统", "Media & System"),
    kc!(222, "Mac Launchpad", "Mac Launchpad", "媒体与系统", "Media & System"),
    kc!(223, "Mac Mission Control", "Mac Mission Ctrl", "媒体与系统", "Media & System"),
    kc!(224, "Mac Assistant", "Mac Siri", "媒体与系统", "Media & System"),
    // Mouse (251..=255)
    kc!(251, "鼠标左键", "Mouse Left", "鼠标", "Mouse"),
    kc!(252, "鼠标右键", "Mouse Right", "鼠标", "Mouse"),
    kc!(253, "鼠标中键", "Mouse Middle", "鼠标", "Mouse"),
    kc!(254, "鼠标侧键 4", "Mouse Back", "鼠标", "Mouse"),
    kc!(255, "鼠标侧键 5", "Mouse Forward", "鼠标", "Mouse"),
    // Device functions
    kc!(306, "Esc / ~", "Esc / ~", "设备功能", "Device"),
    kc!(307, "配置 1", "Profile 1", "设备功能", "Device"),
    kc!(308, "配置 2", "Profile 2", "设备功能", "Device"),
    kc!(309, "配置 3", "Profile 3", "设备功能", "Device"),
    kc!(310, "配置 4", "Profile 4", "设备功能", "Device"),
    kc!(311, "键灯亮度 +", "LED Bright +", "设备功能", "Device"),
    kc!(312, "键灯亮度 -", "LED Bright -", "设备功能", "Device"),
    kc!(313, "下一灯效", "Next Effect", "设备功能", "Device"),
    kc!(314, "上一灯效", "Prev Effect", "设备功能", "Device"),
    kc!(315, "键灯开关", "LED Toggle", "设备功能", "Device"),
    kc!(316, "Win 锁", "Win Lock", "设备功能", "Device"),
    kc!(317, "灯效速度 +", "LED Speed +", "设备功能", "Device"),
    kc!(318, "灯效速度 -", "LED Speed -", "设备功能", "Device"),
    kc!(319, "恢复出厂", "Factory Reset", "设备功能", "Device"),
    kc!(322, "键灯颜色切换", "LED Color Cycle", "设备功能", "Device"),
    kc!(339, "旋钮功能切换", "Knob Mode Cycle", "设备功能", "Device"),
    kc!(351, "Win 模式", "Win Mode", "设备功能", "Device"),
    kc!(352, "Mac 模式", "Mac Mode", "设备功能", "Device"),
    kc!(353, "显示电量", "Battery Level", "设备功能", "Device"),
    kc!(354, "蓝牙 1", "BT 1", "设备功能", "Device"),
    kc!(355, "蓝牙 2", "BT 2", "设备功能", "Device"),
    kc!(356, "蓝牙 3", "BT 3", "设备功能", "Device"),
    kc!(357, "2.4G 模式", "2.4G Mode", "设备功能", "Device"),
    kc!(358, "USB 模式", "USB Mode", "设备功能", "Device"),
    kc!(370, "USB 回报率切换", "Report Rate Cycle", "设备功能", "Device"),
    // Layers & Macro Control
    kc!(401, "Fn 1", "Fn 1", "层功能", "Layers"),
    kc!(402, "Fn 2", "Fn 2", "层功能", "Layers"),
    kc!(403, "Fn 3", "Fn 3", "层功能", "Layers"),
    kc!(404, "Fn 4", "Fn 4", "层功能", "Layers"),
    kc!(405, "Fn 5", "Fn 5", "层功能", "Layers"),
    kc!(171, "中止宏", "Stop Macro", "宏控制", "Macro"),
];

pub fn effect_by_id(id: u8) -> Option<&'static EffectDef> {
    EFFECTS.iter().find(|e| e.id == id)
}

pub fn matrix_effect_by_id(id: u8) -> Option<&'static MatrixEffectDef> {
    MATRIX_EFFECTS.iter().find(|e| e.id == id)
}

pub fn report_rate_by_index(index: u8) -> Option<&'static ReportRateDef> {
    REPORT_RATES.iter().find(|r| r.index == index)
}

pub fn keycode_label(code: i16, lang_en: bool) -> String {
    if (151..=170).contains(&code) {
        let slot = code - 150;
        return if lang_en {
            format!("Macro {slot}")
        } else {
            format!("宏 {slot}")
        };
    }
    if let Some(def) = KEYCODES.iter().find(|k| k.code == code) {
        return if lang_en {
            def.label_en.to_string()
        } else {
            def.label.to_string()
        };
    }
    if lang_en {
        format!("Key {code}")
    } else {
        format!("键码 {code}")
    }
}

/// Checks whether `(layer, key_index)` is protected by firmware rules.
/// - Layer 0 protects `76` (`Fn`)
/// - Layer 1 protects system/wireless/lighting hardware slots `{0, 16..=20, 28, 29, 43, 46, 47, 51, 57, 71, 73, 78..=80}`
/// - Layer 3 protects firmware-managed numpad slots
pub fn is_reserved_key(layer: u8, key_index: u8) -> bool {
    match layer {
        0 => key_index == 76,
        1 => matches!(
            key_index,
            0 | 16 | 17 | 18 | 19 | 20 | 28 | 29 | 43 | 46 | 47 | 51 | 57 | 71 | 73 | 78 | 79 | 80
        ),
        3 => matches!(
            key_index,
            23 | 24 | 25 | 37 | 38 | 39 | 40 | 52 | 53 | 54 | 55 | 57 | 65 | 66 | 67 | 68 | 69
        ),
        _ => false,
    }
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
        knob_actions: KNOB_ACTIONS.to_vec(),
        effects: EFFECTS.to_vec(),
        matrix_effects: MATRIX_EFFECTS.to_vec(),
        builtin_solid_presets: BUILTIN_SOLID_PRESETS.to_vec(),
        keycodes: KEYCODES.to_vec(),
        report_rates: REPORT_RATES.to_vec(),
        modifier_names: MODIFIER_NAMES.to_vec(),
        groups: key_groups(),
    }
}
