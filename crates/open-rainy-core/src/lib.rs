pub mod controller;
pub mod layout;
pub mod protocol;
pub mod transport;

pub use controller::{DynamicEffectPatch, KeyboardStatus, LightingSnapshot, Rainy75Controller};
pub use layout::{
    effect_by_id, key_groups, layout_info, EffectDef, KeyDef, LayoutInfo, SolidPresetDef,
    BUILTIN_SOLID_PRESETS, CAPS_COMPANION_LED, CAPS_PRIMARY_LED, EFFECTS, KEYS,
    MAX_BRIGHTNESS_RAW, TOTAL_LEDS,
};
pub use protocol::{parse_color, rgb_to_hex, RainyError, Result};
pub use transport::{discover_devices, ConnectionKind, DeviceInfo, HidTransport, HidapiTransport};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{PARAM_CURRENT_PROFILE, PARAM_KEY_RGB, PARAM_KEY_STATIC_FLAGS, PARAM_LIGHT_MODE};
    use crate::protocol::{
        build_read_packet, build_write_packet, chunk_range, hex_to_hsv_bytes, hsv_bytes_to_hex,
        normalize_caps_leds, parse_short_ack, sum16, validate_read_response, CMD_BATTERY,
        CMD_BEGIN_END_WIRELESS, CMD_ONLINE_CHECK, CMD_READ_PARAM, CMD_RUN_MODE, CMD_WRITE_PARAM,
        FRAME_FOOTER, FRAME_HEADER,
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
        queue: VecDeque<Vec<u8>>,
        params: BTreeMap<u8, Vec<u8>>,
    }

    impl MockState {
        fn new(fail_write_on_id: Option<u8>, drop_write_acks: usize) -> Self {
            let mut params = BTreeMap::new();
            params.insert(PARAM_CURRENT_PROFILE, vec![0]);
            params.insert(PARAM_LIGHT_MODE, vec![109, 85, 255, 240, 120, 1, 255, 0]);
            params.insert(PARAM_KEY_STATIC_FLAGS, vec![0; TOTAL_LEDS]);
            params.insert(PARAM_KEY_RGB, vec![0; TOTAL_LEDS * 3]);
            Self {
                opened: false,
                fail_write_on_id,
                drop_write_acks,
                write_attempts: Vec::new(),
                run_mode_history: Vec::new(),
                wireless_history: Vec::new(),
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
                    st.queue
                        .push_back(vec![FRAME_HEADER, CMD_WRITE_PARAM, 5, 0, FRAME_FOOTER]);
                }
                _ => {}
            }
            Ok(())
        }

        fn read_report(&mut self, _timeout_ms: i32) -> Result<Option<Vec<u8>>> {
            Ok(self.state.lock().unwrap().queue.pop_front())
        }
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
        let led_set: std::collections::HashSet<u8> = KEYS.iter().map(|k| k.light_index).collect();
        assert_eq!(led_set.len(), 81);
        assert!(!led_set.contains(&(CAPS_COMPANION_LED as u8)));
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
        let m2 = Arc::clone(&mock);
        let ctrl = Rainy75Controller::with_hooks(
            Arc::new(move || {
                Ok(Box::new(MockTransport {
                    wireless: true,
                    state: Arc::clone(&m2),
                }))
            }),
            Arc::new(|_| {}),
            Arc::new(|| Duration::from_secs(10)),
        );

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
    fn failure_still_restores_scan_and_closes_wireless() {
        let mock = Arc::new(Mutex::new(MockState::new(Some(PARAM_KEY_RGB), 0)));
        let m2 = Arc::clone(&mock);
        let ctrl = Rainy75Controller::with_hooks(
            Arc::new(move || {
                Ok(Box::new(MockTransport {
                    wireless: true,
                    state: Arc::clone(&m2),
                }))
            }),
            Arc::new(|_| {}),
            Arc::new(|| Duration::from_secs(10)),
        );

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

    /// Live hardware round-trip test (requires connected Rainy75 V2).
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
}
