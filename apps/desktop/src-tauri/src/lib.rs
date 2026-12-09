mod presets;

use open_rainy_core::{
    layout_info, parse_color, ConnectionKind, DynamicEffectPatch, KeyboardStatus, LayoutInfo,
    Rainy75Controller,
};
use presets::{PresetStore, SavePresetInput, SavedPreset};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

struct AppState {
    controller: Arc<Rainy75Controller>,
    presets: Arc<PresetStore>,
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
    let tip = format!("Open Rainy · {conn}{bat}");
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
fn list_presets(state: State<'_, AppState>) -> Result<Vec<SavedPreset>, String> {
    state.presets.list()
}

#[tauri::command]
fn save_preset(
    state: State<'_, AppState>,
    preset: SavePresetInput,
) -> Result<Vec<SavedPreset>, String> {
    state.presets.add(preset)
}

#[tauri::command]
fn delete_preset(state: State<'_, AppState>, id: String) -> Result<Vec<SavedPreset>, String> {
    state.presets.delete(&id)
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
    let sep1 = PredefinedMenuItem::separator(app)?;
    let white_item = MenuItem::with_id(app, "tray-solid-white", "纯色常亮: 纯白 (#FFFFFF)", true, None::<&str>)?;
    let warm_item = MenuItem::with_id(app, "tray-solid-warm", "纯色常亮: 暖白 (#FFE4B5)", true, None::<&str>)?;
    let ice_item = MenuItem::with_id(app, "tray-solid-ice", "纯色常亮: 冰蓝 (#00D4FF)", true, None::<&str>)?;
    let green_item = MenuItem::with_id(app, "tray-solid-green", "纯色常亮: 翡翠绿 (#00E676)", true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let clear_item = MenuItem::with_id(app, "tray-clear-static", "恢复动态灯效 / Dynamic", true, None::<&str>)?;
    let off_item = MenuItem::with_id(app, "tray-off", "关闭背光 / Lights Off", true, None::<&str>)?;
    let sep3 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "tray-quit", "退出 / Quit", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &show_item,
            &sep1,
            &white_item,
            &warm_item,
            &ice_item,
            &green_item,
            &sep2,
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
                        let res = run_blocking(move || match action.as_str() {
                            "tray-solid-white" => ctrl_clone.set_solid_color(255, 255, 255, None),
                            "tray-solid-warm" => ctrl_clone.set_solid_color(255, 228, 181, None),
                            "tray-solid-ice" => ctrl_clone.set_solid_color(0, 212, 255, None),
                            "tray-solid-green" => ctrl_clone.set_solid_color(0, 230, 118, None),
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
            let presets_path = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("presets.json");
            let state = AppState {
                controller: Arc::clone(&controller),
                presets: Arc::new(PresetStore::new(presets_path)),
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
            set_solid_color,
            set_per_key_colors,
            clear_static,
            set_dynamic_effect,
            set_power,
            set_brightness,
            list_presets,
            save_preset,
            delete_preset,
            hide_to_tray,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Open Rainy desktop application");
}
