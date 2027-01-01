//! The background thread that samples the foreground once a second.

use std::collections::HashSet;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use chrono::{Local, Utc};
use screentime_core::accounting::{Accountant, Config, Sample, Usage};
use screentime_core::limits::{self, Foreground, Limit, TodayUsage};
use screentime_core::store::{self, Item, ItemId, ItemKind, Store, Target};
use tauri::{AppHandle, Manager};

use crate::block;
use crate::state::{lock, AppState};
use crate::win::browser::{is_browser, SiteReader};
use crate::win::enforce;
use crate::win::foreground::{App, AppResolver, Window};
use crate::win::{self, icon, session, watching};

const TICK: Duration = Duration::from_secs(1);
const TICKS_PER_SAVE: u32 = 5;

pub struct Tracker {
    stop: Sender<()>,
    thread: JoinHandle<()>,
}

impl Tracker {
    pub fn start(app: AppHandle, state: Arc<AppState>) -> std::io::Result<Self> {
        let (stop, stopped) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("tracker".into())
            .spawn(move || {
                win::init_com();
                let mut worker = Worker::new(app, state);
                while stopped.recv_timeout(TICK) == Err(RecvTimeoutError::Timeout) {
                    worker.tick();
                }
                worker.finish();
            })?;
        Ok(Self { stop, thread })
    }

    /// Saves what has been counted so far and waits for the thread to end.
    pub fn stop(self) {
        let _ = self.stop.send(());
        let _ = self.thread.join();
    }
}

struct Worker {
    app: AppHandle,
    state: Arc<AppState>,
    accountant: Accountant<Target, Local>,
    apps: AppResolver,
    sites: Option<SiteReader>,
    with_icon: HashSet<ItemId>,
    unsaved: Usage<Target>,
    ticks: u32,
}

impl Worker {
    fn new(app: AppHandle, state: Arc<AppState>) -> Self {
        let sites = SiteReader::new()
            .inspect_err(|e| log::error!("sites cannot be tracked: {e}"))
            .ok();
        Self {
            app,
            state,
            accountant: Accountant::new(Config::default(), Local),
            apps: AppResolver::default(),
            sites,
            with_icon: HashSet::new(),
            unsaved: Usage::new(),
            ticks: 0,
        }
    }

    fn tick(&mut self) {
        let (idle_minutes, count_video) = {
            let settings = lock(&self.state.settings);
            (settings.idle_minutes.max(1), settings.count_video)
        };
        let config = Config {
            idle_threshold: Duration::from_secs(u64::from(idle_minutes) * 60),
            ..Config::default()
        };
        self.accountant.set_config(config);

        let locked = session::is_away();
        let idle = session::idle_time();
        let foreground = (!locked).then(|| self.apps.foreground()).flatten();
        let watching = count_video
            && idle >= config.idle_threshold
            && foreground
                .as_ref()
                .is_some_and(|(window, app)| watching::is_watching(*window, app));
        let seen = foreground
            .as_ref()
            .map(|(window, app)| (*window, app.clone()));
        let target = seen.as_ref().and_then(|(window, app)| {
            let site = self
                .sites
                .as_mut()
                .filter(|_| is_browser(&app.exe))
                .and_then(|sites| sites.site(*window));
            self.target(app, site.as_deref())
        });

        self.accountant.record(Sample {
            mono: session::awake_time(),
            wall: Utc::now(),
            idle,
            locked,
            watching,
            target,
        });

        self.ticks += 1;
        if self.ticks.is_multiple_of(TICKS_PER_SAVE) {
            let usage = self.accountant.take();
            self.save(usage);
        }
        self.enforce(seen.as_ref(), target);
    }

    fn enforce(&self, seen: Option<&(Window, App)>, target: Option<Target>) {
        if seen.is_some_and(|(_, app)| app.exe == "screentime.exe") {
            // The main window stays usable. The block window is kept on top
            // only while it itself is the foreground.
            if self.foreground_is_block(seen.map(|(window, _)| *window)) {
                block::keep_visible(&self.app);
            } else {
                block::conceal(&self.app);
            }
            return;
        }
        let Some((window, _)) = seen else {
            block::conceal(&self.app);
            return;
        };
        if enforce::is_protected(&seen.unwrap().1.exe) || target.is_none() {
            block::conceal(&self.app);
            return;
        }
        let Some(hit) = self.exhausted(target.unwrap()) else {
            block::conceal(&self.app);
            return;
        };
        enforce::minimize(window.0);
        block::show(&self.app, &self.state, hit.limit, hit.name, hit.kind);
        block::keep_visible(&self.app);
    }

