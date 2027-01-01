//! Which application the user is looking at.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;

use windows::core::{w, BOOL, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, MAX_PATH, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoExW, GetFileVersionInfoSizeExW, VerQueryValueW, FILE_VER_GET_LOCALISED,
    FILE_VER_GET_NEUTRAL, GET_FILE_VERSION_INFO_FLAGS,
};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId,
};

#[derive(Debug, Clone)]
pub struct App {
    /// Stays the same across updates that move the executable.
    pub key: String,
    pub name: String,
    /// What the shell can resolve to an icon: an executable or an app id.
    pub shell_path: String,
    /// Lower-case executable name.
    pub exe: String,
    pub exe_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window(pub HWND);

#[derive(Default)]
pub struct AppResolver {
    known: HashMap<(u32, String), App>,
}

impl AppResolver {
    pub fn foreground(&mut self) -> Option<(Window, App)> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_invalid() {
            return None;
        }
        let mut pid = process_of(hwnd);
        let mut path = process_path(pid)?;
        if exe_name(&path) == "applicationframehost.exe" {
            // Store apps are drawn inside a frame owned by another process.
            pid = hosted_process(hwnd, pid)?;
            path = process_path(pid)?;
        }
        if matches!(
            exe_name(&path).as_str(),
            "lockapp.exe" | "logonui.exe" | "dwm.exe"
        ) {
            return None;
        }

        let id = (pid, path);
        if let Some(app) = self.known.get(&id) {
            return Some((Window(hwnd), app.clone()));
        }
        // Process ids are reused; the map only has to avoid repeated lookups.
        if self.known.len() > 256 {
            self.known.clear();
        }
        let app = describe(pid, &id.1);
        self.known.insert(id, app.clone());
        Some((Window(hwnd), app))
    }
}

impl Window {
    pub fn title(self) -> String {
        unsafe {
            let mut buffer = vec![0u16; GetWindowTextLengthW(self.0).max(0) as usize + 1];
            let len = GetWindowTextW(self.0, &mut buffer);
            String::from_utf16_lossy(&buffer[..len.max(0) as usize])
        }
    }

    pub fn is_fullscreen(self) -> bool {
        let mut class = [0u16; 64];
        let len = unsafe { GetClassNameW(self.0, &mut class) }.max(0) as usize;
        if matches!(
            String::from_utf16_lossy(&class[..len]).as_str(),
            "Progman" | "WorkerW"
        ) {
            return false;
        }
        let mut window = RECT::default();
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let known = unsafe {
            GetWindowRect(self.0, &mut window).is_ok()
                && GetMonitorInfoW(
                    MonitorFromWindow(self.0, MONITOR_DEFAULTTONEAREST),
                    &mut monitor,
                )
                .as_bool()
        };
        known
            && window.left <= monitor.rcMonitor.left
            && window.top <= monitor.rcMonitor.top
            && window.right >= monitor.rcMonitor.right
            && window.bottom >= monitor.rcMonitor.bottom
    }
}

pub fn process_path(pid: u32) -> Option<String> {
    with_process(pid, |process| {
        let mut buffer = [0u16; 1024];
        let mut len = buffer.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut len,
            )
        }
        .ok()?;
        Some(String::from_utf16_lossy(&buffer[..len as usize]))
    })
}

fn with_process<T>(pid: u32, f: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let result = f(process);
        let _ = CloseHandle(process);
        result
    }
}

fn process_of(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

fn hosted_process(frame: HWND, frame_pid: u32) -> Option<u32> {
    struct Search {
        frame_pid: u32,
        found: Option<u32>,
    }
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data.0 as *mut Search) };
        let pid = process_of(hwnd);
        if pid != 0 && pid != search.frame_pid {
            search.found = Some(pid);
            return false.into();
        }
        true.into()
    }
    let mut search = Search {
        frame_pid,
        found: None,
    };
    let _ = unsafe { EnumChildWindows(Some(frame), Some(visit), LPARAM(&raw mut search as isize)) };
    search.found
}

