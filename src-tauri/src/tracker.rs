//! The background thread that samples the foreground once a second.

use std::collections::HashSet;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use chrono::{Local, Utc};
use screentime_core::accounting::{Accountant, Config, Sample, Usage};
use screentime_core::store::{self, ItemId, ItemKind, Store, Target};

use crate::state::{lock, AppState};
use crate::win::browser::{is_browser, SiteReader};
use crate::win::foreground::{App, AppResolver};
use crate::win::{self, icon, session, watching};

const TICK: Duration = Duration::from_secs(1);
const TICKS_PER_SAVE: u32 = 5;

pub struct Tracker {
    stop: Sender<()>,
    thread: JoinHandle<()>,
}

impl Tracker {
    pub fn start(state: Arc<AppState>) -> std::io::Result<Self> {
        let (stop, stopped) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("tracker".into())
            .spawn(move || {
                win::init_com();
                let mut worker = Worker::new(state);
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
    state: Arc<AppState>,
    accountant: Accountant<Target, Local>,
    apps: AppResolver,
    sites: Option<SiteReader>,
    with_icon: HashSet<ItemId>,
    unsaved: Usage<Target>,
    ticks: u32,
}

impl Worker {
    fn new(state: Arc<AppState>) -> Self {
        let sites = SiteReader::new()
            .inspect_err(|e| log::error!("sites cannot be tracked: {e}"))
            .ok();
        Self {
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
        let target = foreground.and_then(|(window, app)| {
            let site = self
                .sites
                .as_mut()
                .filter(|_| is_browser(&app.exe))
                .and_then(|sites| sites.site(window));
            self.target(&app, site.as_deref())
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

fn store_icon(store: &Store, id: ItemId, shell_path: &str) -> store::Result<()> {
    if store.icon(id)?.is_none() {
        // An empty icon records that there is none to be found.
        store.set_icon(id, &icon::png(shell_path).unwrap_or_default())?;
    }
    Ok(())
}
