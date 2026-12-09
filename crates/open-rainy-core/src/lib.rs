pub mod controller;
pub mod layout;
pub mod protocol;
pub mod transport;

pub use controller::{
    AdvancedKeysState, DeviceOverview, DynamicEffectPatch, InputModeState, KeyboardStatus,
    KeymapState, LightingSnapshot, MacroEntry, MacrosState, MatrixStatus, ProfileBackup,
    Rainy75Controller,
};
pub use layout::{
    effect_by_id, is_reserved_key, key_groups, keycode_label, layout_info, matrix_effect_by_id,
    report_rate_by_index, EffectDef, KeyDef, KeycodeDef, KnobActionDef, LayoutInfo, MatrixEffectDef,
    ReportRateDef, SolidPresetDef, BUILTIN_SOLID_PRESETS, CAPS_COMPANION_LED, CAPS_PRIMARY_LED,
    DEFAULT_LAYER0, DEFAULT_LAYER1, EFFECTS, KEYCODES, KEYMAP_SLOTS, KEYS, KNOB_ACTIONS,
    LAYER_COUNT, MACRO_BIND_SLOT_COUNT, MACRO_BUFFER_SIZE, MACRO_SLOT_COUNT, MATRIX_EFFECTS,
    MATRIX_LED_COUNT, MAX_BRIGHTNESS_RAW, MODIFIER_NAMES, PROFILE_COUNT, REPORT_RATES, TOTAL_LEDS,
    TOTAL_PHYSICAL_KEYS,
};
pub use protocol::{
    is_macro_keycode, is_valid_advanced_output, is_valid_keymap_keycode, parse_color, rgb_to_hex,
    AdvancedKeyRecord, MacroAction, MacroBinding, RainyError, Result,
};
pub use transport::{discover_devices, ConnectionKind, DeviceInfo, HidTransport, HidapiTransport};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{
        ADVANCED_SLOT_COUNT, PARAM_ADVANCED_MODES, PARAM_ADVANCED_RECORDS, PARAM_CURRENT_PROFILE,
        PARAM_DEBOUNCE_PRESS,
        PARAM_DEBOUNCE_RELEASE, PARAM_EXTRA_PROFILES, PARAM_FW_VERSION, PARAM_INPUT_MODE,
        PARAM_KEYMAP_LAYER0, PARAM_KEY_RGB, PARAM_KEY_STATIC_FLAGS, PARAM_LIFETIME_KEYS,
        PARAM_LIFETIME_UPTIME, PARAM_LIGHT_MODE, PARAM_LOW_BATTERY, PARAM_MACRO_ACTIONS,
        PARAM_MACRO_BIND_KEYS, PARAM_MACRO_BIND_RECORDS, PARAM_MACRO_COUNTS, PARAM_MACRO_ENABLED,
        PARAM_MACRO_OFFSETS, PARAM_MATRIX_FLAGS, PARAM_MATRIX_MODE, PARAM_MATRIX_RGB,
        PARAM_MODULE_TYPE, PARAM_PROFILE_NAMES, PARAM_REPORT_RATE, PARAM_SLEEP_SECONDS,
    };
    use crate::protocol::{
        build_read_packet, build_write_packet, chunk_range, encode_i16_le, hex_to_hsv_bytes,
        hsv_bytes_to_hex, normalize_caps_leds, parse_short_ack, sum16, validate_read_response,
        CMD_BATTERY, CMD_BEGIN_END_WIRELESS, CMD_FACTORY_RESET, CMD_ONLINE_CHECK, CMD_PROFILE_ACK,
        CMD_READ_PARAM, CMD_RECEIVER_FW, CMD_RUN_MODE, CMD_WRITE_PARAM, FRAME_FOOTER, FRAME_HEADER,
    };
    use crate::transport::normalize_hid_input_report;
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[derive(Default)]
    struct MockState {
        opened: bool,
        fail_write_on_id: Option<u8>,
        drop_write_acks: usize,
        write_attempts: Vec<u8>,
        run_mode_history: Vec<u8>,
        wireless_history: Vec<u8>,
        factory_reset_calls: usize,
        queue: VecDeque<Vec<u8>>,
        params: BTreeMap<u8, Vec<u8>>,
    }

    impl MockState {
        fn new(fail_write_on_id: Option<u8>, drop_write_acks: usize) -> Self {
            let mut params = BTreeMap::new();
            for l in 0..LAYER_COUNT {
                let mut bytes = Vec::with_capacity(KEYMAP_SLOTS * 2);
                for idx in 0..KEYMAP_SLOTS {
                    let code = match l {
                        0 => DEFAULT_LAYER0[idx],
                        1 => DEFAULT_LAYER1[idx],
                        _ => 1000,
                    };
                    bytes.extend_from_slice(&encode_i16_le(code));
                }
                params.insert(PARAM_KEYMAP_LAYER0 + l as u8, bytes);
            }
            let mut adv_modes = vec![0u8; ADVANCED_SLOT_COUNT];
            adv_modes[0] = 1;
            let mut adv_records = vec![0u8; ADVANCED_SLOT_COUNT * 12];
            adv_records[0..12].copy_from_slice(&[1, 0, 81, 255, 83, 1, 50, 255, 255, 255, 255, 255]);
            params.insert(PARAM_ADVANCED_MODES, adv_modes);
            params.insert(PARAM_ADVANCED_RECORDS, adv_records);
            params.insert(PARAM_MACRO_BIND_KEYS, vec![255; MACRO_BIND_SLOT_COUNT]);
            params.insert(PARAM_MACRO_BIND_RECORDS, vec![255; MACRO_BIND_SLOT_COUNT * 8]);

            params.insert(PARAM_KEY_RGB, vec![0; TOTAL_LEDS * 3]);
            params.insert(PARAM_KEY_STATIC_FLAGS, vec![0; TOTAL_LEDS]);
            params.insert(PARAM_LIGHT_MODE, vec![109, 85, 255, 240, 120, 1, 255, 0]);
            params.insert(PARAM_MATRIX_RGB, vec![0; MATRIX_LED_COUNT * 3]);
            params.insert(PARAM_MATRIX_FLAGS, vec![0; MATRIX_LED_COUNT]);
            params.insert(PARAM_MATRIX_MODE, vec![(1 << 2) | 1, 0, 255, 120, 100, 0, 255, 0]);

            params.insert(PARAM_DEBOUNCE_PRESS, vec![25; TOTAL_PHYSICAL_KEYS]);
            params.insert(PARAM_DEBOUNCE_RELEASE, vec![25; TOTAL_PHYSICAL_KEYS]);

            let mut p67 = vec![0u8; PROFILE_COUNT * 64];
            for i in 0..PROFILE_COUNT {
                let s = format!("默认配置{}", i + 1);
                p67[i * 64..i * 64 + s.len()].copy_from_slice(s.as_bytes());
            }
            params.insert(PARAM_PROFILE_NAMES, p67);
            params.insert(PARAM_FW_VERSION, vec![0, 0, 70, 0]);
            params.insert(PARAM_CURRENT_PROFILE, vec![0]);
            params.insert(PARAM_EXTRA_PROFILES, vec![0, 0]);
            params.insert(PARAM_SLEEP_SECONDS, vec![120, 0, 44, 1]); // 120s, 300s
            params.insert(PARAM_LOW_BATTERY, vec![20]);
            params.insert(PARAM_REPORT_RATE, vec![0]);
            params.insert(PARAM_MACRO_ENABLED, vec![0; MACRO_SLOT_COUNT]);
            params.insert(PARAM_MACRO_COUNTS, vec![0; MACRO_SLOT_COUNT * 2]);
            params.insert(PARAM_MACRO_OFFSETS, vec![0; MACRO_SLOT_COUNT * 2]);
            params.insert(PARAM_MACRO_ACTIONS, vec![0; MACRO_BUFFER_SIZE]);
            params.insert(PARAM_LIFETIME_KEYS, 305896u64.to_le_bytes().to_vec());
            params.insert(PARAM_LIFETIME_UPTIME, 248332u64.to_le_bytes().to_vec());
            params.insert(PARAM_MODULE_TYPE, vec![0]);
            params.insert(PARAM_INPUT_MODE, vec![0, 0]);

            Self {
                opened: false,
                fail_write_on_id,
                drop_write_acks,
                write_attempts: Vec::new(),
                run_mode_history: Vec::new(),
                wireless_history: Vec::new(),
                factory_reset_calls: 0,
                queue: VecDeque::new(),
                params,
            }
        }
    }

    struct MockTransport {
        wireless: bool,
        state: Arc<Mutex<MockState>>,
    }

    impl HidTransport for MockTransport {
        fn is_wireless(&self) -> bool {
            self.wireless
        }

        fn connection_kind(&self) -> ConnectionKind {
            if self.wireless {
                ConnectionKind::Wireless24G
            } else {
                ConnectionKind::Usb
            }
        }

        fn product_name(&self) -> &str {
            "Mock Rainy75 V2"
        }

        fn open(&mut self) -> Result<()> {
            self.state.lock().unwrap().opened = true;
            Ok(())
        }

        fn close(&mut self) {
            self.state.lock().unwrap().opened = false;
        }

        fn send_report(&mut self, payload: &[u8]) -> Result<()> {
            let mut st = self.state.lock().unwrap();
            let cmd = payload[1];
            match cmd {
                CMD_ONLINE_CHECK => {
                    st.queue
                        .push_back(vec![FRAME_HEADER, CMD_ONLINE_CHECK, 5, 1, FRAME_FOOTER]);
                }
                CMD_BATTERY => {
                    st.queue
                        .push_back(vec![FRAME_HEADER, CMD_BATTERY, 6, 80, 0, FRAME_FOOTER]);
                }
                CMD_RECEIVER_FW => {
                    st.queue
                        .push_back(vec![FRAME_HEADER, CMD_RECEIVER_FW, 7, 1, 2, 3, FRAME_FOOTER]);
                }
                CMD_FACTORY_RESET => {
                    st.factory_reset_calls += 1;
                    st.queue
                        .push_back(vec![FRAME_HEADER, CMD_FACTORY_RESET, 4, FRAME_FOOTER]);
                }
                CMD_BEGIN_END_WIRELESS => {
                    let val = payload[3];
                    st.wireless_history.push(val);
                    if val == 1 {
                        st.queue.push_back(vec![
                            FRAME_HEADER,
                            CMD_BEGIN_END_WIRELESS,
                            5,
                            1,
                            FRAME_FOOTER,
                        ]);
                    }
                }
                CMD_RUN_MODE => {
                    let val = payload[3];
                    st.run_mode_history.push(val);
                    st.queue
                        .push_back(vec![FRAME_HEADER, CMD_RUN_MODE, 5, val, FRAME_FOOTER]);
                }
                CMD_READ_PARAM => {
                    let did = payload[3];
                    let ln = payload[4] as usize;
                    let off = (payload[5] as usize) | ((payload[6] as usize) << 8);
                    let data = st.params[&did][off..off + ln].to_vec();
                    let mut hdr = vec![
                        FRAME_HEADER,
                        CMD_READ_PARAM,
                        (ln + 10) as u8,
                        did,
                        ln as u8,
                        (off & 0xFF) as u8,
                        (off >> 8) as u8,
                    ];
                    hdr.extend_from_slice(&data);
                    let chk = sum16(&hdr);
                    hdr.push((chk & 0xFF) as u8);
                    hdr.push((chk >> 8) as u8);
                    hdr.push(FRAME_FOOTER);
                    st.queue.push_back(hdr);
                }
                CMD_WRITE_PARAM => {
                    let did = payload[3];
                    let ln = payload[4] as usize;
                    let off = (payload[5] as usize) | ((payload[6] as usize) << 8);
                    st.write_attempts.push(did);
                    if st.drop_write_acks > 0 {
                        st.drop_write_acks -= 1;
                        return Ok(());
                    }
                    if st.fail_write_on_id == Some(did) {
                        st.queue
                            .push_back(vec![FRAME_HEADER, CMD_WRITE_PARAM, 5, 2, FRAME_FOOTER]);
                        return Ok(());
                    }
                    st.params.get_mut(&did).unwrap()[off..off + ln]
                        .copy_from_slice(&payload[7..7 + ln]);
                    if did == PARAM_ADVANCED_RECORDS {
                        let adv = st.params[&PARAM_ADVANCED_RECORDS].clone();
                        let modes = st.params.get_mut(&PARAM_ADVANCED_MODES).unwrap();
                        for slot in 0..ADVANCED_SLOT_COUNT {
                            modes[slot] = adv[slot * 12];
                        }
                    } else if did == PARAM_MACRO_BIND_RECORDS {
                        let recs = st.params[&PARAM_MACRO_BIND_RECORDS].clone();
                        let occ = st.params.get_mut(&PARAM_MACRO_BIND_KEYS).unwrap();
                        let start_slot = off / 8;
                        let end_slot = (off + ln + 7) / 8;
                        for slot in start_slot..end_slot.min(MACRO_BIND_SLOT_COUNT) {
                            let val = recs[slot * 8];
                            occ[slot] = if val < TOTAL_PHYSICAL_KEYS as u8 { val } else { 255 };
                        }
                    } else if did == PARAM_MACRO_BIND_KEYS {
                        let occ = st.params[&PARAM_MACRO_BIND_KEYS].clone();
                        let recs = st.params.get_mut(&PARAM_MACRO_BIND_RECORDS).unwrap();
                        for slot in 0..MACRO_BIND_SLOT_COUNT {
                            if occ[slot] == 255 {
                                recs[slot * 8] = 255;
                            }
                        }
                    }

                    if did == PARAM_CURRENT_PROFILE && off == 0 && ln == 1 {
                        let p = st.params[&PARAM_CURRENT_PROFILE][0];
                        st.queue
                            .push_back(vec![FRAME_HEADER, CMD_PROFILE_ACK, 5, p, FRAME_FOOTER]);
                    } else {
                        st.queue
                            .push_back(vec![FRAME_HEADER, CMD_WRITE_PARAM, 5, 0, FRAME_FOOTER]);
                    }
                }
                _ => {}
            }
            Ok(())
        }

        fn read_report(&mut self, _timeout_ms: i32) -> Result<Option<Vec<u8>>> {
            Ok(self.state.lock().unwrap().queue.pop_front())
        }
    }

    fn make_ctrl(mock: &Arc<Mutex<MockState>>) -> Rainy75Controller {
        let m2 = Arc::clone(mock);
        Rainy75Controller::with_hooks(
            Arc::new(move || {
                Ok(Box::new(MockTransport {
                    wireless: true,
                    state: Arc::clone(&m2),
                }))
            }),
            Arc::new(|_| {}),
            Arc::new(|| Duration::from_secs(10)),
        )
    }

    #[test]
    fn packet_build_and_validate() {
        let rpkt = build_read_packet(50, 0, 8).unwrap();
        assert_eq!(&rpkt[..7], &[0xBE, 0xE4, 10, 50, 8, 0, 0]);
        assert_eq!(rpkt[9], 0xED);
        let rchk = sum16(&rpkt[..7]);
        assert_eq!(rchk, (rpkt[7] as u16) | ((rpkt[8] as u16) << 8));

        let payload = [1u8, 2, 3, 4];
        let wpkt = build_write_packet(50, 4, &payload).unwrap();
        assert_eq!(&wpkt[..7], &[0xBE, 0xE3, 14, 50, 4, 4, 0]);
        assert_eq!(&wpkt[7..11], &payload);

        let mut resp = vec![0xBE, 0xE4, 14, 50, 4, 4, 0];
        resp.extend_from_slice(&payload);
        let chk = sum16(&resp);
        resp.push((chk & 0xFF) as u8);
        resp.push((chk >> 8) as u8);
        resp.push(0xED);
        assert_eq!(validate_read_response(&resp, 50, 4, 4).unwrap(), payload);

        assert_eq!(parse_short_ack(&[0xBE, 0xE3, 5, 0, 0xED], 0xE3, None).unwrap(), 0);
        assert!(matches!(
            parse_short_ack(&[0xBE, 0xE3, 5, 2, 0xED], 0xE3, None),
            Err(RainyError::WriteRejected(2))
        ));
    }

    #[test]
    fn chunk_and_layout_invariants() {
        assert_eq!(chunk_range(0, 246, 3).unwrap(), vec![(0, 240), (240, 6)]);
        assert_eq!(chunk_range(0, 82, 1).unwrap(), vec![(0, 82)]);
        assert_eq!(KEYS.len(), 81);
        assert_eq!(EFFECTS.len(), 34);
        assert_eq!(MATRIX_EFFECTS.len(), 11);
        let led_set: std::collections::HashSet<u8> = KEYS.iter().map(|k| k.light_index).collect();
        assert_eq!(led_set.len(), 81);
        assert!(!led_set.contains(&(CAPS_COMPANION_LED as u8)));
        assert!(is_reserved_key(0, 76));
        assert!(is_reserved_key(1, 16));
        assert!(is_reserved_key(3, 23));
        assert!(!is_reserved_key(0, 32));
    }

    #[test]
    fn report_id_stripping_normalization() {
        let mut with_prefix = vec![0u8; 257];
        with_prefix[0] = 0x00;
        with_prefix[1] = 0xBE;
        with_prefix[2] = 0x65;
        let norm1 = normalize_hid_input_report(&with_prefix);
        assert_eq!(norm1.len(), 256);
        assert_eq!(norm1[0], 0xBE);
        assert_eq!(norm1[1], 0x65);

        let stripped = vec![0xBE, 0xE3, 0x05, 0x00, 0xED];
        let norm2 = normalize_hid_input_report(&stripped);
        assert_eq!(norm2.len(), 256);
        assert_eq!(&norm2[..5], &[0xBE, 0xE3, 0x05, 0x00, 0xED]);
    }

    #[test]
    fn color_helpers_and_caps_normalization() {
        assert_eq!(parse_color("#FFE4B5").unwrap(), (255, 228, 181));
        assert_eq!(parse_color("纯白").unwrap(), (255, 255, 255));
        assert_eq!(parse_color("10,20,30").unwrap(), (10, 20, 30));

        let (h, s, v) = hex_to_hsv_bytes("#ff0000").unwrap();
        assert_eq!((h, s, v), (0, 255, 240));
        assert_eq!(hsv_bytes_to_hex(h, s, v), "#ff0000");

        let mut rgb = vec![0u8; TOTAL_LEDS * 3];
        let mut flags = vec![0u8; TOTAL_LEDS];
        rgb[CAPS_PRIMARY_LED * 3..CAPS_PRIMARY_LED * 3 + 3].copy_from_slice(&[12, 34, 56]);
        flags[CAPS_PRIMARY_LED] = 1;
        normalize_caps_leds(&mut rgb, &mut flags).unwrap();
        assert_eq!(
            &rgb[CAPS_COMPANION_LED * 3..CAPS_COMPANION_LED * 3 + 3],
            &[12, 34, 56]
        );
        assert_eq!(flags[CAPS_COMPANION_LED], 1);
    }

    #[test]
    fn solid_color_per_key_and_restore_dynamic() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 0)));
        let ctrl = make_ctrl(&mock);

        let st = ctrl.set_solid_color(255, 228, 181, Some(100)).unwrap();
        assert!(st.is_full_solid);
        assert_eq!(st.static_count, TOTAL_LEDS);
        assert_eq!(st.key_colors[0], "#ffe4b5");
        assert_eq!(st.key_colors[CAPS_PRIMARY_LED], "#ffe4b5");
        assert_eq!(st.key_colors[CAPS_COMPANION_LED], "#ffe4b5");
        assert_eq!(mock.lock().unwrap().params[&PARAM_LIGHT_MODE][6], 255);
        assert_eq!(mock.lock().unwrap().run_mode_history, vec![0, 1]);
        assert_eq!(mock.lock().unwrap().wireless_history, vec![1, 0]);

        let mut map = BTreeMap::new();
        map.insert(CAPS_PRIMARY_LED as u8, "#112233".to_string());
        let st2 = ctrl.set_per_key_colors(&map, true).unwrap();
        assert_eq!(st2.static_count, 2);
        assert_eq!(st2.key_colors[CAPS_PRIMARY_LED], "#112233");
        assert_eq!(st2.key_colors[CAPS_COMPANION_LED], "#112233");

        let st3 = ctrl
            .set_dynamic_effect(&DynamicEffectPatch {
                mode: Some(9),
                brightness_pct: Some(75),
                speed_pct: Some(60),
                color_mode: Some(1),
                clear_static: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(st3.mode, 9);
        assert_eq!(st3.static_count, 0);
        assert_eq!(st3.color_mode, 1);
        assert_eq!(mock.lock().unwrap().params[&PARAM_LIGHT_MODE][6], 255);
    }

    #[test]
    fn overview_profile_rate_sleep_debounce_and_input_mode() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 0)));
        let ctrl = make_ctrl(&mock);

        let ov = ctrl.read_overview().unwrap();
        assert_eq!(ov.active_profile, 0);
        assert_eq!(ov.profile_names[0], "默认配置1");
        assert_eq!(ov.report_rate_hz, 8000);
        assert_eq!(ov.sleep_light_seconds, 120);
        assert_eq!(ov.sleep_deep_seconds, 300);
        assert_eq!(ov.total_keypresses, 305896);
        assert_eq!(ov.receiver_version.as_deref(), Some(&[1, 2, 3][..]));

        let ov_p3 = ctrl.switch_profile(2).unwrap();
        assert_eq!(ov_p3.active_profile, 2);
        assert!(ov_p3.extra_profiles_enabled[0]);

        let ov_rate = ctrl.set_report_rate(1).unwrap();
        assert_eq!(ov_rate.report_rate_hz, 4000);

        assert!(ctrl.set_sleep_minutes(20, 10).is_err());
        let ov_slp = ctrl.set_sleep_minutes(5, 15).unwrap();
        assert_eq!(ov_slp.sleep_light_seconds, 300);
        assert_eq!(ov_slp.sleep_deep_seconds, 900);

        assert!(ctrl.set_debounce(Some(5), None, Some(&[81])).is_err());
        let ov_db = ctrl
            .set_debounce(Some(10), Some(15), Some(&[32, 46]))
            .unwrap();
        assert_eq!(ov_db.debounce_press[32], 10);
        assert_eq!(ov_db.debounce_release[46], 15);
        assert_eq!(ov_db.debounce_press[0], 25);

        let run_modes_before = mock.lock().unwrap().run_mode_history.len();
        let ov_in = ctrl.set_input_mode(Some(true), Some(true)).unwrap();
        assert_eq!(
            ov_in.input_mode,
            Some(InputModeState {
                mac_mode: true,
                win_locked: true
            })
        );
        // Param 135 must NOT send CMD_RUN_MODE 0/1 around the write.
        assert_eq!(mock.lock().unwrap().run_mode_history.len(), run_modes_before);
    }

    #[test]
    fn keymap_remap_reserved_and_reset_layer() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 0)));
        let ctrl = make_ctrl(&mock);

        assert!(ctrl.set_keymap_entry(0, 76, 44).is_err());
        assert!(ctrl.set_keymap_entry(1, 16, 44).is_err());
        assert!(ctrl.set_keymap_entry(3, 23, 44).is_err());

        let km = ctrl.set_keymap_entry(0, 45, -8).unwrap();
        assert_eq!(km.layers[0][45], -8);

        let km_knob = ctrl.set_keymap_entry(0, 81, 204).unwrap();
        assert_eq!(km_knob.layers[0][81], 204);

        let km_reset = ctrl.reset_keymap_layer(0).unwrap();
        assert_eq!(km_reset.layers[0][45], 57);
        assert_eq!(km_reset.layers[0][76], 401);
    }

    #[test]
    fn advanced_keys_modes_slot0_and_conflicts() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 0)));
        let ctrl = make_ctrl(&mock);

        let init = ctrl.read_advanced_keys().unwrap();
        assert_eq!(init.records.len(), 1);
        assert_eq!(init.records[0].slot, 0);
        assert!(init.records[0].readonly);

        assert!(ctrl.delete_advanced_key(0).is_err());
        assert!(ctrl
            .set_advanced_key(&AdvancedKeyRecord {
                slot: 0,
                mode: 1,
                layer: 0,
                key1: 45,
                key2: 255,
                output_keycode: -8,
                hold_ms: 200,
                socd_mode: 0,
                input_modifiers: 0,
                output_modifiers: 0,
                readonly: false,
            })
            .is_err());

        // SOCD on A (46) + D (48)
        let after_socd = ctrl
            .set_advanced_key(&AdvancedKeyRecord {
                slot: 1,
                mode: 3,
                layer: 0,
                key1: 46,
                key2: 48,
                output_keycode: 0,
                hold_ms: 0,
                socd_mode: 0,
                input_modifiers: 0,
                output_modifiers: 0,
                readonly: false,
            })
            .unwrap();
        assert!(after_socd
            .records
            .iter()
            .any(|r| r.slot == 1 && r.mode == 3 && r.key1 == 46 && r.key2 == 48));

        // Conflict on key 46 in another slot must fail
        assert!(ctrl
            .set_advanced_key(&AdvancedKeyRecord {
                slot: 2,
                mode: 1,
                layer: 0,
                key1: 46,
                key2: 255,
                output_keycode: -8,
                hold_ms: 200,
                socd_mode: 0,
                input_modifiers: 0,
                output_modifiers: 0,
                readonly: false,
            })
            .is_err());

        // Mode 2 (TGL) allows FN layer code 402; mode 1 (MT) rejects 402
        assert!(!is_valid_advanced_output(1, 402));
        assert!(is_valid_advanced_output(2, 402));

        // Mode 4 (Override)
        let after_ovr = ctrl
            .set_advanced_key(&AdvancedKeyRecord {
                slot: 2,
                mode: 4,
                layer: 0,
                key1: 31,
                key2: 255,
                output_keycode: 6,
                hold_ms: 0,
                socd_mode: 0,
                input_modifiers: 1,
                output_modifiers: 2,
                readonly: false,
            })
            .unwrap();
        let rec2 = after_ovr.records.iter().find(|r| r.slot == 2).unwrap();
        assert_eq!(rec2.input_modifiers, 1);
        assert_eq!(rec2.output_modifiers, 2);
        assert_eq!(rec2.output_keycode, 6);

        let after_del = ctrl.delete_advanced_key(1).unwrap();
        assert!(!after_del.records.iter().any(|r| r.slot == 1));
    }

    #[test]
    fn macros_save_layout_bind_and_unbind() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 0)));
        let ctrl = make_ctrl(&mock);

        // Unbalanced macro must fail
        assert!(ctrl
            .save_macro(
                0,
                true,
                &[MacroAction {
                    keycode: 4,
                    state: 1,
                    delay_ms: 20
                }]
            )
            .is_err());

        let m_st = ctrl
            .save_macro(
                0,
                true,
                &[
                    MacroAction {
                        keycode: 4,
                        state: 1,
                        delay_ms: 25,
                    },
                    MacroAction {
                        keycode: 4,
                        state: 0,
                        delay_ms: 10,
                    },
                ],
            )
            .unwrap();
        assert_eq!(m_st.macros[0].action_count, 2);
        assert_eq!(m_st.macros[0].byte_offset, 0);
        assert_eq!(m_st.free_bytes, MACRO_BUFFER_SIZE - 10);

        let bound = ctrl
            .bind_macro(&MacroBinding {
                slot: 0,
                key_index: 31, // Q
                layer: 0,
                stop_type: 0,
                macro_index: 0,
                repeat_count: 1,
            })
            .unwrap();
        assert_eq!(bound.bindings.len(), 1);
        let km = ctrl.read_keymaps().unwrap();
        assert_eq!(km.layers[0][31], 151);

        let unbound = ctrl.unbind_macro(0, None).unwrap();
        assert!(unbound.bindings.is_empty());
        let km2 = ctrl.read_keymaps().unwrap();
        assert_eq!(km2.layers[0][31], DEFAULT_LAYER0[31]);
    }

    #[test]
    fn matrix_module_backup_and_factory_reset() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 0)));
        let ctrl = make_ctrl(&mock);

        assert!(!ctrl.read_matrix().unwrap().supported);
        mock.lock().unwrap().params.insert(PARAM_MODULE_TYPE, vec![2]);
        let mx = ctrl.set_matrix_solid("#00d4ff", Some(50)).unwrap();
        assert!(mx.supported);
        assert_eq!(mx.colors[0], "#00d4ff");

        ctrl.set_report_rate(2).unwrap();
        ctrl.set_keymap_entry(0, 31, 5).unwrap();
        let backup = ctrl.export_profile_backup().unwrap();
        assert_eq!(backup.report_rate_index, 2);
        assert_eq!(backup.keymaps[0][31], 5);

        ctrl.set_report_rate(0).unwrap();
        ctrl.set_keymap_entry(0, 31, 20).unwrap();
        let restored = ctrl.import_profile_backup(&backup).unwrap();
        assert_eq!(restored.report_rate_index, 2);
        assert_eq!(ctrl.read_keymaps().unwrap().layers[0][31], 5);

        assert!(ctrl.factory_reset(false).is_err());
        ctrl.factory_reset(true).unwrap();
        assert_eq!(mock.lock().unwrap().factory_reset_calls, 1);
    }

    #[test]
    fn failure_still_restores_scan_and_closes_wireless() {
        let mock = Arc::new(Mutex::new(MockState::new(Some(PARAM_KEY_RGB), 0)));
        let ctrl = make_ctrl(&mock);

        let err = ctrl.set_solid_color(255, 255, 255, None).unwrap_err();
        assert!(matches!(err, RainyError::WriteRejected(2)));
        let st = mock.lock().unwrap();
        assert_eq!(
            st.write_attempts.iter().filter(|&&id| id == PARAM_KEY_RGB).count(),
            1
        );
        assert_eq!(st.run_mode_history, vec![0, 1]);
        assert_eq!(st.wireless_history, vec![1, 0]);
        assert!(!st.opened);
    }

    #[test]
    fn transient_write_timeout_retries_and_post_write_pacing() {
        let mock = Arc::new(Mutex::new(MockState::new(None, 1)));
        let m2 = Arc::clone(&mock);
        let now = Arc::new(Mutex::new(Duration::from_secs(100)));
        let sleeps = Arc::new(Mutex::new(Vec::<Duration>::new()));

        let now_clock = Arc::clone(&now);
        let now_sleep = Arc::clone(&now);
        let sleeps_rec = Arc::clone(&sleeps);

        let ctrl = Rainy75Controller::with_hooks(
            Arc::new(move || {
                Ok(Box::new(MockTransport {
                    wireless: true,
                    state: Arc::clone(&m2),
                }))
            }),
            Arc::new(move |d| {
                sleeps_rec.lock().unwrap().push(d);
                let mut t = now_sleep.lock().unwrap();
                *t += d;
            }),
            Arc::new(move || *now_clock.lock().unwrap()),
        );

        let st = ctrl.set_solid_color(255, 228, 181, Some(100)).unwrap();
        assert!(st.is_full_solid);
        assert_eq!(
            mock.lock()
                .unwrap()
                .write_attempts
                .iter()
                .filter(|&&id| id == PARAM_KEY_RGB)
                .count(),
            3
        );
        let rec = sleeps.lock().unwrap();
        assert!(rec.contains(&Duration::from_millis(100)));
        assert!(rec.contains(&Duration::from_millis(50)));
    }

    /// Live hardware lighting round-trip test (requires connected Rainy75 V2).
    /// Run with: cargo test -p open-rainy-core -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_hardware_solid_roundtrip() {
        let ctrl = Rainy75Controller::new();
        let snapshot = ctrl.read_lighting_raw().expect("read_lighting_raw");
        let orig_st = ctrl.read_status().expect("read_status");
        println!(
            "Original: conn={:?} bat={:?} mode={} static={}",
            orig_st.connection, orig_st.battery, orig_st.mode, orig_st.static_count
        );

        struct RestoreGuard<'a> {
            ctrl: &'a Rainy75Controller,
            snapshot: &'a LightingSnapshot,
        }
        impl Drop for RestoreGuard<'_> {
            fn drop(&mut self) {
                let _ = self.ctrl.write_lighting_raw(self.snapshot);
            }
        }
        let _guard = RestoreGuard {
            ctrl: &ctrl,
            snapshot: &snapshot,
        };

        let st_solid = ctrl
            .set_solid_color(0xFF, 0xE4, 0xB5, Some(100))
            .expect("set_solid_color");
        assert!(st_solid.is_full_solid);
        assert_eq!(st_solid.static_count, TOTAL_LEDS);
        assert!(st_solid.enabled);
        assert_eq!(st_solid.key_colors[0], "#ffe4b5");
        assert_eq!(st_solid.key_colors[CAPS_PRIMARY_LED], "#ffe4b5");
        assert_eq!(st_solid.key_colors[CAPS_COMPANION_LED], "#ffe4b5");

        let st_clr = ctrl.clear_static(None).expect("clear_static");
        assert_eq!(st_clr.static_count, 0);

        drop(_guard);
        let restored = ctrl.read_status().expect("read restored status");
        assert_eq!(restored.mode, orig_st.mode);
        assert_eq!(restored.static_count, orig_st.static_count);
        assert_eq!(restored.raw_p50, orig_st.raw_p50);
        println!(
            "Restored cleanly: mode={} static={} bat={:?}",
            restored.mode, restored.static_count, restored.battery
        );
    }

    /// Live hardware system overview & sleep round-trip test (requires connected Rainy75 V2).
    /// Run with: cargo test -p open-rainy-core -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_hardware_system_and_sleep_roundtrip() {
        let ctrl = Rainy75Controller::new();
        let orig = ctrl.read_overview().expect("read_overview");
        println!(
            "Overview: profile={} rate={}Hz sleep={}s/{}s keys={} uptime={}s adv_slots={}",
            orig.active_profile + 1,
            orig.report_rate_hz,
            orig.sleep_light_seconds,
            orig.sleep_deep_seconds,
            orig.total_keypresses,
            orig.total_uptime_seconds,
            ctrl.read_advanced_keys().expect("read_advanced_keys").records.len()
        );

        struct SleepRestoreGuard<'a> {
            ctrl: &'a Rainy75Controller,
            light_s: u16,
            deep_s: u16,
        }
        impl Drop for SleepRestoreGuard<'_> {
            fn drop(&mut self) {
                let _ = self.ctrl.set_sleep_seconds(self.light_s, self.deep_s);
            }
        }
        let _guard = SleepRestoreGuard {
            ctrl: &ctrl,
            light_s: orig.sleep_light_seconds,
            deep_s: orig.sleep_deep_seconds,
        };

        let changed = ctrl.set_sleep_minutes(1, 3).expect("set_sleep_minutes(1, 3)");
        assert_eq!(changed.sleep_light_seconds, 60);
        assert_eq!(changed.sleep_deep_seconds, 180);

        drop(_guard);
        let restored = ctrl.read_overview().expect("read restored overview");
        assert_eq!(restored.sleep_light_seconds, orig.sleep_light_seconds);
        assert_eq!(restored.sleep_deep_seconds, orig.sleep_deep_seconds);
        println!(
            "Sleep restored cleanly: {}s / {}s",
            restored.sleep_light_seconds, restored.sleep_deep_seconds
        );
    }
}
