//! The always-on-top block window. Closing it does not lift the limit: the
//! tracker opens it again while the blocked app or site is in the foreground.

use std::sync::Arc;
use std::time::Instant;

use chrono::Local;
use screentime_core::limits::{self, Limit};
use screentime_core::settings::{Language, Theme};
use serde::Serialize;
use tauri::window::Color;
use tauri::{AppHandle, Manager, Theme as TauriTheme, WebviewUrl, WebviewWindowBuilder};

use crate::shell;
use crate::state::{lock, AppState};

pub const LABEL: &str = "block";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockView {
    pub active: bool,
    pub limit_id: i64,
    pub name: String,
    pub kind: String,
    pub wait_remaining_ms: u64,
    pub wait_ready: bool,
    pub extra_minutes: u32,
    pub has_password: bool,
    pub language: Language,
    pub theme: Theme,
    pub reduce_motion: bool,
}

impl BlockView {
    pub fn idle(state: &AppState) -> Self {
        let settings = lock(&state.settings).clone();
        Self {
            active: false,
            limit_id: 0,
            name: String::new(),
            kind: String::new(),
            wait_remaining_ms: 0,
            wait_ready: false,
            extra_minutes: (limits::EXTRA.as_secs() / 60) as u32,
            has_password: lock(&state.store).password_hash().ok().flatten().is_some(),
            language: settings.language,
            theme: settings.theme,
            reduce_motion: settings.reduce_motion,
        }
    }
}

pub fn view(state: &AppState) -> BlockView {
    let Some(active) = lock(&state.block).clone() else {
        return BlockView::idle(state);
    };
    let elapsed = active.wait_started.elapsed();
    let remaining = limits::WAIT.saturating_sub(elapsed);
    let settings = lock(&state.settings).clone();
    BlockView {
        active: true,
        limit_id: active.limit.id,
        name: active.name,
        kind: active.kind,
        wait_remaining_ms: remaining.as_millis() as u64,
        wait_ready: remaining.is_zero(),
        extra_minutes: (limits::EXTRA.as_secs() / 60).max(1) as u32,
        has_password: lock(&state.store).password_hash().ok().flatten().is_some(),
        language: settings.language,
        theme: settings.theme,
        reduce_motion: settings.reduce_motion,
    }
}

#[derive(Debug, Clone)]
pub struct ActiveBlock {
    pub limit: Limit,
    pub name: String,
    pub kind: String,
    pub wait_started: Instant,
}

pub fn show(app: &AppHandle, state: &Arc<AppState>, limit: Limit, name: String, kind: String) {
    {
        let mut current = lock(&state.block);
        match current.as_mut() {
            Some(active) if active.limit.id == limit.id => {
                active.limit = limit;
                active.name = name;
                active.kind = kind;
            }
            _ => {
                *current = Some(ActiveBlock {
                    limit,
                    name,
                    kind,
                    wait_started: Instant::now(),
                });
            }
        }
    }
    let handle = app.clone();
    let state = state.clone();
    let _ = app.run_on_main_thread(move || open_window(&handle, &state));
}

pub fn hide(app: &AppHandle, state: &Arc<AppState>) {
    *lock(&state.block) = None;
    conceal(app);
}

/// Closes the overlay without forgetting the wait, so the user can open
/// Screentime or another program and the timer keeps running.
pub fn conceal(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(LABEL) {
            let _ = window.close();
        }
    });
}

pub fn keep_visible(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = handle.get_webview_window(LABEL) {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            if let Ok(hwnd) = window.hwnd() {
                crate::win::enforce::keep_on_top(windows::Win32::Foundation::HWND(hwnd.0));
            }
        } else if handle
            .try_state::<Arc<AppState>>()
            .is_some_and(|state| lock(&state.block).is_some())
        {
            if let Some(state) = handle.try_state::<Arc<AppState>>() {
                open_window(&handle, &state);
            }
        }
    });
}

fn open_window(app: &AppHandle, state: &AppState) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        if let Ok(hwnd) = window.hwnd() {
            crate::win::enforce::keep_on_top(windows::Win32::Foundation::HWND(hwnd.0));
        }
        return;
    }
    let dark = shell::resolved_dark(lock(&state.settings).theme);
    let (width, height) = overlay_size(app);
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("block.html".into()))
        .title("Screentime")
        .inner_size(width, height)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .closable(true)
        .focused(true)
        .theme(Some(if dark {
            TauriTheme::Dark
        } else {
            TauriTheme::Light
        }))
        .background_color(if dark {
            Color(0, 0, 0, 255)
        } else {
            Color(242, 242, 247, 255)
        })
        .build();
    match window {
        Ok(window) => {
            let _ = window.set_fullscreen(false);
            if let Ok(Some(monitor)) = window.current_monitor() {
                let area = monitor.work_area();
                let _ = window.set_position(tauri::PhysicalPosition::new(
                    area.position.x,
                    area.position.y,
                ));
                let _ =
                    window.set_size(tauri::PhysicalSize::new(area.size.width, area.size.height));
            }
            if let Ok(hwnd) = window.hwnd() {
                crate::win::enforce::keep_on_top(windows::Win32::Foundation::HWND(hwnd.0));
            }
        }
        Err(e) => log::error!("block window: {e}"),
    }
}

fn overlay_size(app: &AppHandle) -> (f64, f64) {
    let Ok(Some(monitor)) = app.primary_monitor() else {
        return (1280.0, 720.0);
    };
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    (
        area.size.width as f64 / scale,
        area.size.height as f64 / scale,
    )
}

pub fn grant_extra(state: &AppState, limit_id: i64) -> Result<(), String> {
    let day = Local::now().date_naive();
    lock(&state.store)
        .add_extra_ms(day, limit_id, limits::EXTRA.as_millis() as u64)
        .map_err(|e| e.to_string())
}
