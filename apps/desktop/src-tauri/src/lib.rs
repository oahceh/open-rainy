mod storage;

use open_rainy_core::{
    layout_info, parse_color, AdvancedKeyRecord, AdvancedKeysState, ConnectionKind,
    DeviceOverview, DynamicEffectPatch, KeyboardStatus, KeymapState, LayoutInfo, MacroAction,
    MacroBinding, MacrosState, MatrixStatus, ProfileBackup, Rainy75Controller,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use storage::{AppStore, SavePresetInput, SavedPreset};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

struct AppState {
    controller: Arc<Rainy75Controller>,
    store: Arc<AppStore>,
}

fn update_tray_tooltip(app: &AppHandle, st: &KeyboardStatus) {
    let conn = match st.connection {
        ConnectionKind::Wireless24G => "2.4G",
        ConnectionKind::Usb => "USB",
    };
    let bat = st
        .battery
        .map(|b| format!(" · {b}%"))
        .unwrap_or_default();
    let tip = format!("Open Rainy · P{} · {conn}{bat}", st.profile);
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(tip));
    }
}

async fn run_blocking<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> open_rainy_core::Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("后台任务失败: {e}"))?
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_layout() -> LayoutInfo {
    layout_info()
}

#[tauri::command]
async fn get_status(app: AppHandle, state: State<'_, AppState>) -> Result<KeyboardStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.read_status()).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn get_overview(app: AppHandle, state: State<'_, AppState>) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov = run_blocking(move || ctrl.read_overview()).await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn set_solid_color(
    app: AppHandle,
    state: State<'_, AppState>,
    hex: String,
    brightness_pct: Option<u8>,
) -> Result<KeyboardStatus, String> {
    let (r, g, b) = parse_color(&hex).map_err(|e| e.to_string())?;
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.set_solid_color(r, g, b, brightness_pct)).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn set_per_key_colors(
    app: AppHandle,
    state: State<'_, AppState>,
    led_map: BTreeMap<u8, String>,
    clear_others: bool,
) -> Result<KeyboardStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.set_per_key_colors(&led_map, clear_others)).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn clear_static(
    app: AppHandle,
    state: State<'_, AppState>,
    led_indices: Option<Vec<u8>>,
) -> Result<KeyboardStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.clear_static(led_indices.as_deref())).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn set_dynamic_effect(
    app: AppHandle,
    state: State<'_, AppState>,
    patch: DynamicEffectPatch,
) -> Result<KeyboardStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.set_dynamic_effect(&patch)).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn set_power(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<KeyboardStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.set_power(enabled)).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn set_brightness(
    app: AppHandle,
    state: State<'_, AppState>,
    brightness_pct: u8,
) -> Result<KeyboardStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    let st = run_blocking(move || ctrl.set_brightness(brightness_pct)).await?;
    update_tray_tooltip(&app, &st);
    Ok(st)
}

#[tauri::command]
async fn switch_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_idx: u8,
) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov = run_blocking(move || ctrl.switch_profile(profile_idx)).await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn set_report_rate(
    app: AppHandle,
    state: State<'_, AppState>,
    rate_index: u8,
) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov = run_blocking(move || ctrl.set_report_rate(rate_index)).await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn set_sleep_minutes(
    app: AppHandle,
    state: State<'_, AppState>,
    light_minutes: u16,
    deep_minutes: u16,
) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov = run_blocking(move || ctrl.set_sleep_minutes(light_minutes, deep_minutes)).await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn set_debounce(
    app: AppHandle,
    state: State<'_, AppState>,
    press_ms: Option<u8>,
    release_ms: Option<u8>,
    key_indices: Option<Vec<u8>>,
) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov =
        run_blocking(move || ctrl.set_debounce(press_ms, release_ms, key_indices.as_deref()))
            .await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn set_input_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    mac_mode: Option<bool>,
    win_locked: Option<bool>,
) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov = run_blocking(move || ctrl.set_input_mode(mac_mode, win_locked)).await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn get_keymaps(state: State<'_, AppState>) -> Result<KeymapState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.read_keymaps()).await
}

#[tauri::command]
async fn set_keymap_entry(
    state: State<'_, AppState>,
    layer: u8,
    key_index: u8,
    keycode: i16,
) -> Result<KeymapState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.set_keymap_entry(layer, key_index, keycode)).await
}

#[tauri::command]
async fn reset_keymap_layer(state: State<'_, AppState>, layer: u8) -> Result<KeymapState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.reset_keymap_layer(layer)).await
}

#[tauri::command]
async fn get_advanced_keys(state: State<'_, AppState>) -> Result<AdvancedKeysState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.read_advanced_keys()).await
}

#[tauri::command]
async fn set_advanced_key(
    state: State<'_, AppState>,
    record: AdvancedKeyRecord,
) -> Result<AdvancedKeysState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.set_advanced_key(&record)).await
}

