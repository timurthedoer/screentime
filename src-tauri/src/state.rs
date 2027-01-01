use std::sync::{Mutex, MutexGuard, PoisonError};

use screentime_core::settings::Settings;
use screentime_core::store::Store;

use crate::block::ActiveBlock;

pub struct AppState {
    /// Real data. The tracker writes here whether or not demo mode is on.
    pub store: Mutex<Store>,
    /// Present while demo mode is on. In memory only.
    pub demo: Mutex<Option<Store>>,
    pub settings: Mutex<Settings>,
    /// The limit currently covering the screen, if any.
    pub block: Mutex<Option<ActiveBlock>>,
}

/// A panic elsewhere must not stop tracking, so poisoning is ignored.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AppState {
    /// Runs `f` on the store the user is looking at.
    pub fn with_visible_store<T>(&self, f: impl FnOnce(&Store) -> T) -> T {
        if let Some(demo) = lock(&self.demo).as_ref() {
            return f(demo);
        }
        f(&lock(&self.store))
    }
}
