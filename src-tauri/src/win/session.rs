//! Clock, last input and lock state of the current session.

use std::time::Duration;

use windows::core::PWSTR;
use windows::Win32::System::RemoteDesktop::{
    WTSActive, WTSFreeMemory, WTSQuerySessionInformationW, WTSSessionInfoEx, WTSINFOEXW,
    WTS_CURRENT_SESSION,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETSCREENSAVERRUNNING, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

/// Monotonic time that stands still while the PC sleeps or hibernates.
pub fn awake_time() -> Duration {
    let mut ticks = 0u64;
    // Fails only for a null pointer.
    let _ = unsafe { QueryUnbiasedInterruptTime(&mut ticks) };
    Duration::from_nanos(ticks * 100)
}

pub fn idle_time() -> Duration {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        return Duration::ZERO;
    }
    let idle = unsafe { GetTickCount() }.wrapping_sub(info.dwTime);
    // Input that arrived between the two calls makes the difference wrap.
    Duration::from_millis(if idle > u32::MAX / 2 { 0 } else { idle.into() })
}

/// Locked, switched to another user, disconnected or showing a screen saver.
pub fn is_away() -> bool {
    !session_is_open() || screen_saver_running()
}

fn session_is_open() -> bool {
    const SESSION_FLAG_LOCKED: i32 = 0;
    let mut buffer = PWSTR::null();
    let mut size = 0u32;
    unsafe {
        if WTSQuerySessionInformationW(
            None,
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut buffer,
            &mut size,
        )
        .is_err()
        {
            return true;
        }
        let info = buffer.0.cast::<WTSINFOEXW>().read_unaligned();
        WTSFreeMemory(buffer.0.cast());
        if info.Level != 1 {
            return true;
        }
        let info = info.Data.WTSInfoExLevel1;
        info.SessionState == WTSActive && info.SessionFlags != SESSION_FLAG_LOCKED
    }
}

fn screen_saver_running() -> bool {
    let mut running = windows::core::BOOL(0);
    unsafe {
        SystemParametersInfoW(
            SPI_GETSCREENSAVERRUNNING,
            0,
            Some((&raw mut running).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok()
        && running.as_bool()
}
