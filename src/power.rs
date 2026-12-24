use crate::model::MAX_TIMEOUT_MINUTES;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_READ, KEY_SET_VALUE, REG_DWORD, REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetShellWindow, SendMessageTimeoutW};

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const fn guid(d1: u32, d2: u16, d3: u16, d4: [u8; 8]) -> Guid {
    Guid { data1: d1, data2: d2, data3: d3, data4: d4 }
}

const SUB_VIDEO: Guid = guid(0x7516b95f, 0xf776, 0x4464, [0x8c, 0x53, 0x06, 0x16, 0x7f, 0x40, 0xcc, 0x99]);
const VIDEO_IDLE: Guid = guid(0x3c0bc021, 0xc8a8, 0x4e07, [0xa9, 0x73, 0x6b, 0x14, 0xcb, 0xcb, 0x2b, 0x7e]);
const SUB_SLEEP: Guid = guid(0x238c9fa8, 0x0aad, 0x41ed, [0x83, 0xf4, 0x97, 0xbe, 0x24, 0x2c, 0x8f, 0x20]);
const STANDBY_IDLE: Guid = guid(0x29f6c1db, 0x86da, 0x48c5, [0x9f, 0xdb, 0xf2, 0xb6, 0x7b, 0x1f, 0x44, 0xda]);
const SUB_BUTTONS: Guid = guid(0x4f971e89, 0xeebd, 0x4455, [0xa8, 0xde, 0x9e, 0x59, 0x04, 0x0e, 0x73, 0x47]);
const LID_ACTION: Guid = guid(0x5ca83367, 0x6e45, 0x459f, [0xa2, 0x7b, 0x47, 0x6b, 0x1d, 0x01, 0xc9, 0x36]);

#[repr(C)]
struct SystemPowerStatus {
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
    battery_life_time: i32,
    battery_full_life_time: i32,
}

#[repr(C)]
struct ReasonContext {
    version: u32,
    flags: u32,
    simple_reason_string: *const u16,
}

#[link(name = "powrprof")]
unsafe extern "system" {
    fn PowerGetActiveScheme(user_root_power_key: *mut c_void, active_policy_guid: *mut *mut Guid) -> u32;
    fn PowerReadACValueIndex(root_power_key: *mut c_void, scheme_guid: *const Guid, sub_group_guid: *const Guid, power_setting_guid: *const Guid, ac_value_index: *mut u32) -> u32;
    fn PowerReadDCValueIndex(root_power_key: *mut c_void, scheme_guid: *const Guid, sub_group_guid: *const Guid, power_setting_guid: *const Guid, dc_value_index: *mut u32) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LocalFree(mem: *mut c_void) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
    fn PowerCreateRequest(context: *const ReasonContext) -> *mut c_void;
    fn PowerSetRequest(request: *mut c_void, request_type: i32) -> i32;
    fn PowerClearRequest(request: *mut c_void, request_type: i32) -> i32;
    fn SetThreadExecutionState(flags: u32) -> u32;
}

fn read_value(ac: bool, sub: &Guid, setting: &Guid) -> Option<u32> {
    unsafe {
        let mut scheme: *mut Guid = std::ptr::null_mut();
        if PowerGetActiveScheme(std::ptr::null_mut(), &mut scheme) != 0 || scheme.is_null() {
            return None;
        }
        let mut value = 0u32;
        let status = if ac {
            PowerReadACValueIndex(std::ptr::null_mut(), scheme, sub, setting, &mut value)
        } else {
            PowerReadDCValueIndex(std::ptr::null_mut(), scheme, sub, setting, &mut value)
        };
        LocalFree(scheme as *mut c_void);
        if status == 0 { Some(value) } else { None }
    }
}

