use crate::layout::{
    CAPS_COMPANION_LED, CAPS_PRIMARY_LED, LAYER_COUNT, MACRO_BUFFER_SIZE, MACRO_SLOT_COUNT,
    MAX_BRIGHTNESS_RAW, PROFILE_COUNT, TOTAL_LEDS, TOTAL_PHYSICAL_KEYS,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const CMD_ONLINE_CHECK: u8 = 0x65;
pub const CMD_BEGIN_END_WIRELESS: u8 = 0x93;
pub const CMD_BATTERY: u8 = 0xBB;
pub const CMD_PROFILE_ACK: u8 = 0xC0;
pub const CMD_RECEIVER_FW: u8 = 0xD1;
pub const CMD_FACTORY_RESET: u8 = 0xDF;
pub const CMD_WRITE_PARAM: u8 = 0xE3;
pub const CMD_READ_PARAM: u8 = 0xE4;
pub const CMD_RUN_MODE: u8 = 0xF7;

pub const FRAME_HEADER: u8 = 0xBE;
pub const FRAME_FOOTER: u8 = 0xED;
pub const MAX_PACKET_DATA_BYTES: usize = 245;

#[derive(Debug, Error)]
pub enum RainyError {
    #[error("未检测到 Rainy75 V2 键盘（请检查 USB 线或 2.4G 接收器连接）")]
    DeviceNotFound,

    #[error("2.4G 接收器已连接，但键盘未唤醒或处于离线状态，请按任意键唤醒键盘后重试")]
    KeyboardOffline,

    #[error("等待设备响应超时")]
    Timeout,

    #[error("设备拒绝写入 (0xE3 status=0x{0:02X})")]
    WriteRejected(u8),

    #[error("协议错误: {0}")]
    Protocol(String),

    #[error("参数错误: {0}")]
    InvalidInput(String),

    #[error("HID 通信错误: {0}")]
    Hid(String),
}

pub type Result<T> = std::result::Result<T, RainyError>;

pub fn sum16(data: &[u8]) -> u16 {
    data.iter().fold(0u16, |acc, &b| acc.wrapping_add(b as u16))
}

pub fn build_read_packet(data_id: u8, offset: u16, length: usize) -> Result<Vec<u8>> {
    if length == 0 || length > MAX_PACKET_DATA_BYTES {
        return Err(RainyError::InvalidInput(format!(
            "read length out of range: {length}"
        )));
    }
    let mut pkt = Vec::with_capacity(10);
    pkt.extend_from_slice(&[
        FRAME_HEADER,
        CMD_READ_PARAM,
        10,
        data_id,
        length as u8,
        (offset & 0xFF) as u8,
        (offset >> 8) as u8,
    ]);
    let chk = sum16(&pkt);
    pkt.push((chk & 0xFF) as u8);
    pkt.push((chk >> 8) as u8);
    pkt.push(FRAME_FOOTER);
    Ok(pkt)
}

pub fn build_write_packet(data_id: u8, offset: u16, data: &[u8]) -> Result<Vec<u8>> {
    if data.is_empty() || data.len() > MAX_PACKET_DATA_BYTES {
        return Err(RainyError::InvalidInput(format!(
            "write payload length out of range: {}",
            data.len()
        )));
    }
    let len = data.len();
    let mut pkt = Vec::with_capacity(len + 10);
    pkt.extend_from_slice(&[
        FRAME_HEADER,
        CMD_WRITE_PARAM,
        (len + 10) as u8,
        data_id,
        len as u8,
        (offset & 0xFF) as u8,
        (offset >> 8) as u8,
    ]);
    pkt.extend_from_slice(data);
    let chk = sum16(&pkt);
    pkt.push((chk & 0xFF) as u8);
    pkt.push((chk >> 8) as u8);
    pkt.push(FRAME_FOOTER);
    Ok(pkt)
}

pub fn validate_read_response(raw: &[u8], data_id: u8, offset: u16, length: usize) -> Result<Vec<u8>> {
    let frame_len = length + 10;
    if raw.len() < frame_len {
        return Err(RainyError::Protocol(format!(
            "Read response truncated: got {}, need {frame_len}",
            raw.len()
        )));
    }
    if raw[0] != FRAME_HEADER || raw[1] != CMD_READ_PARAM {
        return Err(RainyError::Protocol(format!(
            "Unexpected read response header: {:02X}{:02X}",
            raw[0], raw[1]
        )));
    }
    if raw[2] as usize != frame_len {
        return Err(RainyError::Protocol(format!(
            "Unexpected frame length byte: {} != {frame_len}",
            raw[2]
        )));
    }
    let resp_offset = (raw[5] as u16) | ((raw[6] as u16) << 8);
    if raw[3] != data_id || raw[4] as usize != length || resp_offset != offset {
        return Err(RainyError::Protocol(format!(
            "Read identity mismatch: got id={} len={} off={resp_offset}, expected id={data_id} len={length} off={offset}",
            raw[3], raw[4]
        )));
    }
    if raw[frame_len - 1] != FRAME_FOOTER {
        return Err(RainyError::Protocol(format!(
            "Invalid read response footer: 0x{:02X}",
            raw[frame_len - 1]
        )));
    }
    Ok(raw[7..7 + length].to_vec())
}

pub fn parse_short_ack(raw: &[u8], expected_cmd: u8, expected_value: Option<u8>) -> Result<u8> {
    if raw.len() < 5 || raw[0] != FRAME_HEADER || raw[2] != 5 || raw[4] != FRAME_FOOTER {
        return Err(RainyError::Protocol("Malformed short ACK frame".into()));
    }
    if raw[1] != expected_cmd {
        return Err(RainyError::Protocol(format!(
            "ACK command mismatch: got 0x{:02X}, expected 0x{expected_cmd:02X}",
            raw[1]
        )));
    }
    let val = raw[3];
    if expected_cmd == CMD_WRITE_PARAM && val != 0 {
        return Err(RainyError::WriteRejected(val));
    }
    if let Some(exp) = expected_value {
        if val != exp {
            return Err(RainyError::Protocol(format!(
                "ACK value mismatch: got {val}, expected {exp}"
            )));
        }
    }
    Ok(val)
}

pub fn chunk_range(offset: usize, length: usize, element_size: usize) -> Result<Vec<(u16, usize)>> {
    if length == 0 {
        return Err(RainyError::InvalidInput("length must be positive".into()));
    }
    if element_size == 0 || offset % element_size != 0 || length % element_size != 0 {
        return Err(RainyError::InvalidInput(
            "offset and length must be aligned to element_size".into(),
        ));
    }
    let mut chunks = Vec::new();
    let mut pos = 0usize;
    while pos < length {
        let remaining = length - pos;
        let chunk_len = if remaining <= MAX_PACKET_DATA_BYTES {
            remaining
        } else {
            (240 / element_size) * element_size
        };
        if chunk_len == 0 {
            return Err(RainyError::InvalidInput(
                "element_size exceeds max packet payload".into(),
            ));
        }
        chunks.push(((offset + pos) as u16, chunk_len));
        pos += chunk_len;
    }
    Ok(chunks)
}

pub fn normalize_caps_leds(rgb_bytes: &mut [u8], flags_bytes: &mut [u8]) -> Result<()> {
    if rgb_bytes.len() != TOTAL_LEDS * 3 {
        return Err(RainyError::InvalidInput("rgb_bytes length must be 246".into()));
    }
    if flags_bytes.len() != TOTAL_LEDS {
        return Err(RainyError::InvalidInput("flags_bytes length must be 82".into()));
    }
    let p = CAPS_PRIMARY_LED * 3;
    let c = CAPS_COMPANION_LED * 3;
    let primary = [rgb_bytes[p], rgb_bytes[p + 1], rgb_bytes[p + 2]];
    rgb_bytes[c..c + 3].copy_from_slice(&primary);
    flags_bytes[CAPS_COMPANION_LED] = flags_bytes[CAPS_PRIMARY_LED];
    Ok(())
}

pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn hex_to_rgb(hex: &str) -> Result<(u8, u8, u8)> {
    let cleaned = hex.trim().trim_start_matches('#');
    if cleaned.len() != 6 || !cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(RainyError::InvalidInput(format!("无效的 HEX 颜色: {hex}")));
    }
    let r = u8::from_str_radix(&cleaned[0..2], 16)
        .map_err(|_| RainyError::InvalidInput(format!("无效的 HEX 颜色: {hex}")))?;
    let g = u8::from_str_radix(&cleaned[2..4], 16)
        .map_err(|_| RainyError::InvalidInput(format!("无效的 HEX 颜色: {hex}")))?;
    let b = u8::from_str_radix(&cleaned[4..6], 16)
        .map_err(|_| RainyError::InvalidInput(format!("无效的 HEX 颜色: {hex}")))?;
    Ok((r, g, b))
}