pub fn exe_name(path: &str) -> String {
    path.rsplit('\\').next().unwrap_or(path).to_lowercase()
}

fn describe(pid: u32, path: &str) -> App {
    let exe = exe_name(path);
    if let Some(id) = app_user_model_id(pid) {
        let shell_path = format!(r"shell:AppsFolder\{id}");
        if let Some(name) = shell_name(&shell_path) {
            let family = id.split('!').next().unwrap_or(&id).to_lowercase();
            return App {
                key: family,
                name,
                shell_path,
                exe,
                exe_path: path.into(),
            };
        }
    }

    let product = version_string(path, "ProductName", FILE_VER_GET_NEUTRAL).unwrap_or_default();
    // Programs that describe themselves misleadingly.
    let known = match (exe.as_str(), product.as_str()) {
        // Steam draws its window from a helper process.
        ("steamwebhelper.exe", _) => Some(("steam.exe|steam", "Steam")),
        ("browser.exe", "Yandex") => Some(("browser.exe|yandex", "Yandex Browser")),
        _ => None,
    };
    if let Some((key, name)) = known {
        return App {
            key: key.into(),
            name: name.into(),
            shell_path: path.into(),
            exe,
            exe_path: path.into(),
        };
    }

    let name = version_string(path, "FileDescription", FILE_VER_GET_LOCALISED)
        .or_else(|| (!product.is_empty()).then(|| product.clone()))
        .or_else(|| {
            Path::new(path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| exe.clone());
    App {
        key: format!("{exe}|{}", product.to_lowercase()),
        name,
        shell_path: path.into(),
        exe,
        exe_path: path.into(),
    }
}

fn app_user_model_id(pid: u32) -> Option<String> {
    with_process(pid, |process| {
        let mut buffer = [0u16; MAX_PATH as usize];
        let mut len = buffer.len() as u32;
        unsafe { GetApplicationUserModelId(process, &mut len, Some(PWSTR(buffer.as_mut_ptr()))) }
            .ok()
            .ok()?;
        Some(String::from_utf16_lossy(
            &buffer[..(len as usize).saturating_sub(1)],
        ))
    })
}

fn shell_name(shell_path: &str) -> Option<String> {
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(&HSTRING::from(shell_path), None).ok()?;
        let name = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let text = name.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(name.0 as *const c_void));
        text.filter(|t| !t.is_empty())
    }
}

fn version_string(path: &str, field: &str, flags: GET_FILE_VERSION_INFO_FLAGS) -> Option<String> {
    let path = HSTRING::from(path);
    unsafe {
        let mut ignored = 0;
        let size = GetFileVersionInfoSizeExW(flags, &path, &mut ignored);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoExW(flags, &path, None, size, data.as_mut_ptr().cast()).ok()?;

        let mut value = std::ptr::null_mut();
        let mut len = 0u32;
        let mut languages = vec![(0x0409u16, 0x04B0u16)];
        if VerQueryValueW(
            data.as_ptr().cast(),
            w!(r"\VarFileInfo\Translation"),
            &mut value,
            &mut len,
        )
        .as_bool()
        {
            let listed = std::slice::from_raw_parts(value.cast::<u16>(), len as usize / 2);
            languages.splice(0..0, listed.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])));
        }
        languages.into_iter().find_map(|(language, codepage)| {
            let query = HSTRING::from(format!(
                r"\StringFileInfo\{language:04x}{codepage:04x}\{field}"
            ));
            VerQueryValueW(
                data.as_ptr().cast(),
                PCWSTR(query.as_ptr()),
                &mut value,
                &mut len,
            )
            .as_bool()
            .then(|| {
                let text = std::slice::from_raw_parts(value.cast::<u16>(), len as usize);
                String::from_utf16_lossy(text)
                    .trim_matches(|c: char| c == '\0' || c.is_whitespace())
                    .to_owned()
            })
            .filter(|t| !t.is_empty())
        })
    }
}
