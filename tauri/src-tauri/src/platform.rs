use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};

/// Returns global keyboard/mouse idle duration in seconds if supported by the OS.
#[cfg(target_os = "windows")]
pub fn get_idle_seconds() -> Option<u64> {
    use std::mem::size_of;
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut info) == 0 {
            return None;
        }
        let now = GetTickCount();
        let elapsed_ms = now.wrapping_sub(info.dwTime);
        Some((elapsed_ms / 1000) as u64)
    }
}

#[cfg(target_os = "macos")]
pub fn get_idle_seconds() -> Option<u64> {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
    }
    const K_CG_EVENT_SOURCE_STATE_COMBINED_SESSION: i32 = 0;
    const K_CG_ANY_INPUT_EVENT_TYPE: u32 = u32::MAX;
    unsafe {
        let secs = CGEventSourceSecondsSinceLastEventType(
            K_CG_EVENT_SOURCE_STATE_COMBINED_SESSION,
            K_CG_ANY_INPUT_EVENT_TYPE,
        );
        if secs.is_finite() && secs >= 0.0 {
            Some(secs as u64)
        } else {
            None
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn get_idle_seconds() -> Option<u64> {
    None
}

/// Checks whether the foreground window occupies the primary screen (non-maximized borderless fullscreen).
#[cfg(target_os = "windows")]
pub fn is_foreground_fullscreen() -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetSystemMetrics, GetWindowRect, IsZoomed, SM_CXSCREEN, SM_CYSCREEN,
    };

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() || IsZoomed(hwnd) != 0 {
            return false;
        }
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return false;
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        screen_w > 0 && screen_h > 0 && width >= screen_w && height >= screen_h
    }
}

#[cfg(target_os = "macos")]
pub fn is_foreground_fullscreen() -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(the_array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(the_array: *const c_void, idx: isize) -> *const c_void;
        fn CFDictionaryGetValue(the_dict: *const c_void, key: *const c_void) -> *const c_void;
        fn CFNumberGetValue(number: *const c_void, the_type: i32, value_ptr: *mut c_void) -> bool;
        fn CFStringCreateWithBytes(
            alloc: *const c_void,
            bytes: *const u8,
            num_bytes: isize,
            encoding: u32,
            is_external_representation: u8,
        ) -> *const c_void;
        fn CFRelease(cf: *const c_void);
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayBounds(display: u32) -> CGRect;
        fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> *const c_void;
        fn CGRectMakeWithDictionaryRepresentation(dict: *const c_void, rect: *mut CGRect) -> bool;
    }

    const K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY: u32 = 1 << 0;
    const K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS: u32 = 1 << 4;
    const K_CF_NUMBER_SINT32_TYPE: i32 = 3;
    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    unsafe fn cf_key(s: &str) -> *const c_void {
        CFStringCreateWithBytes(
            std::ptr::null(),
            s.as_ptr(),
            s.len() as isize,
            K_CF_STRING_ENCODING_UTF8,
            0,
        )
    }

    unsafe {
        let display_bounds = CGDisplayBounds(CGMainDisplayID());
        if display_bounds.size.width <= 0.0 || display_bounds.size.height <= 0.0 {
            return false;
        }
        let array = CGWindowListCopyWindowInfo(
            K_CG_WINDOW_LIST_OPTION_ON_SCREEN_ONLY | K_CG_WINDOW_LIST_EXCLUDE_DESKTOP_ELEMENTS,
            0,
        );
        if array.is_null() {
            return false;
        }

        let k_layer = cf_key("kCGWindowLayer");
        let k_bounds = cf_key("kCGWindowBounds");
        let mut found = false;

        let count = CFArrayGetCount(array);
        for i in 0..count {
            let dict = CFArrayGetValueAtIndex(array, i);
            if dict.is_null() {
                continue;
            }
            let layer_ref = CFDictionaryGetValue(dict, k_layer);
            if layer_ref.is_null() {
                continue;
            }
            let mut layer: i32 = -1;
            if !CFNumberGetValue(
                layer_ref,
                K_CF_NUMBER_SINT32_TYPE,
                &mut layer as *mut i32 as *mut c_void,
            ) || layer != 0
            {
                continue;
            }
            let bounds_ref = CFDictionaryGetValue(dict, k_bounds);
            if bounds_ref.is_null() {
                continue;
            }
            let mut rect = CGRect {
                origin: CGPoint { x: 0.0, y: 0.0 },
                size: CGSize {
                    width: 0.0,
                    height: 0.0,
                },
            };
            if CGRectMakeWithDictionaryRepresentation(bounds_ref, &mut rect)
                && (rect.size.width - display_bounds.size.width).abs() < 3.0
                && (rect.size.height - display_bounds.size.height).abs() < 3.0
            {
                found = true;
                break;
            }
        }

        if !k_layer.is_null() {
            CFRelease(k_layer);
        }
        if !k_bounds.is_null() {
            CFRelease(k_bounds);
        }
        CFRelease(array);
        found
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn is_foreground_fullscreen() -> bool {
    false
}

/// Checks whether any allowlisted process name is currently running (case-insensitive substring/stem match).
pub fn is_allowlisted_process_running(allowlist: &[String]) -> bool {
    if allowlist.is_empty() {
        return false;
    }
    let wanted: Vec<String> = allowlist
        .iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    if wanted.is_empty() {
        return false;
    }

    let mut sys = System::new_with_specifics(
        RefreshKind::nothing().with_processes(ProcessRefreshKind::nothing()),
    );
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.processes().values().any(|proc_info| {
        let name = proc_info.name().to_string_lossy().to_ascii_lowercase();
        let stem = name.strip_suffix(".exe").unwrap_or(&name);
        wanted.iter().any(|w| {
            let w_stem = w.strip_suffix(".exe").unwrap_or(w);
            stem == w_stem || name == *w
        })
    })
}
