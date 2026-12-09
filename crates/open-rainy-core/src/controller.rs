use crate::layout::{
    effect_by_id, CAPS_COMPANION_LED, CAPS_PRIMARY_LED, PARAM_CURRENT_PROFILE, PARAM_KEY_RGB,
    PARAM_KEY_STATIC_FLAGS, PARAM_LIGHT_MODE, TOTAL_LEDS,
};
use crate::protocol::{
    brightness_pct_to_raw, build_read_packet, build_write_packet, chunk_range, hex_to_hsv_bytes,
    hex_to_rgb, hsv_bytes_to_hex, normalize_caps_leds, parse_short_ack, raw_to_brightness_pct,
    rgb_to_hex, validate_read_response, RainyError, Result, CMD_BATTERY, CMD_BEGIN_END_WIRELESS,
    CMD_ONLINE_CHECK, CMD_READ_PARAM, CMD_RUN_MODE, CMD_WRITE_PARAM, FRAME_FOOTER, FRAME_HEADER,
};
use crate::transport::{ConnectionKind, HidTransport, HidapiTransport};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize)]
pub struct KeyboardStatus {
    pub connected: bool,
    pub connection: ConnectionKind,
    pub product_name: String,
    pub online: bool,
    pub battery: Option<u8>,
    pub charge_state: Option<u8>,
    pub profile: u8,
    pub enabled: bool,
    pub mode: u8,
    pub mode_name: String,
    pub mode_name_en: String,
    pub mode_category: String,
    pub h: u8,
    pub s: u8,
    pub v: u8,
    pub brightness_pct: u8,
    pub hex_color: String,
    pub speed: u8,
    pub speed_pct: u8,
    pub direction: u8,
    pub color_mode: u8,
    pub static_count: usize,
    pub is_full_solid: bool,
    pub static_flags: Vec<u8>,
    pub key_colors: Vec<String>,
    pub raw_p50: Vec<u8>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DynamicEffectPatch {
    pub mode: Option<u8>,
    pub enabled: Option<bool>,
    pub hex_color: Option<String>,
    pub h: Option<u8>,
    pub s: Option<u8>,
    pub brightness_pct: Option<u8>,
    pub speed_pct: Option<u8>,
    pub direction: Option<u8>,
    pub color_mode: Option<u8>,
    #[serde(default = "default_true")]
    pub clear_static: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone)]
pub struct LightingSnapshot {
    pub p48: Vec<u8>,
    pub p49: Vec<u8>,
    pub p50: Vec<u8>,
}

pub type TransportFactory = Arc<dyn Fn() -> Result<Box<dyn HidTransport>> + Send + Sync>;
pub type SleepFn = Arc<dyn Fn(Duration) + Send + Sync>;
pub type ClockFn = Arc<dyn Fn() -> Duration + Send + Sync>;

struct WirelessTiming {
    last_sent: Option<Duration>,
    last_read_reply: Option<Duration>,
    last_write_reply: Option<Duration>,
    last_closed: Option<Duration>,
}

impl WirelessTiming {
    fn new() -> Self {
        Self {
            last_sent: None,
            last_read_reply: None,
            last_write_reply: None,
            last_closed: None,
        }
    }
}

struct ControllerState {
    timing: WirelessTiming,
}

pub struct Rainy75Controller {
    transport_factory: TransportFactory,
    sleep: SleepFn,
    clock: ClockFn,
    state: Mutex<ControllerState>,
}

impl Rainy75Controller {
    pub fn new() -> Self {
        let start = Instant::now();
        Self::with_hooks(
            Arc::new(HidapiTransport::open_default),
            Arc::new(|d| std::thread::sleep(d)),
            Arc::new(move || start.elapsed()),
        )
    }

    pub fn with_hooks(
        transport_factory: TransportFactory,
        sleep: SleepFn,
        clock: ClockFn,
    ) -> Self {
        Self {
            transport_factory,
            sleep,
            clock,
            state: Mutex::new(ControllerState {
                timing: WirelessTiming::new(),
            }),
        }
    }

