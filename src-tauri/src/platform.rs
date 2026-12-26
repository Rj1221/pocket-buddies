//! Everything that asks the operating system a question, one module per OS.
//! All rectangles are returned in logical points; `scale` converts where the OS uses pixels.
use crate::brain::Rect;

#[cfg(target_os = "macos")]
mod mac {
    use super::Rect;
    use core_foundation::{
        base::{CFType, TCFType},
        dictionary::{CFDictionary, CFDictionaryRef},
        number::CFNumber,
        string::CFString,
    };
    use core_graphics::{geometry::CGRect, window::*};

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOPSGetTimeRemainingEstimate() -> f64;
    }

    /// Cheap enough to ask every second, unlike starting pmset.
    pub fn plugged_in() -> bool {
        // -2 means "unlimited", which is what a Mac on mains power reports.
        unsafe { IOPSGetTimeRemainingEstimate() == -2.0 }
    }

    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
        fn getloadavg(averages: *mut f64, count: i32) -> i32;
    }

    /// The effect window has to stay under the buddies. "Always on top" gives all of them the
    /// same level (5), and then whichever was shown last covers the rest. Main thread only.
    pub fn below_buddies(ns_window: *mut std::ffi::c_void) {
        #[link(name = "objc")]
        extern "C" {
            fn sel_registerName(name: *const u8) -> *const std::ffi::c_void;
            fn objc_msgSend();
        }
        type SetLevel = unsafe extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_void, isize);
        unsafe {
            let send: SetLevel = std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send(ns_window, sel_registerName(b"setLevel:\0".as_ptr()), 4);
        }
    }

    /// (app name, bounds) of normal windows, front-most first. Titles are never read.
    pub fn windows(_scale: f64) -> Vec<(String, Rect)> {
        let Some(list) = copy_window_info(
            kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
            kCGNullWindowID,
        ) else {
            return Vec::new();
        };
        list.iter()
            .filter_map(|item| {
                let info: CFDictionary<CFString, CFType> =
                    unsafe { CFDictionary::wrap_under_get_rule(*item as CFDictionaryRef) };
                let field = |key| {
                    let key = unsafe { CFString::wrap_under_get_rule(key) };
                    info.find(&key).map(|value| value.clone())
                };
                let layer = field(unsafe { kCGWindowLayer })?.downcast::<CFNumber>()?.to_i32()?;
                if layer != 0 {
                    return None;
                }
                let owner = field(unsafe { kCGWindowOwnerName })?.downcast::<CFString>()?;
                let bounds = field(unsafe { kCGWindowBounds })?.downcast::<CFDictionary>()?;
                let rect = CGRect::from_dict_representation(&bounds)?;
                // Skips toolbars and popovers.
                if rect.size.width < 200.0 || rect.size.height < 100.0 {
                    return None;
                }
                Some((
                    owner.to_string(),
                    Rect {
                        left: rect.origin.x,
                        top: rect.origin.y,
                        width: rect.size.width,
                        height: rect.size.height,
                    },
                ))
            })
            .collect()
    }

    /// Needs no permission: it says how long ago input happened, not what it was.
    pub fn idle_seconds() -> f64 {
        // 0 is the combined session state, u32::MAX means "any input event".
        unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) }
    }

    pub fn cpu_busy() -> bool {
        let mut load = [0.0; 1];
        let cores = std::thread::available_parallelism().map_or(8, |count| count.get());
        unsafe { getloadavg(load.as_mut_ptr(), 1) == 1 && load[0] > cores as f64 * 1.5 }
    }

    // ponytail: spawns pmset; the caller asks only every two minutes. IOKit if that ever matters.
    pub fn battery_low() -> bool {
        let Ok(output) = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output()
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&output.stdout);
        let percent = text
            .split('%')
            .next()
            .and_then(|head| head.rsplit(|c: char| !c.is_ascii_digit()).next())
            .and_then(|digits| digits.parse::<u32>().ok());
        text.contains("discharging") && percent.is_some_and(|value| value <= 20)
    }
}

