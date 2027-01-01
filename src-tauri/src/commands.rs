use std::sync::Arc;

use base64::prelude::{Engine, BASE64_STANDARD};
use chrono::{Local, NaiveDate};
use screentime_core::categories::Category;
use screentime_core::demo;
use screentime_core::limits::{self, Limit, LimitKind};
use screentime_core::password;
use screentime_core::settings::Settings;
use screentime_core::store::{Item, ItemId, Week};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::block::{self, BlockView};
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
    has_password: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitStatus {
    limit: Limit,
    name: String,
    used_ms: u64,
    extra_ms: u64,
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
        has_password: lock(&state.store).password_hash().ok().flatten().is_some(),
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
    let theme = settings.theme;
    let previous = std::mem::replace(&mut *lock(&state.settings), settings);
    if previous.language != language {
        shell::update_tray(&app, language).map_err(text)?;
    }
    if previous.theme != theme {
        shell::apply_theme(&app);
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

#[tauri::command(async)]
pub fn list_items(state: Shared) -> Answer<Vec<Item>> {
    lock(&state.store).all_items().map_err(text)
}

#[tauri::command(async)]
pub fn list_limits(state: Shared) -> Answer<Vec<LimitStatus>> {
    let store = lock(&state.store);
    let limits = store.limits().map_err(text)?;
    let usage = store.today_usage(Local::now().date_naive()).map_err(text)?;
    let extra = store.extra_ms(Local::now().date_naive()).map_err(text)?;
    let items = store.all_items().map_err(text)?;
    Ok(limits
        .into_iter()
        .map(|limit| {
            let name = limit_name(&limit, &items);
            let used_ms = limit.used_ms(&usage);
            let extra_ms = extra.get(&limit.id).copied().unwrap_or(0);
            LimitStatus {
                limit,
                name,
                used_ms,
                extra_ms,
            }
        })
        .collect())
}

fn limit_name(limit: &Limit, items: &[Item]) -> String {
    match limit.kind {
        LimitKind::Category if limit.uncategorised => String::new(),
        LimitKind::Category => limit
            .category
            .map(|c| c.id().to_string())
            .unwrap_or_default(),
        _ => limit
            .item_id
            .and_then(|id| items.iter().find(|item| item.id == id))
            .map(|item| item.name.clone())
            .unwrap_or_default(),
    }
}

#[tauri::command(async)]
pub fn save_limit(state: Shared, limit: Limit, password: Option<String>) -> Answer<Limit> {
    if !limits::validate_minutes(limit.minutes) {
        return Err("limit must be between 1 minute and 24 hours".into());
    }
    let store = lock(&state.store);
    if limit.id != 0 {
        let existing = store
            .limits()
            .map_err(text)?
            .into_iter()
            .find(|l| l.id == limit.id)
            .ok_or_else(|| "limit not found".to_string())?;
        if limit.minutes > existing.minutes {
            check_password(&store, password.as_deref())?;
        }
    }
    if limit.kind != LimitKind::Category {
        let id = limit
            .item_id
            .ok_or_else(|| "choose an app or a site".to_string())?;
        let item = store
            .item_by_id(id)
            .map_err(text)?
            .ok_or_else(|| "unknown app or site".to_string())?;
        if !limits::kind_matches_item(limit.kind, &item) {
            return Err("limit type does not match the item".into());
        }
    }
    store.save_limit(&limit).map_err(text)
}

#[tauri::command(async)]
pub fn delete_limit(state: Shared, id: i64, password: Option<String>) -> Answer<()> {
    let store = lock(&state.store);
    check_password(&store, password.as_deref())?;
    store.delete_limit(id).map_err(text)
}

#[tauri::command(async)]
pub fn set_password(state: Shared, current: Option<String>, next: String) -> Answer<()> {
    let store = lock(&state.store);
    if store.password_hash().map_err(text)?.is_some() {
        check_password(&store, current.as_deref())?;
    }
    let hash = password::hash(&next).map_err(|e| e.to_string())?;
    store.set_password_hash(&hash).map_err(text)
}

fn check_password(store: &screentime_core::store::Store, password: Option<&str>) -> Answer<()> {
    let Some(stored) = store.password_hash().map_err(text)? else {
        return Ok(());
    };
    match password {
        Some(value) if password::verify(value, &stored) => Ok(()),
        _ => Err("wrong password".into()),
    }
}

#[tauri::command]
pub fn get_block(state: Shared) -> BlockView {
    block::view(&state)
}

#[tauri::command(async)]
pub fn unlock_with_password(app: AppHandle, state: Shared, password: String) -> Answer<()> {
    let stored = lock(&state.store)
        .password_hash()
        .map_err(text)?
        .ok_or_else(|| "no password is set".to_string())?;
    if !password::verify(&password, &stored) {
        return Err("wrong password".into());
    }
    finish_unlock(&app, &state)
}

#[tauri::command(async)]
pub fn unlock_after_wait(app: AppHandle, state: Shared) -> Answer<()> {
    let ready = {
        let current = lock(&state.block);
        current
            .as_ref()
            .is_some_and(|active| active.wait_started.elapsed() >= limits::WAIT)
    };
    if !ready {
        return Err("the wait is not over yet".into());
    }
    finish_unlock(&app, &state)
}

fn finish_unlock(app: &AppHandle, state: &Arc<AppState>) -> Answer<()> {
    let limit_id = lock(&state.block)
        .as_ref()
        .map(|active| active.limit.id)
        .ok_or_else(|| "nothing is blocked".to_string())?;
    block::grant_extra(state, limit_id)?;
    block::hide(app, state);
    Ok(())
}