#[tauri::command]
async fn delete_advanced_key(
    state: State<'_, AppState>,
    slot: u8,
) -> Result<AdvancedKeysState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.delete_advanced_key(slot)).await
}

#[tauri::command]
async fn get_macros(state: State<'_, AppState>) -> Result<MacrosState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.read_macros()).await
}

#[tauri::command]
async fn save_macro(
    state: State<'_, AppState>,
    macro_index: u8,
    enabled: bool,
    actions: Vec<MacroAction>,
) -> Result<MacrosState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.save_macro(macro_index, enabled, &actions)).await
}

#[tauri::command]
async fn bind_macro(
    state: State<'_, AppState>,
    binding: MacroBinding,
) -> Result<MacrosState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.bind_macro(&binding)).await
}

#[tauri::command]
async fn unbind_macro(
    state: State<'_, AppState>,
    slot: u8,
    restore_keycode: Option<i16>,
) -> Result<MacrosState, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.unbind_macro(slot, restore_keycode)).await
}

#[tauri::command]
async fn get_matrix(state: State<'_, AppState>) -> Result<MatrixStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.read_matrix()).await
}

#[tauri::command]
async fn set_matrix_effect(
    state: State<'_, AppState>,
    patch: DynamicEffectPatch,
) -> Result<MatrixStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.set_matrix_effect(&patch)).await
}

#[tauri::command]
async fn set_matrix_solid(
    state: State<'_, AppState>,
    hex: String,
    brightness_pct: Option<u8>,
) -> Result<MatrixStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.set_matrix_solid(&hex, brightness_pct)).await
}

#[tauri::command]
async fn set_matrix_per_key(
    state: State<'_, AppState>,
    colors: BTreeMap<u8, String>,
    clear_others: bool,
) -> Result<MatrixStatus, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.set_matrix_per_key(&colors, clear_others)).await
}

#[tauri::command]
async fn export_profile_backup(state: State<'_, AppState>) -> Result<ProfileBackup, String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.export_profile_backup()).await
}

#[tauri::command]
async fn import_profile_backup(
    app: AppHandle,
    state: State<'_, AppState>,
    backup: ProfileBackup,
) -> Result<DeviceOverview, String> {
    let ctrl = Arc::clone(&state.controller);
    let ov = run_blocking(move || ctrl.import_profile_backup(&backup)).await?;
    update_tray_tooltip(&app, &ov.lighting);
    Ok(ov)
}

#[tauri::command]
async fn factory_reset(
    app: AppHandle,
    state: State<'_, AppState>,
    confirm: bool,
) -> Result<(), String> {
    let ctrl = Arc::clone(&state.controller);
    run_blocking(move || ctrl.factory_reset(confirm)).await?;
    let ctrl2 = Arc::clone(&state.controller);
    if let Ok(ov) = run_blocking(move || ctrl2.read_overview()).await {
        update_tray_tooltip(&app, &ov.lighting);
        let _ = app.emit("overview-updated", &ov);
    }
    Ok(())
}

#[tauri::command]
fn list_presets(state: State<'_, AppState>) -> Result<Vec<SavedPreset>, String> {
    state.store.list_presets()
}

#[tauri::command]
fn save_preset(
    state: State<'_, AppState>,
    preset: SavePresetInput,
) -> Result<Vec<SavedPreset>, String> {
    state.store.add_preset(preset)
}

#[tauri::command]
fn delete_preset(state: State<'_, AppState>, id: String) -> Result<Vec<SavedPreset>, String> {
    state.store.delete_preset(&id)
}

#[tauri::command]
fn get_profile_aliases(state: State<'_, AppState>) -> Result<[String; 4], String> {
    state.store.get_profile_aliases()
}

