#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod access;
mod app;
mod gfx;
mod layout;
mod model;
mod power;
mod render;

use gfx::GdiplusGuard;
use model::{log_line, normalize_language, Settings, MUTEX_NAME, TRAY_CLASS};
use std::ptr::null_mut;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, SetLastError};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn main() {
    unsafe {
        app::enable_dpi_awareness();
    }

    let args: Vec<String> = std::env::args().collect();

    // Small headless helpers used by the installer and uninstaller.
    let enable_startup = args.iter().any(|a| a == "--enable-startup");
    let disable_startup = args.iter().any(|a| a == "--disable-startup");
    let prepare_uninstall = args.iter().any(|a| a == "--prepare-uninstall");
    if enable_startup || disable_startup || prepare_uninstall {
        let mut settings = Settings::load();
        let mut code = 0;
        if prepare_uninstall {
            // Put the previous lid actions back if this app left them at keep-running.
            if settings.lid_prevented {
                let (ac, dc) = power::get_lid_close_actions();
                if matches!((ac, dc), (Some(0), Some(0))) {
                    let prev_ac = settings.lid_previous_ac.clamp(1, 4);
                    let prev_dc = settings.lid_previous_dc.clamp(1, 4);
                    if let Err(err) = power::try_set_lid_close_actions(prev_ac, prev_dc) {
                        log_line(&format!("uninstall lid restore failed: {err}"));
                        code = 1;
                    }
                }
                if code == 0 {
                    settings.lid_prevented = false;
                }
            }
            if power::apply_startup(false).is_err() {
                code = 1;
            }
            settings.start_with_windows = false;
            settings.hotkeys_enabled = false;
            settings.save();
            std::process::exit(code);
        }
        let enable = enable_startup && !disable_startup;
        match power::apply_startup(enable) {
            Ok(()) => {
                settings.start_with_windows = enable;
                settings.save();
                log_line(&format!("startup command-line {}", if enable { "enabled" } else { "disabled" }));
            }
            Err(err) => {
                log_line(&format!("startup command-line failed: {err}"));
                code = 1;
            }
        }
        std::process::exit(code);
    }

    if let Some(pos) = args.iter().position(|a| a == "--render-preview") {
        let path = match args.get(pos + 1) {
            Some(p) => p.clone(),
            None => {
                log_line("render-preview requires an output path");
                return;
            }
        };
        let mut lang = "en".to_string();
        let mut lid = false;
        let mut popup = false;
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--lang" => {
                    if let Some(code) = args.get(i + 1) {
                        lang = normalize_language(code);
                    }
                    i += 1;
                }
                "--lid" => lid = true,
                "--popup" => popup = true,
                _ => {}
            }
            i += 1;
        }
        match app::render_preview(&path, &lang, lid, popup) {
            Ok(()) => log_line(&format!("preview written: {path}")),
            Err(err) => log_line(&format!("preview error: {err}")),
        }
        return;
    }

    let startup_mode = args.iter().any(|a| a.eq_ignore_ascii_case("--startup"));
    let silent_mode = args.iter().any(|a| a.eq_ignore_ascii_case("--silent"));
    let force_lid = args.iter().any(|a| a == "--force-lid");
    let open_on_start = !startup_mode && !silent_mode;

    let settings = Settings::load();

    // Single-instance guard. A second launch asks the existing tray host to show the panel.
    let mutex_name = wide(MUTEX_NAME);
    let mutex = unsafe {
        SetLastError(0);
        CreateMutexW(null_mut(), 1, mutex_name.as_ptr())
    };
    let last_error = unsafe { GetLastError() };
    if last_error == 183 {
        let tray_class = wide(TRAY_CLASS);
        unsafe {
            for _ in 0..40 {
                let hwnd = FindWindowW(tray_class.as_ptr(), std::ptr::null());
                if !hwnd.is_null() {
                    PostMessageW(hwnd, app::WM_APP_SHOW, 0, 0);
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
        }
        return;
    }

    if startup_mode && !settings.start_with_windows {
        log_line("startup skipped by setting");
        unsafe {
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
        }
        return;
    }

    let _token = match GdiplusGuard::start() {
        Ok(g) => g,
        Err(err) => {
            log_line(err);
            return;
        }
    };
    let gfx = match gfx::Gfx::new() {
        Ok(g) => g,
        Err(err) => {
            log_line(&format!("graphics init failed: {err}"));
            unsafe {
                if !mutex.is_null() {
                    CloseHandle(mutex);
                }
            }
            return;
        }
    };

    let mut host = match app::Host::new(settings, gfx, force_lid, open_on_start, startup_mode) {
        Ok(h) => h,
        Err(err) => {
            log_line(&format!("host init failed: {err}"));
            unsafe {
                if !mutex.is_null() {
                    CloseHandle(mutex);
                }
            }
            return;
        }
    };

    if let Err(err) = host.run() {
        log_line(&format!("run error: {err}"));
    }
    drop(host);
    unsafe {
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}
