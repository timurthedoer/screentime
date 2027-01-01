//! Windows that must stay reachable, and the blocked window itself.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic, SetWindowPos, ShowWindow, HWND_TOPMOST, SET_WINDOW_POS_FLAGS, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_MINIMIZE,
};

use super::foreground::exe_name;

/// Programs that keep Windows and Screentime usable. A limit never covers them.
const PROTECTED: &[&str] = &[
    "screentime.exe",
    "explorer.exe",
    "taskmgr.exe",
    "systemsettings.exe",
    "searchhost.exe",
    "startmenuexperiencehost.exe",
    "shellexperiencehost.exe",
    "lockapp.exe",
    "logonui.exe",
    "dwm.exe",
    "csrss.exe",
    "sihost.exe",
    "ctfmon.exe",
    "textinputhost.exe",
    "runtimebroker.exe",
    "securityhealthsystray.exe",
    "applicationframehost.exe",
];

pub fn is_protected(exe_path: &str) -> bool {
    PROTECTED.contains(&exe_name(exe_path).as_str())
}

pub fn minimize(hwnd: HWND) {
    if hwnd.is_invalid() {
        return;
    }
    unsafe {
        if !IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        }
    }
}

pub fn keep_on_top(hwnd: HWND) {
    if hwnd.is_invalid() {
        return;
    }
    let flags =
        SET_WINDOW_POS_FLAGS(SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOACTIVATE.0 | SWP_SHOWWINDOW.0);
    let _ = unsafe { SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags) };
}