#[tauri::command]
fn set_profile_alias(
    state: State<'_, AppState>,
    slot: u8,
    alias: String,
) -> Result<[String; 4], String> {
    state.store.set_profile_alias(slot, alias)
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn setup_tray(app: &AppHandle, ctrl: Arc<Rainy75Controller>) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "tray-show", "显示主界面 / Show", true, None::<&str>)?;
    let sep0 = PredefinedMenuItem::separator(app)?;
    let prof0 = MenuItem::with_id(app, "tray-profile-0", "切换到配置 1 / Profile 1", true, None::<&str>)?;
    let prof1 = MenuItem::with_id(app, "tray-profile-1", "切换到配置 2 / Profile 2", true, None::<&str>)?;
    let prof2 = MenuItem::with_id(app, "tray-profile-2", "切换到配置 3 / Profile 3", true, None::<&str>)?;
    let prof3 = MenuItem::with_id(app, "tray-profile-3", "切换到配置 4 / Profile 4", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let white_item = MenuItem::with_id(app, "tray-solid-white", "纯色常亮: 纯白 (#FFFFFF)", true, None::<&str>)?;
    let warm_item = MenuItem::with_id(app, "tray-solid-warm", "纯色常亮: 暖白 (#FFE4B5)", true, None::<&str>)?;
    let ice_item = MenuItem::with_id(app, "tray-solid-ice", "纯色常亮: 冰蓝 (#00D4FF)", true, None::<&str>)?;
    let sea_item = MenuItem::with_id(app, "tray-solid-sea", "纯色常亮: 海蓝 (#2D60FF)", true, None::<&str>)?;
    let green_item = MenuItem::with_id(app, "tray-solid-green", "纯色常亮: 翡翠绿 (#00E676)", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let rainbow_item = MenuItem::with_id(app, "tray-dynamic-rainbow", "动态灯效: 彩虹横流 / Rainbow", true, None::<&str>)?;
    let clear_item = MenuItem::with_id(app, "tray-clear-static", "恢复当前动态 / Restore Dynamic", true, None::<&str>)?;
    let off_item = MenuItem::with_id(app, "tray-off", "关闭背光 / Lights Off", true, None::<&str>)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "tray-quit", "退出 / Quit", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &sep0,
            &prof0,
            &prof1,
            &prof2,
            &prof3,
            &sep1,
            &white_item,
            &warm_item,
            &ice_item,
            &sea_item,
            &green_item,
            &sep2,
            &rainbow_item,
            &clear_item,
            &off_item,
            &sep3,
            &quit_item,
        ],
    )?;

    let icon = Image::from_bytes(include_bytes!("../icons/32x32.png"))?;

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .tooltip("Open Rainy — Rainy75 V2")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .on_menu_event(move |app, event| {
            let id = event.id.as_ref();
            match id {
                "tray-show" => show_main_window(app),
                "tray-quit" => app.exit(0),
                _ => {
                    let ctrl_clone = Arc::clone(&ctrl);
                    let app_clone = app.clone();
                    let action = id.to_string();
                    tauri::async_runtime::spawn(async move {
                        if let Some(rest) = action.strip_prefix("tray-profile-") {
                            if let Ok(idx) = rest.parse::<u8>() {
                                if let Ok(ov) =
                                    run_blocking(move || ctrl_clone.switch_profile(idx)).await
                                {
                                    update_tray_tooltip(&app_clone, &ov.lighting);
                                    let _ = app_clone.emit("overview-updated", &ov);
                                    let _ = app_clone.emit("status-updated", &ov.lighting);
                                }
                            }
                            return;
                        }
                        let res = run_blocking(move || match action.as_str() {
                            "tray-solid-white" => ctrl_clone.set_solid_color(255, 255, 255, None),
                            "tray-solid-warm" => ctrl_clone.set_solid_color(255, 228, 181, None),
                            "tray-solid-ice" => ctrl_clone.set_solid_color(0, 212, 255, None),
                            "tray-solid-sea" => ctrl_clone.set_solid_color(45, 96, 255, None),
                            "tray-solid-green" => ctrl_clone.set_solid_color(0, 230, 118, None),
                            "tray-dynamic-rainbow" => ctrl_clone.set_dynamic_effect(&DynamicEffectPatch {
                                mode: Some(9),
                                color_mode: Some(1),
                                clear_static: true,
                                ..Default::default()
                            }),
                            "tray-clear-static" => ctrl_clone.clear_static(None),
                            "tray-off" => ctrl_clone.set_power(false),
                            _ => ctrl_clone.read_status(),
                        })
                        .await;
                        if let Ok(st) = res {
                            update_tray_tooltip(&app_clone, &st);
                            let _ = app_clone.emit("status-updated", &st);
                        }
                    });
                }
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let controller = Arc::new(Rainy75Controller::new());

    tauri::Builder::default()
        .setup(move |app| {
            let store_path = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("open_rainy_store.json");
            let state = AppState {
                controller: Arc::clone(&controller),
                store: Arc::new(AppStore::new(store_path)),
            };
            app.manage(state);
            setup_tray(app.handle(), Arc::clone(&controller))?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_layout,
            get_status,
            get_overview,
            set_solid_color,
            set_per_key_colors,
            clear_static,
            set_dynamic_effect,
            set_power,
            set_brightness,
            switch_profile,
            set_report_rate,
            set_sleep_minutes,
            set_debounce,
            set_input_mode,
            get_keymaps,
            set_keymap_entry,
            reset_keymap_layer,
            get_advanced_keys,
            set_advanced_key,
            delete_advanced_key,
            get_macros,
            save_macro,
            bind_macro,
            unbind_macro,
            get_matrix,
            set_matrix_effect,
            set_matrix_solid,
            set_matrix_per_key,
            export_profile_backup,
            import_profile_backup,
            factory_reset,
            list_presets,
            save_preset,
            delete_preset,
            get_profile_aliases,
            set_profile_alias,
            hide_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Open Rainy desktop application");
}
