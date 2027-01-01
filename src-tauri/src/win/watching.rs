//! Tells a film or a gamepad session from an abandoned PC.

use windows::core::{Interface, Result};
use windows::Win32::Media::Audio::{
    eMultimedia, eRender, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
use windows::Win32::System::Power::{
    CallNtPowerInformation, SystemExecutionState, ES_DISPLAY_REQUIRED,
};

use super::foreground::{process_path, App, Window};

/// True when an app keeps the display on, as players and games do, and the
/// foreground app is the likely reason: it is full screen or plays sound.
pub fn is_watching(window: Window, app: &App) -> bool {
    display_is_kept_on() && (window.is_fullscreen() || plays_sound(app).unwrap_or(false))
}

fn display_is_kept_on() -> bool {
    let mut state = 0u32;
    let status = unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            None,
            0,
            Some((&raw mut state).cast()),
            size_of::<u32>() as u32,
        )
    };
    status.is_ok() && state & ES_DISPLAY_REQUIRED.0 != 0
}

fn plays_sound(app: &App) -> Result<bool> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = manager.GetSessionEnumerator()?;
        for index in 0..sessions.GetCount()? {
            let session = sessions.GetSession(index)?;
            if session.GetState()? != AudioSessionStateActive {
                continue;
            }
            let pid = session.cast::<IAudioSessionControl2>()?.GetProcessId()?;
            // Browsers play sound from a child process of the same executable.
            if process_path(pid).is_some_and(|p| p.eq_ignore_ascii_case(&app.exe_path)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