    fn pace(
        &self,
        timing: &mut WirelessTiming,
        wireless: bool,
        check_closed: bool,
        after_read: bool,
    ) {
        if !wireless {
            return;
        }
        let now = (self.clock)();
        let mut until = now;
        if let Some(t) = timing.last_sent {
            until = until.max(t + Duration::from_millis(10));
        }
        if let Some(t) = timing.last_write_reply {
            until = until.max(t + Duration::from_millis(50));
        }
        if check_closed {
            if let Some(t) = timing.last_closed {
                until = until.max(t + Duration::from_millis(100));
            }
        }
        if after_read {
            if let Some(t) = timing.last_read_reply {
                until = until.max(t + Duration::from_millis(50));
            }
        }
        if until > now {
            (self.sleep)(until - now);
        }
    }

    fn send_only(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        payload: &[u8],
        is_close: bool,
    ) -> Result<()> {
        let wireless = transport.is_wireless();
        self.pace(timing, wireless, false, false);
        timing.last_sent = Some((self.clock)());
        transport.send_report(payload)?;
        if is_close && wireless {
            timing.last_closed = Some((self.clock)());
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn exchange<F>(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        payload: &[u8],
        expected_cmd: u8,
        timeout_ms: u64,
        is_open: bool,
        after_read: bool,
        mut matcher: F,
    ) -> Result<Vec<u8>>
    where
        F: FnMut(&[u8]) -> bool,
    {
        let wireless = transport.is_wireless();
        self.pace(timing, wireless, is_open, after_read);
        timing.last_sent = Some((self.clock)());
        transport.send_report(payload)?;

        let deadline = (self.clock)() + Duration::from_millis(timeout_ms);
        loop {
            let now = (self.clock)();
            let rem_ms = deadline
                .saturating_sub(now)
                .as_millis()
                .max(50)
                .min(i32::MAX as u128) as i32;
            let Some(resp) = transport.read_report(rem_ms)? else {
                return Err(RainyError::Timeout);
            };
            if resp.len() < 4 || resp[0] != FRAME_HEADER || resp[1] != expected_cmd {
                if (self.clock)() >= deadline {
                    return Err(RainyError::Timeout);
                }
                continue;
            }
            if !matcher(&resp) {
                if (self.clock)() >= deadline {
                    return Err(RainyError::Timeout);
                }
                continue;
            }
            if wireless {
                if expected_cmd == CMD_READ_PARAM {
                    timing.last_read_reply = Some((self.clock)());
                } else if expected_cmd == CMD_WRITE_PARAM {
                    timing.last_write_reply = Some((self.clock)());
                }
            }
            return Ok(resp);
        }
    }

    fn ensure_online(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Result<bool> {
        if !transport.is_wireless() {
            return Ok(true);
        }
        let pkt = [FRAME_HEADER, CMD_ONLINE_CHECK, 0x04, FRAME_FOOTER];
        let resp = self.exchange(
            transport,
            timing,
            &pkt,
            CMD_ONLINE_CHECK,
            1500,
            false,
            false,
            |_| true,
        )?;
        let online = resp.len() >= 5 && resp[3] == 1;
        if !online {
            return Err(RainyError::KeyboardOffline);
        }
        Ok(true)
    }

    fn read_optional_battery(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> (Option<u8>, Option<u8>) {
        if !transport.is_wireless() {
            return (None, None);
        }
        let pkt = [FRAME_HEADER, CMD_BATTERY, 0x04, FRAME_FOOTER];
        match self.exchange(
            transport,
            timing,
            &pkt,
            CMD_BATTERY,
            900,
            false,
            false,
            |r| r.len() >= 6,
        ) {
            Ok(resp) if resp.len() >= 6 => (Some(resp[3]), Some(resp[4])),
            _ => (None, None),
        }
    }

    fn set_run_mode(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        run_mode: u8,
    ) -> Result<()> {
        let pkt = [FRAME_HEADER, CMD_RUN_MODE, 0x05, run_mode, FRAME_FOOTER];
        let resp = self.exchange(
            transport,
            timing,
            &pkt,
            CMD_RUN_MODE,
            2000,
            false,
            false,
            |r| r.len() >= 5 && r[3] == run_mode,
        )?;
        parse_short_ack(&resp, CMD_RUN_MODE, Some(run_mode))?;
        Ok(())
    }

    fn read_param(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        data_id: u8,
        total_len: usize,
        element_size: usize,
    ) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(total_len);
        for (off, ln) in chunk_range(0, total_len, element_size)? {
            let pkt = build_read_packet(data_id, off, ln)?;
            let mut last_err = None;
            for attempt in 0..3 {
                match self.exchange(
                    transport,
                    timing,
                    &pkt,
                    CMD_READ_PARAM,
                    2500,
                    false,
                    true,
                    |r| {
                        r.len() >= ln + 10
                            && r[3] == data_id
                            && r[4] as usize == ln
                            && ((r[5] as u16) | ((r[6] as u16) << 8)) == off
                    },
                ) {
                    Ok(resp) => {
                        let chunk = validate_read_response(&resp, data_id, off, ln)?;
                        out.extend_from_slice(&chunk);
                        last_err = None;
                        break;
                    }
                    Err(RainyError::Timeout) => {
                        last_err = Some(RainyError::Timeout);
                        if attempt < 2 {
                            (self.sleep)(Duration::from_millis(50));
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
            if let Some(err) = last_err {
                return Err(err);
            }
        }
        Ok(out)
    }

    fn write_param(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        data_id: u8,
        offset: u16,
        data: &[u8],
        element_size: usize,
    ) -> Result<()> {
        for (rel_off, ln) in chunk_range(0, data.len(), element_size)? {
            let rel_u = rel_off as usize;
            let pkt = build_write_packet(data_id, offset + rel_off, &data[rel_u..rel_u + ln])?;
            let mut last_err = None;
            for attempt in 0..3 {
                match self.exchange(
                    transport,
                    timing,
                    &pkt,
                    CMD_WRITE_PARAM,
                    2500,
                    false,
                    false,
                    |r| r.len() >= 5,
                ) {
                    Ok(resp) => {
                        parse_short_ack(&resp, CMD_WRITE_PARAM, None)?;
                        last_err = None;
                        break;
                    }
                    Err(RainyError::Timeout) => {
                        last_err = Some(RainyError::Timeout);
                        if attempt < 2 {
                            (self.sleep)(Duration::from_millis(100));
                        }
                    }
                    Err(e) => return Err(e),
                }
            }
            if let Some(err) = last_err {
                return Err(err);
            }
        }
        Ok(())
    }

    fn with_session<T, F>(&self, write: bool, op: F) -> Result<T>
    where
        F: FnOnce(
            &mut dyn HidTransport,
            &mut WirelessTiming,
            bool,
            Option<u8>,
            Option<u8>,
        ) -> Result<T>,
    {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| RainyError::Protocol("Controller mutex poisoned".into()))?;
        let timing = &mut guard.timing;

        let mut transport = (self.transport_factory)()?;
        transport.open()?;

        let mut wireless_opened = false;
        let mut scan_paused = false;

        let main_res: Result<T> = (|| {
            let online = self.ensure_online(transport.as_mut(), timing)?;
            if transport.is_wireless() {
                let open_pkt = [
                    FRAME_HEADER,
                    CMD_BEGIN_END_WIRELESS,
                    0x05,
                    0x01,
                    FRAME_FOOTER,
                ];
                let resp = self.exchange(
                    transport.as_mut(),
                    timing,
                    &open_pkt,
                    CMD_BEGIN_END_WIRELESS,
                    2500,
                    true,
                    false,
                    |r| r.len() >= 5 && r[3] == 1,
                )?;
                if resp[3] != 1 {
                    return Err(RainyError::KeyboardOffline);
                }
                wireless_opened = true;
            }
            let (battery, charge_state) = self.read_optional_battery(transport.as_mut(), timing);
            if write {
                self.set_run_mode(transport.as_mut(), timing, 0)?;
                scan_paused = true;
            }
            op(transport.as_mut(), timing, online, battery, charge_state)
        })();

        let mut cleanup_err: Option<RainyError> = None;
        if scan_paused {
            for attempt in 0..3 {
                match self.set_run_mode(transport.as_mut(), timing, 1) {
                    Ok(()) => {
                        cleanup_err = None;
                        break;
                    }
                    Err(e) => {
                        cleanup_err = Some(e);
                        if attempt < 2 {
                            (self.sleep)(Duration::from_millis(50));
                        }
                    }
                }
            }
        }
        if wireless_opened {
            let close_pkt = [
                FRAME_HEADER,
                CMD_BEGIN_END_WIRELESS,
                0x05,
                0x00,
                FRAME_FOOTER,
            ];
            if let Err(e) = self.send_only(transport.as_mut(), timing, &close_pkt, true) {
                if cleanup_err.is_none() {
                    cleanup_err = Some(e);
                }
            }
        }
        transport.close();

        match main_res {
            Ok(val) => {
                if let Some(err) = cleanup_err {
                    Err(err)
                } else {
                    Ok(val)
                }
            }
            Err(err) => Err(err),
        }
    }

    fn collect_status(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        online: bool,
        battery: Option<u8>,
        charge_state: Option<u8>,
    ) -> Result<KeyboardStatus> {
        let prof = self.read_param(transport, timing, PARAM_CURRENT_PROFILE, 1, 1)?[0];
        let p50 = self.read_param(transport, timing, PARAM_LIGHT_MODE, 8, 1)?;
        let p49 = self.read_param(transport, timing, PARAM_KEY_STATIC_FLAGS, TOTAL_LEDS, 1)?;
        let p48 = self.read_param(transport, timing, PARAM_KEY_RGB, TOTAL_LEDS * 3, 3)?;

        let enabled = (p50[0] & 0x01) != 0;
        let mode = p50[0] >> 2;
        let (h, s, v, speed, direction, color_mode) =
            (p50[1], p50[2], p50[3], p50[4], p50[5], p50[7]);
        let key_colors: Vec<String> = (0..TOTAL_LEDS)
            .map(|i| rgb_to_hex(p48[i * 3], p48[i * 3 + 1], p48[i * 3 + 2]))
            .collect();
        let static_count = p49.iter().filter(|&&f| f != 0).count();
        let unique_colors: HashSet<&str> = key_colors.iter().map(String::as_str).collect();
        let effect = effect_by_id(mode);

        Ok(KeyboardStatus {
            connected: true,
            connection: transport.connection_kind(),
            product_name: transport.product_name().to_string(),
            online,
            battery,
            charge_state,
            profile: prof + 1,
            enabled,
            mode,
            mode_name: effect
                .map(|e| e.name.to_string())
                .unwrap_or_else(|| format!("未知模式 {mode}")),
            mode_name_en: effect
                .map(|e| e.name_en.to_string())
                .unwrap_or_else(|| format!("Mode {mode}")),
            mode_category: effect
                .map(|e| e.category.to_string())
                .unwrap_or_default(),
            h,
            s,
            v,
            brightness_pct: raw_to_brightness_pct(v),
            hex_color: hsv_bytes_to_hex(h, s, v),
            speed,
            speed_pct: ((speed as f64 / 255.0) * 100.0).round() as u8,
            direction,
            color_mode,
            static_count,
            is_full_solid: static_count == TOTAL_LEDS && unique_colors.len() == 1,
            static_flags: p49,
            key_colors,
            raw_p50: p50,
        })
    }

    pub fn read_status(&self) -> Result<KeyboardStatus> {
        self.with_session(false, |t, timing, online, bat, chg| {
            self.collect_status(t, timing, online, bat, chg)
        })
    }

    pub fn set_solid_color(
        &self,
        r: u8,
        g: u8,
        b: u8,
        brightness_pct: Option<u8>,
    ) -> Result<KeyboardStatus> {
        self.with_session(true, |t, timing, online, bat, chg| {
            let p50_before = self.read_param(t, timing, PARAM_LIGHT_MODE, 8, 1)?;
            let mut p50 = p50_before.clone();
            p50[0] = (p50[0] & 0xFC) | 0x01;
            if let Some(pct) = brightness_pct {
                p50[3] = brightness_pct_to_raw(pct);
            }

            let mut rgb_buf = vec![0u8; TOTAL_LEDS * 3];
            for chunk in rgb_buf.chunks_exact_mut(3) {
                chunk[0] = r;
                chunk[1] = g;
                chunk[2] = b;
            }
            let mut flags_buf = vec![1u8; TOTAL_LEDS];
            normalize_caps_leds(&mut rgb_buf, &mut flags_buf)?;

            self.write_param(t, timing, PARAM_KEY_RGB, 0, &rgb_buf, 3)?;
            self.write_param(t, timing, PARAM_KEY_STATIC_FLAGS, 0, &flags_buf, 1)?;
            if p50 != p50_before {
                self.write_param(t, timing, PARAM_LIGHT_MODE, 0, &p50, 1)?;
            }
            self.collect_status(t, timing, online, bat, chg)
        })
    }

    pub fn set_per_key_colors(
        &self,
        led_hex_map: &BTreeMap<u8, String>,
        clear_others: bool,
    ) -> Result<KeyboardStatus> {
        if led_hex_map.is_empty() && !clear_others {
            return Err(RainyError::InvalidInput("请至少选择一个按键灯位".into()));
        }
        self.with_session(true, |t, timing, online, bat, chg| {
            let mut rgb_buf = self.read_param(t, timing, PARAM_KEY_RGB, TOTAL_LEDS * 3, 3)?;
            let mut flags_buf =
                self.read_param(t, timing, PARAM_KEY_STATIC_FLAGS, TOTAL_LEDS, 1)?;
            let mut p50 = self.read_param(t, timing, PARAM_LIGHT_MODE, 8, 1)?;

            if clear_others {
                flags_buf.fill(0);
            }

            let mut caps_color: Option<(u8, u8, u8)> = None;
            for (&idx_u8, hex) in led_hex_map {
                let idx = idx_u8 as usize;
                if idx >= TOTAL_LEDS {
                    return Err(RainyError::InvalidInput(format!(
                        "灯位索引超出范围 (0..{}): {idx}",
                        TOTAL_LEDS - 1
                    )));
                }
                let (r, g, b) = hex_to_rgb(hex)?;
                rgb_buf[idx * 3] = r;
                rgb_buf[idx * 3 + 1] = g;
                rgb_buf[idx * 3 + 2] = b;
                flags_buf[idx] = 1;
                if idx == CAPS_PRIMARY_LED || idx == CAPS_COMPANION_LED {
                    caps_color = Some((r, g, b));
                }
            }

            if let Some((r, g, b)) = caps_color {
                for c_idx in [CAPS_PRIMARY_LED, CAPS_COMPANION_LED] {
                    rgb_buf[c_idx * 3] = r;
                    rgb_buf[c_idx * 3 + 1] = g;
                    rgb_buf[c_idx * 3 + 2] = b;
                    flags_buf[c_idx] = 1;
                }
            }
            normalize_caps_leds(&mut rgb_buf, &mut flags_buf)?;

            self.write_param(t, timing, PARAM_KEY_RGB, 0, &rgb_buf, 3)?;
            self.write_param(t, timing, PARAM_KEY_STATIC_FLAGS, 0, &flags_buf, 1)?;
            if flags_buf.iter().any(|&f| f != 0) && (p50[0] & 0x03) != 1 {
                p50[0] = (p50[0] & 0xFC) | 0x01;
                self.write_param(t, timing, PARAM_LIGHT_MODE, 0, &p50, 1)?;
            }
            self.collect_status(t, timing, online, bat, chg)
        })
    }

    pub fn clear_static(&self, led_indices: Option<&[u8]>) -> Result<KeyboardStatus> {
        self.with_session(true, |t, timing, online, bat, chg| {
            let mut flags_buf = match led_indices {
                None => vec![0u8; TOTAL_LEDS],
                Some(indices) => {
                    let mut cur =
                        self.read_param(t, timing, PARAM_KEY_STATIC_FLAGS, TOTAL_LEDS, 1)?;
                    for &idx_u8 in indices {
                        let idx = idx_u8 as usize;
                        if idx >= TOTAL_LEDS {
                            return Err(RainyError::InvalidInput(format!(
                                "灯位索引超出范围 (0..{}): {idx}",
                                TOTAL_LEDS - 1
                            )));
                        }
                        cur[idx] = 0;
                        if idx == CAPS_PRIMARY_LED || idx == CAPS_COMPANION_LED {
                            cur[CAPS_PRIMARY_LED] = 0;
                            cur[CAPS_COMPANION_LED] = 0;
                        }
                    }
                    cur
                }
            };
            let mut dummy_rgb = vec![0u8; TOTAL_LEDS * 3];
            let _ = &mut dummy_rgb;
            if flags_buf[CAPS_PRIMARY_LED] != flags_buf[CAPS_COMPANION_LED] {
                flags_buf[CAPS_COMPANION_LED] = flags_buf[CAPS_PRIMARY_LED];
            }
            self.write_param(t, timing, PARAM_KEY_STATIC_FLAGS, 0, &flags_buf, 1)?;
            self.collect_status(t, timing, online, bat, chg)
        })
    }

    pub fn set_dynamic_effect(&self, patch: &DynamicEffectPatch) -> Result<KeyboardStatus> {
        self.with_session(true, |t, timing, online, bat, chg| {
            let p50_before = self.read_param(t, timing, PARAM_LIGHT_MODE, 8, 1)?;
            let mut p50 = p50_before.clone();

            if let Some(m) = patch.mode {
                if !(1..=34).contains(&m) {
                    return Err(RainyError::InvalidInput("灯效模式必须为 1..34".into()));
                }
                p50[0] = (p50[0] & 0x03) | (m << 2);
            }
            if let Some(en) = patch.enabled {
                p50[0] = (p50[0] & 0xFC) | if en { 1 } else { 0 };
            } else if patch.mode.is_some() {
                p50[0] = (p50[0] & 0xFC) | 0x01;
            }

            if let Some(ref hex) = patch.hex_color {
                let (ch, cs, cv) = hex_to_hsv_bytes(hex)?;
                p50[1] = ch;
                p50[2] = cs;
                if patch.brightness_pct.is_none() {
                    p50[3] = cv;
                }
            }
            if let Some(h) = patch.h {
                p50[1] = h;
            }
            if let Some(s) = patch.s {
                p50[2] = s;
            }
            if let Some(pct) = patch.brightness_pct {
                p50[3] = brightness_pct_to_raw(pct);
            }
            if let Some(sp) = patch.speed_pct {
                let clamped = sp.min(100) as f64;
                p50[4] = ((clamped / 100.0) * 255.0).round() as u8;
            }
            if let Some(dir) = patch.direction {
                if dir > 1 {
                    return Err(RainyError::InvalidInput("方向必须为 0 或 1".into()));
                }
                p50[5] = dir;
            }
            if let Some(cm) = patch.color_mode {
                if cm > 1 {
                    return Err(RainyError::InvalidInput(
                        "颜色模式必须为 0 (单色) 或 1 (七彩)".into(),
                    ));
                }
                p50[7] = cm;
            }

            if p50 != p50_before {
                self.write_param(t, timing, PARAM_LIGHT_MODE, 0, &p50, 1)?;
            }
            if patch.clear_static {
                let flags = self.read_param(t, timing, PARAM_KEY_STATIC_FLAGS, TOTAL_LEDS, 1)?;
                if flags.iter().any(|&f| f != 0) {
                    let zero_flags = vec![0u8; TOTAL_LEDS];
                    self.write_param(t, timing, PARAM_KEY_STATIC_FLAGS, 0, &zero_flags, 1)?;
                }
            }
            self.collect_status(t, timing, online, bat, chg)
        })
    }

    pub fn set_power(&self, enabled: bool) -> Result<KeyboardStatus> {
        self.set_dynamic_effect(&DynamicEffectPatch {
            enabled: Some(enabled),
            clear_static: false,
            ..Default::default()
        })
    }

    pub fn set_brightness(&self, brightness_pct: u8) -> Result<KeyboardStatus> {
        self.set_dynamic_effect(&DynamicEffectPatch {
            brightness_pct: Some(brightness_pct),
            clear_static: false,
            ..Default::default()
        })
    }

    pub fn read_lighting_raw(&self) -> Result<LightingSnapshot> {
        self.with_session(false, |t, timing, _, _, _| {
            let p48 = self.read_param(t, timing, PARAM_KEY_RGB, TOTAL_LEDS * 3, 3)?;
            let p49 = self.read_param(t, timing, PARAM_KEY_STATIC_FLAGS, TOTAL_LEDS, 1)?;
            let p50 = self.read_param(t, timing, PARAM_LIGHT_MODE, 8, 1)?;
            Ok(LightingSnapshot { p48, p49, p50 })
        })
    }

    pub fn write_lighting_raw(&self, snapshot: &LightingSnapshot) -> Result<KeyboardStatus> {
        self.with_session(true, |t, timing, online, bat, chg| {
            self.write_param(t, timing, PARAM_KEY_RGB, 0, &snapshot.p48, 3)?;
            self.write_param(t, timing, PARAM_KEY_STATIC_FLAGS, 0, &snapshot.p49, 1)?;
            self.write_param(t, timing, PARAM_LIGHT_MODE, 0, &snapshot.p50, 1)?;
            self.collect_status(t, timing, online, bat, chg)
        })
    }
}

impl Default for Rainy75Controller {
    fn default() -> Self {
        Self::new()
    }
}
