#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod games;
mod keys;
mod runtime;
mod session;
mod store;
mod system;

use runtime::{Runtime, Status};
use serde::Serialize;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};
use wheel_core::config::Config;
use wheel_device::{g920, Control};

#[derive(Serialize)]
struct Snapshot {
    config: Config,
    status: Status,
    controls: Vec<&'static Control>,
}

#[tauri::command]
fn snapshot(runtime: State<Arc<Runtime>>) -> Snapshot {
    Snapshot {
        config: runtime.config.lock().unwrap().clone(),
        status: runtime.status.lock().unwrap().clone(),
        controls: g920::controls().collect(),
    }
}

#[tauri::command]
fn save_config(runtime: State<Arc<Runtime>>, config: Config) -> Result<(), String> {
    runtime.save(config)
}

#[tauri::command]
fn is_key_supported(code: &str) -> bool {
    keys::scan_code(code).is_some()
}

#[tauri::command]
fn set_paused(runtime: State<Arc<Runtime>>, paused: bool) {
    runtime.set_paused(paused);
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            app.manage(Runtime::start(app.handle().clone(), store::Store::new(&dir)));

            let open = MenuItem::with_id(app, "open", "Abrir", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("ícone do app").clone())
                .tooltip("Wheel App")
                .menu(&Menu::with_items(app, &[&open, &quit])?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show(app),
                    "quit" => {
                        // Solta qualquer tecla em uso antes de encerrar.
                        app.state::<Arc<Runtime>>().set_paused(true);
                        std::thread::sleep(std::time::Duration::from_millis(60));
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                        show(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            // Fechar a janela mantém o app na bandeja, com os botões funcionando.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                window.state::<Arc<Runtime>>().set_paused(false);
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![games::installed_games, snapshot, save_config, set_paused, is_key_supported])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o app");
}
