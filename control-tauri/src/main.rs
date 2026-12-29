#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf, process::Command};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

#[derive(Serialize, Deserialize, Clone)]
struct AppSettings {
    pet_color: String,
    pet_walk: bool,
    city: String,
    lat: f64,
    lon: f64,
    always_on_top: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            pet_color: "#FF8C42".into(),
            pet_walk: true,
            city: "Череповец".into(),
            lat: 59.13,
            lon: 37.90,
            always_on_top: true,
        }
    }
}

fn settings_path() -> PathBuf {
    let base = env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join("PixelPetSuite");
    let _ = fs::create_dir_all(&dir);
    dir.join("settings.json")
}

#[tauri::command]
fn load_settings() -> AppSettings {
    let path = settings_path();
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(cfg) = serde_json::from_str::<AppSettings>(&content) {
            return cfg;
        }
    }
    AppSettings::default()
}

#[tauri::command]
fn save_settings(cfg: AppSettings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    fs::write(settings_path(), json).map_err(|e| e.to_string())
}

#[tauri::command]
fn launch_widget() -> Result<String, String> {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let widget = dir.join("pixel-pet.exe");
            if widget.exists() {
                Command::new(widget).spawn().map_err(|e| e.to_string())?;
                return Ok("Виджет запущен!".into());
            }
        }
    }
    Err("Положи pixel-pet.exe в ту же папку, где лежит этот пульт".into())
}

#[tauri::command]
fn stop_widget() {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "pixel-pet.exe"])
        .output();
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let open_i = MenuItem::with_id(app, "open", "Открыть пульт", true, None::<&str>)?;
            let start_i = MenuItem::with_id(app, "start", "Запустить виджет", true, None::<&str>)?;
            let stop_i = MenuItem::with_id(app, "stop", "Остановить виджет", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_i, &start_i, &stop_i, &quit_i])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("PixelPet — Пульт управления")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(w) = app.get_webview_window("settings") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "start" => {
                        let _ = launch_widget();
                    }
                    "stop" => {
                        stop_widget();
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("settings") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            launch_widget,
            stop_widget
        ])
        .run(tauri::generate_context!())
        .expect("error while running control panel");
}
