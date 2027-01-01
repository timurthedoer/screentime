use std::sync::Arc;

use base64::prelude::{Engine, BASE64_STANDARD};
use chrono::{Local, NaiveDate};
use screentime_core::categories::Category;
use screentime_core::demo;
use screentime_core::settings::Settings;
use screentime_core::store::{ItemId, Week};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::shell;
use crate::state::{lock, AppState};

type Shared<'a> = State<'a, Arc<AppState>>;
type Answer<T> = Result<T, String>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    settings: Settings,
    demo: bool,
    autostart: bool,
    version: String,
}

fn text(error: impl std::fmt::Display) -> String {
    log::error!("{error}");
    error.to_string()
}

#[tauri::command]
pub fn get_status(app: AppHandle, state: Shared) -> Status {
    Status {
        settings: lock(&state.settings).clone(),
        demo: lock(&state.demo).is_some(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        version: app.package_info().version.to_string(),
    }
}

#[tauri::command(async)]
pub fn get_week(state: Shared, start: NaiveDate) -> Answer<Week> {
    state.with_visible_store(|s| s.week(start)).map_err(text)
}

#[tauri::command(async)]
pub fn get_icon(state: Shared, id: ItemId) -> Answer<Option<String>> {
    let png = state.with_visible_store(|s| s.icon(id)).map_err(text)?;
    Ok(png
        .filter(|p| !p.is_empty())
        .map(|p| format!("data:image/png;base64,{}", BASE64_STANDARD.encode(p))))
}

#[tauri::command(async)]
pub fn set_category(state: Shared, id: ItemId, category: Option<Category>) -> Answer<()> {
    state
        .with_visible_store(|s| s.set_category(id, category))
        .map_err(text)
}

#[tauri::command(async)]
pub fn save_settings(app: AppHandle, state: Shared, settings: Settings) -> Answer<()> {
    lock(&state.store).save_settings(&settings).map_err(text)?;
    let language = settings.language;
    let changed = std::mem::replace(&mut *lock(&state.settings), settings).language != language;
    if changed {
        shell::update_tray(&app, language).map_err(text)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn set_demo(state: Shared, enabled: bool) -> Answer<()> {
    *lock(&state.demo) = if enabled {
        Some(demo::store(Local::now().date_naive()).map_err(text)?)
    } else {
        None
    };
    Ok(())
}

#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Answer<()> {
    let autostart = app.autolaunch();
    if enabled {
        autostart.enable()
    } else {
        autostart.disable()
    }
    .map_err(text)
}