pub fn timeout_seconds_to_minutes(seconds: i32) -> i32 {
    if seconds <= 0 { 0 } else { ((seconds as f64) / 60.0).round().max(1.0) as i32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_timeout_seconds_convert_to_minutes() {
        assert_eq!(timeout_seconds_to_minutes(-1), 0);
        assert_eq!(timeout_seconds_to_minutes(0), 0);
        assert_eq!(timeout_seconds_to_minutes(1), 1);
        assert_eq!(timeout_seconds_to_minutes(30), 1);
        assert_eq!(timeout_seconds_to_minutes(60), 1);
        assert_eq!(timeout_seconds_to_minutes(90), 2);
        assert_eq!(timeout_seconds_to_minutes(600), 10);
        assert_eq!(timeout_seconds_to_minutes(86_400), 1440);
    }

    #[test]
    fn timeout_limits_match_the_ui_range() {
        assert_eq!(MAX_TIMEOUT_MINUTES, 1440);
        assert_eq!(MAX_TIMEOUT_MINUTES * 60, 86_400);
    }
}

pub fn get_monitor_timeout_ac_minutes() -> i32 {
    read_value(true, &SUB_VIDEO, &VIDEO_IDLE).map(|v| timeout_seconds_to_minutes(v as i32)).unwrap_or(-1)
}

pub fn get_sleep_timeout_ac_minutes() -> i32 {
    read_value(true, &SUB_SLEEP, &STANDBY_IDLE).map(|v| timeout_seconds_to_minutes(v as i32)).unwrap_or(0)
}

pub fn get_lid_close_actions() -> (Option<i32>, Option<i32>) {
    let ac = read_value(true, &SUB_BUTTONS, &LID_ACTION).map(|v| v as i32);
    let dc = read_value(false, &SUB_BUTTONS, &LID_ACTION).map(|v| v as i32);
    (ac, dc)
}

fn has_battery() -> bool {
    let mut status: SystemPowerStatus = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut status) } == 0 {
        return false;
    }
    status.battery_flag != 128 && status.battery_flag != 255
}

pub fn has_laptop_lid() -> bool {
    let forced = std::env::var("SCREENREST_RUST_FORCE_LID").map(|v| v == "1").unwrap_or(false)
        || std::env::args().any(|a| a == "--force-lid");
    if !has_battery() && !forced {
        return false;
    }
    let (ac, dc) = get_lid_close_actions();
    ac.is_some() && dc.is_some()
}

const CREATE_NO_WINDOW: u32 = 0x08000000;

