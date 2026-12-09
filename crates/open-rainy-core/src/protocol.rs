use crate::layout::{CAPS_COMPANION_LED, CAPS_PRIMARY_LED, MAX_BRIGHTNESS_RAW, TOTAL_LEDS};
use thiserror::Error;

pub const CMD_ONLINE_CHECK: u8 = 0x65;
pub const CMD_BEGIN_END_WIRELESS: u8 = 0x93;
pub const CMD_BATTERY: u8 = 0xBB;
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
