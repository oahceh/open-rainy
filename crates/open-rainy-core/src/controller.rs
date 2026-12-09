use crate::layout::{
    effect_by_id, report_rate_by_index, ADVANCED_SLOT_COUNT, CAPS_COMPANION_LED, CAPS_PRIMARY_LED,
    DEFAULT_LAYER0, DEFAULT_LAYER1, KEYMAP_SLOTS, LAYER_COUNT, MACRO_BIND_SLOT_COUNT,
    MACRO_BUFFER_SIZE, MACRO_SLOT_COUNT, MATRIX_LED_COUNT, PARAM_ADVANCED_MODES,
    PARAM_ADVANCED_RECORDS, PARAM_CURRENT_PROFILE, PARAM_DEBOUNCE_PRESS, PARAM_DEBOUNCE_RELEASE,
    PARAM_EXTRA_PROFILES, PARAM_FW_VERSION, PARAM_INPUT_MODE, PARAM_KEYMAP_LAYER0, PARAM_KEY_RGB,
    PARAM_KEY_STATIC_FLAGS, PARAM_LIFETIME_KEYS, PARAM_LIFETIME_UPTIME, PARAM_LIGHT_MODE,
    PARAM_LOW_BATTERY, PARAM_MACRO_ACTIONS, PARAM_MACRO_BIND_KEYS, PARAM_MACRO_BIND_RECORDS,
    PARAM_MACRO_COUNTS, PARAM_MACRO_ENABLED, PARAM_MACRO_OFFSETS, PARAM_MATRIX_FLAGS,
    PARAM_MATRIX_MODE, PARAM_MATRIX_RGB, PARAM_MODULE_TYPE, PARAM_PROFILE_NAMES, PARAM_REPORT_RATE,
    PARAM_SLEEP_SECONDS, PROFILE_COUNT, TOTAL_LEDS, TOTAL_PHYSICAL_KEYS, is_reserved_key,
};
use crate::protocol::{
    allocate_macro_offset, brightness_pct_to_raw, build_read_packet, build_write_packet,
    chunk_range, decode_i16_le, decode_macro_actions, encode_i16_le, encode_macro_actions,
    hex_to_hsv_bytes, hex_to_rgb, hsv_bytes_to_hex, is_valid_keymap_keycode, normalize_caps_leds,
    parse_advanced_record, parse_factory_reset_ack, parse_macro_binding, parse_profile_names,
    parse_receiver_fw, parse_short_ack, raw_to_brightness_pct, rgb_to_hex,
    serialize_advanced_record, serialize_macro_binding, validate_macro_layout,
    validate_read_response, AdvancedKeyRecord, MacroAction, MacroBinding, RainyError, Result,
    CMD_BATTERY, CMD_BEGIN_END_WIRELESS, CMD_FACTORY_RESET, CMD_ONLINE_CHECK, CMD_PROFILE_ACK,
    CMD_READ_PARAM, CMD_RECEIVER_FW, CMD_RUN_MODE, CMD_WRITE_PARAM, FRAME_FOOTER, FRAME_HEADER,
};
use crate::transport::{ConnectionKind, HidTransport, HidapiTransport};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InputModeState {
    pub mac_mode: bool,
    pub win_locked: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceOverview {
    pub lighting: KeyboardStatus,
    pub active_profile: u8,
    pub profile_names: Vec<String>,
    pub extra_profiles_enabled: [bool; 2],
    pub report_rate_index: u8,
    pub report_rate_hz: u16,
    pub sleep_light_seconds: u16,
    pub sleep_deep_seconds: u16,
    pub low_battery_threshold: u8,
    pub debounce_press: Vec<u8>,
    pub debounce_release: Vec<u8>,
    pub input_mode: Option<InputModeState>,
    pub firmware_version: Option<Vec<u8>>,
    pub receiver_version: Option<Vec<u8>>,
    pub module_type: Option<u8>,
    pub total_keypresses: u64,
    pub total_uptime_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeymapState {
    pub active_profile: u8,
    pub layers: Vec<Vec<i16>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdvancedKeysState {
    pub records: Vec<AdvancedKeyRecord>,
    pub free_user_slots: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MacroEntry {
    pub index: u8,
    pub enabled: bool,
    pub action_count: u16,
    pub byte_offset: u16,
    pub actions: Vec<MacroAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacrosState {
    pub macros: Vec<MacroEntry>,
    pub bindings: Vec<MacroBinding>,
    pub free_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatrixStatus {
    pub supported: bool,
    pub module_type: u8,
    pub enabled: bool,
    pub mode: u8,
    pub h: u8,
    pub s: u8,
    pub v: u8,
    pub brightness_pct: u8,
    pub hex_color: String,
    pub speed: u8,
    pub speed_pct: u8,
    pub direction: u8,
    pub color_mode: u8,
    pub static_flags: Vec<u8>,
    pub colors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileBackup {
    pub version: u32,
    pub device_name: String,
    pub exported_at: String,
    pub active_profile: u8,
    pub keymaps: Vec<Vec<i16>>,
    pub p48: Vec<u8>,
    pub p49: Vec<u8>,
    pub p50: Vec<u8>,
    pub advanced_records: Vec<Vec<u8>>,
    pub report_rate_index: u8,
    pub sleep_light_seconds: u16,
    pub sleep_deep_seconds: u16,
    pub debounce_press: Vec<u8>,
    pub debounce_release: Vec<u8>,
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
                } else if expected_cmd == CMD_WRITE_PARAM || expected_cmd == CMD_PROFILE_ACK {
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

    fn read_optional_receiver_fw(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Option<Vec<u8>> {
        if !transport.is_wireless() {
            return None;
        }
        let pkt = [FRAME_HEADER, CMD_RECEIVER_FW, 0x04, FRAME_FOOTER];
        match self.exchange(
            transport,
            timing,
            &pkt,
            CMD_RECEIVER_FW,
            900,
            false,
            false,
            |r| r.len() >= 7,
        ) {
            Ok(resp) => parse_receiver_fw(&resp).ok().map(|v| v.to_vec()),
            Err(_) => None,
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

    fn read_range(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        data_id: u8,
        start_offset: usize,
        total_len: usize,
        element_size: usize,
    ) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(total_len);
        for (off, ln) in chunk_range(start_offset, total_len, element_size)? {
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

    fn read_param(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        data_id: u8,
        total_len: usize,
        element_size: usize,
    ) -> Result<Vec<u8>> {
        self.read_range(transport, timing, data_id, 0, total_len, element_size)
    }

    fn read_optional_param(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        data_id: u8,
        total_len: usize,
        element_size: usize,
    ) -> Result<Option<Vec<u8>>> {
        match self.read_param(transport, timing, data_id, total_len, element_size) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(RainyError::Timeout | RainyError::Protocol(_)) => Ok(None),
            Err(e) => Err(e),
        }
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
        let is_profile_switch =
            data_id == PARAM_CURRENT_PROFILE && offset == 0 && data.len() == 1;
        let expected_cmd = if is_profile_switch {
            CMD_PROFILE_ACK
        } else {
            CMD_WRITE_PARAM
        };

        for (rel_off, ln) in chunk_range(0, data.len(), element_size)? {
            let rel_u = rel_off as usize;
            let pkt = build_write_packet(data_id, offset + rel_off, &data[rel_u..rel_u + ln])?;
            let mut last_err = None;
            for attempt in 0..3 {
                match self.exchange(
                    transport,
                    timing,
                    &pkt,
                    expected_cmd,
                    2500,
                    false,
                    false,
                    |r| r.len() >= 5,
                ) {
                    Ok(resp) => {
                        let expected_val = if is_profile_switch {
                            Some(data[0])
                        } else {
                            None
                        };
                        parse_short_ack(&resp, expected_cmd, expected_val)?;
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

    fn collect_overview(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
        online: bool,
        battery: Option<u8>,
        charge_state: Option<u8>,
    ) -> Result<DeviceOverview> {
        let lighting = self.collect_status(transport, timing, online, battery, charge_state)?;
        let active_profile = lighting.profile.saturating_sub(1);
        let p67 = self.read_param(transport, timing, PARAM_PROFILE_NAMES, PROFILE_COUNT * 64, 64)?;
        let profile_names = parse_profile_names(&p67)?;
        let p70 = self.read_param(transport, timing, PARAM_EXTRA_PROFILES, 2, 1)?;
        let p71 = self.read_param(transport, timing, PARAM_SLEEP_SECONDS, 4, 2)?;
        let p72 = self.read_param(transport, timing, PARAM_LOW_BATTERY, 1, 1)?;
        let p78 = self.read_param(transport, timing, PARAM_REPORT_RATE, 1, 1)?;
        let p65 = self.read_param(transport, timing, PARAM_DEBOUNCE_PRESS, TOTAL_PHYSICAL_KEYS, 1)?;
        let p66 = self.read_param(
            transport,
            timing,
            PARAM_DEBOUNCE_RELEASE,
            TOTAL_PHYSICAL_KEYS,
            1,
        )?;
        let p129 = self.read_param(transport, timing, PARAM_LIFETIME_KEYS, 8, 1)?;
        let p130 = self.read_param(transport, timing, PARAM_LIFETIME_UPTIME, 8, 1)?;

        let firmware_version = self.read_optional_param(transport, timing, PARAM_FW_VERSION, 4, 1)?;
        let module_type = self
            .read_optional_param(transport, timing, PARAM_MODULE_TYPE, 1, 1)?
            .and_then(|v| v.first().copied());
        let input_mode = self
            .read_optional_param(transport, timing, PARAM_INPUT_MODE, 2, 1)?
            .and_then(|v| {
                if v.len() >= 2 && v[0] <= 1 && v[1] <= 1 {
                    Some(InputModeState {
                        mac_mode: v[0] == 1,
                        win_locked: v[1] == 1,
                    })
                } else {
                    None
                }
            });
        let receiver_version = self.read_optional_receiver_fw(transport, timing);

        let report_rate_index = p78[0].min(3);
        let report_rate_hz = report_rate_by_index(report_rate_index)
            .map(|r| r.hz)
            .unwrap_or(1000);

        Ok(DeviceOverview {
            lighting,
            active_profile,
            profile_names,
            extra_profiles_enabled: [p70[0] != 0, p70[1] != 0],
            report_rate_index,
            report_rate_hz,
            sleep_light_seconds: u16::from_le_bytes([p71[0], p71[1]]),
            sleep_deep_seconds: u16::from_le_bytes([p71[2], p71[3]]),
            low_battery_threshold: p72[0],
            debounce_press: p65,
            debounce_release: p66,
            input_mode,
            firmware_version,
            receiver_version,
            module_type,
            total_keypresses: u64::from_le_bytes(
                p129.as_slice()
                    .try_into()
                    .map_err(|_| RainyError::Protocol("Invalid Param 129 length".into()))?,
            ),
            total_uptime_seconds: u64::from_le_bytes(
                p130.as_slice()
                    .try_into()
                    .map_err(|_| RainyError::Protocol("Invalid Param 130 length".into()))?,
            ),
        })
    }

    pub fn read_status(&self) -> Result<KeyboardStatus> {
        self.with_session(false, |t, timing, online, bat, chg| {
            self.collect_status(t, timing, online, bat, chg)
        })
    }

    pub fn read_overview(&self) -> Result<DeviceOverview> {
        self.with_session(false, |t, timing, online, bat, chg| {
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    pub fn switch_profile(&self, profile_idx: u8) -> Result<DeviceOverview> {
        if profile_idx as usize >= PROFILE_COUNT {
            return Err(RainyError::InvalidInput("配置槽索引必须为 0..3".into()));
        }
        self.with_session(true, |t, timing, online, bat, chg| {
            if profile_idx >= 2 {
                let extra_idx = (profile_idx - 2) as u16;
                let p70 = self.read_param(t, timing, PARAM_EXTRA_PROFILES, 2, 1)?;
                if p70[extra_idx as usize] == 0 {
                    self.write_param(t, timing, PARAM_EXTRA_PROFILES, extra_idx, &[1], 1)?;
                }
            }
            self.write_param(t, timing, PARAM_CURRENT_PROFILE, 0, &[profile_idx], 1)?;
            (self.sleep)(Duration::from_millis(200));
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    pub fn set_report_rate(&self, rate_index: u8) -> Result<DeviceOverview> {
        if rate_index > 3 {
            return Err(RainyError::InvalidInput(
                "回报率索引必须为 0(8K) / 1(4K) / 2(2K) / 3(1K)".into(),
            ));
        }
        self.with_session(true, |t, timing, online, bat, chg| {
            self.write_param(t, timing, PARAM_REPORT_RATE, 0, &[rate_index], 1)?;
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    pub fn set_sleep_seconds(
        &self,
        light_seconds: u16,
        deep_seconds: u16,
    ) -> Result<DeviceOverview> {
        if light_seconds > 3600 || deep_seconds > 3600 {
            return Err(RainyError::InvalidInput("休眠时间上限为 3600 秒 (60 分钟)".into()));
        }
        if light_seconds > 0 && deep_seconds > 0 && light_seconds > deep_seconds {
            return Err(RainyError::InvalidInput(
                "浅休眠时间不能大于深度休眠时间".into(),
            ));
        }
        let mut buf = [0u8; 4];
        buf[0..2].copy_from_slice(&light_seconds.to_le_bytes());
        buf[2..4].copy_from_slice(&deep_seconds.to_le_bytes());
        self.with_session(true, |t, timing, online, bat, chg| {
            self.write_param(t, timing, PARAM_SLEEP_SECONDS, 0, &buf, 2)?;
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    pub fn set_sleep_minutes(
        &self,
        light_minutes: u16,
        deep_minutes: u16,
    ) -> Result<DeviceOverview> {
        if light_minutes > 60 || deep_minutes > 60 {
            return Err(RainyError::InvalidInput("休眠时间必须在 0..60 分钟之间".into()));
        }
        if light_minutes > 0 && deep_minutes > 0 && light_minutes > deep_minutes {
            return Err(RainyError::InvalidInput(
                "浅休眠分钟数不能大于深度休眠分钟数".into(),
            ));
        }
        self.set_sleep_seconds(light_minutes * 60, deep_minutes * 60)
    }

    pub fn set_debounce(
        &self,
        press_ms: Option<u8>,
        release_ms: Option<u8>,
        key_indices: Option<&[u8]>,
    ) -> Result<DeviceOverview> {
        if press_ms.is_none() && release_ms.is_none() {
            return Err(RainyError::InvalidInput("请至少指定按下或抬起消抖毫秒数".into()));
        }
        if let Some(indices) = key_indices {
            if indices.is_empty() {
                return Err(RainyError::InvalidInput("按键列表不能为空".into()));
            }
            for &idx in indices {
                if idx as usize >= TOTAL_PHYSICAL_KEYS {
                    return Err(RainyError::InvalidInput(format!(
                        "消抖仅支持物理按键 0..80，不支持 {idx}"
                    )));
                }
            }
        }
        self.with_session(true, |t, timing, online, bat, chg| {
            for (param_id, val_opt) in [
                (PARAM_DEBOUNCE_PRESS, press_ms),
                (PARAM_DEBOUNCE_RELEASE, release_ms),
            ] {
                let Some(val) = val_opt else {
                    continue;
                };
                match key_indices {
                    None => {
                        let buf = vec![val; TOTAL_PHYSICAL_KEYS];
                        self.write_param(t, timing, param_id, 0, &buf, 1)?;
                    }
                    Some(indices) => {
                        let mut cur = self.read_param(t, timing, param_id, TOTAL_PHYSICAL_KEYS, 1)?;
                        for &idx in indices {
                            cur[idx as usize] = val;
                        }
                        self.write_param(t, timing, param_id, 0, &cur, 1)?;
                    }
                }
            }
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    pub fn read_input_mode(&self) -> Result<Option<InputModeState>> {
        self.with_session(false, |t, timing, _, _, _| {
            let Some(v) = self.read_optional_param(t, timing, PARAM_INPUT_MODE, 2, 1)? else {
                return Ok(None);
            };
            if v.len() < 2 || v[0] > 1 || v[1] > 1 {
                return Err(RainyError::Protocol("Invalid Param 135 input mode value".into()));
            }
            Ok(Some(InputModeState {
                mac_mode: v[0] == 1,
                win_locked: v[1] == 1,
            }))
        })
    }

    pub fn set_input_mode(
        &self,
        mac_mode: Option<bool>,
        win_locked: Option<bool>,
    ) -> Result<DeviceOverview> {
        if mac_mode.is_none() && win_locked.is_none() {
            return Err(RainyError::InvalidInput("请至少指定 mac_mode 或 win_locked".into()));
        }
        // Param 135 is written directly inside the wireless session without set_run_mode(0).
        self.with_session(false, |t, timing, online, bat, chg| {
            let cur = self.read_param(t, timing, PARAM_INPUT_MODE, 2, 1)?;
            if cur[0] > 1 || cur[1] > 1 {
                return Err(RainyError::Protocol("Invalid Param 135 input mode value".into()));
            }
            let next = [
                mac_mode.unwrap_or(cur[0] == 1) as u8,
                win_locked.unwrap_or(cur[1] == 1) as u8,
            ];
            if next != cur.as_slice() {
                self.write_param(t, timing, PARAM_INPUT_MODE, 0, &next, 1)?;
                (self.sleep)(Duration::from_millis(350));
            }
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    fn collect_keymaps(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Result<KeymapState> {
        let active_profile = self.read_param(transport, timing, PARAM_CURRENT_PROFILE, 1, 1)?[0];
        let mut layers = Vec::with_capacity(LAYER_COUNT);
        for layer in 0..LAYER_COUNT {
            let raw = self.read_param(
                transport,
                timing,
                PARAM_KEYMAP_LAYER0 + layer as u8,
                KEYMAP_SLOTS * 2,
                2,
            )?;
            let mut decoded = Vec::with_capacity(KEYMAP_SLOTS);
            for chunk in raw.chunks_exact(2) {
                decoded.push(decode_i16_le(chunk)?);
            }
            layers.push(decoded);
        }
        Ok(KeymapState {
            active_profile,
            layers,
        })
    }

    pub fn read_keymaps(&self) -> Result<KeymapState> {
        self.with_session(false, |t, timing, _, _, _| self.collect_keymaps(t, timing))
    }

    pub fn set_keymap_entry(&self, layer: u8, key_index: u8, keycode: i16) -> Result<KeymapState> {
        if layer as usize >= LAYER_COUNT {
            return Err(RainyError::InvalidInput("层索引必须为 0..5".into()));
        }
        if key_index as usize >= KEYMAP_SLOTS {
            return Err(RainyError::InvalidInput("按键索引必须为 0..83".into()));
        }
        if is_reserved_key(layer, key_index) {
            return Err(RainyError::InvalidInput(format!(
                "层 {layer} 按键 {key_index} 为固件保留键位，禁止覆盖"
            )));
        }
        if !is_valid_keymap_keycode(keycode) {
            return Err(RainyError::InvalidInput(format!("不支持的键码: {keycode}")));
        }
        self.with_session(true, |t, timing, _, _, _| {
            self.write_param(
                t,
                timing,
                PARAM_KEYMAP_LAYER0 + layer,
                (key_index as u16) * 2,
                &encode_i16_le(keycode),
                2,
            )?;
            self.collect_keymaps(t, timing)
        })
    }

    pub fn reset_keymap_layer(&self, layer: u8) -> Result<KeymapState> {
        if layer as usize >= LAYER_COUNT {
            return Err(RainyError::InvalidInput("层索引必须为 0..5".into()));
        }
        self.with_session(true, |t, timing, _, _, _| {
            let param_id = PARAM_KEYMAP_LAYER0 + layer;
            let cur = self.read_param(t, timing, param_id, KEYMAP_SLOTS * 2, 2)?;
            let mut out = Vec::with_capacity(KEYMAP_SLOTS * 2);
            for idx in 0..KEYMAP_SLOTS {
                if is_reserved_key(layer, idx as u8) {
                    out.extend_from_slice(&cur[idx * 2..idx * 2 + 2]);
                } else {
                    let def_code = match layer {
                        0 => DEFAULT_LAYER0[idx],
                        1 => DEFAULT_LAYER1[idx],
                        _ => 1000,
                    };
                    out.extend_from_slice(&encode_i16_le(def_code));
                }
            }
            self.write_param(t, timing, param_id, 0, &out, 2)?;
            self.collect_keymaps(t, timing)
        })
    }

    fn collect_advanced_keys(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Result<AdvancedKeysState> {
        let _modes = self.read_param(transport, timing, PARAM_ADVANCED_MODES, ADVANCED_SLOT_COUNT, 1)?;
        let raw = self.read_param(
            transport,
            timing,
            PARAM_ADVANCED_RECORDS,
            ADVANCED_SLOT_COUNT * 12,
            12,
        )?;
        let mut records = Vec::new();
        let mut free_user_slots = Vec::new();
        for slot in 0..ADVANCED_SLOT_COUNT {
            let rec = parse_advanced_record(slot as u8, &raw[slot * 12..(slot + 1) * 12])?;
            if rec.mode != 0 {
                records.push(rec);
            } else if slot >= 1 {
                free_user_slots.push(slot as u8);
            }
        }
        Ok(AdvancedKeysState {
            records,
            free_user_slots,
        })
    }

    pub fn read_advanced_keys(&self) -> Result<AdvancedKeysState> {
        self.with_session(false, |t, timing, _, _, _| self.collect_advanced_keys(t, timing))
    }

    pub fn set_advanced_key(&self, record: &AdvancedKeyRecord) -> Result<AdvancedKeysState> {
        if record.mode == 0 {
            return self.delete_advanced_key(record.slot);
        }
        if record.slot == 0 || record.slot as usize >= ADVANCED_SLOT_COUNT {
            return Err(RainyError::InvalidInput(
                "高级键槽位必须为 1..39 (槽位 0 为固件只读保留)".into(),
            ));
        }
        if is_reserved_key(record.layer, record.key1)
            || (record.mode == 3 && is_reserved_key(record.layer, record.key2))
        {
            return Err(RainyError::InvalidInput("不能对固件保留按键配置高级键规则".into()));
        }
        let encoded = serialize_advanced_record(record)?;
        let keys_to_check: Vec<u8> = if record.mode == 3 {
            vec![record.key1, record.key2]
        } else {
            vec![record.key1]
        };

        self.with_session(true, |t, timing, _, _, _| {
            let adv_raw = self.read_param(
                t,
                timing,
                PARAM_ADVANCED_RECORDS,
                ADVANCED_SLOT_COUNT * 12,
                12,
            )?;
            for s in 0..ADVANCED_SLOT_COUNT {
                if s as u8 == record.slot {
                    continue;
                }
                let other = parse_advanced_record(s as u8, &adv_raw[s * 12..(s + 1) * 12])?;
                if other.mode != 0 && other.layer == record.layer {
                    for &k in &keys_to_check {
                        if other.key1 == k || (other.mode == 3 && other.key2 == k) {
                            return Err(RainyError::InvalidInput(format!(
                                "层 {} 按键 {} 已在高级键槽 {} 中使用",
                                record.layer, k, s
                            )));
                        }
                    }
                }
            }

            let bind_occ =
                self.read_param(t, timing, PARAM_MACRO_BIND_KEYS, MACRO_BIND_SLOT_COUNT, 1)?;
            let bind_raw = self.read_param(
                t,
                timing,
                PARAM_MACRO_BIND_RECORDS,
                MACRO_BIND_SLOT_COUNT * 8,
                8,
            )?;
            for s in 0..MACRO_BIND_SLOT_COUNT {
                if let Some(b) =
                    parse_macro_binding(s as u8, bind_occ[s], &bind_raw[s * 8..(s + 1) * 8])?
                {
                    if b.layer == record.layer && keys_to_check.contains(&b.key_index) {
                        return Err(RainyError::InvalidInput(format!(
                            "层 {} 按键 {} 已绑定宏槽 {}，请先解除宏绑定",
                            b.layer, b.key_index, b.slot
                        )));
                    }
                }
            }

            self.write_param(
                t,
                timing,
                PARAM_ADVANCED_RECORDS,
                (record.slot as u16) * 12,
                &encoded,
                12,
            )?;
            self.collect_advanced_keys(t, timing)
        })
    }

    pub fn delete_advanced_key(&self, slot: u8) -> Result<AdvancedKeysState> {
        if slot == 0 || slot as usize >= ADVANCED_SLOT_COUNT {
            return Err(RainyError::InvalidInput(
                "不能删除槽位 0；有效用户槽位为 1..39".into(),
            ));
        }
        self.with_session(true, |t, timing, _, _, _| {
            self.write_param(
                t,
                timing,
                PARAM_ADVANCED_RECORDS,
                (slot as u16) * 12,
                &[0u8; 12],
                12,
            )?;
            self.collect_advanced_keys(t, timing)
        })
    }

    fn read_macro_metadata(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Result<(Vec<u8>, Vec<u16>, Vec<u16>)> {
        let enabled = self.read_param(transport, timing, PARAM_MACRO_ENABLED, MACRO_SLOT_COUNT, 1)?;
        let counts_raw =
            self.read_param(transport, timing, PARAM_MACRO_COUNTS, MACRO_SLOT_COUNT * 2, 2)?;
        let offsets_raw =
            self.read_param(transport, timing, PARAM_MACRO_OFFSETS, MACRO_SLOT_COUNT * 2, 2)?;
        let counts: Vec<u16> = counts_raw
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let offsets: Vec<u16> = offsets_raw
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        validate_macro_layout(&counts, &offsets)?;
        Ok((enabled, counts, offsets))
    }

    fn collect_macros(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Result<MacrosState> {
        let (enabled, counts, offsets) = self.read_macro_metadata(transport, timing)?;
        let mut macros = Vec::with_capacity(MACRO_SLOT_COUNT);
        let mut used_bytes = 0usize;
        for m in 0..MACRO_SLOT_COUNT {
            let count = counts[m];
            let off = offsets[m];
            let actions = if count > 0 {
                let bytes = self.read_range(
                    transport,
                    timing,
                    PARAM_MACRO_ACTIONS,
                    off as usize,
                    (count as usize) * 5,
                    1,
                )?;
                used_bytes += bytes.len();
                decode_macro_actions(&bytes)?
            } else {
                Vec::new()
            };
            macros.push(MacroEntry {
                index: m as u8,
                enabled: enabled[m] != 0,
                action_count: count,
                byte_offset: off,
                actions,
            });
        }

        let bind_occ =
            self.read_param(transport, timing, PARAM_MACRO_BIND_KEYS, MACRO_BIND_SLOT_COUNT, 1)?;
        let bind_raw = self.read_param(
            transport,
            timing,
            PARAM_MACRO_BIND_RECORDS,
            MACRO_BIND_SLOT_COUNT * 8,
            8,
        )?;
        let mut bindings = Vec::new();
        for s in 0..MACRO_BIND_SLOT_COUNT {
            if let Some(b) =
                parse_macro_binding(s as u8, bind_occ[s], &bind_raw[s * 8..(s + 1) * 8])?
            {
                bindings.push(b);
            }
        }

        Ok(MacrosState {
            macros,
            bindings,
            free_bytes: MACRO_BUFFER_SIZE.saturating_sub(used_bytes),
        })
    }

    pub fn read_macros(&self) -> Result<MacrosState> {
        self.with_session(false, |t, timing, _, _, _| self.collect_macros(t, timing))
    }

    pub fn save_macro(
        &self,
        macro_index: u8,
        enabled: bool,
        actions: &[MacroAction],
    ) -> Result<MacrosState> {
        if macro_index as usize >= MACRO_SLOT_COUNT {
            return Err(RainyError::InvalidInput("宏编号必须为 0..19".into()));
        }
        let encoded = encode_macro_actions(actions)?;
        let action_count = actions.len() as u16;
        self.with_session(true, |t, timing, _, _, _| {
            let (_, mut counts, mut offsets) = self.read_macro_metadata(t, timing)?;
            let m = macro_index as usize;
            let new_off = allocate_macro_offset(m, encoded.len(), &counts, &offsets)?;
            counts[m] = action_count;
            offsets[m] = new_off;
            validate_macro_layout(&counts, &offsets)?;

            // Official metadata commit order: disable -> action bytes -> offset -> count -> enable.
            self.write_param(t, timing, PARAM_MACRO_ENABLED, m as u16, &[0], 1)?;
            self.write_param(t, timing, PARAM_MACRO_ACTIONS, new_off, &encoded, 1)?;
            self.write_param(
                t,
                timing,
                PARAM_MACRO_OFFSETS,
                (m * 2) as u16,
                &new_off.to_le_bytes(),
                2,
            )?;
            self.write_param(
                t,
                timing,
                PARAM_MACRO_COUNTS,
                (m * 2) as u16,
                &action_count.to_le_bytes(),
                2,
            )?;
            self.write_param(
                t,
                timing,
                PARAM_MACRO_ENABLED,
                m as u16,
                &[enabled as u8],
                1,
            )?;
            self.collect_macros(t, timing)
        })
    }

    pub fn bind_macro(&self, binding: &MacroBinding) -> Result<MacrosState> {
        if binding.slot as usize >= MACRO_BIND_SLOT_COUNT {
            return Err(RainyError::InvalidInput("宏绑定槽位必须为 0..39".into()));
        }
        if is_reserved_key(binding.layer, binding.key_index) {
            return Err(RainyError::InvalidInput("不能将宏绑定到固件保留键位".into()));
        }
        let encoded = serialize_macro_binding(binding)?;
        self.with_session(true, |t, timing, _, _, _| {
            let (_, counts, _) = self.read_macro_metadata(t, timing)?;
            if counts[binding.macro_index as usize] == 0 {
                return Err(RainyError::InvalidInput(format!(
                    "宏 {} 尚无动作内容，请先保存宏动作",
                    binding.macro_index
                )));
            }
            let bind_occ =
                self.read_param(t, timing, PARAM_MACRO_BIND_KEYS, MACRO_BIND_SLOT_COUNT, 1)?;
            let bind_raw = self.read_param(
                t,
                timing,
                PARAM_MACRO_BIND_RECORDS,
                MACRO_BIND_SLOT_COUNT * 8,
                8,
            )?;
            for s in 0..MACRO_BIND_SLOT_COUNT {
                if let Some(existing) =
                    parse_macro_binding(s as u8, bind_occ[s], &bind_raw[s * 8..(s + 1) * 8])?
                {
                    if s as u8 == binding.slot
                        && (existing.layer != binding.layer || existing.key_index != binding.key_index)
                    {
                        return Err(RainyError::InvalidInput(format!(
                            "宏绑定槽 {} 已绑定到其它按键，请先解除原绑定",
                            binding.slot
                        )));
                    }
                    if s as u8 != binding.slot
                        && existing.layer == binding.layer
                        && existing.key_index == binding.key_index
                    {
                        return Err(RainyError::InvalidInput(format!(
                            "层 {} 按键 {} 已在宏绑定槽 {} 中绑定，请先解除",
                            binding.layer, binding.key_index, s
                        )));
                    }
                }
            }
            let adv_raw = self.read_param(
                t,
                timing,
                PARAM_ADVANCED_RECORDS,
                ADVANCED_SLOT_COUNT * 12,
                12,
            )?;
            for s in 0..ADVANCED_SLOT_COUNT {
                let adv = parse_advanced_record(s as u8, &adv_raw[s * 12..(s + 1) * 12])?;
                if adv.mode != 0
                    && adv.layer == binding.layer
                    && (adv.key1 == binding.key_index
                        || (adv.mode == 3 && adv.key2 == binding.key_index))
                {
                    return Err(RainyError::InvalidInput(format!(
                        "层 {} 按键 {} 已在高级键槽 {} 中使用，请先移除",
                        binding.layer, binding.key_index, s
                    )));
                }
            }

            self.write_param(
                t,
                timing,
                PARAM_MACRO_BIND_RECORDS,
                (binding.slot as u16) * 8,
                &encoded,
                8,
            )?;
            self.write_param(
                t,
                timing,
                PARAM_KEYMAP_LAYER0 + binding.layer,
                (binding.key_index as u16) * 2,
                &encode_i16_le(151 + binding.macro_index as i16),
                2,
            )?;
            self.collect_macros(t, timing)
        })
    }

    pub fn unbind_macro(&self, slot: u8, restore_keycode: Option<i16>) -> Result<MacrosState> {
        if slot as usize >= MACRO_BIND_SLOT_COUNT {
            return Err(RainyError::InvalidInput("宏绑定槽位必须为 0..39".into()));
        }
        self.with_session(true, |t, timing, _, _, _| {
            let occ = self.read_range(t, timing, PARAM_MACRO_BIND_KEYS, slot as usize, 1, 1)?[0];
            let rec =
                self.read_range(t, timing, PARAM_MACRO_BIND_RECORDS, (slot as usize) * 8, 8, 8)?;
            let Some(binding) = parse_macro_binding(slot, occ, &rec)? else {
                return Err(RainyError::InvalidInput(format!("绑定槽 {slot} 当前为空")));
            };
            let restore = restore_keycode.unwrap_or_else(|| match binding.layer {
                0 => DEFAULT_LAYER0[binding.key_index as usize],
                1 => DEFAULT_LAYER1[binding.key_index as usize],
                _ => 1000,
            });
            if !is_valid_keymap_keycode(restore) {
                return Err(RainyError::InvalidInput(format!(
                    "恢复键码无效: {restore}"
                )));
            }
            self.write_param(t, timing, PARAM_MACRO_BIND_KEYS, slot as u16, &[255], 1)?;
            self.write_param(
                t,
                timing,
                PARAM_KEYMAP_LAYER0 + binding.layer,
                (binding.key_index as u16) * 2,
                &encode_i16_le(restore),
                2,
            )?;
            self.collect_macros(t, timing)
        })
    }

    fn collect_matrix(
        &self,
        transport: &mut dyn HidTransport,
        timing: &mut WirelessTiming,
    ) -> Result<MatrixStatus> {
        let module_type = self
            .read_optional_param(transport, timing, PARAM_MODULE_TYPE, 1, 1)?
            .and_then(|v| v.first().copied())
            .unwrap_or(0);
        if module_type != 2 {
            return Ok(MatrixStatus {
                supported: false,
                module_type,
                enabled: false,
                mode: 0,
                h: 0,
                s: 0,
                v: 0,
                brightness_pct: 0,
                hex_color: "#000000".into(),
                speed: 0,
                speed_pct: 0,
                direction: 0,
                color_mode: 0,
                static_flags: Vec::new(),
                colors: Vec::new(),
            });
        }
        let p56 = self.read_param(transport, timing, PARAM_MATRIX_MODE, 8, 1)?;
        let p55 = self.read_param(transport, timing, PARAM_MATRIX_FLAGS, MATRIX_LED_COUNT, 1)?;
        let p54 = self.read_param(transport, timing, PARAM_MATRIX_RGB, MATRIX_LED_COUNT * 3, 3)?;
        let (h, s, v, speed, direction, color_mode) =
            (p56[1], p56[2], p56[3], p56[4], p56[5], p56[7]);
        let colors = p54
            .chunks_exact(3)
            .map(|c| rgb_to_hex(c[0], c[1], c[2]))
            .collect();
        Ok(MatrixStatus {
            supported: true,
            module_type,
            enabled: (p56[0] & 0x01) != 0,
            mode: p56[0] >> 2,
            h,
            s,
            v,
            brightness_pct: raw_to_brightness_pct(v),
            hex_color: hsv_bytes_to_hex(h, s, v),
            speed,
            speed_pct: ((speed as f64 / 255.0) * 100.0).round() as u8,
            direction,
            color_mode,
            static_flags: p55,
            colors,
        })
    }

    pub fn read_matrix(&self) -> Result<MatrixStatus> {
        self.with_session(false, |t, timing, _, _, _| self.collect_matrix(t, timing))
    }

    pub fn set_matrix_effect(&self, patch: &DynamicEffectPatch) -> Result<MatrixStatus> {
        self.with_session(true, |t, timing, _, _, _| {
            let cur = self.collect_matrix(t, timing)?;
            if !cur.supported {
                return Err(RainyError::InvalidInput("当前键盘未安装 7×7 点阵灯板模块".into()));
            }
            let p56_before = self.read_param(t, timing, PARAM_MATRIX_MODE, 8, 1)?;
            let mut p56 = p56_before.clone();
            apply_effect_patch(&mut p56, patch, 11)?;
            if p56 != p56_before {
                self.write_param(t, timing, PARAM_MATRIX_MODE, 0, &p56, 1)?;
            }
            if patch.clear_static {
                let flags = self.read_param(t, timing, PARAM_MATRIX_FLAGS, MATRIX_LED_COUNT, 1)?;
                if flags.iter().any(|&f| f != 0) {
                    self.write_param(t, timing, PARAM_MATRIX_FLAGS, 0, &[0u8; MATRIX_LED_COUNT], 1)?;
                }
            }
            self.collect_matrix(t, timing)
        })
    }

    pub fn set_matrix_solid(&self, hex: &str, brightness_pct: Option<u8>) -> Result<MatrixStatus> {
        let (r, g, b) = hex_to_rgb(hex)?;
        self.with_session(true, |t, timing, _, _, _| {
            let cur = self.collect_matrix(t, timing)?;
            if !cur.supported {
                return Err(RainyError::InvalidInput("当前键盘未安装 7×7 点阵灯板模块".into()));
            }
            let p56_before = self.read_param(t, timing, PARAM_MATRIX_MODE, 8, 1)?;
            let mut p56 = p56_before.clone();
            p56[0] = (p56[0] & 0xFC) | 0x01;
            if let Some(pct) = brightness_pct {
                p56[3] = brightness_pct_to_raw(pct);
            }
            let mut rgb_buf = vec![0u8; MATRIX_LED_COUNT * 3];
            for chunk in rgb_buf.chunks_exact_mut(3) {
                chunk.copy_from_slice(&[r, g, b]);
            }
            let flags = vec![1u8; MATRIX_LED_COUNT];
            self.write_param(t, timing, PARAM_MATRIX_RGB, 0, &rgb_buf, 3)?;
            self.write_param(t, timing, PARAM_MATRIX_FLAGS, 0, &flags, 1)?;
            if p56 != p56_before {
                self.write_param(t, timing, PARAM_MATRIX_MODE, 0, &p56, 1)?;
            }
            self.collect_matrix(t, timing)
        })
    }

    pub fn set_matrix_per_key(
        &self,
        colors: &BTreeMap<u8, String>,
        clear_others: bool,
    ) -> Result<MatrixStatus> {
        if colors.is_empty() && !clear_others {
            return Err(RainyError::InvalidInput("请至少选择一个点阵像素".into()));
        }
        self.with_session(true, |t, timing, _, _, _| {
            let cur = self.collect_matrix(t, timing)?;
            if !cur.supported {
                return Err(RainyError::InvalidInput("当前键盘未安装 7×7 点阵灯板模块".into()));
            }
            let mut rgb_buf = self.read_param(t, timing, PARAM_MATRIX_RGB, MATRIX_LED_COUNT * 3, 3)?;
            let mut flags = self.read_param(t, timing, PARAM_MATRIX_FLAGS, MATRIX_LED_COUNT, 1)?;
            let mut p56 = self.read_param(t, timing, PARAM_MATRIX_MODE, 8, 1)?;
            if clear_others {
                flags.fill(0);
            }
            for (&idx_u8, hex) in colors {
                let idx = idx_u8 as usize;
                if idx >= MATRIX_LED_COUNT {
                    return Err(RainyError::InvalidInput(format!(
                        "点阵灯位超出范围 (0..{}): {idx}",
                        MATRIX_LED_COUNT - 1
                    )));
                }
                let (r, g, b) = hex_to_rgb(hex)?;
                rgb_buf[idx * 3..idx * 3 + 3].copy_from_slice(&[r, g, b]);
                flags[idx] = 1;
            }
            self.write_param(t, timing, PARAM_MATRIX_RGB, 0, &rgb_buf, 3)?;
            self.write_param(t, timing, PARAM_MATRIX_FLAGS, 0, &flags, 1)?;
            if flags.iter().any(|&f| f != 0) && (p56[0] & 0x03) != 1 {
                p56[0] = (p56[0] & 0xFC) | 0x01;
                self.write_param(t, timing, PARAM_MATRIX_MODE, 0, &p56, 1)?;
            }
            self.collect_matrix(t, timing)
        })
    }

    pub fn export_profile_backup(&self) -> Result<ProfileBackup> {
        self.with_session(false, |t, timing, _, _, _| {
            let keymaps = self.collect_keymaps(t, timing)?;
            let p48 = self.read_param(t, timing, PARAM_KEY_RGB, TOTAL_LEDS * 3, 3)?;
            let p49 = self.read_param(t, timing, PARAM_KEY_STATIC_FLAGS, TOTAL_LEDS, 1)?;
            let p50 = self.read_param(t, timing, PARAM_LIGHT_MODE, 8, 1)?;
            let adv_raw = self.read_param(
                t,
                timing,
                PARAM_ADVANCED_RECORDS,
                ADVANCED_SLOT_COUNT * 12,
                12,
            )?;
            let p78 = self.read_param(t, timing, PARAM_REPORT_RATE, 1, 1)?;
            let p71 = self.read_param(t, timing, PARAM_SLEEP_SECONDS, 4, 2)?;
            let p65 = self.read_param(t, timing, PARAM_DEBOUNCE_PRESS, TOTAL_PHYSICAL_KEYS, 1)?;
            let p66 =
                self.read_param(t, timing, PARAM_DEBOUNCE_RELEASE, TOTAL_PHYSICAL_KEYS, 1)?;
            let secs = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            Ok(ProfileBackup {
                version: 2,
                device_name: t.product_name().to_string(),
                exported_at: format!("{secs}"),
                active_profile: keymaps.active_profile,
                keymaps: keymaps.layers,
                p48,
                p49,
                p50,
                advanced_records: adv_raw.chunks_exact(12).map(|c| c.to_vec()).collect(),
                report_rate_index: p78[0],
                sleep_light_seconds: u16::from_le_bytes([p71[0], p71[1]]),
                sleep_deep_seconds: u16::from_le_bytes([p71[2], p71[3]]),
                debounce_press: p65,
                debounce_release: p66,
            })
        })
    }

    pub fn import_profile_backup(&self, backup: &ProfileBackup) -> Result<DeviceOverview> {
        if backup.keymaps.len() != LAYER_COUNT
            || backup.keymaps.iter().any(|l| l.len() != KEYMAP_SLOTS)
        {
            return Err(RainyError::InvalidInput("备份文件中的键位映射尺寸无效".into()));
        }
        if backup.p48.len() != TOTAL_LEDS * 3
            || backup.p49.len() != TOTAL_LEDS
            || backup.p50.len() != 8
        {
            return Err(RainyError::InvalidInput("备份文件中的灯效数据尺寸无效".into()));
        }
        if backup.advanced_records.len() != ADVANCED_SLOT_COUNT
            || backup.advanced_records.iter().any(|r| r.len() != 12)
        {
            return Err(RainyError::InvalidInput("备份文件中的高级键尺寸无效".into()));
        }
        if backup.debounce_press.len() != TOTAL_PHYSICAL_KEYS
            || backup.debounce_release.len() != TOTAL_PHYSICAL_KEYS
        {
            return Err(RainyError::InvalidInput("备份文件中的消抖数据尺寸无效".into()));
        }
        if backup.report_rate_index > 3 {
            return Err(RainyError::InvalidInput("备份文件中的回报率索引无效".into()));
        }

        self.with_session(true, |t, timing, online, bat, chg| {
            let mut p48 = backup.p48.clone();
            let mut p49 = backup.p49.clone();
            normalize_caps_leds(&mut p48, &mut p49)?;
            self.write_param(t, timing, PARAM_KEY_RGB, 0, &p48, 3)?;
            self.write_param(t, timing, PARAM_KEY_STATIC_FLAGS, 0, &p49, 1)?;
            self.write_param(t, timing, PARAM_LIGHT_MODE, 0, &backup.p50, 1)?;

            for (layer, codes) in backup.keymaps.iter().enumerate() {
                let param_id = PARAM_KEYMAP_LAYER0 + layer as u8;
                let cur = self.read_param(t, timing, param_id, KEYMAP_SLOTS * 2, 2)?;
                let mut payload = Vec::with_capacity(KEYMAP_SLOTS * 2);
                for (idx, &code) in codes.iter().enumerate() {
                    if is_reserved_key(layer as u8, idx as u8) {
                        payload.extend_from_slice(&cur[idx * 2..idx * 2 + 2]);
                    } else {
                        payload.extend_from_slice(&encode_i16_le(code));
                    }
                }
                self.write_param(t, timing, param_id, 0, &payload, 2)?;
            }

            let mut adv_payload = Vec::with_capacity((ADVANCED_SLOT_COUNT - 1) * 12);
            for slot in 1..ADVANCED_SLOT_COUNT {
                adv_payload.extend_from_slice(&backup.advanced_records[slot]);
            }
            self.write_param(t, timing, PARAM_ADVANCED_RECORDS, 12, &adv_payload, 12)?;
            self.write_param(t, timing, PARAM_REPORT_RATE, 0, &[backup.report_rate_index], 1)?;
            let mut sleep_buf = [0u8; 4];
            sleep_buf[0..2].copy_from_slice(&backup.sleep_light_seconds.to_le_bytes());
            sleep_buf[2..4].copy_from_slice(&backup.sleep_deep_seconds.to_le_bytes());
            self.write_param(t, timing, PARAM_SLEEP_SECONDS, 0, &sleep_buf, 2)?;
            self.write_param(t, timing, PARAM_DEBOUNCE_PRESS, 0, &backup.debounce_press, 1)?;
            self.write_param(t, timing, PARAM_DEBOUNCE_RELEASE, 0, &backup.debounce_release, 1)?;
            self.collect_overview(t, timing, online, bat, chg)
        })
    }

    pub fn factory_reset(&self, confirm: bool) -> Result<()> {
        if !confirm {
            return Err(RainyError::InvalidInput(
                "恢复出厂设置需要明确确认 (confirm=true)".into(),
            ));
        }
        self.with_session(true, |t, timing, _, _, _| {
            let pkt = [FRAME_HEADER, CMD_FACTORY_RESET, 0x04, FRAME_FOOTER];
            let resp = self.exchange(
                t,
                timing,
                &pkt,
                CMD_FACTORY_RESET,
                4000,
                false,
                false,
                |r| r.len() >= 4,
            )?;
            parse_factory_reset_ack(&resp)?;
            (self.sleep)(Duration::from_millis(400));
            Ok(())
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
            apply_effect_patch(&mut p50, patch, 34)?;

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

fn apply_effect_patch(buf: &mut [u8], patch: &DynamicEffectPatch, max_mode: u8) -> Result<()> {
    if buf.len() < 8 {
        return Err(RainyError::Protocol("Effect mode buffer truncated".into()));
    }
    if let Some(m) = patch.mode {
        if !(1..=max_mode).contains(&m) {
            return Err(RainyError::InvalidInput(format!(
                "灯效模式必须为 1..{max_mode}"
            )));
        }
        buf[0] = (buf[0] & 0x03) | (m << 2);
    }
    if let Some(en) = patch.enabled {
        buf[0] = (buf[0] & 0xFC) | if en { 1 } else { 0 };
    } else if patch.mode.is_some() {
        buf[0] = (buf[0] & 0xFC) | 0x01;
    }

    if let Some(ref hex) = patch.hex_color {
        let (ch, cs, cv) = hex_to_hsv_bytes(hex)?;
        buf[1] = ch;
        buf[2] = cs;
        if patch.brightness_pct.is_none() {
            buf[3] = cv;
        }
    }
    if let Some(h) = patch.h {
        buf[1] = h;
    }
    if let Some(s) = patch.s {
        buf[2] = s;
    }
    if let Some(pct) = patch.brightness_pct {
        buf[3] = brightness_pct_to_raw(pct);
    }
    if let Some(sp) = patch.speed_pct {
        let clamped = sp.min(100) as f64;
        buf[4] = ((clamped / 100.0) * 255.0).round() as u8;
    }
    if let Some(dir) = patch.direction {
        if dir > 1 {
            return Err(RainyError::InvalidInput("方向必须为 0 或 1".into()));
        }
        buf[5] = dir;
    }
    if let Some(cm) = patch.color_mode {
        if cm > 1 {
            return Err(RainyError::InvalidInput(
                "颜色模式必须为 0 (单色) 或 1 (七彩)".into(),
            ));
        }
        buf[7] = cm;
    }
    Ok(())
}

impl Default for Rainy75Controller {
    fn default() -> Self {
        Self::new()
    }
}
