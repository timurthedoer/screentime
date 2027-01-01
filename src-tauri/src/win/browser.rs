//! Reads the open site from the address bar through UI Automation, the
//! interface screen readers use. It needs no extension or browser setup.
//! Only the domain leaves this module.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use screentime_core::domain::from_address_bar;
use windows::core::{Interface, Result};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation, IUIAutomation2, IUIAutomationCacheRequest, IUIAutomationElement,
    IUIAutomationTreeWalker, IUIAutomationValuePattern, UIA_AutomationIdPropertyId,
    UIA_ClassNamePropertyId, UIA_ComboBoxControlTypeId, UIA_ControlTypePropertyId,
    UIA_DocumentControlTypeId, UIA_EditControlTypeId, UIA_ValuePatternId,
};

use super::foreground::Window;

const BROWSERS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "browser.exe", // Yandex Browser
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "chromium.exe",
    "arc.exe",
    "thorium.exe",
    "librewolf.exe",
    "waterfox.exe",
    "zen.exe",
];

/// Class names and automation ids of the address field: Chromium and Edge,
/// Opera, Yandex, Firefox. Other browsers fall back to the first text field that
/// holds an address.
const ADDRESS_FIELDS: &[&str] = &[
    "OmniboxViewViews",
    "AddressTextfieldView",
    "SmartboxEditField",
    "urlbar-input",
];

pub fn is_browser(exe: &str) -> bool {
    BROWSERS.contains(&exe)
}

/// A hung browser must not stall the tracker.
const UIA_TIMEOUT_MS: u32 = 700;
/// How long to wait before searching a window without an address bar again.
const RETRY_AFTER: Duration = Duration::from_secs(3);
const MAX_NODES: usize = 1500;

pub struct SiteReader {
    automation: IUIAutomation,
    walker: IUIAutomationTreeWalker,
    cache: IUIAutomationCacheRequest,
    windows: HashMap<isize, Entry>,
}

#[derive(Default)]
struct Entry {
    address_bar: Option<IUIAutomationElement>,
    searched: Option<Instant>,
    title: String,
    site: Option<String>,
}

impl SiteReader {
    pub fn new() -> Result<Self> {
        unsafe {
            let automation: IUIAutomation =
                CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            if let Ok(automation) = automation.cast::<IUIAutomation2>() {
                automation.SetConnectionTimeout(UIA_TIMEOUT_MS)?;
                automation.SetTransactionTimeout(UIA_TIMEOUT_MS)?;
            }
            let walker = automation.ControlViewWalker()?;
            let cache = automation.CreateCacheRequest()?;
            for property in [
                UIA_ControlTypePropertyId,
                UIA_ClassNamePropertyId,
                UIA_AutomationIdPropertyId,
            ] {
                cache.AddProperty(property)?;
            }
            Ok(Self {
                automation,
                walker,
                cache,
                windows: HashMap::new(),
            })
        }
    }

    pub fn site(&mut self, window: Window) -> Option<String> {
        let title = window.title();
        let key = window.0 .0 as isize;
        if self.windows.len() > 64 && !self.windows.contains_key(&key) {
            self.windows.clear();
        }
        let mut entry = self.windows.remove(&key).unwrap_or_default();

        let reading = self.read(window, &mut entry);
        entry.site = match reading {
            Some(Reading { text, focused }) => {
                let site = from_address_bar(&text);
                // While the user types, the bar no longer shows the open page.
                let typing = focused && !text.is_empty() && entry.title == title;
                if typing {
                    entry.site
                } else {
                    site
                }
            }
            // Full screen hides the address bar but keeps the page.
            None if window.is_fullscreen() => entry.site,
            None => None,
        };
        entry.title = title;
        let site = entry.site.clone();
        self.windows.insert(key, entry);
        site
    }

    fn read(&self, window: Window, entry: &mut Entry) -> Option<Reading> {
        if let Some(reading) = entry.address_bar.as_ref().and_then(|e| read_value(e).ok()) {
            return Some(reading);
        }
        entry.address_bar = None;
        if entry.searched.is_some_and(|t| t.elapsed() < RETRY_AFTER) {
            return None;
        }
        entry.searched = Some(Instant::now());
        let found = self.find_address_bar(window).ok().flatten()?;
        let reading = read_value(&found).ok();
        entry.address_bar = Some(found);
        reading
    }

    /// Walks the browser's own controls. Page content is skipped: it is large,
    /// and asking for it would make the browser build accessibility data for
    /// every page.
    fn find_address_bar(&self, window: Window) -> Result<Option<IUIAutomationElement>> {
        unsafe {
            let root = self
                .automation
                .ElementFromHandleBuildCache(window.0, &self.cache)?;
            let mut stack = vec![root];
            let mut fallback = None;
            for _ in 0..MAX_NODES {
                let Some(element) = stack.pop() else { break };
                let kind = element.CachedControlType()?;
                let class = element.CachedClassName().unwrap_or_default().to_string();
                if kind == UIA_DocumentControlTypeId || class == "Chrome_RenderWidgetHostHWND" {
                    continue;
                }
                // Firefox's address field is a combo box.
                if kind == UIA_EditControlTypeId || kind == UIA_ComboBoxControlTypeId {
                    let id = element.CachedAutomationId().unwrap_or_default().to_string();
                    if ADDRESS_FIELDS.contains(&class.as_str())
                        || ADDRESS_FIELDS.contains(&id.as_str())
                    {
                        return Ok(Some(element));
                    }
                    if fallback.is_none()
                        && read_value(&element).is_ok_and(|r| from_address_bar(&r.text).is_some())
                    {
                        fallback = Some(element.clone());
                    }
                }
                let mut children = Vec::new();
                let mut next = self
                    .walker
                    .GetFirstChildElementBuildCache(&element, &self.cache);
                while let Ok(child) = next {
                    next = self
                        .walker
                        .GetNextSiblingElementBuildCache(&child, &self.cache);
                    children.push(child);
                }
                stack.extend(children.into_iter().rev());
            }
            Ok(fallback)
        }
    }
}

struct Reading {
    text: String,
    focused: bool,
}

fn read_value(element: &IUIAutomationElement) -> Result<Reading> {
    unsafe {
        let value: IUIAutomationValuePattern = element.GetCurrentPatternAs(UIA_ValuePatternId)?;
        Ok(Reading {
            text: value.CurrentValue()?.to_string(),
            focused: element.CurrentHasKeyboardFocus()?.as_bool(),
        })
    }
}
