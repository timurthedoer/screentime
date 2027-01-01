#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod block;
mod commands;
mod shell;
mod state;
mod tracker;
mod win;

use std::error::Error;
use std::sync::{Arc, Mutex};

use chrono::Local;
use screentime_core::demo;
use screentime_core::store::Store;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use state::{lock, AppState};
use tracker::Tracker;

/// Passed by the autostart entry: stay in the tray, open no window.
const HIDDEN: &str = "--hidden";
/// Opens with demo data. Real tracking goes on in the background.
const DEMO: &str = "--demo";

fn main() {
    let app = tauri::Builder::default()
        // Must come first, so that a second launch exits before doing anything.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            shell::show_window(app);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Warn)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN]),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::get_week,
            commands::get_icon,
            commands::set_category,
            commands::save_settings,
            commands::set_demo,
            commands::set_autostart,
            commands::list_items,
            commands::list_limits,
            commands::save_limit,
            commands::delete_limit,
            commands::set_password,
            commands::get_block,
            commands::unlock_with_password,
            commands::unlock_after_wait,
        ])
        .setup(|app| setup(app.handle()))
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                shell::explain_tray_once(window.app_handle());
            }
        })
        .build(tauri::generate_context!())
        .expect("failed to start Screentime");

    app.run(|app, event| match event {
        // No code means the last window was closed: keep running in the tray.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => {
            let tracker = app.state::<Mutex<Option<Tracker>>>();
            let tracker = lock(&tracker).take();
            if let Some(tracker) = tracker {
                tracker.stop();
            }
        }
        _ => {}
    });
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn Error>> {
    let has_flag = |flag: &str| std::env::args().any(|a| a == flag);

    let dir = app.path().app_local_data_dir()?;
    std::fs::create_dir_all(&dir)?;
    let store = Store::open(&dir.join("screentime.db"))?;
    let settings = store.settings()?;
    let language = settings.language;
    let demo = if has_flag(DEMO) {
        Some(demo::store(Local::now().date_naive())?)
    } else {
        None
    };

    let state = Arc::new(AppState {
        store: Mutex::new(store),
        demo: Mutex::new(demo),
        settings: Mutex::new(settings),
        block: Mutex::new(None),
    });
    app.manage(state.clone());
    app.manage(Mutex::new(Some(Tracker::start(app.clone(), state)?)));

    shell::create_tray(app, language)?;
    if !has_flag(HIDDEN) {
        shell::show_window(app);
    }
    Ok(())
}