pub fn parse_color(text: &str) -> Result<(u8, u8, u8)> {
    let raw = text.trim();
    let key = raw.to_ascii_lowercase().replace(' ', "");
    let named = match key.as_str() {
        "white" | "纯白" | "白" | "白色" => Some((255, 255, 255)),
        "warm" | "warmwhite" | "暖白" | "暖白色" => Some((255, 228, 181)),
        "red" | "红" | "红色" => Some((255, 42, 42)),
        "green" | "绿" | "绿色" => Some((0, 230, 118)),
        "blue" | "蓝" | "蓝色" => Some((45, 96, 255)),
        "ice" | "iceblue" | "冰蓝" => Some((0, 212, 255)),
        "cyan" | "青" | "青色" => Some((0, 255, 255)),
        "mint" | "薄荷青" => Some((46, 230, 197)),
        "yellow" | "黄" | "黄色" => Some((255, 215, 0)),
        "orange" | "橙" | "橙色" => Some((255, 145, 0)),
        "pink" | "粉" | "粉色" | "樱花粉" => Some((255, 92, 138)),
        "purple" | "紫" | "紫色" | "紫罗兰" => Some((168, 85, 247)),
        "off" | "black" | "黑" => Some((0, 0, 0)),
        _ => None,
    };
    if let Some(rgb) = named {
        return Ok(rgb);
    }

    let no_hash = raw.trim_start_matches('#');
    if no_hash.len() == 6 && no_hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return hex_to_rgb(no_hash);
    }
    if no_hash.len() == 3 && no_hash.chars().all(|c| c.is_ascii_hexdigit()) {
        let chars: Vec<char> = no_hash.chars().collect();
        let expanded = format!(
            "{0}{0}{1}{1}{2}{2}",
            chars[0], chars[1], chars[2]
        );
        return hex_to_rgb(&expanded);
    }

    let parts: Vec<&str> = raw
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() == 3 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            parts[0].parse::<u8>(),
            parts[1].parse::<u8>(),
            parts[2].parse::<u8>(),
        ) {
            return Ok((r, g, b));
        }
    }

    Err(RainyError::InvalidInput(format!(
        "无法识别的颜色格式: {text} (支持 #FFFFFF、255,255,255 或纯白/冰蓝等名称)"
    )))
}

