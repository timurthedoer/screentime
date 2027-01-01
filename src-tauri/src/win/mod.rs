//! Everything that talks to Windows.

pub mod browser;
pub mod enforce;
pub mod foreground;
pub mod icon;
pub mod session;
pub mod watching;

use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// UI Automation clients must not run on a thread that owns windows, so the
/// tracker thread joins the multithreaded apartment.
pub fn init_com() {
    let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    if result.is_err() {
        log::error!("COM init failed: {result:?}");
    }
}