#[cfg(windows)]
mod win {
    use super::Rect;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT},
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        System::{
            Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
            SystemInformation::GetTickCount,
            Threading::{
                GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW,
                PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
        UI::{
            Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            WindowsAndMessaging::{
                EnumWindows, GetWindowLongW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
                GWL_EXSTYLE, WS_EX_TOOLWINDOW,
            },
        },
    };

    fn app_name(process: u32) -> String {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process);
            if handle.is_null() {
                return String::new();
            }
            let mut path = [0u16; 260];
            let mut length = path.len() as u32;
            let found = QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length);
            CloseHandle(handle);
            if found == 0 {
                return String::new();
            }
            let path = String::from_utf16_lossy(&path[..length as usize]);
            let file = path.rsplit('\\').next().unwrap_or_default();
            file.trim_end_matches(".exe").to_string()
        }
    }

    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> i32 {
        let list = &mut *(list as *mut Vec<(String, Rect)>);
        if IsWindowVisible(window) == 0 || IsIconic(window) != 0 {
            return 1;
        }
        if GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0 {
            return 1;
        }
        // Windows keeps hidden store apps "visible" but cloaked.
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(window, DWMWA_CLOAKED as u32, (&mut cloaked as *mut u32).cast(), 4);
        let mut process = 0;
        GetWindowThreadProcessId(window, &mut process);
        if cloaked != 0 || process == GetCurrentProcessId() {
            return 1;
        }
        let mut bounds: RECT = std::mem::zeroed();
        let size = std::mem::size_of::<RECT>() as u32;
        let attribute = DWMWA_EXTENDED_FRAME_BOUNDS as u32;
        if DwmGetWindowAttribute(window, attribute, (&mut bounds as *mut RECT).cast(), size) != 0 {
            return 1;
        }
        let (width, height) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
        if width < 200 || height < 100 {
            return 1;
        }
        list.push((
            app_name(process),
            Rect {
                left: bounds.left as f64,
                top: bounds.top as f64,
                width: width as f64,
                height: height as f64,
            },
        ));
        1
    }

    /// (app name, bounds) of normal windows, front-most first. Titles are never read.
    pub fn windows(scale: f64) -> Vec<(String, Rect)> {
        let mut list: Vec<(String, Rect)> = Vec::new();
        unsafe { EnumWindows(Some(collect), &mut list as *mut _ as LPARAM) };
        for (_, rect) in &mut list {
            rect.left /= scale;
            rect.top /= scale;
            rect.width /= scale;
            rect.height /= scale;
        }
        list
    }

    pub fn idle_seconds() -> f64 {
        let mut last = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe {
            if GetLastInputInfo(&mut last) == 0 {
                return 0.0;
            }
            GetTickCount().wrapping_sub(last.dwTime) as f64 / 1000.0
        }
    }

    pub fn plugged_in() -> bool {
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        let read = unsafe { GetSystemPowerStatus(&mut status) } != 0;
        !read || status.ACLineStatus != 0
    }

    // No load average on Windows, so the "hot" reaction stays off there.
    pub fn cpu_busy() -> bool {
        false
    }

    pub fn battery_low() -> bool {
        let mut status: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        let read = unsafe { GetSystemPowerStatus(&mut status) } != 0;
        read && status.ACLineStatus == 0
            && status.BatteryLifePercent <= 20
    }
}

#[cfg(target_os = "macos")]
pub use mac::*;
#[cfg(windows)]
pub use win::*;

#[cfg(not(any(target_os = "macos", windows)))]
mod other {
    use super::Rect;
    pub fn windows(_scale: f64) -> Vec<(String, Rect)> {
        Vec::new()
    }
    pub fn idle_seconds() -> f64 {
        0.0
    }
    pub fn cpu_busy() -> bool {
        false
    }
    pub fn battery_low() -> bool {
        false
    }
    pub fn plugged_in() -> bool {
        true
    }
}
#[cfg(not(any(target_os = "macos", windows)))]
pub use other::*;

#[cfg(all(test, target_os = "macos"))]
mod tests {
    #[test]
    fn plugged_in_agrees_with_pmset() {
        let output = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output().unwrap();
        let on_mains = String::from_utf8_lossy(&output.stdout).contains("'AC Power'");
        assert_eq!(super::plugged_in(), on_mains);
    }
}