pub fn hex_to_hsv_bytes(hex: &str) -> Result<(u8, u8, u8)> {
    let (r, g, b) = hex_to_rgb(hex)?;
    let rf = r as f64 / 255.0;
    let gf = g as f64 / 255.0;
    let bf = b as f64 / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if (max - rf).abs() < f64::EPSILON {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() < f64::EPSILON {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    let s = if max == 0.0 { 0.0 } else { delta / max };
    let v = max;

    let hb = ((h / 360.0) * 255.0).round().clamp(0.0, 255.0) as u8;
    let sb = (s * 255.0).round().clamp(0.0, 255.0) as u8;
    let vb = (v * MAX_BRIGHTNESS_RAW as f64)
        .round()
        .clamp(0.0, MAX_BRIGHTNESS_RAW as f64) as u8;
    Ok((hb, sb, vb))
}

pub fn hsv_bytes_to_hex(h: u8, s: u8, v: u8) -> String {
    let hf = (h as f64 / 255.0) * 360.0;
    let sf = s as f64 / 255.0;
    let vf = (v.min(MAX_BRIGHTNESS_RAW) as f64) / MAX_BRIGHTNESS_RAW as f64;

    let c = vf * sf;
    let x = c * (1.0 - (((hf / 60.0) % 2.0) - 1.0).abs());
    let m = vf - c;

    let (rp, gp, bp) = if hf < 60.0 {
        (c, x, 0.0)
    } else if hf < 120.0 {
        (x, c, 0.0)
    } else if hf < 180.0 {
        (0.0, c, x)
    } else if hf < 240.0 {
        (0.0, x, c)
    } else if hf < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let r = ((rp + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    let g = ((gp + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = ((bp + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgb_to_hex(r, g, b)
}

pub fn brightness_pct_to_raw(pct: u8) -> u8 {
    let clamped = pct.min(100) as f64;
    ((clamped / 100.0) * MAX_BRIGHTNESS_RAW as f64).round() as u8
}

pub fn raw_to_brightness_pct(raw_v: u8) -> u8 {
    let clamped = raw_v.min(MAX_BRIGHTNESS_RAW) as f64;
    ((clamped / MAX_BRIGHTNESS_RAW as f64) * 100.0).round() as u8
}

pub fn encode_i16_le(code: i16) -> [u8; 2] {
    code.to_le_bytes()
}

pub fn decode_i16_le(bytes: &[u8]) -> Result<i16> {
    if bytes.len() < 2 {
        return Err(RainyError::Protocol("i16 payload truncated".into()));
    }
    Ok(i16::from_le_bytes([bytes[0], bytes[1]]))
}

pub fn parse_receiver_fw(raw: &[u8]) -> Result<[u8; 3]> {
    if raw.len() < 7
        || raw[0] != FRAME_HEADER
        || raw[1] != CMD_RECEIVER_FW
        || raw[2] != 7
        || raw[6] != FRAME_FOOTER
    {
        return Err(RainyError::Protocol("Malformed receiver FW frame".into()));
    }
    Ok([raw[3], raw[4], raw[5]])
}

pub fn parse_factory_reset_ack(raw: &[u8]) -> Result<()> {
    if raw.len() < 4
        || raw[0] != FRAME_HEADER
        || raw[1] != CMD_FACTORY_RESET
        || raw[2] != 4
        || raw[3] != FRAME_FOOTER
    {
        return Err(RainyError::Protocol(
            "Malformed factory reset ACK frame".into(),
        ));
    }
    Ok(())
}

pub fn parse_profile_names(raw: &[u8]) -> Result<Vec<String>> {
    if raw.len() != PROFILE_COUNT * 64 {
        return Err(RainyError::Protocol(format!(
            "Unexpected profile names payload length: {}",
            raw.len()
        )));
    }
    Ok(raw
        .chunks_exact(64)
        .enumerate()
        .map(|(idx, chunk)| {
            let end = chunk.iter().position(|&b| b == 0).unwrap_or(chunk.len());
            let decoded = String::from_utf8_lossy(&chunk[..end]).trim().to_string();
            if decoded.is_empty() {
                format!("配置 {}", idx + 1)
            } else {
                decoded
            }
        })
        .collect())
}

pub fn is_macro_keycode(code: i16) -> bool {
    matches!(code, -8..=-1 | 4..=49 | 51..=99 | 101 | 104..=115 | 118 | 251..=255)
}

pub fn is_valid_keymap_keycode(code: i16) -> bool {
    is_macro_keycode(code)
        || matches!(
            code,
            151..=171 | 201..=224 | 306..=319 | 322 | 339 | 351..=358 | 370 | 401..=405 | 1000
        )
}

pub fn is_valid_advanced_output(mode: u8, code: i16) -> bool {
    matches!(mode, 1 | 2 | 4)
        && (is_macro_keycode(code)
            || (201..=224).contains(&code)
            || code == 1000
            || (mode == 2 && (401..=405).contains(&code)))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedKeyRecord {
    pub slot: u8,
    pub mode: u8,
    pub layer: u8,
    pub key1: u8,
    pub key2: u8,
    pub output_keycode: i16,
    pub hold_ms: u16,
    pub socd_mode: u8,
    pub input_modifiers: u8,
    pub output_modifiers: u8,
    pub readonly: bool,
}

pub fn parse_advanced_record(slot: u8, bytes: &[u8]) -> Result<AdvancedKeyRecord> {
    if bytes.len() < 12 {
        return Err(RainyError::Protocol("Advanced key record truncated".into()));
    }
    let mode = bytes[0];
    let readonly = slot == 0 && mode == 1 && bytes[1] == 0 && bytes[2] == 81;
    let layer = bytes[1];
    let key1 = bytes[2];
    let key2 = bytes[3];
    let (output_keycode, hold_ms, socd_mode, input_modifiers, output_modifiers) = match mode {
        0 => (0, 0, 0, 0, 0),
        1 | 2 => (decode_i16_le(&bytes[4..6])?, (bytes[6] as u16) * 10, 0, 0, 0),
        3 => (0, 0, bytes[4], 0, 0),
        4 => (decode_i16_le(&bytes[6..8])?, 0, 0, bytes[4], bytes[5]),
        _ => (0, 0, 0, 0, 0),
    };
    Ok(AdvancedKeyRecord {
        slot,
        mode,
        layer,
        key1,
        key2,
        output_keycode,
        hold_ms,
        socd_mode,
        input_modifiers,
        output_modifiers,
        readonly,
    })
}

pub fn serialize_advanced_record(rec: &AdvancedKeyRecord) -> Result<[u8; 12]> {
    if rec.mode == 0 {
        return Ok([0u8; 12]);
    }
    if rec.layer as usize >= LAYER_COUNT {
        return Err(RainyError::InvalidInput(format!(
            "高级键层索引超出范围: {}",
            rec.layer
        )));
    }
    if rec.key1 as usize >= TOTAL_PHYSICAL_KEYS {
        return Err(RainyError::InvalidInput(format!(
            "高级键主按键索引超出范围: {}",
            rec.key1
        )));
    }
    let mut out = [0u8; 12];
    out[0] = rec.mode;
    out[1] = rec.layer;
    out[2] = rec.key1;
    match rec.mode {
        1 | 2 => {
            if !is_valid_advanced_output(rec.mode, rec.output_keycode) {
                return Err(RainyError::InvalidInput(format!(
                    "高级键模式 {} 不支持输出键码 {}",
                    rec.mode, rec.output_keycode
                )));
            }
            if rec.hold_ms < 10 || rec.hold_ms > 2550 || rec.hold_ms % 10 != 0 {
                return Err(RainyError::InvalidInput(
                    "触发时间须为 10–2550ms 且为 10ms 整数倍".into(),
                ));
            }
            out[3] = 255;
            out[4..6].copy_from_slice(&encode_i16_le(rec.output_keycode));
            out[6] = (rec.hold_ms / 10) as u8;
        }
        3 => {
            if rec.key2 as usize >= TOTAL_PHYSICAL_KEYS || rec.key2 == rec.key1 {
                return Err(RainyError::InvalidInput(
                    "SOCD 第二个按键必须为不同的物理按键".into(),
                ));
            }
            if rec.socd_mode > 4 {
                return Err(RainyError::InvalidInput(format!(
                    "SOCD 策略超出范围 (0..4): {}",
                    rec.socd_mode
                )));
            }
            out[3] = rec.key2;
            out[4] = rec.socd_mode;
        }
        4 => {
            if !is_valid_advanced_output(4, rec.output_keycode) {
                return Err(RainyError::InvalidInput(format!(
                    "Override 不支持输出键码 {}",
                    rec.output_keycode
                )));
            }
            out[3] = 255;
            out[4] = rec.input_modifiers;
            out[5] = rec.output_modifiers;
            out[6..8].copy_from_slice(&encode_i16_le(rec.output_keycode));
        }
        other => {
            return Err(RainyError::InvalidInput(format!(
                "不支持的高级键模式: {other}"
            )));
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MacroAction {
    pub keycode: i16,
    pub state: u8,
    pub delay_ms: u16,
}

pub fn validate_macro_actions(actions: &[MacroAction]) -> Result<()> {
    if actions.is_empty() {
        return Err(RainyError::InvalidInput("宏至少需要包含一个动作".into()));
    }
    if actions.len() * 5 > MACRO_BUFFER_SIZE {
        return Err(RainyError::InvalidInput("宏动作总长度超出存储上限".into()));
    }
    let mut pressed = std::collections::BTreeSet::new();
    for act in actions {
        if !is_macro_keycode(act.keycode) {
            return Err(RainyError::InvalidInput(format!(
                "宏仅支持普通按键、修饰键和鼠标按钮，不支持键码 {}",
                act.keycode
            )));
        }
        match act.state {
            1 => {
                if !pressed.insert(act.keycode) {
                    return Err(RainyError::InvalidInput(format!(
                        "宏键码 {} 重复按下且尚未释放",
                        act.keycode
                    )));
                }
            }
            0 => {
                if !pressed.remove(&act.keycode) {
                    return Err(RainyError::InvalidInput(format!(
                        "宏键码 {} 缺少对应的按下动作",
                        act.keycode
                    )));
                }
            }
            s => {
                return Err(RainyError::InvalidInput(format!(
                    "宏动作状态必须为 1 (按下) 或 0 (释放)，收到 {s}"
                )));
            }
        }
    }
    if !pressed.is_empty() {
        return Err(RainyError::InvalidInput(
            "宏结尾仍有未释放的按键，请补充抬起动作".into(),
        ));
    }
    Ok(())
}

pub fn encode_macro_actions(actions: &[MacroAction]) -> Result<Vec<u8>> {
    validate_macro_actions(actions)?;
    let mut out = Vec::with_capacity(actions.len() * 5);
    for act in actions {
        out.extend_from_slice(&encode_i16_le(act.keycode));
        out.push(act.state);
        out.extend_from_slice(&act.delay_ms.to_le_bytes());
    }
    Ok(out)
}

pub fn decode_macro_actions(bytes: &[u8]) -> Result<Vec<MacroAction>> {
    if bytes.len() % 5 != 0 {
        return Err(RainyError::Protocol(format!(
            "Macro action buffer length {} is not a multiple of 5",
            bytes.len()
        )));
    }
    let mut actions = Vec::with_capacity(bytes.len() / 5);
    for chunk in bytes.chunks_exact(5) {
        actions.push(MacroAction {
            keycode: decode_i16_le(&chunk[0..2])?,
            state: chunk[2],
            delay_ms: u16::from_le_bytes([chunk[3], chunk[4]]),
        });
    }
    Ok(actions)
}

pub fn validate_macro_layout(counts: &[u16], offsets: &[u16]) -> Result<()> {
    if counts.len() != MACRO_SLOT_COUNT || offsets.len() != MACRO_SLOT_COUNT {
        return Err(RainyError::Protocol("Macro metadata count mismatch".into()));
    }
    let mut spans: Vec<(usize, usize, usize)> = Vec::new();
    for i in 0..MACRO_SLOT_COUNT {
        let count = counts[i] as usize;
        let off = offsets[i] as usize;
        if count == 0 {
            continue;
        }
        let end = off.saturating_add(count * 5);
        if end > MACRO_BUFFER_SIZE {
            return Err(RainyError::Protocol(format!(
                "Macro {i} span {off}..{end} exceeds {MACRO_BUFFER_SIZE}"
            )));
        }
        spans.push((off, end, i));
    }
    spans.sort_by_key(|s| s.0);
    for pair in spans.windows(2) {
        if pair[0].1 > pair[1].0 {
            return Err(RainyError::Protocol(format!(
                "Overlapping macro regions between slot {} and {}",
                pair[0].2, pair[1].2
            )));
        }
    }
    Ok(())
}

pub fn allocate_macro_offset(
    macro_index: usize,
    byte_len: usize,
    counts: &[u16],
    offsets: &[u16],
) -> Result<u16> {
    if macro_index >= MACRO_SLOT_COUNT {
        return Err(RainyError::InvalidInput("宏槽位索引超出范围 (0..19)".into()));
    }
    if byte_len == 0 || byte_len > MACRO_BUFFER_SIZE {
        return Err(RainyError::InvalidInput("宏动作区大小超出限制".into()));
    }
    let mut occupied: Vec<(usize, usize)> = (0..MACRO_SLOT_COUNT)
        .filter(|&i| i != macro_index && counts[i] > 0)
        .map(|i| {
            let s = offsets[i] as usize;
            (s, s + (counts[i] as usize) * 5)
        })
        .collect();
    occupied.sort_by_key(|s| s.0);

    let fits = |cand: usize| -> bool {
        cand + byte_len <= MACRO_BUFFER_SIZE
            && !occupied
                .iter()
                .any(|&(s, e)| cand < e && s < cand + byte_len)
    };

    let current = offsets[macro_index] as usize;
    if fits(current) {
        return Ok(current as u16);
    }
    if fits(0) {
        return Ok(0);
    }
    for &(_, end) in &occupied {
        if fits(end) {
            return Ok(end as u16);
        }
    }
    Err(RainyError::InvalidInput(
        "全局宏存储区空间不足，无法分配连续区间".into(),
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MacroBinding {
    pub slot: u8,
    pub key_index: u8,
    pub layer: u8,
    pub stop_type: u8,
    pub macro_index: u8,
    pub repeat_count: u32,
}

pub fn parse_macro_binding(
    slot: u8,
    occupied_key: u8,
    bytes: &[u8],
) -> Result<Option<MacroBinding>> {
    if bytes.len() < 8 {
        return Err(RainyError::Protocol("Macro binding record truncated".into()));
    }
    if occupied_key == 255 || bytes[0] == 255 {
        return Ok(None);
    }
    Ok(Some(MacroBinding {
        slot,
        key_index: bytes[0],
        layer: bytes[1],
        stop_type: bytes[2],
        macro_index: bytes[3],
        repeat_count: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
    }))
}

pub fn serialize_macro_binding(b: &MacroBinding) -> Result<[u8; 8]> {
    if b.key_index as usize >= TOTAL_PHYSICAL_KEYS {
        return Err(RainyError::InvalidInput("宏绑定按键索引超出范围 (0..80)".into()));
    }
    if b.layer as usize >= LAYER_COUNT {
        return Err(RainyError::InvalidInput("宏绑定层索引超出范围 (0..5)".into()));
    }
    if b.stop_type > 4 {
        return Err(RainyError::InvalidInput("宏触发停止方式必须为 0..4".into()));
    }
    if b.macro_index as usize >= MACRO_SLOT_COUNT {
        return Err(RainyError::InvalidInput("宏编号超出范围 (0..19)".into()));
    }
    if b.stop_type == 4 && b.repeat_count == 0 {
        return Err(RainyError::InvalidInput("指定次数模式重复次数至少为 1".into()));
    }
    let mut out = [0u8; 8];
    out[0] = b.key_index;
    out[1] = b.layer;
    out[2] = b.stop_type;
    out[3] = b.macro_index;
    out[4..8].copy_from_slice(&b.repeat_count.max(1).to_le_bytes());
    Ok(out)
}