fn run_powercfg(args: &[String]) -> Result<(), String> {
    let output = Command::new("powercfg.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("could not start powercfg.exe: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

fn try_set_ac_timeout(option: &str, minutes: i32) -> Result<(), String> {
    if !(0..=MAX_TIMEOUT_MINUTES).contains(&minutes) {
        return Err("Time must be between 0 and 1,440 minutes.".into());
    }
    run_powercfg(&["/change".into(), option.into(), minutes.to_string()])?;
    let expected = minutes * 60;
    let (sub, setting) = if option == "monitor-timeout-ac" { (&SUB_VIDEO, &VIDEO_IDLE) } else { (&SUB_SLEEP, &STANDBY_IDLE) };
    if let Some(actual) = read_value(true, sub, setting) {
        if actual as i32 != expected && timeout_seconds_to_minutes(actual as i32) != minutes {
            return Err(format!("Windows still reports the previous timeout ({actual} seconds)."));
        }
    }
    Ok(())
}

pub fn try_set_monitor_timeout_ac(minutes: i32) -> Result<(), String> {
    try_set_ac_timeout("monitor-timeout-ac", minutes)
}

pub fn try_set_sleep_timeout_ac(minutes: i32) -> Result<(), String> {
    try_set_ac_timeout("standby-timeout-ac", minutes)
}

pub fn try_set_lid_close_actions(ac_value: i32, dc_value: i32) -> Result<(), String> {
    if !(0..=4).contains(&ac_value) || !(0..=4).contains(&dc_value) {
        return Err("Lid action must be between 0 and 4.".into());
    }
    run_powercfg(&["/setacvalueindex".into(), "SCHEME_CURRENT".into(), "SUB_BUTTONS".into(), "LIDACTION".into(), ac_value.to_string()])?;
    run_powercfg(&["/setdcvalueindex".into(), "SCHEME_CURRENT".into(), "SUB_BUTTONS".into(), "LIDACTION".into(), dc_value.to_string()])?;
    run_powercfg(&["/setactive".into(), "SCHEME_CURRENT".into()])?;
    let (after_ac, after_dc) = get_lid_close_actions();
    match (after_ac, after_dc) {
        (Some(a), Some(d)) if a == ac_value && d == dc_value => Ok(()),
        (Some(_), Some(_)) => Err("Windows still reports the previous lid action.".into()),
        _ => Err("This PC does not expose a lid-close power setting.".into()),
    }
}

/// Temporary keep-awake request using Windows power requests with a SetThreadExecutionState fallback.
pub struct KeepAwakeRequest {
    handle: *mut c_void,
}

impl KeepAwakeRequest {
    pub fn acquire() -> Option<Self> {
        const POWER_REQUEST_CONTEXT_VERSION: u32 = 0;
        const POWER_REQUEST_CONTEXT_SIMPLE_STRING: u32 = 1;
        const POWER_REQUEST_DISPLAY_REQUIRED: i32 = 0;
        const POWER_REQUEST_SYSTEM_REQUIRED: i32 = 1;
        const ES_CONTINUOUS: u32 = 0x80000000;
        const ES_SYSTEM_REQUIRED: u32 = 0x00000001;
        const ES_DISPLAY_REQUIRED: u32 = 0x00000002;

        let reason: Vec<u16> = "Screen Rest keep awake".encode_utf16().chain(std::iter::once(0)).collect();
        let context = ReasonContext {
            version: POWER_REQUEST_CONTEXT_VERSION,
            flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            simple_reason_string: reason.as_ptr(),
        };
        unsafe {
            let handle = PowerCreateRequest(&context);
            if !handle.is_null() && handle != (-1isize as *mut c_void) {
                let system_ok = PowerSetRequest(handle, POWER_REQUEST_SYSTEM_REQUIRED) != 0;
                let display_ok = PowerSetRequest(handle, POWER_REQUEST_DISPLAY_REQUIRED) != 0;
                if system_ok && display_ok {
                    crate::model::log_line("keep awake power request acquired");
                    return Some(Self { handle });
                }
                crate::model::log_line(&format!("keep awake power request failed system_ok={system_ok} display_ok={display_ok}; falling back"));
                CloseHandle(handle);
            } else {
                crate::model::log_line("PowerCreateRequest failed; falling back to SetThreadExecutionState");
            }
            let flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED;
            if SetThreadExecutionState(flags) != 0 {
                crate::model::log_line("keep awake execution-state fallback acquired");
                Some(Self { handle: std::ptr::null_mut() })
            } else {
                None
            }
        }
    }
}

impl Drop for KeepAwakeRequest {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() {
                PowerClearRequest(self.handle, 0);
                PowerClearRequest(self.handle, 1);
                CloseHandle(self.handle);
                self.handle = std::ptr::null_mut();
            }
            SetThreadExecutionState(0x80000000);
        }
    }
}