    fn foreground_is_block(&self, window: Option<Window>) -> bool {
        let Some(window) = window else { return false };
        let Some(block_window) = self.app.get_webview_window(block::LABEL) else {
            return false;
        };
        let Ok(hwnd) = block_window.hwnd() else {
            return false;
        };
        windows::Win32::Foundation::HWND(hwnd.0) == window.0
    }

    fn exhausted(&self, target: Target) -> Option<Hit> {
        let store = lock(&self.state.store);
        let limits = store.limits().ok()?;
        if limits.is_empty() {
            return None;
        }
        let day = Local::now().date_naive();
        let mut usage = store.today_usage(day).ok()?;
        let extra = store.extra_ms(day).ok()?;
        drop(store);
        add_unsaved(&self.state, &mut usage, &self.unsaved);
        let pending = self.accountant.snapshot();
        add_unsaved(&self.state, &mut usage, &pending);

        let app_item = lock(&self.state.store)
            .item_by_id(target.app)
            .ok()
            .flatten()?;
        let site_item = target
            .site
            .and_then(|id| lock(&self.state.store).item_by_id(id).ok().flatten());
        let foreground = Foreground {
            app: target.app,
            site: target.site,
            app_category: app_item.category,
            site_category: site_item.as_ref().and_then(|item| item.category),
        };
        let limit = limits::exhausted(&limits, &usage, &extra, foreground)?.clone();
        let (name, kind) = describe_limit(&limit, &app_item, site_item.as_ref());
        Some(Hit { limit, name, kind })
    }

    fn finish(&mut self) {
        let usage = self.accountant.finish();
        self.save(usage);
    }

    fn target(&mut self, app: &App, site: Option<&str>) -> Option<Target> {
        let mut store = lock(&self.state.store);
        let result = store
            .item(ItemKind::App, &app.key, &app.name, &app.shell_path)
            .and_then(|id| {
                if self.with_icon.insert(id) {
                    store_icon(&store, id, &app.shell_path)?;
                }
                let site = match site {
                    Some(domain) => Some(store.item(ItemKind::Site, domain, domain, "")?),
                    None => None,
                };
                Ok(Target { app: id, site })
            });
        result.inspect_err(|e| log::error!("item: {e}")).ok()
    }

    fn save(&mut self, usage: Usage<Target>) {
        for (bucket, len) in usage {
            *self.unsaved.entry(bucket).or_default() += len;
        }
        if self.unsaved.is_empty() {
            return;
        }
        match lock(&self.state.store).add_usage(&self.unsaved) {
            Ok(()) => self.unsaved.clear(),
            // Kept in memory and retried with the next batch.
            Err(e) => log::error!("usage not saved: {e}"),
        }
    }
}

struct Hit {
    limit: Limit,
    name: String,
    kind: String,
}

fn describe_limit(limit: &Limit, app: &Item, site: Option<&Item>) -> (String, String) {
    match limit.kind {
        limits::LimitKind::App => (app.name.clone(), "app".into()),
        limits::LimitKind::Site => (
            site.map(|item| item.name.clone()).unwrap_or_default(),
            "site".into(),
        ),
        limits::LimitKind::Category => (
            limit
                .category
                .map(|category| category.id().to_string())
                .unwrap_or_default(),
            "category".into(),
        ),
    }
}

fn add_unsaved(state: &AppState, usage: &mut TodayUsage, batch: &Usage<Target>) {
    let store = lock(&state.store);
    for (bucket, len) in batch {
        let app_category = store
            .item_by_id(bucket.target.app)
            .ok()
            .flatten()
            .and_then(|item| item.category);
        let site_category = bucket.target.site.and_then(|id| {
            store
                .item_by_id(id)
                .ok()
                .flatten()
                .and_then(|item| item.category)
        });
        limits::add_slice(
            usage,
            bucket.target.app,
            bucket.target.site,
            app_category,
            site_category,
            len.as_millis() as u64,
        );
    }
}

fn store_icon(store: &Store, id: ItemId, shell_path: &str) -> store::Result<()> {
    if store.icon(id)?.is_none() {
        // An empty icon records that there is none to be found.
        store.set_icon(id, &icon::png(shell_path).unwrap_or_default())?;
    }
    Ok(())
}
