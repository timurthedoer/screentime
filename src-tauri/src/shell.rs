//! Main window and tray icon.

use std::sync::Arc;

use screentime_core::settings::Language;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::Color;
use tauri::{AppHandle, Manager, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};
use tauri_plugin_notification::NotificationExt;

use crate::state::{lock, AppState};

const MAIN: &str = "main";
const TRAY: &str = "tray";
const SIZE: (f64, f64) = (1120.0, 800.0);
const MIN_SIZE: (f64, f64) = (760.0, 520.0);

/// The window is destroyed when closed, so that only the small tracker stays in
/// memory, and is created again here.
pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let (width, height) = initial_size(app);
    let window = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .title("Screentime")
        .inner_size(width, height)
        .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
        .center()
        .theme(Some(Theme::Dark))
        .background_color(Color(0, 0, 0, 255))
        .build();
    match window {
        Ok(window) => blend_title_bar(&window),
        Err(e) => log::error!("window: {e}"),
    }
}

/// Keeps the window clear of the taskbar on small or strongly scaled screens.
fn initial_size(app: &AppHandle) -> (f64, f64) {
    const TITLE_BAR: f64 = 40.0;
    let Ok(Some(monitor)) = app.primary_monitor() else {
        return SIZE;
    };
    let area = monitor
        .work_area()
        .size
        .to_logical::<f64>(monitor.scale_factor());
    (
        SIZE.0.min(area.width - 16.0).max(MIN_SIZE.0),
        SIZE.1.min(area.height - TITLE_BAR).max(MIN_SIZE.1),
    )
}

/// Windows 11 can paint the title bar in the app's colour; Windows 10 ignores
/// this and keeps its standard dark one.
fn blend_title_bar(window: &WebviewWindow) {
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CAPTION_COLOR};

    let Ok(hwnd) = window.hwnd() else { return };
    let black = COLORREF(0);
    let _ = unsafe {
        DwmSetWindowAttribute(
            HWND(hwnd.0),
            DWMWA_CAPTION_COLOR,
            (&raw const black).cast(),
            size_of::<COLORREF>() as u32,
        )
    };
}

pub fn create_tray(app: &AppHandle, language: Language) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY)
        .icon(app.default_window_icon().cloned().expect("bundled icon"))
        .tooltip("Screentime")
        .menu(&tray_menu(app, language)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn update_tray(app: &AppHandle, language: Language) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY) {
        tray.set_menu(Some(tray_menu(app, language)?))?;
    }
    Ok(())
}

fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<Menu<Wry>> {
    let (open, quit) = match language {
        Language::Ru => ("Открыть Screentime", "Выйти и остановить учёт"),
        Language::En => ("Open Screentime", "Quit and stop tracking"),
    };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", open, true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", quit, true, None::<&str>)?,
        ],
    )
}

/// Says once that closing the window does not stop the app.
pub fn explain_tray_once(app: &AppHandle) {
    let state = app.state::<Arc<AppState>>();
    let settings = {
        let mut settings = lock(&state.settings);
        if settings.tray_hint_shown {
            return;
        }
        settings.tray_hint_shown = true;
        settings.clone()
    };
    if let Err(e) = lock(&state.store).save_settings(&settings) {
        log::error!("settings: {e}");
    }
    let body = match settings.language {
        Language::Ru => {
            "Учёт времени продолжается. Открыть окно или выйти можно через значок у часов."
        }
        Language::En => {
            "Tracking continues. Use the icon next to the clock to open the window or quit."
        }
    };
    let _ = app
        .notification()
        .builder()
        .title("Screentime")
        .body(body)
        .show();
}