pub fn turn_off_display_now() -> bool {
    let targets = [unsafe { GetShellWindow() }, 0xFFFFusize as *mut c_void];
    for target in targets {
        if target.is_null() { continue; }
        let mut result = 0usize;
        let ok = unsafe { SendMessageTimeoutW(target, 0x0112, 0x00F170, 2, 2, 1000, &mut result) };
        if ok != 0 {
            return true;
        }
    }
    false
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "ScreenRestRust";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Marks this executable's Windows 11 tray entry as promoted (visible in the main tray area)
/// using the same per-icon NotifyIconSettings value as Taskbar settings.
pub fn promote_own_tray_icon() -> bool {
    let exe = match std::env::current_exe() {
        Ok(p) => p.to_string_lossy().to_string(),
        Err(_) => return false,
    };
    unsafe {
        let root_name = wide("Control Panel\\NotifyIconSettings");
        let mut root: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, root_name.as_ptr(), 0, KEY_READ, &mut root) != 0 || root.is_null() {
            return false;
        }
        let exec_name = wide("ExecutablePath");
        let promoted_name = wide("IsPromoted");
        let mut matched = false;
        let mut index = 0u32;
        loop {
            let mut sub_name = [0u16; 256];
            let mut len = sub_name.len() as u32;
            let status = RegEnumKeyExW(root, index, sub_name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            if status == 259 {
                break;
            }
            if status != 0 {
                break;
            }
            index += 1;
            let mut sub: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(root, sub_name.as_ptr(), 0, KEY_QUERY_VALUE | KEY_SET_VALUE, &mut sub) != 0 || sub.is_null() {
                continue;
            }
            let mut path_buf = [0u16; 1024];
            let mut path_size = (path_buf.len() * 2) as u32;
            let mut value_type = 0u32;
            let q_status = RegQueryValueExW(sub, exec_name.as_ptr(), std::ptr::null(), &mut value_type, path_buf.as_mut_ptr() as *mut u8, &mut path_size);
            if q_status == 0 {
                let units = (path_size as usize / 2).min(path_buf.len());
                let mut value_len = 0usize;
                while value_len < units && path_buf[value_len] != 0 {
                    value_len += 1;
                }
                let path = String::from_utf16_lossy(&path_buf[..value_len]);
                if path.eq_ignore_ascii_case(&exe) {
                    matched = true;
                    let mut promoted = 0u32;
                    let mut promo_size = 4u32;
                    let mut promo_type = 0u32;
                    let p_status = RegQueryValueExW(sub, promoted_name.as_ptr(), std::ptr::null(), &mut promo_type, &mut promoted as *mut u32 as *mut u8, &mut promo_size);
                    if p_status != 0 || promoted != 1 {
                        let new_value = 1u32;
                        if RegSetValueExW(sub, promoted_name.as_ptr(), 0, REG_DWORD, &new_value as *const u32 as *const u8, 4) == 0 {
                            let sub_name_text = String::from_utf16_lossy(&sub_name[..len as usize]);
                            crate::model::log_line(&format!("tray icon promoted ({sub_name_text})"));
                        }
                    }
                }
            }
            RegCloseKey(sub);
        }
        RegCloseKey(root);
        matched
    }
}

pub fn apply_startup(enabled: bool) -> Result<(), String> {
    let key_name = wide_null(RUN_KEY);
    unsafe {
        let mut key: HKEY = std::ptr::null_mut();
        let status = RegOpenKeyExW(HKEY_CURRENT_USER, key_name.as_ptr(), 0, KEY_SET_VALUE, &mut key);
        if status != 0 || key.is_null() {
            return Err(format!("Couldn't open the startup registry key (error {status})."));
        }
        let result = if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let command = format!("\"{}\" --startup", exe.display());
            let value_name = wide_null(RUN_VALUE);
            let data: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
            let set_status = RegSetValueExW(
                key,
                value_name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * 2) as u32,
            );
            if set_status != 0 {
                Err(format!("Couldn't update the startup setting (error {set_status})."))
            } else {
                Ok(())
            }
        } else {
            let value_name = wide_null(RUN_VALUE);
            let del_status = RegDeleteValueW(key, value_name.as_ptr());
            if del_status == 0 || del_status == 2 {
                Ok(())
            } else {
                Err(format!("Couldn't remove the startup setting (error {del_status})."))
            }
        };
        RegCloseKey(key);
        result
    }
}


