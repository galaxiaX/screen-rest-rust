use crate::access::{self, AccObj};
use crate::gfx::*;
use crate::layout::{Layout, WINDOW_WIDTH};
use crate::model::*;
use crate::power::{self, KeepAwakeRequest};
use crate::render;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, SYSTEMTIME, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, HDC, HGDIOBJ,
};
use windows_sys::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromScan0, GdipDeleteGraphics, GdipDisposeImage, GdipDrawImageRectRect,
    GdipGetImageGraphicsContext, GdipGraphicsClear, GdipSaveImageToFile, GdipScaleWorldTransform,
    GdipSetCompositingMode, GdipSetInterpolationMode, GdipSetPixelOffsetMode,
    GdipSetSmoothingMode, GdipTranslateWorldTransform, GpBitmap, GpGraphics, GpImage,
    CompositingModeSourceOver, InterpolationModeHighQualityBicubic, MatrixOrderAppend,
    MatrixOrderPrepend, PixelOffsetModeHighQuality, SmoothingModeHighQuality, UnitPixel,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, RegisterHotKey, ReleaseCapture, SetCapture, TrackMouseEvent, UnregisterHotKey,
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, FindWindowExW, FindWindowW, GetCursorPos, GetForegroundWindow, GetMessageW,
    GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, MSG, PostMessageW, PostQuitMessage,
    RegisterClassExW, RegisterWindowMessageW, SendMessageW, SetCursor, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, ShowWindow, SystemParametersInfoW, TrackPopupMenuEx, TranslateMessage,
    UpdateLayeredWindow, WNDCLASSEXW, WNDPROC,
};

pub const WM_APP_SHOW: u32 = 0x8002;
const WM_APP_TRAY: u32 = 0x8001;
const TIMER_PANEL_SAVED: usize = 1;
const TIMER_AWAKE: usize = 2;
const TIMER_SCREEN_OFF: usize = 3;
const TIMER_STARTUP_TRIM: usize = 4;
const TIMER_TRAY_PROMOTE: usize = 6;
const TIMER_PENDING_APPLY: usize = 7;
const TIMER_PANEL_ANIM: usize = 8;
const TIMER_SCHEDULE: usize = 9;

const WM_ACTIVATE: u32 = 0x0006;
const WM_HOTKEY: u32 = 0x0312;
const WM_SETTINGCHANGE: u32 = 0x001A;
const HOTKEY_TURN_OFF: i32 = 0xA101;
const HOTKEY_KEEP_AWAKE: i32 = 0xA102;
const HOTKEY_TURN_OFF_VK: u32 = 0x4F; // O
const HOTKEY_KEEP_AWAKE_VK: u32 = 0x4B; // K
const HOTKEY_AWAKE_MINUTES: i32 = 60;
const WM_POWERBROADCAST: u32 = 0x0218;
const WM_CLOSE: u32 = 0x0010;
const WM_DESTROY: u32 = 0x0002;
const WM_KEYDOWN: u32 = 0x0100;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_NCLBUTTONDOWN: u32 = 0x00A1;
const HTCAPTION: usize = 2;
const VK_ESCAPE: usize = 0x1B;
const VK_TAB: usize = 0x09;
const VK_RETURN: usize = 0x0D;
const VK_SPACE: usize = 0x20;
const VK_PRIOR: usize = 0x21;
const VK_NEXT: usize = 0x22;
const VK_END: usize = 0x23;
const VK_HOME: usize = 0x24;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const MF_STRING: u32 = 0x0000;
const MF_CHECKED: u32 = 0x0008;
const MF_POPUP: u32 = 0x0010;
const MF_SEPARATOR: u32 = 0x0800;
const TPM_LEFTALIGN: u32 = 0x0000;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_BOTTOMALIGN: u32 = 0x0020;
const TPM_NONOTIFY: u32 = 0x0080;
const TPM_RETURNCMD: u32 = 0x0100;
const MENU_OPEN: usize = 1;
const MENU_AWAKE_BASE: usize = 10;
const MENU_TURN_OFF: usize = 20;
const MENU_RESET: usize = 21;
const MENU_HOTKEYS: usize = 22;
const MENU_QUIT: usize = 30;
const MENU_SCHED_OFF: usize = 40;
const MENU_SCHED_BASE: usize = 50;
const SCHEDULE_TIMES: [(i32, i32); 7] = [(20, 0), (21, 0), (22, 0), (23, 0), (0, 0), (1, 0), (2, 0)];
const SHOW_DURATION_MS: f32 = 190.0;
const HIDE_DURATION_MS: f32 = 120.0;
const TME_LEAVE: u32 = 0x10;
const GWLP_USERDATA_INDEX: i32 = -21;

const WS_POPUP: u32 = 0x80000000;
const WS_EX_TOPMOST: u32 = 0x00000008;
const WS_EX_TOOLWINDOW: u32 = 0x00000080;
const WS_EX_LAYERED: u32 = 0x00080000;
const LWA_ALPHA: u32 = 2;
const AC_SRC_ALPHA: u8 = 1;

#[repr(C)]
struct PreviewGuid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetDpiForWindow(hwnd: HWND) -> u32;
    fn GetSystemMetrics(index: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn SetProcessWorkingSetSize(process: *mut c_void, minimum: usize, maximum: usize) -> i32;
}

pub unsafe fn enable_dpi_awareness() {
    unsafe {
        // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4
        SetProcessDpiAwarenessContext(-4);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn append_menu(menu: *mut c_void, flags: u32, id: usize, label: &str) {
    let text = wide(label);
    unsafe {
        AppendMenuW(menu, flags, id, if label.is_empty() { null() } else { text.as_ptr() });
    }
}

fn trim_working_set() {
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

struct Surface {
    mem_dc: HDC,
    dib: *mut c_void,
    old: HGDIOBJ,
    bits: *mut c_void,
    w: i32,
    h: i32,
}

impl Surface {
    fn new(w: i32, h: i32) -> Option<Self> {
        if w <= 0 || h <= 0 { return None; }
        unsafe {
            let screen_dc = GetDC(null_mut());
            if screen_dc.is_null() { return None; }
            let mem_dc = CreateCompatibleDC(screen_dc);
            let mut bmi: BITMAPINFO = zeroed();
            bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = w;
            bmi.bmiHeader.biHeight = -h;
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = 0; // BI_RGB
            let mut bits: *mut c_void = null_mut();
            let dib = CreateDIBSection(screen_dc, &bmi, 0, &mut bits, null_mut(), 0);
            ReleaseDC(null_mut(), screen_dc);
            if mem_dc.is_null() || dib.is_null() || bits.is_null() {
                if !dib.is_null() { DeleteObject(dib); }
                if !mem_dc.is_null() { DeleteDC(mem_dc); }
                return None;
            }
            let old = SelectObject(mem_dc, dib);
            Some(Self { mem_dc, dib, old, bits, w, h })
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if !self.old.is_null() { SelectObject(self.mem_dc, self.old); }
            if !self.dib.is_null() { DeleteObject(self.dib); }
            if !self.mem_dc.is_null() { DeleteDC(self.mem_dc); }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimKind {
    None,
    Show,
    Hide,
}

struct Panel {
    hwnd: HWND,
    scale: f32,
    surface: Option<Surface>,
    present_surface: Option<Surface>,
    layout: Layout,
    view: PanelView,
    dragging_slider: bool,
    closing: bool,
    is_shown: bool,
    opened_at: Instant,
    tracking_mouse: bool,
    saved_at: Option<Instant>,
    saved_hold_ms: u64,
    anim_kind: AnimKind,
    anim_started: Instant,
    anim_t: f32,
}

pub struct Host {
    settings: Settings,
    gfx: Gfx,
    hwnd: HWND,
    panel: Option<Panel>,
    tray_icon: *mut c_void,
    keep_awake: Option<KeepAwakeRequest>,
    awake_minutes: i32,
    awake_until: Option<Instant>,
    force_lid: bool,
    shutting_down: bool,
    tray_added: bool,
    taskbar_created_msg: u32,
    last_deactivated: Option<Instant>,
    last_shown: Option<Instant>,
    open_on_start: bool,
    startup_mode: bool,
    acc_root: *mut AccObj,
    acc_children: Vec<*mut AccObj>,
    pending_slider: Option<i32>,
    promote_attempts: i32,
    hotkeys_registered: bool,
    schedule_due_secs: Option<u32>,
}

impl Host {
    pub fn new(settings: Settings, gfx: Gfx, force_lid: bool, open_on_start: bool, startup_mode: bool) -> Result<Self, String> {
        let tray_icon = gfx.create_tray_icon();
        let msg = unsafe {
            let name = wide("TaskbarCreated");
            RegisterWindowMessageW(name.as_ptr())
        };
        let mut host = Self {
            settings,
            gfx,
            hwnd: null_mut(),
            panel: None,
            tray_icon,
            keep_awake: None,
            awake_minutes: 0,
            awake_until: None,
            force_lid,
            shutting_down: false,
            tray_added: false,
            taskbar_created_msg: msg,
            last_deactivated: None,
            last_shown: None,
            open_on_start,
            startup_mode,
            acc_root: null_mut(),
            acc_children: Vec::new(),
            pending_slider: None,
            promote_attempts: 0,
            hotkeys_registered: false,
            schedule_due_secs: None,
        };
        // If the previous session ended without restoring the lid action (crash or power loss),
        // put the saved AC/DC lid actions back before showing any state to the user.
        host.restore_lid_action("startup recovery");
        Ok(host)
    }

    /// Put the previous lid-close actions back if this app is the one that set them to 0/0.
    /// Returns true when nothing is left pending.
    fn restore_lid_action(&mut self, reason: &str) -> bool {
        if !self.settings.lid_prevented {
            return true;
        }
        let (ac, dc) = power::get_lid_close_actions();
        let ours = matches!((ac, dc), (Some(0), Some(0)));
        if !ours {
            // The user or another tool already changed the lid action; nothing to restore.
            self.settings.lid_prevented = false;
            self.settings.save();
            return true;
        }
        let prev_ac = self.settings.lid_previous_ac.clamp(1, 4);
        let prev_dc = self.settings.lid_previous_dc.clamp(1, 4);
        match power::try_set_lid_close_actions(prev_ac, prev_dc) {
            Ok(()) => {
                self.settings.lid_prevented = false;
                self.settings.save();
                log_line(&format!("restored previous lid action ({reason})"));
                true
            }
            Err(err) => {
                log_line(&format!("could not restore lid action ({reason}): {err}"));
                false
            }
        }
    }

    pub fn run(&mut self) -> Result<(), String> {
        unsafe {
            let hinst = GetModuleHandleW(null());
            register_class(TRAY_CLASS, Some(tray_wndproc), hinst)?;
            register_class(PANEL_CLASS, Some(panel_wndproc), hinst)?;
            let class = wide(TRAY_CLASS);
            let title = wide(APP_NAME);
            let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), hinst, null());
            if hwnd.is_null() {
                return Err("unable to create tray window".into());
            }
            self.hwnd = hwnd;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA_INDEX, self as *mut Host as isize);
            let (acc_root, acc_children) = access::create_tree(self as *mut Host);
            self.acc_root = acc_root;
            self.acc_children = acc_children;
            self.add_tray_icon();
            self.start_tray_promotion_watch();
            log_line(&format!(
                "started version={} pid={} startup={} language={} displayMinutes={} sleepMinutes={}",
                APP_VERSION,
                GetCurrentProcessId(),
                self.startup_mode,
                normalize_language(&self.settings.language),
                power::get_monitor_timeout_ac_minutes(),
                power::get_sleep_timeout_ac_minutes()
            ));
            SetTimer(hwnd, TIMER_STARTUP_TRIM, 1500, None);
            self.apply_hotkeys_setting();
            self.arm_schedule_timer();
            if self.open_on_start {
                PostMessageW(hwnd, WM_APP_SHOW, 0, 0);
            }
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        Ok(())
    }

    fn add_tray_icon(&mut self) {
        let mut data = self.notify_data();
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        let text = self.build_tooltip();
        set_tip(&mut data, &text);
        let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
        if ok != 0 {
            self.tray_added = true;
        } else {
            log_line("tray icon add failed");
        }
    }

    fn start_tray_promotion_watch(&mut self) {
        self.promote_attempts = 0;
        if !self.hwnd.is_null() {
            unsafe { SetTimer(self.hwnd, TIMER_TRAY_PROMOTE, 500, None) };
        }
    }

    fn on_promote_timer(&mut self) {
        self.promote_attempts += 1;
        if power::promote_own_tray_icon() || self.promote_attempts >= 12 {
            unsafe { KillTimer(self.hwnd, TIMER_TRAY_PROMOTE) };
        }
    }

    fn remove_tray_icon(&mut self) {
        if !self.tray_added { return; }
        let data = self.notify_data();
        unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
        self.tray_added = false;
    }

    fn notify_data(&self) -> NOTIFYICONDATAW {
        let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.hwnd;
        data.uID = 1;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = WM_APP_TRAY;
        data.hIcon = self.tray_icon;
        data
    }

    fn update_tray_tip(&mut self) {
        if !self.tray_added { return; }
        let mut data = self.notify_data();
        data.uFlags = NIF_TIP;
        let text = self.build_tooltip();
        set_tip(&mut data, &text);
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
    }

    fn build_tooltip(&self) -> String {
        let lang = normalize_language(&self.settings.language);
        let display = power::get_monitor_timeout_ac_minutes();
        let sleep = power::get_sleep_timeout_ac_minutes();
        let awake = self.awake_minutes_left();
        let screen = if display < 0 {
            tr(&lang, "TrayReady").to_string()
        } else if display == 0 {
            tr(&lang, "TrayNeverOff").to_string()
        } else {
            trf(&lang, "TrayOffFormat", &[&short_timeout(display, &lang)])
        };
        let sleep_text = if sleep > 0 {
            trf(&lang, "TraySleepFormat", &[&short_timeout(sleep, &lang)])
        } else {
            tr(&lang, "TraySleepOff").to_string()
        };
        let mut text = format!("Screen Rest Rust | {screen} | {sleep_text}");
        if awake > 0 {
            text.push_str(" | ");
            text.push_str(&trf(&lang, "TrayAwakeFormat", &[&short_timeout(awake, &lang)]));
        }
        if text.chars().count() > 63 {
            text = text.chars().take(63).collect();
        }
        text
    }

    fn awake_minutes_left(&self) -> i32 {
        match self.awake_until {
            Some(until) if self.keep_awake.is_some() => {
                let now = Instant::now();
                if until <= now {
                    0
                } else {
                    let secs = (until - now).as_secs() as f64;
                    (secs / 60.0).ceil().max(1.0) as i32
                }
            }
            _ => 0,
        }
    }

    fn refresh_awake_expiry(&mut self) -> bool {
        let expired = self.awake_until.map(|u| Instant::now() >= u).unwrap_or(false);
        if expired {
            self.awake_until = None;
            self.keep_awake = None;
            self.awake_minutes = 0;
            unsafe { KillTimer(self.hwnd, TIMER_AWAKE) };
            log_line("keep awake ended");
        }
        expired
    }

    fn build_state(&mut self) -> PanelState {
        let minutes = power::get_monitor_timeout_ac_minutes();
        if minutes > 0 {
            self.settings.last_custom_minutes = minutes.clamp(1, MAX_TIMEOUT_MINUTES);
        }
        let sleep = power::get_sleep_timeout_ac_minutes();
        if sleep > 0 {
            self.settings.sleep_minutes = sleep.clamp(5, MAX_TIMEOUT_MINUTES);
        }
        let has_lid = self.force_lid || power::has_laptop_lid();
        let mut lid_keep_running = false;
        if has_lid {
            let (ac, dc) = power::get_lid_close_actions();
            lid_keep_running = matches!((ac, dc), (Some(0), Some(0)));
            if self.settings.lid_prevented != lid_keep_running {
                self.settings.lid_prevented = lid_keep_running;
                self.settings.save();
            }
        }
        self.refresh_awake_expiry();
        let awake_active = self.keep_awake.is_some() && self.awake_until.map(|u| u > Instant::now()).unwrap_or(false);
        PanelState {
            display_minutes: minutes,
            sleep_minutes: sleep,
            has_lid,
            lid_keep_running,
            remembered_sleep_minutes: self.settings.sleep_minutes.clamp(5, MAX_TIMEOUT_MINUTES),
            last_custom_minutes: self.settings.last_custom_minutes.clamp(1, MAX_TIMEOUT_MINUTES),
            language: normalize_language(&self.settings.language),
            start_with_windows: self.settings.start_with_windows,
            awake_active,
            awake_minutes: if awake_active { self.awake_minutes } else { 0 },
            awake_minutes_left: if awake_active { self.awake_minutes_left() } else { 0 },
        }
    }

    fn rebuild_layout(&mut self) {
        let Some(panel) = self.panel.as_ref() else { return; };
        let state = panel.view.state.clone();
        let lang = state.language.clone();
        let layout = Layout::build(&mut self.gfx, &state, &lang);
        if let Some(p) = self.panel.as_mut() {
            p.layout = layout;
        }
    }

    fn render_scene(&mut self) {
        let Some(p) = self.panel.as_ref() else { return; };
        let Some(surface) = p.surface.as_ref() else { return; };
        let lang = normalize_language(&p.view.state.language);
        unsafe {
            let mut bitmap: *mut GpBitmap = null_mut();
            let status = GdipCreateBitmapFromScan0(surface.w, surface.h, surface.w * 4, PIXEL_FORMAT_32BPP_PARGB, surface.bits as *const u8, &mut bitmap);
            if status != 0 || bitmap.is_null() { return; }
            let mut graphics: *mut GpGraphics = null_mut();
            let gs = GdipGetImageGraphicsContext(bitmap as *mut GpImage, &mut graphics);
            if gs == 0 && !graphics.is_null() {
                if (p.scale - 1.0).abs() > 0.001 {
                    GdipScaleWorldTransform(graphics, p.scale, p.scale, MatrixOrderAppend);
                }
                render::render(&mut self.gfx, graphics, &p.layout, &p.view, &lang);
                GdipDeleteGraphics(graphics);
            }
            GdipDisposeImage(bitmap as *mut GpImage);
        }
    }

    fn update_layered_from(&mut self, use_present: bool, alpha: u8) {
        let Some(p) = self.panel.as_ref() else { return; };
        if p.hwnd.is_null() { return; }
        let surface = if use_present { p.present_surface.as_ref() } else { p.surface.as_ref() };
        let Some(surface) = surface else { return; };
        unsafe {
            let mut rect: RECT = zeroed();
            GetWindowRect(p.hwnd, &mut rect);
            let dst = POINT { x: rect.left, y: rect.top };
            let size = SIZE { cx: surface.w, cy: surface.h };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA };
            let screen_dc = GetDC(null_mut());
            if !screen_dc.is_null() {
                UpdateLayeredWindow(p.hwnd, screen_dc, &dst, &size, surface.mem_dc, &src, 0, &blend, LWA_ALPHA);
                ReleaseDC(null_mut(), screen_dc);
            }
        }
    }

    fn present_open_frame(&mut self, t: f32) {
        let Some(p) = self.panel.as_ref() else { return; };
        let (w, h) = match p.surface.as_ref() {
            Some(s) => (s.w, s.h),
            None => return,
        };
        if p.present_surface.is_none() {
            let surf = Surface::new(w, h);
            if let Some(p) = self.panel.as_mut() {
                p.present_surface = surf;
            }
        }
        let Some(p) = self.panel.as_ref() else { return; };
        let Some(present) = p.present_surface.as_ref() else { return; };
        let Some(scene) = p.surface.as_ref() else { return; };
        let t = t.clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        let scale_factor = 0.965 + 0.035 * ease;
        let translate_y = 12.0 * (1.0 - ease) * p.scale;
        let wf = w as f32;
        let hf = h as f32;
        let cx = wf / 2.0;
        let cy = hf / 2.0;
        unsafe {
            let mut scene_bmp: *mut GpBitmap = null_mut();
            let mut present_bmp: *mut GpBitmap = null_mut();
            if GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_FORMAT_32BPP_PARGB, scene.bits as *const u8, &mut scene_bmp) != 0 || scene_bmp.is_null() {
                return;
            }
            if GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_FORMAT_32BPP_PARGB, present.bits as *const u8, &mut present_bmp) != 0 || present_bmp.is_null() {
                GdipDisposeImage(scene_bmp as *mut GpImage);
                return;
            }
            let mut graphics: *mut GpGraphics = null_mut();
            if GdipGetImageGraphicsContext(present_bmp as *mut GpImage, &mut graphics) == 0 && !graphics.is_null() {
                GdipGraphicsClear(graphics, 0);
                GdipSetCompositingMode(graphics, CompositingModeSourceOver);
                GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
                GdipSetPixelOffsetMode(graphics, PixelOffsetModeHighQuality);
                GdipSetSmoothingMode(graphics, SmoothingModeHighQuality);
                GdipTranslateWorldTransform(graphics, cx, cy + translate_y, MatrixOrderPrepend);
                GdipScaleWorldTransform(graphics, scale_factor, scale_factor, MatrixOrderPrepend);
                GdipTranslateWorldTransform(graphics, -cx, -cy, MatrixOrderPrepend);
                GdipDrawImageRectRect(
                    graphics, scene_bmp as *mut GpImage,
                    0.0, 0.0, wf, hf, 0.0, 0.0, wf, hf,
                    UnitPixel, std::ptr::null(), 0, std::ptr::null_mut(),
                );
                GdipDeleteGraphics(graphics);
            }
            GdipDisposeImage(present_bmp as *mut GpImage);
            GdipDisposeImage(scene_bmp as *mut GpImage);
        }
        let alpha = (255.0 * ease).round().clamp(0.0, 255.0) as u8;
        self.update_layered_from(true, alpha);
    }

    fn present_panel(&mut self) {
        let Some(p) = self.panel.as_ref() else { return; };
        if p.closing || p.hwnd.is_null() { return; }
        let show_t = if p.anim_kind == AnimKind::Show { Some(p.anim_t) } else { None };
        self.render_scene();
        if let Some(t) = show_t {
            self.present_open_frame(t);
        } else {
            self.update_layered_from(false, 255);
        }
    }

    fn compute_panel_position(layout: &Layout, scale: f32) -> (i32, i32) {
        unsafe {
            let mut work: RECT = zeroed();
            SystemParametersInfoW(0x0030, 0, &mut work as *mut RECT as *mut c_void, 0);
            let mut left = work.right as f32 / scale - WINDOW_WIDTH - 10.0;
            let mut top = work.bottom as f32 / scale - layout.window_height - 10.0;

            let shell_class = wide("Shell_TrayWnd");
            let shell = FindWindowW(shell_class.as_ptr(), null());
            if !shell.is_null() {
                let tray_class = wide("TrayNotifyWnd");
                let tray = FindWindowExW(shell, null_mut(), tray_class.as_ptr(), null());
                if !tray.is_null() {
                    let mut rect: RECT = zeroed();
                    if GetWindowRect(tray, &mut rect) != 0 {
                        let screen_h = GetSystemMetrics(1);
                        let screen_w = GetSystemMetrics(0);
                        let dpi = GetDpiForWindow(tray);
                        let tray_scale = if dpi >= 96 { dpi as f32 / 96.0 } else { 1.0 };
                        let mut visible_top = rect.top;
                        if rect.bottom > screen_h {
                            visible_top = rect.top - (rect.bottom - screen_h);
                        }
                        if rect.top as f32 > screen_h as f32 * 0.5 {
                            let left_dip = (rect.right - 6) as f32 / tray_scale - WINDOW_WIDTH;
                            let top_dip = (visible_top + 12) as f32 / tray_scale - layout.window_height;
                            let max_left = (screen_w as f32 / tray_scale - WINDOW_WIDTH - 2.0).max(6.0);
                            let max_top = (screen_h as f32 / tray_scale - layout.window_height - 2.0).max(6.0);
                            left = left_dip.clamp(6.0, max_left);
                            top = top_dip.clamp(6.0, max_top);
                        }
                    }
                }
            }
            ((left * scale).round() as i32, (top * scale).round() as i32)
        }
    }

    fn show_panel(&mut self) {
        if self.shutting_down { return; }
        if self.panel.is_some() {
            if self.panel.as_ref().map(|p| p.is_shown).unwrap_or(false) {
                force_foreground(self.panel.as_ref().unwrap().hwnd);
                return;
            }
            self.finalize_close_panel();
        }
        let started = Instant::now();
        let state = self.build_state();
        let lang = state.language.clone();
        let layout = Layout::build(&mut self.gfx, &state, &lang);
        if let Err(err) = self.gfx.ensure_images() {
            log_line(&format!("panel image error: {err}"));
            return;
        }
        let dpi = unsafe { GetDpiForSystem() };
        let scale = if dpi >= 96 { dpi as f32 / 96.0 } else { 1.0 };
        let w_phys = (WINDOW_WIDTH * scale).round().max(1.0) as i32;
        let h_phys = (layout.window_height * scale).round().max(1.0) as i32;
        let (x_phys, y_phys) = Self::compute_panel_position(&layout, scale);
        let surface = match Surface::new(w_phys, h_phys) {
            Some(s) => s,
            None => {
                log_line("panel surface creation failed");
                self.gfx.unload_images();
                return;
            }
        };
        let mut view = PanelView::new(state);
        let mut focused = UiElement::Slider;
        for (i, minutes) in PRESET_MINUTES.iter().enumerate() {
            if *minutes == view.state.display_minutes {
                focused = UiElement::Preset(i);
                break;
            }
        }
        view.focused = focused;
        let hwnd = unsafe {
            let hinst = GetModuleHandleW(null());
            let class = wide(PANEL_CLASS);
            let title = wide(APP_NAME);
            let ex_style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
            let hwnd = CreateWindowExW(ex_style, class.as_ptr(), title.as_ptr(), WS_POPUP, x_phys, y_phys, w_phys, h_phys, null_mut(), null_mut(), hinst, null());
            if hwnd.is_null() { return; }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA_INDEX, self as *mut Host as isize);
            hwnd
        };
        let now = Instant::now();
        self.panel = Some(Panel {
            hwnd,
            scale,
            surface: Some(surface),
            present_surface: None,
            layout,
            view,
            dragging_slider: false,
            closing: false,
            is_shown: true,
            opened_at: now,
            tracking_mouse: false,
            saved_at: None,
            saved_hold_ms: 0,
            anim_kind: AnimKind::Show,
            anim_started: now,
            anim_t: 0.0,
        });
        self.present_panel();
        unsafe {
            ShowWindow(hwnd, 5); // SW_SHOW
            force_foreground(hwnd);
            SetTimer(hwnd, TIMER_PANEL_ANIM, 15, None);
        }
        self.last_shown = Some(Instant::now());
        log_line(&format!("panel opened in {} ms", started.elapsed().as_millis()));
    }

    fn flush_pending_slider(&mut self) {
        if let Some(value) = self.pending_slider.take() {
            unsafe { KillTimer(self.hwnd, TIMER_PENDING_APPLY) };
            self.apply_display(value);
        }
    }

    fn begin_close_panel(&mut self, animate: bool) {
        if self.panel.as_ref().map(|p| p.closing).unwrap_or(true) {
            return;
        }
        self.flush_pending_slider();
        if self.panel.is_none() {
            return;
        }
        if !animate {
            self.finalize_close_panel();
            return;
        }
        let now = Instant::now();
        if let Some(p) = self.panel.as_mut() {
            p.view.popup_open = false;
            p.is_shown = false;
            p.closing = true;
            p.saved_at = None;
            p.saved_hold_ms = 0;
            p.view.saved_opacity = 0.0;
            p.anim_kind = AnimKind::Hide;
            p.anim_started = now;
            p.anim_t = 0.0;
            unsafe {
                KillTimer(p.hwnd, TIMER_PANEL_SAVED);
                SetTimer(p.hwnd, TIMER_PANEL_ANIM, 15, None);
            }
        }
        self.update_layered_from(false, 255);
    }

    fn finalize_close_panel(&mut self) {
        let Some(mut panel) = self.panel.take() else { return; };
        panel.closing = true;
        unsafe {
            KillTimer(panel.hwnd, TIMER_PANEL_SAVED);
            KillTimer(panel.hwnd, TIMER_PANEL_ANIM);
            if !panel.hwnd.is_null() {
                DestroyWindow(panel.hwnd);
            }
        }
        panel.present_surface = None;
        panel.surface = None;
        panel.view.saved_opacity = 0.0;
        self.pending_slider = None;
        self.gfx.unload_images();
        self.last_deactivated = Some(Instant::now());
        trim_working_set();
        log_line("panel closed");
    }

    fn on_panel_anim_tick(&mut self) {
        let Some(p) = self.panel.as_ref() else { return; };
        let kind = p.anim_kind;
        let hwnd = p.hwnd;
        let elapsed = p.anim_started.elapsed().as_secs_f32() * 1000.0;
        match kind {
            AnimKind::Show => {
                let t = (elapsed / SHOW_DURATION_MS).clamp(0.0, 1.0);
                if let Some(p) = self.panel.as_mut() {
                    p.anim_t = t;
                }
                if t >= 1.0 {
                    if let Some(p) = self.panel.as_mut() {
                        p.anim_kind = AnimKind::None;
                        p.anim_t = 1.0;
                        p.present_surface = None;
                    }
                    unsafe { KillTimer(hwnd, TIMER_PANEL_ANIM) };
                    self.update_layered_from(false, 255);
                } else {
                    self.present_open_frame(t);
                }
            }
            AnimKind::Hide => {
                let t = (elapsed / HIDE_DURATION_MS).clamp(0.0, 1.0);
                let ease = t * t * t;
                let alpha = (255.0 * (1.0 - ease)).round().clamp(0.0, 255.0) as u8;
                if t >= 1.0 {
                    unsafe { KillTimer(hwnd, TIMER_PANEL_ANIM) };
                    self.finalize_close_panel();
                } else {
                    self.update_layered_from(false, alpha);
                }
            }
            AnimKind::None => {
                unsafe { KillTimer(hwnd, TIMER_PANEL_ANIM) };
            }
        }
    }

    fn on_tray_click(&mut self) {
        if self.shutting_down { return; }
        if self.panel.as_ref().map(|p| p.is_shown).unwrap_or(false) {
            self.begin_close_panel(true);
            return;
        }
        if let Some(t) = self.last_deactivated {
            if t.elapsed() < Duration::from_millis(260) { return; }
        }
        if let Some(t) = self.last_shown {
            if t.elapsed() < Duration::from_millis(180) { return; }
        }
        self.show_panel();
    }

    fn show_tray_menu(&mut self, hwnd: HWND) {
        if self.shutting_down { return; }
        let lang = self.acc_lang();
        let awake_index = if matches!(self.awake_until, Some(until) if until > Instant::now()) && self.keep_awake.is_some() {
            AWAKE_MINUTES.iter().position(|m| *m == self.awake_minutes).unwrap_or(0)
        } else {
            0
        };
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() { return; }
            append_menu(menu, MF_STRING, MENU_OPEN, tr(&lang, "TrayOpen"));
            append_menu(menu, MF_SEPARATOR, 0, "");
            for (i, key) in AWAKE_KEYS.iter().enumerate() {
                let flags = MF_STRING | if i == awake_index { MF_CHECKED } else { 0 };
                append_menu(menu, flags, MENU_AWAKE_BASE + i, tr(&lang, key));
            }
            append_menu(menu, MF_SEPARATOR, 0, "");
            let sched_menu = CreatePopupMenu();
            if !sched_menu.is_null() {
                let off_flags = MF_STRING | if self.settings.schedule_hour < 0 { MF_CHECKED } else { 0 };
                append_menu(sched_menu, off_flags, MENU_SCHED_OFF, tr(&lang, "AutoOffOff"));
                append_menu(sched_menu, MF_SEPARATOR, 0, "");
                for (i, (h, m)) in SCHEDULE_TIMES.iter().enumerate() {
                    let flags = MF_STRING | if self.settings.schedule_hour == *h && self.settings.schedule_minute == *m { MF_CHECKED } else { 0 };
                    let time = format!("{h:02}:{m:02}");
                    append_menu(sched_menu, flags, MENU_SCHED_BASE + i, &time);
                }
                let sched_label = wide(tr(&lang, "AutoOffMenu"));
                AppendMenuW(menu, MF_POPUP, sched_menu as usize, sched_label.as_ptr());
            }
            let hotkey_flags = MF_STRING | if self.hotkeys_registered { MF_CHECKED } else { 0 };
            append_menu(menu, hotkey_flags, MENU_HOTKEYS, tr(&lang, "HotkeysToggle"));
            append_menu(menu, MF_STRING, MENU_TURN_OFF, tr(&lang, "TurnOffNow"));
            append_menu(menu, MF_STRING, MENU_RESET, tr(&lang, "ResetDefaults"));
            append_menu(menu, MF_SEPARATOR, 0, "");
            append_menu(menu, MF_STRING, MENU_QUIT, tr(&lang, "Quit"));
            let mut pt: POINT = zeroed();
            GetCursorPos(&mut pt);
            force_foreground(hwnd);
            let cmd = TrackPopupMenuEx(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
                pt.x,
                pt.y,
                hwnd,
                null(),
            ) as usize;
            DestroyMenu(menu);
            PostMessageW(hwnd, 0, 0, 0);
            match cmd {
                MENU_OPEN => self.show_panel(),
                MENU_HOTKEYS => {
                    let enable = !self.hotkeys_registered;
                    self.set_hotkeys_enabled(enable);
                }
                MENU_SCHED_OFF => self.set_schedule(-1, 0),
                c if (MENU_SCHED_BASE..MENU_SCHED_BASE + SCHEDULE_TIMES.len()).contains(&c) => {
                    let (h, m) = SCHEDULE_TIMES[c - MENU_SCHED_BASE];
                    self.set_schedule(h, m);
                }
                MENU_TURN_OFF => {
                    let _ = power::turn_off_display_now();
                }
                MENU_RESET => self.reset_defaults(),
                MENU_QUIT => self.request_quit(),
                c if (MENU_AWAKE_BASE..MENU_AWAKE_BASE + AWAKE_MINUTES.len()).contains(&c) => {
                    let minutes = AWAKE_MINUTES[c - MENU_AWAKE_BASE];
                    self.set_keep_awake(minutes);
                }
                _ => {}
            }
        }
    }

    fn try_register_hotkeys(&mut self) -> bool {
        if self.hotkeys_registered {
            return true;
        }
        if self.hwnd.is_null() {
            return false;
        }
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        let off_ok = unsafe { RegisterHotKey(self.hwnd, HOTKEY_TURN_OFF, mods, HOTKEY_TURN_OFF_VK) } != 0;
        if !off_ok {
            log_line("global hotkey Ctrl+Alt+O is already in use");
            return false;
        }
        let awake_ok = unsafe { RegisterHotKey(self.hwnd, HOTKEY_KEEP_AWAKE, mods, HOTKEY_KEEP_AWAKE_VK) } != 0;
        if !awake_ok {
            unsafe { UnregisterHotKey(self.hwnd, HOTKEY_TURN_OFF) };
            log_line("global hotkey Ctrl+Alt+K is already in use");
            return false;
        }
        self.hotkeys_registered = true;
        log_line("global hotkeys enabled: Ctrl+Alt+O turn off screen, Ctrl+Alt+K toggle keep awake");
        true
    }

    fn unregister_hotkeys(&mut self) {
        if !self.hotkeys_registered {
            return;
        }
        if !self.hwnd.is_null() {
            unsafe {
                UnregisterHotKey(self.hwnd, HOTKEY_TURN_OFF);
                UnregisterHotKey(self.hwnd, HOTKEY_KEEP_AWAKE);
            }
        }
        self.hotkeys_registered = false;
    }

    fn set_hotkeys_enabled(&mut self, enabled: bool) {
        if enabled {
            if self.try_register_hotkeys() {
                self.settings.hotkeys_enabled = true;
            } else {
                self.unregister_hotkeys();
                self.settings.hotkeys_enabled = false;
            }
        } else {
            self.unregister_hotkeys();
            self.settings.hotkeys_enabled = false;
        }
        self.settings.save();
    }

    fn apply_hotkeys_setting(&mut self) {
        if self.settings.hotkeys_enabled && !self.try_register_hotkeys() {
            self.settings.hotkeys_enabled = false;
            self.settings.save();
        }
    }

    fn on_hotkey(&mut self, id: i32) {
        match id {
            HOTKEY_TURN_OFF => {
                if !power::turn_off_display_now() {
                    log_line("global hotkey TurnOffNow request was not delivered");
                }
            }
            HOTKEY_KEEP_AWAKE => {
                let active = self.keep_awake.is_some() && self.awake_until.map(|u| u > Instant::now()).unwrap_or(false);
                let next = if active { 0 } else { HOTKEY_AWAKE_MINUTES };
                self.set_keep_awake(next);
                log_line(&format!("global hotkey toggled keep awake ({next} min)"));
            }
            _ => {}
        }
    }

    fn local_secs_now() -> u32 {
        let mut st: SYSTEMTIME = unsafe { zeroed() };
        unsafe { GetLocalTime(&mut st) };
        st.wHour as u32 * 3600 + st.wMinute as u32 * 60 + st.wSecond as u32
    }

    fn arm_schedule_timer(&mut self) {
        if self.hwnd.is_null() {
            return;
        }
        unsafe { KillTimer(self.hwnd, TIMER_SCHEDULE) };
        let Some(target_secs) = schedule_target_secs(self.settings.schedule_hour, self.settings.schedule_minute) else {
            self.schedule_due_secs = None;
            return;
        };
        self.schedule_due_secs = Some(target_secs);
        let wait = schedule_delay_ms(Self::local_secs_now(), target_secs);
        unsafe { SetTimer(self.hwnd, TIMER_SCHEDULE, wait, None) };
        log_line(&format!("auto screen off scheduled for {:02}:{:02} ({} ms)", self.settings.schedule_hour, self.settings.schedule_minute, wait));
    }

    fn set_schedule(&mut self, hour: i32, minute: i32) {
        self.settings.schedule_hour = if (0..=23).contains(&hour) { hour } else { -1 };
        self.settings.schedule_minute = if self.settings.schedule_hour >= 0 { minute.clamp(0, 59) } else { 0 };
        self.settings.save();
        log_line(&format!("auto screen off setting changed: hour={} minute={}", self.settings.schedule_hour, self.settings.schedule_minute));
        self.arm_schedule_timer();
    }

    fn on_schedule_timer(&mut self) {
        let Some(target) = self.schedule_due_secs.take() else { return };
        let now = Self::local_secs_now();
        if schedule_due_on_time(now, target, 180) {
            if power::turn_off_display_now() {
                log_line("scheduled screen off request delivered");
            } else {
                log_line("scheduled screen off request was not delivered");
            }
        } else {
            log_line(&format!("scheduled screen off skipped at now={now} target={target}"));
        }
        self.arm_schedule_timer();
    }

    fn reset_defaults(&mut self) {
        let mut had_error = false;
        self.settings.schedule_hour = -1;
        self.settings.schedule_minute = 0;
        self.arm_schedule_timer();
        if power::try_set_monitor_timeout_ac(10).is_ok() {
            self.settings.last_custom_minutes = 10;
        } else {
            had_error = true;
        }
        if power::try_set_sleep_timeout_ac(15).is_ok() {
            self.settings.sleep_minutes = 15;
        } else {
            had_error = true;
        }
        self.settings.save();
        if self.keep_awake.is_some() || self.awake_until.is_some() {
            self.set_keep_awake(0);
        }
        let has_lid = self.force_lid || power::has_laptop_lid();
        if has_lid {
            let (ac, dc) = power::get_lid_close_actions();
            if matches!((ac, dc), (Some(0), Some(0))) || self.settings.lid_prevented {
                if !self.restore_lid_action("reset defaults") {
                    had_error = true;
                }
            }
        }
        log_line(&format!("defaults restored failed={had_error}"));
        self.sync_panel_state();
        self.update_tray_tip();
        let lang = self.acc_lang();
        let text = tr(&lang, if had_error { "CouldNotUpdate" } else { "SavedOk" }).to_string();
        self.flash_saved(text, if had_error { COLOR_ERROR } else { COLOR_GOOD }, 2400);
        if self.panel.is_some() {
            self.present_panel();
        }
    }

    /// Re-read Windows timeouts and lid state and repaint the open panel only if something changed.
    fn sync_from_os_if_changed(&mut self) {
        let Some(p) = self.panel.as_ref() else { return; };
        if p.closing || p.dragging_slider { return; }
        let old = (
            p.view.state.display_minutes,
            p.view.state.sleep_minutes,
            p.view.state.has_lid,
            p.view.state.lid_keep_running,
            p.view.state.start_with_windows,
        );
        let state = self.build_state();
        let new = (
            state.display_minutes,
            state.sleep_minutes,
            state.has_lid,
            state.lid_keep_running,
            state.start_with_windows,
        );
        if old == new {
            return;
        }
        if let Some(p) = self.panel.as_mut() {
            p.view.state = state;
        }
        self.rebuild_layout();
        self.update_tray_tip();
        self.present_panel();
    }

    fn tray_message(&mut self, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if self.taskbar_created_msg != 0 && msg == self.taskbar_created_msg {
            if !self.tray_added {
                self.add_tray_icon();
            }
            return 0;
        }
        match msg {
            WM_APP_TRAY => {
                let event = (lparam as u32) & 0xFFFF;
                match event {
                    WM_LBUTTONUP | 0x0203 | 0x0400 => self.on_tray_click(),
                    WM_RBUTTONUP | 0x007B | 0x0401 => self.show_tray_menu(hwnd),
                    _ => {}
                }
                0
            }
            WM_HOTKEY => {
                self.on_hotkey(wparam as i32);
                0
            }
            WM_SETTINGCHANGE | WM_POWERBROADCAST => {
                self.update_tray_tip();
                self.sync_from_os_if_changed();
                0
            }
            WM_APP_SHOW => {
                if self.shutting_down { return 0; }
                if let Some(p) = self.panel.as_ref() {
                    if p.is_shown {
                        force_foreground(p.hwnd);
                        return 0;
                    }
                }
                self.show_panel();
                0
            }
            WM_TIMER => {
                if wparam == TIMER_AWAKE {
                    self.on_awake_tick();
                } else if wparam == TIMER_SCREEN_OFF {
                    unsafe { KillTimer(self.hwnd, TIMER_SCREEN_OFF) };
                    if !power::turn_off_display_now() {
                        log_line("TurnOffNow request was not delivered");
                    }
                } else if wparam == TIMER_STARTUP_TRIM {
                    unsafe { KillTimer(self.hwnd, TIMER_STARTUP_TRIM) };
                    if self.panel.is_none() {
                        trim_working_set();
                    }
                } else if wparam == TIMER_TRAY_PROMOTE {
                    self.on_promote_timer();
                } else if wparam == TIMER_PENDING_APPLY {
                    unsafe { KillTimer(self.hwnd, TIMER_PENDING_APPLY) };
                    if let Some(value) = self.pending_slider.take() {
                        self.apply_display(value);
                    }
                } else if wparam == TIMER_SCHEDULE {
                    self.on_schedule_timer();
                }
                0
            }
            WM_CLOSE => {
                self.request_quit();
                0
            }
            WM_DESTROY => {
                self.on_destroyed();
                unsafe { PostQuitMessage(0) };
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    fn on_awake_tick(&mut self) {
        let expired = self.refresh_awake_expiry();
        if expired {
            if let Some(p) = self.panel.as_mut() {
                p.view.state.awake_active = false;
                p.view.state.awake_minutes = 0;
                p.view.state.awake_minutes_left = 0;
            }
            let lang = normalize_language(&self.settings.language);
            let text = tr(&lang, "KeepAwakeEnded").to_string();
            self.flash_saved(text, COLOR_INFO, 2600);
            self.update_tray_tip();
            return;
        }
        let left = self.awake_minutes_left();
        let mut need_present = false;
        if let Some(p) = self.panel.as_mut() {
            if p.view.state.awake_active && p.view.state.awake_minutes_left != left {
                p.view.state.awake_minutes_left = left;
                need_present = true;
            }
        }
        if need_present {
            self.present_panel();
        }
        self.update_tray_tip();
    }

    fn request_quit(&mut self) {
        if self.shutting_down { return; }
        self.shutting_down = true;
        log_line("exit requested");
        self.unregister_hotkeys();
        // Lid keep-running is only meant to last while the tray app is running.
        self.restore_lid_action("exit");
        unsafe {
            KillTimer(self.hwnd, TIMER_AWAKE);
            KillTimer(self.hwnd, TIMER_SCREEN_OFF);
            KillTimer(self.hwnd, TIMER_STARTUP_TRIM);
            KillTimer(self.hwnd, TIMER_TRAY_PROMOTE);
            KillTimer(self.hwnd, TIMER_PENDING_APPLY);
            KillTimer(self.hwnd, TIMER_SCHEDULE);
        }
        self.pending_slider = None;
        if self.panel.is_some() {
            self.finalize_close_panel();
        }
        self.keep_awake = None;
        self.awake_until = None;
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }

    fn on_destroyed(&mut self) {
        self.unregister_hotkeys();
        self.remove_tray_icon();
        if self.panel.is_some() {
            self.finalize_close_panel();
        }
        self.keep_awake = None;
        if !self.tray_icon.is_null() {
            unsafe { windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(self.tray_icon) };
            self.tray_icon = null_mut();
        }
    }

    fn flash_saved(&mut self, text: String, color: u32, hold_ms: u64) {
        let Some(p) = self.panel.as_mut() else { return; };
        p.view.saved_text = text;
        p.view.saved_color = color;
        p.view.saved_opacity = 1.0;
        p.saved_at = Some(Instant::now());
        p.saved_hold_ms = hold_ms;
        let hwnd = p.hwnd;
        unsafe { SetTimer(hwnd, TIMER_PANEL_SAVED, 50, None) };
        self.present_panel();
    }

    fn on_saved_timer(&mut self) {
        let Some(p) = self.panel.as_mut() else { return; };
        let Some(saved_at) = p.saved_at else {
            unsafe { KillTimer(p.hwnd, TIMER_PANEL_SAVED) };
            return;
        };
        let elapsed = saved_at.elapsed().as_millis() as u64;
        let hold = p.saved_hold_ms;
        let opacity = if elapsed < hold {
            1.0
        } else {
            1.0 - ((elapsed - hold) as f32 / 320.0).clamp(0.0, 1.0)
        };
        let done = opacity <= 0.0;
        if done {
            p.view.saved_opacity = 0.0;
            p.view.saved_text.clear();
            p.saved_at = None;
            unsafe { KillTimer(p.hwnd, TIMER_PANEL_SAVED) };
        } else {
            p.view.saved_opacity = opacity;
        }
        self.present_panel();
    }

    fn sync_panel_state(&mut self) {
        let state = self.build_state();
        if let Some(p) = self.panel.as_mut() {
            p.view.state = state;
        }
        self.rebuild_layout();
    }

    fn update_display_view(&mut self, minutes: i32) {
        let state = self.build_state();
        let last_custom = self.settings.last_custom_minutes;
        if let Some(p) = self.panel.as_mut() {
            p.view.state = state;
            p.view.selected_chip_minutes = minutes;
            if minutes > 0 {
                let smax = 180.max(minutes.min(MAX_TIMEOUT_MINUTES));
                p.view.slider_max = smax;
                p.view.slider_value = minutes.clamp(1, smax);
            } else {
                p.view.slider_max = 180;
                p.view.slider_value = last_custom.clamp(1, 180);
            }
        }
        self.rebuild_layout();
    }

    fn apply_display(&mut self, minutes: i32) {
        let lang = normalize_language(&self.settings.language);
        let current_os = power::get_monitor_timeout_ac_minutes();
        if current_os == minutes {
            self.update_display_view(minutes);
            self.update_tray_tip();
            let text = tr(&lang, "AlreadySet").to_string();
            self.flash_saved(text, COLOR_GOOD, 1600);
            return;
        }
        match power::try_set_monitor_timeout_ac(minutes) {
            Ok(()) => {
                if minutes > 0 {
                    self.settings.last_custom_minutes = minutes.clamp(1, MAX_TIMEOUT_MINUTES);
                    self.settings.save();
                }
                log_line(&format!("display timeout set to {}", if minutes == 0 { "never".to_string() } else { format!("{minutes} min") }));
                self.update_display_view(minutes);
                self.update_tray_tip();
                let text = tr(&lang, "SavedOk").to_string();
                self.flash_saved(text, COLOR_GOOD, 1600);
            }
            Err(err) => {
                log_line(&format!("set timeout {minutes} failed: {err}"));
                self.sync_panel_state();
                self.update_tray_tip();
                let text = tr(&lang, "CouldNotUpdate").to_string();
                self.flash_saved(text, COLOR_ERROR, 4500);
            }
        }
    }

    fn nudge_display(&mut self, delta: i32) {
        let Some(p) = self.panel.as_ref() else { return; };
        let current = p.view.slider_value;
        let next = (current + delta).clamp(1, p.view.slider_max);
        if next == current { return; }
        if let Some(p) = self.panel.as_mut() {
            p.view.slider_value = next;
            p.view.selected_chip_minutes = next;
            p.view.state.display_minutes = next;
        }
        self.present_panel();
        self.apply_display(next);
    }

    fn apply_sleep(&mut self, minutes: i32) {
        let lang = normalize_language(&self.settings.language);
        let current = self.panel.as_ref().map(|p| p.view.state.sleep_minutes).unwrap_or(0);
        if current == minutes {
            self.sync_panel_state();
            self.update_tray_tip();
            let text = tr(&lang, "AlreadySet").to_string();
            self.flash_saved(text, COLOR_GOOD, 1600);
            return;
        }
        match power::try_set_sleep_timeout_ac(minutes) {
            Ok(()) => {
                if minutes > 0 {
                    self.settings.sleep_minutes = minutes.clamp(5, MAX_TIMEOUT_MINUTES);
                    self.settings.save();
                }
                log_line(&format!("sleep timeout set to {}", if minutes == 0 { "never".to_string() } else { format!("{minutes} min") }));
                self.sync_panel_state();
                self.update_tray_tip();
                let text = tr(&lang, "SavedOk").to_string();
                self.flash_saved(text, COLOR_GOOD, 1600);
            }
            Err(err) => {
                log_line(&format!("set sleep {minutes} failed: {err}"));
                self.sync_panel_state();
                self.update_tray_tip();
                let text = tr(&lang, "CouldNotUpdate").to_string();
                self.flash_saved(text, COLOR_ERROR, 4500);
            }
        }
    }

    fn nudge_sleep(&mut self, direction: i32) {
        const SLEEP_PRESETS: [i32; 11] = [5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240];
        let Some(p) = self.panel.as_ref() else { return; };
        let current = p.view.state.sleep_minutes;
        if current <= 0 { return; }
        let mut next = 0;
        if direction > 0 {
            for preset in SLEEP_PRESETS {
                if preset > current { next = preset; break; }
            }
        } else {
            for preset in SLEEP_PRESETS.iter().rev() {
                if *preset < current { next = *preset; break; }
            }
        }
        if next > 0 {
            self.apply_sleep(next);
        }
    }

    fn apply_lid(&mut self, keep_running: bool) {
        let lang = normalize_language(&self.settings.language);
        let has_lid = self.panel.as_ref().map(|p| p.view.state.has_lid).unwrap_or(false);
        if !has_lid {
            self.sync_panel_state();
            let text = tr(&lang, "CouldNotUpdate").to_string();
            self.flash_saved(text, COLOR_ERROR, 4500);
            return;
        }
        let (target_ac, target_dc) = if keep_running {
            let (ac, dc) = power::get_lid_close_actions();
            if let Some(v) = ac {
                if v != 0 { self.settings.lid_previous_ac = v.clamp(1, 4); }
            }
            if let Some(v) = dc {
                if v != 0 { self.settings.lid_previous_dc = v.clamp(1, 4); }
            }
            // Journal the previous values and pending state BEFORE touching Windows,
            // so a crash between powercfg calls can be recovered on the next launch.
            self.settings.lid_prevented = true;
            self.settings.save();
            (0, 0)
        } else {
            let (ac, dc) = power::get_lid_close_actions();
            if !matches!((ac, dc), (Some(0), Some(0))) {
                // The user already changed the lid action outside the app.
                self.settings.lid_prevented = false;
                self.settings.save();
                self.sync_panel_state();
                let text = tr(&lang, "SavedOk").to_string();
                self.flash_saved(text, COLOR_GOOD, 2000);
                return;
            }
            (self.settings.lid_previous_ac.clamp(1, 4), self.settings.lid_previous_dc.clamp(1, 4))
        };
        match power::try_set_lid_close_actions(target_ac, target_dc) {
            Ok(()) => {
                self.settings.lid_prevented = keep_running;
                self.settings.save();
                log_line(&format!("lid close action set to {}", if keep_running { "keep running" } else { "sleep as usual" }));
                self.sync_panel_state();
                self.update_tray_tip();
                let text = tr(&lang, "SavedOk").to_string();
                self.flash_saved(text, COLOR_GOOD, 2000);
            }
            Err(err) => {
                log_line(&format!("set lid action failed: {err}"));
                let (ac, dc) = power::get_lid_close_actions();
                self.settings.lid_prevented = matches!((ac, dc), (Some(0), Some(0)));
                self.settings.save();
                self.sync_panel_state();
                let text = tr(&lang, "CouldNotUpdate").to_string();
                self.flash_saved(text, COLOR_ERROR, 4500);
            }
        }
    }

    fn set_keep_awake(&mut self, minutes: i32) {
        let lang = normalize_language(&self.settings.language);
        if minutes <= 0 {
            self.keep_awake = None;
            self.awake_until = None;
            self.awake_minutes = 0;
            log_line("keep awake disabled");
            unsafe { KillTimer(self.hwnd, TIMER_AWAKE) };
            if let Some(p) = self.panel.as_mut() {
                p.view.state.awake_active = false;
                p.view.state.awake_minutes = 0;
                p.view.state.awake_minutes_left = 0;
            }
            self.update_tray_tip();
            self.present_panel();
            return;
        }
        self.keep_awake = None;
        match KeepAwakeRequest::acquire() {
            Some(request) => {
                self.keep_awake = Some(request);
                self.awake_minutes = minutes;
                self.awake_until = Some(Instant::now() + Duration::from_secs(minutes as u64 * 60));
                unsafe { SetTimer(self.hwnd, TIMER_AWAKE, 1000, None) };
                log_line(&format!("keep awake set for {minutes} min"));
                let left = self.awake_minutes_left();
                if let Some(p) = self.panel.as_mut() {
                    p.view.state.awake_active = true;
                    p.view.state.awake_minutes = minutes;
                    p.view.state.awake_minutes_left = left;
                }
                self.update_tray_tip();
                let text = tr(&lang, "SavedOk").to_string();
                self.flash_saved(text, COLOR_GOOD, 1600);
            }
            None => {
                log_line("keep awake request failed");
                self.sync_panel_state();
                let text = tr(&lang, "KeepAwakeError").to_string();
                self.flash_saved(text, COLOR_ERROR, 4500);
            }
        }
    }

    fn toggle_startup(&mut self) {
        let lang = normalize_language(&self.settings.language);
        let enabled = !self.settings.start_with_windows;
        match power::apply_startup(enabled) {
            Ok(()) => {
                self.settings.start_with_windows = enabled;
                self.settings.save();
                log_line(&format!("start with Windows {}", if enabled { "enabled" } else { "disabled" }));
                self.sync_panel_state();
                self.present_panel();
            }
            Err(err) => {
                log_line(&format!("startup registry update failed: {err}"));
                self.sync_panel_state();
                let text = tr(&lang, "CouldNotUpdate").to_string();
                self.flash_saved(text, COLOR_ERROR, 4500);
            }
        }
    }

    fn current_language_index(&self) -> usize {
        let lang = self.panel.as_ref()
            .map(|p| normalize_language(&p.view.state.language))
            .unwrap_or_else(|| normalize_language(&self.settings.language));
        LANGUAGES.iter().position(|o| o.code == lang).unwrap_or(0)
    }

    fn close_popup(&mut self) {
        if let Some(p) = self.panel.as_mut() {
            p.view.popup_open = false;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
            p.view.focused = UiElement::LanguageButton;
        }
        set_cursor(false);
        self.present_panel();
    }

    fn toggle_popup(&mut self) {
        let open = self.panel.as_ref().map(|p| p.view.popup_open).unwrap_or(false);
        if open {
            self.close_popup();
            return;
        }
        let current = self.current_language_index();
        if let Some(p) = self.panel.as_mut() {
            p.view.popup_open = true;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
            p.view.focused = UiElement::LanguageItem(current);
        }
        set_cursor(false);
        self.present_panel();
        self.notify_acc_focus();
    }

    fn notify_acc_focus(&self) {
        if let Some(p) = self.panel.as_ref() {
            let focused = if p.view.focused == UiElement::None { None } else { Some(p.view.focused) };
            access::notify_focus(p.hwnd, self, focused);
        }
    }

    fn get_tab_order(&self) -> Vec<UiElement> {
        let Some(p) = self.panel.as_ref() else { return Vec::new(); };
        let mut order = vec![UiElement::LanguageButton, UiElement::CloseButton];
        let mut preset_index = 0usize;
        for (i, minutes) in PRESET_MINUTES.iter().enumerate() {
            if *minutes == p.view.selected_chip_minutes {
                preset_index = i;
                break;
            }
        }
        order.push(UiElement::Preset(preset_index));
        order.push(UiElement::DecreaseDisplay);
        order.push(UiElement::Slider);
        order.push(UiElement::IncreaseDisplay);
        order.push(UiElement::SleepToggle);
        if p.view.state.sleep_minutes > 0 {
            order.push(UiElement::SleepDecrease);
            order.push(UiElement::SleepIncrease);
        }
        if p.view.state.has_lid {
            order.push(if p.view.state.lid_keep_running { UiElement::LidKeepRunning } else { UiElement::LidSleep });
        }
        let awake_index = if p.view.state.awake_active {
            AWAKE_MINUTES.iter().position(|m| *m == p.view.state.awake_minutes).unwrap_or(0)
        } else {
            0
        };
        order.push(UiElement::Awake(awake_index));
        order.push(UiElement::TurnOffNow);
        order.push(UiElement::StartupToggle);
        order.push(UiElement::ResetDefaults);
        order.push(UiElement::Quit);
        order
    }

    fn focus_next(&mut self, backwards: bool) {
        let Some(p) = self.panel.as_ref() else { return; };
        let order = self.get_tab_order();
        if order.is_empty() { return; }
        let len = order.len() as i32;
        let current = order.iter().position(|e| *e == p.view.focused);
        let mut index = match current {
            Some(i) => i as i32,
            None => if backwards { 0 } else { -1 },
        };
        index = if backwards { (index - 1 + len) % len } else { (index + 1) % len };
        let next = order[index as usize];
        if let Some(p) = self.panel.as_mut() {
            p.view.focused = next;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
        }
        set_cursor(false);
        self.present_panel();
        self.notify_acc_focus();
    }

    fn is_focusable(&self, element: UiElement) -> bool {
        let Some(p) = self.panel.as_ref() else { return false; };
        if !element.is_interactive() { return false; }
        match element {
            UiElement::SleepDecrease | UiElement::SleepIncrease => p.view.state.sleep_minutes > 0,
            UiElement::LidKeepRunning | UiElement::LidSleep => p.view.state.has_lid,
            UiElement::LanguageItem(_) => p.view.popup_open,
            _ => true,
        }
    }

    fn apply_language(&mut self, index: usize) {
        let Some(option) = LANGUAGES.get(index) else { return; };
        let target = normalize_language(option.code);
        let current = self.panel.as_ref()
            .map(|p| normalize_language(&p.view.state.language))
            .unwrap_or_else(|| normalize_language(&self.settings.language));
        if let Some(p) = self.panel.as_mut() {
            p.view.popup_open = false;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
            p.view.focused = UiElement::LanguageButton;
        }
        if target == current {
            self.present_panel();
            return;
        }
        self.settings.language = target.clone();
        self.settings.save();
        log_line(&format!("language set to {}", target));
        let state = self.build_state();
        if let Some(p) = self.panel.as_mut() {
            p.view.state = state;
            p.view.popup_open = false;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
            p.view.focused = UiElement::LanguageButton;
        }
        self.rebuild_layout();
        self.update_tray_tip();
        self.present_panel();
        self.notify_acc_focus();
    }

    fn schedule_slider_key_value(&mut self, value: i32) {
        let Some(p) = self.panel.as_mut() else { return; };
        let max = p.view.slider_max;
        let value = value.clamp(1, max);
        if value == p.view.slider_value { return; }
        p.view.slider_value = value;
        p.view.selected_chip_minutes = value;
        p.view.state.display_minutes = value;
        p.view.focused = UiElement::Slider;
        self.pending_slider = Some(value);
        unsafe { SetTimer(self.hwnd, TIMER_PENDING_APPLY, 220, None) };
        self.present_panel();
    }

    fn handle_popup_key(&mut self, key: usize) -> bool {
        let Some(p) = self.panel.as_ref() else { return false; };
        let current = match p.view.focused {
            UiElement::LanguageItem(i) => i as i32,
            _ => self.current_language_index() as i32,
        };
        let mut next = current;
        match key {
            0x25 => { if current % 2 == 1 { next = current - 1; } }
            0x27 => { if current % 2 == 0 && current + 1 < LANGUAGES.len() as i32 { next = current + 1; } }
            0x26 => next = current - 2,
            0x28 => next = current + 2,
            0x24 => next = 0,
            0x23 => next = LANGUAGES.len() as i32 - 1,
            0x20 | 0x0D => {
                if current >= 0 && (current as usize) < LANGUAGES.len() {
                    self.apply_language(current as usize);
                }
                return true;
            }
            _ => return false,
        }
        if next < 0 { next = current; }
        if next >= LANGUAGES.len() as i32 { next = current; }
        if let Some(p) = self.panel.as_mut() {
            p.view.focused = UiElement::LanguageItem(next as usize);
            p.view.hover = UiElement::None;
        }
        self.present_panel();
        self.notify_acc_focus();
        true
    }

    fn handle_keydown(&mut self, key: usize) {
        let Some(p) = self.panel.as_ref() else { return; };
        if p.closing || !p.is_shown { return; }
        let shift = unsafe { GetKeyState(VK_SHIFT) } < 0;
        let control = unsafe { GetKeyState(VK_CONTROL) } < 0;
        let popup_open = p.view.popup_open;
        let focused = p.view.focused;

        if key == VK_ESCAPE {
            if popup_open {
                self.close_popup();
            } else {
                self.begin_close_panel(true);
            }
            return;
        }
        if key == VK_TAB && !control {
            if popup_open {
                self.close_popup();
            }
            self.focus_next(shift);
            return;
        }
        if popup_open {
            self.handle_popup_key(key);
            return;
        }
        if key == VK_SPACE || key == VK_RETURN {
            if focused != UiElement::None && self.is_focusable(focused) {
                self.handle_click(focused);
            }
            return;
        }

        match focused {
            UiElement::Slider => {
                let Some(p) = self.panel.as_ref() else { return; };
                let current = p.view.slider_value;
                let next = match key {
                    VK_LEFT | VK_DOWN => Some(current - 1),
                    VK_RIGHT | VK_UP => Some(current + 1),
                    VK_NEXT => Some(current - 5),
                    VK_PRIOR => Some(current + 5),
                    VK_HOME => Some(1),
                    VK_END => Some(p.view.slider_max),
                    _ => None,
                };
                if let Some(value) = next {
                    self.schedule_slider_key_value(value);
                }
            }
            UiElement::Preset(index) => {
                let next = match key {
                    VK_LEFT => Some(if index == 0 { 7 } else { index - 1 }),
                    VK_RIGHT => Some(if index == 7 { 0 } else { index + 1 }),
                    VK_UP | VK_DOWN => Some(if index < 4 { index + 4 } else { index - 4 }),
                    VK_HOME => Some(0),
                    VK_END => Some(7),
                    _ => None,
                };
                if let Some(idx) = next {
                    if let Some(target) = PRESET_MINUTES.get(idx).copied() {
                        if let Some(p) = self.panel.as_mut() {
                            p.view.focused = UiElement::Preset(idx);
                        }
                        let _ = target;
                        self.handle_click(UiElement::Preset(idx));
                        self.notify_acc_focus();
                    }
                }
            }
            UiElement::Awake(index) => {
                let next = match key {
                    VK_LEFT | VK_UP => Some((index + 3) % 4),
                    VK_RIGHT | VK_DOWN => Some((index + 1) % 4),
                    VK_HOME => Some(0),
                    VK_END => Some(3),
                    _ => None,
                };
                if let Some(idx) = next {
                    if let Some(p) = self.panel.as_mut() {
                        p.view.focused = UiElement::Awake(idx);
                    }
                    if let Some(minutes) = AWAKE_MINUTES.get(idx).copied() {
                        self.set_keep_awake(minutes);
                        self.notify_acc_focus();
                    }
                }
            }
            UiElement::LidKeepRunning | UiElement::LidSleep => {
                if matches!(key, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) {
                    let keep = focused == UiElement::LidSleep;
                    if let Some(p) = self.panel.as_mut() {
                        p.view.focused = if keep { UiElement::LidKeepRunning } else { UiElement::LidSleep };
                    }
                    self.apply_lid(keep);
                    self.notify_acc_focus();
                }
            }
            _ => {}
        }
    }

    fn handle_click(&mut self, element: UiElement) {
        match element {
            UiElement::Preset(i) => {
                if let Some(minutes) = PRESET_MINUTES.get(i).copied() {
                    self.apply_display(minutes);
                }
            }
            UiElement::DecreaseDisplay => self.nudge_display(-1),
            UiElement::IncreaseDisplay => self.nudge_display(1),
            UiElement::SleepToggle => {
                let (sleep_on, remembered) = self.panel.as_ref().map(|p| (p.view.state.sleep_minutes > 0, p.view.state.remembered_sleep_minutes)).unwrap_or((false, 15));
                if sleep_on {
                    self.apply_sleep(0);
                } else {
                    self.apply_sleep(remembered.clamp(5, MAX_TIMEOUT_MINUTES));
                }
            }
            UiElement::SleepDecrease => self.nudge_sleep(-1),
            UiElement::SleepIncrease => self.nudge_sleep(1),
            UiElement::LidKeepRunning => self.apply_lid(true),
            UiElement::LidSleep => self.apply_lid(false),
            UiElement::Awake(i) => {
                if let Some(minutes) = AWAKE_MINUTES.get(i).copied() {
                    self.set_keep_awake(minutes);
                }
            }
            UiElement::TurnOffNow => {
                self.begin_close_panel(false);
                unsafe { SetTimer(self.hwnd, TIMER_SCREEN_OFF, 180, None) };
            }
            UiElement::StartupToggle => self.toggle_startup(),
            UiElement::ResetDefaults => self.reset_defaults(),
            UiElement::Quit => self.request_quit(),
            UiElement::CloseButton => self.begin_close_panel(true),
            UiElement::LanguageButton => self.toggle_popup(),
            UiElement::LanguageItem(index) => self.apply_language(index),
            _ => {}
        }
    }

    fn handle_panel_message(&mut self, hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let Some(panel) = self.panel.as_ref() else {
            return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
        };
        if panel.hwnd != hwnd {
            return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
        }
        match msg {
            WM_MOUSEMOVE => {
                let scale = panel.scale;
                let (x, y) = mouse_logical(lparam, scale);
                let mut need_present = false;
                {
                    let p = self.panel.as_mut().unwrap();
                    if !p.tracking_mouse {
                        p.tracking_mouse = true;
                        unsafe {
                            let mut tme: TRACKMOUSEEVENT = zeroed();
                            tme.cbSize = size_of::<TRACKMOUSEEVENT>() as u32;
                            tme.dwFlags = TME_LEAVE;
                            tme.hwndTrack = hwnd;
                            TrackMouseEvent(&mut tme);
                        }
                    }
                    if p.dragging_slider {
                        let smax = p.view.slider_max;
                        let value = p.layout.slider_value_from_x(x, smax);
                        if value != p.view.slider_value {
                            p.view.slider_value = value;
                            p.view.selected_chip_minutes = value;
                            p.view.state.display_minutes = value;
                            need_present = true;
                        }
                        set_cursor(true);
                    } else {
                        let mut hit = p.layout.hit_test(
                            x, y, p.view.popup_open, p.view.state.sleep_minutes > 0,
                            p.view.state.has_lid, p.view.state.awake_active, p.view.state.awake_minutes,
                        );
                        if hit == UiElement::DragArea { hit = UiElement::None; }
                        let interactive = hit.is_interactive();
                        if hit != p.view.hover {
                            p.view.hover = hit;
                            need_present = true;
                        }
                        set_cursor(interactive);
                    }
                }
                if need_present { self.present_panel(); }
                0
            }
            WM_MOUSELEAVE => {
                let mut need_present = false;
                if let Some(p) = self.panel.as_mut() {
                    p.tracking_mouse = false;
                    if !p.dragging_slider && p.view.hover != UiElement::None {
                        p.view.hover = UiElement::None;
                        need_present = true;
                    }
                }
                if need_present { self.present_panel(); }
                0
            }
            WM_LBUTTONDOWN => {
                let scale = panel.scale;
                let (x, y) = mouse_logical(lparam, scale);
                let popup = panel.view.popup_open;
                let hit = panel.layout.hit_test(
                    x, y, popup, panel.view.state.sleep_minutes > 0, panel.view.state.has_lid,
                    panel.view.state.awake_active, panel.view.state.awake_minutes,
                );
                if hit == UiElement::DragArea && !popup {
                    if let Some(p) = self.panel.as_mut() {
                        p.view.hover = UiElement::None;
                        p.view.pressed = UiElement::None;
                        p.view.focused = UiElement::None;
                    }
                    self.present_panel();
                    unsafe {
                        ReleaseCapture();
                        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
                    }
                    return 0;
                }
                if popup {
                    if matches!(hit, UiElement::LanguageItem(_)) {
                        if let Some(p) = self.panel.as_mut() {
                            p.view.focused = hit;
                            p.view.hover = hit;
                            p.view.pressed = hit;
                        }
                        unsafe { SetCapture(hwnd) };
                        self.present_panel();
                    } else {
                        self.close_popup();
                    }
                    return 0;
                }
                let mut need_present = false;
                {
                    let p = self.panel.as_mut().unwrap();
                    match hit {
                        UiElement::None => {}
                        UiElement::Slider => {
                            p.view.focused = UiElement::Slider;
                            p.view.hover = UiElement::Slider;
                            p.view.pressed = UiElement::Slider;
                            p.dragging_slider = true;
                            unsafe { SetCapture(hwnd) };
                            let value = p.layout.slider_value_from_x(x, p.view.slider_max);
                            p.view.slider_value = value;
                            p.view.selected_chip_minutes = value;
                            p.view.state.display_minutes = value;
                            need_present = true;
                        }
                        _ if hit.is_interactive() => {
                            p.view.focused = hit;
                            p.view.hover = hit;
                            p.view.pressed = hit;
                            unsafe { SetCapture(hwnd) };
                            need_present = true;
                        }
                        _ => {}
                    }
                }
                if need_present { self.present_panel(); }
                0
            }
            WM_LBUTTONUP => {
                let scale = panel.scale;
                let (x, y) = mouse_logical(lparam, scale);
                let mut action = UiElement::None;
                let mut was_slider = false;
                {
                    let p = self.panel.as_mut().unwrap();
                    let popup = p.view.popup_open;
                    let hit = p.layout.hit_test(
                        x, y, popup, p.view.state.sleep_minutes > 0, p.view.state.has_lid,
                        p.view.state.awake_active, p.view.state.awake_minutes,
                    );
                    if p.dragging_slider {
                        p.dragging_slider = false;
                        p.view.pressed = UiElement::None;
                        p.view.hover = hit;
                        unsafe { ReleaseCapture() };
                        was_slider = true;
                    } else {
                        let pressed = p.view.pressed;
                        p.view.pressed = UiElement::None;
                        unsafe { ReleaseCapture() };
                        if pressed != UiElement::None && pressed == hit {
                            action = hit;
                            p.view.focused = pressed;
                        } else {
                            p.view.hover = hit;
                        }
                    }
                }
                if was_slider {
                    let value = self.panel.as_ref().map(|p| p.view.slider_value).unwrap_or(0);
                    self.apply_display(value);
                } else if action != UiElement::None {
                    self.handle_click(action);
                } else {
                    self.present_panel();
                }
                0
            }
            WM_ACTIVATE => {
                let inactive = (wparam as u32) & 0xFFFF == 0;
                if inactive {
                    let panel = self.panel.as_ref().unwrap();
                    let recent = panel.opened_at.elapsed() < Duration::from_millis(180);
                    if !recent && !panel.closing {
                        self.begin_close_panel(true);
                    }
                }
                0
            }
            WM_KEYDOWN => {
                self.handle_keydown(wparam);
                0
            }
            WM_SETTINGCHANGE | WM_POWERBROADCAST => {
                self.sync_from_os_if_changed();
                0
            }
            WM_TIMER => {
                if wparam == TIMER_PANEL_SAVED {
                    self.on_saved_timer();
                } else if wparam == TIMER_PANEL_ANIM {
                    self.on_panel_anim_tick();
                }
                0
            }
            WM_CLOSE => {
                self.begin_close_panel(true);
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }
}

impl Host {
    pub(crate) fn acc_root_ptr(&self) -> *mut AccObj {
        self.acc_root
    }

    pub(crate) fn acc_child_ptr(&self, element: UiElement) -> *mut AccObj {
        for &obj in &self.acc_children {
            if unsafe { access::element_of(obj) } == Some(element) {
                return obj;
            }
        }
        null_mut()
    }

    pub(crate) fn acc_elements(&self) -> Vec<UiElement> {
        let Some(p) = self.panel.as_ref() else { return Vec::new(); };
        if p.closing {
            return Vec::new();
        }
        if p.view.popup_open {
            return (0..LANGUAGES.len()).map(UiElement::LanguageItem).collect();
        }
        let mut list = vec![UiElement::LanguageButton, UiElement::CloseButton];
        for i in 0..8 { list.push(UiElement::Preset(i)); }
        list.push(UiElement::DecreaseDisplay);
        list.push(UiElement::Slider);
        list.push(UiElement::IncreaseDisplay);
        list.push(UiElement::SleepToggle);
        if p.view.state.sleep_minutes > 0 {
            list.push(UiElement::SleepDecrease);
            list.push(UiElement::SleepIncrease);
        }
        if p.view.state.has_lid {
            list.push(UiElement::LidKeepRunning);
            list.push(UiElement::LidSleep);
        }
        for i in 0..4 { list.push(UiElement::Awake(i)); }
        list.push(UiElement::TurnOffNow);
        list.push(UiElement::StartupToggle);
        list.push(UiElement::ResetDefaults);
        list.push(UiElement::Quit);
        list
    }

    fn acc_lang(&self) -> String {
        self.panel.as_ref()
            .map(|p| normalize_language(&p.view.state.language))
            .unwrap_or_else(|| normalize_language(&self.settings.language))
    }

    pub(crate) fn acc_name(&self, element: Option<UiElement>) -> String {
        let lang = self.acc_lang();
        let Some(el) = element else {
            return format!("{} - {}", APP_NAME, tr(&lang, "WindowAutomation"));
        };
        match el {
            UiElement::Preset(i) => PRESET_KEYS.get(i).map(|k| tr(&lang, k).to_string()).unwrap_or_default(),
            UiElement::Awake(i) => {
                const KEYS: [&str; 4] = ["KeepAwakeOffAutomation", "KeepAwake30Automation", "KeepAwake60Automation", "KeepAwake120Automation"];
                KEYS.get(i).map(|k| tr(&lang, k).to_string()).unwrap_or_default()
            }
            UiElement::LanguageItem(i) => LANGUAGES.get(i).map(|l| l.name.to_string()).unwrap_or_default(),
            UiElement::LanguageButton => tr(&lang, "LanguageSelectorAutomation").to_string(),
            UiElement::CloseButton => tr(&lang, "ClosePanel").to_string(),
            UiElement::DecreaseDisplay => tr(&lang, "DecreaseDisplayAutomation").to_string(),
            UiElement::IncreaseDisplay => tr(&lang, "IncreaseDisplayAutomation").to_string(),
            UiElement::Slider => tr(&lang, "SliderAutomation").to_string(),
            UiElement::SleepToggle => tr(&lang, "SleepToggleAutomation").to_string(),
            UiElement::SleepDecrease => tr(&lang, "SleepDecreaseAutomation").to_string(),
            UiElement::SleepIncrease => tr(&lang, "SleepIncreaseAutomation").to_string(),
            UiElement::LidKeepRunning => tr(&lang, "LidKeepRunningAutomation").to_string(),
            UiElement::LidSleep => tr(&lang, "LidSleepAutomation").to_string(),
            UiElement::TurnOffNow => tr(&lang, "TurnOffNowAutomation").to_string(),
            UiElement::StartupToggle => tr(&lang, "StartWithWindows").to_string(),
            UiElement::ResetDefaults => tr(&lang, "ResetDefaults").to_string(),
            UiElement::Quit => tr(&lang, "QuitAutomation").to_string(),
            _ => String::new(),
        }
    }

    pub(crate) fn acc_role(&self, element: Option<UiElement>) -> i32 {
        let Some(el) = element else { return access::ROLE_SYSTEM_WINDOW; };
        match el {
            UiElement::Slider => access::ROLE_SYSTEM_SLIDER,
            UiElement::SleepToggle | UiElement::StartupToggle => access::ROLE_SYSTEM_CHECKBUTTON,
            UiElement::Preset(_) | UiElement::Awake(_) | UiElement::LanguageItem(_) | UiElement::LidKeepRunning | UiElement::LidSleep => access::ROLE_SYSTEM_RADIOBUTTON,
            _ => access::ROLE_SYSTEM_PUSHBUTTON,
        }
    }

    fn acc_radio_selected(&self, element: UiElement) -> bool {
        let Some(p) = self.panel.as_ref() else { return false; };
        let state = &p.view.state;
        match element {
            UiElement::Preset(i) => PRESET_MINUTES.get(i).copied() == Some(p.view.selected_chip_minutes),
            UiElement::Awake(i) => {
                let minutes = AWAKE_MINUTES.get(i).copied().unwrap_or(0);
                (state.awake_active && minutes == state.awake_minutes) || (!state.awake_active && minutes == 0)
            }
            UiElement::LanguageItem(i) => LANGUAGES.get(i).map(|l| l.code == normalize_language(&state.language)).unwrap_or(false),
            UiElement::LidKeepRunning => state.has_lid && state.lid_keep_running,
            UiElement::LidSleep => state.has_lid && !state.lid_keep_running,
            _ => false,
        }
    }

    fn acc_is_checked(&self, element: UiElement) -> bool {
        let Some(p) = self.panel.as_ref() else { return false; };
        match element {
            UiElement::SleepToggle => p.view.state.sleep_minutes > 0,
            UiElement::StartupToggle => p.view.state.start_with_windows,
            _ => false,
        }
    }

    pub(crate) fn acc_state(&self, element: Option<UiElement>) -> u32 {
        const ST_SELECTED: u32 = 0x2;
        const ST_FOCUSED: u32 = 0x4;
        const ST_CHECKED: u32 = 0x10;
        const ST_EXPANDED: u32 = 0x200;
        const ST_COLLAPSED: u32 = 0x400;
        const ST_FOCUSABLE: u32 = 0x100000;
        const ST_SELECTABLE: u32 = 0x200000;
        const ST_HASPOPUP: u32 = 0x40000000;
        let Some(el) = element else { return 0; };
        let Some(p) = self.panel.as_ref() else { return 0; };
        let role = self.acc_role(Some(el));
        let mut st = ST_FOCUSABLE;
        if p.view.focused == el {
            st |= ST_FOCUSED;
        }
        if role == access::ROLE_SYSTEM_CHECKBUTTON {
            st |= ST_SELECTABLE;
            if self.acc_is_checked(el) { st |= ST_CHECKED; }
        } else if role == access::ROLE_SYSTEM_RADIOBUTTON {
            st |= ST_SELECTABLE;
            if self.acc_radio_selected(el) { st |= ST_CHECKED | ST_SELECTED; }
        } else if el == UiElement::LanguageButton {
            st |= ST_HASPOPUP;
            st |= if p.view.popup_open { ST_EXPANDED } else { ST_COLLAPSED };
        } else if el == UiElement::Slider {
            st |= ST_SELECTABLE;
        }
        st
    }

    pub(crate) fn acc_default_action(&self, element: Option<UiElement>) -> &'static str {
        let Some(el) = element else { return ""; };
        match self.acc_role(Some(el)) {
            access::ROLE_SYSTEM_CHECKBUTTON => if self.acc_is_checked(el) { "Uncheck" } else { "Check" },
            access::ROLE_SYSTEM_RADIOBUTTON => "Select",
            access::ROLE_SYSTEM_SLIDER => "Set value",
            _ => "Press",
        }
    }

    pub(crate) fn acc_value(&self, element: UiElement) -> Option<String> {
        if element != UiElement::Slider { return None; }
        self.panel.as_ref().map(|p| p.view.slider_value.to_string())
    }

    pub(crate) fn acc_bounds(&self, element: Option<UiElement>) -> (i32, i32, i32, i32) {
        let Some(p) = self.panel.as_ref() else { return (0, 0, 0, 0); };
        if p.hwnd.is_null() { return (0, 0, 0, 0); }
        let mut rect: RECT = unsafe { zeroed() };
        if unsafe { GetWindowRect(p.hwnd, &mut rect) } == 0 { return (0, 0, 0, 0); }
        let Some(el) = element else {
            return (rect.left, rect.top, rect.right - rect.left, rect.bottom - rect.top);
        };
        let r = p.layout.bounds_for(el);
        if r.w <= 0.0 || r.h <= 0.0 { return (0, 0, 0, 0); }
        let x = rect.left + (r.x * p.scale).round() as i32;
        let y = rect.top + (r.y * p.scale).round() as i32;
        let w = (r.w * p.scale).round().max(1.0) as i32;
        let h = (r.h * p.scale).round().max(1.0) as i32;
        (x, y, w, h)
    }

    pub(crate) fn acc_focused(&self) -> Option<UiElement> {
        let p = self.panel.as_ref()?;
        if p.view.focused == UiElement::None { None } else { Some(p.view.focused) }
    }

    pub(crate) fn acc_index_of(&self, element: UiElement) -> Option<usize> {
        self.acc_elements().iter().position(|e| *e == element)
    }

    pub(crate) fn acc_hit_test(&self, x: i32, y: i32) -> i32 {
        let Some(p) = self.panel.as_ref() else { return -1; };
        let wrect = self.acc_bounds(None);
        if wrect.2 <= 0 || wrect.3 <= 0 { return -1; }
        let elements = self.acc_elements();
        for (i, el) in elements.iter().enumerate() {
            let (bx, by, bw, bh) = self.acc_bounds(Some(*el));
            if bw > 0 && bh > 0 && x >= bx && x < bx + bw && y >= by && y < by + bh {
                return i as i32 + 1;
            }
        }
        let _ = p;
        if x >= wrect.0 && x < wrect.0 + wrect.2 && y >= wrect.1 && y < wrect.1 + wrect.3 { 0 } else { -1 }
    }

    fn acc_panel_open_for_action(&self) -> bool {
        self.panel.as_ref().map(|p| !p.closing && p.is_shown).unwrap_or(false)
    }

    pub(crate) fn acc_focus(&mut self, element: UiElement) {
        if !self.acc_panel_open_for_action() { return; }
        if let Some(p) = self.panel.as_mut() {
            p.view.focused = element;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
        }
        set_cursor(false);
        self.present_panel();
        self.notify_acc_focus();
    }

    pub(crate) fn acc_activate(&mut self, element: UiElement) {
        if !self.acc_panel_open_for_action() { return; }
        if element == UiElement::Slider { return; }
        if let Some(p) = self.panel.as_mut() {
            p.view.focused = element;
            p.view.hover = UiElement::None;
            p.view.pressed = UiElement::None;
        }
        self.handle_click(element);
        self.notify_acc_focus();
    }

    pub(crate) fn acc_select(&mut self, element: UiElement) {
        self.acc_activate(element);
    }

    pub(crate) fn acc_set_slider(&mut self, minutes: i32) {
        if !self.acc_panel_open_for_action() { return; }
        let Some(p) = self.panel.as_ref() else { return; };
        let value = minutes.clamp(1, p.view.slider_max);
        if let Some(p) = self.panel.as_mut() {
            p.view.focused = UiElement::Slider;
            p.view.slider_value = value;
            p.view.selected_chip_minutes = value;
            p.view.state.display_minutes = value;
        }
        self.apply_display(value);
    }
}

fn mouse_logical(lparam: LPARAM, scale: f32) -> (f32, f32) {
    let x = (lparam & 0xFFFF) as i16 as f32 / scale;
    let y = ((lparam >> 16) & 0xFFFF) as i16 as f32 / scale;
    (x, y)
}

fn set_cursor(hand: bool) {
    unsafe {
        let id = if hand { 32649usize } else { 32512usize };
        let cursor = LoadCursorW(null_mut(), id as *const u16);
        if !cursor.is_null() { SetCursor(cursor); }
    }
}

fn set_tip(data: &mut NOTIFYICONDATAW, text: &str) {
    data.szTip = [0u16; 128];
    for (i, ch) in text.encode_utf16().take(127).enumerate() {
        data.szTip[i] = ch;
    }
}

unsafe fn register_class(name: &str, proc_fn: WNDPROC, hinst: *mut c_void) -> Result<(), String> {
    unsafe {
        let mut cls: WNDCLASSEXW = zeroed();
        cls.cbSize = size_of::<WNDCLASSEXW>() as u32;
        cls.lpfnWndProc = proc_fn;
        cls.hInstance = hinst;
        cls.hCursor = LoadCursorW(null_mut(), 32512usize as *const u16);
        let wname = wide(name);
        cls.lpszClassName = wname.as_ptr();
        let atom = RegisterClassExW(&cls);
        if atom == 0 {
            Err(format!("RegisterClassExW failed for {name}"))
        } else {
            Ok(())
        }
    }
}

fn force_foreground(hwnd: HWND) {
    unsafe {
        if hwnd.is_null() { return; }
        SetForegroundWindow(hwnd);
        if GetForegroundWindow() != hwnd {
            const VK_MENU: u8 = 0x12;
            windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event(VK_MENU, 0, 0, 0);
            SetForegroundWindow(hwnd);
            windows_sys::Win32::UI::Input::KeyboardAndMouse::keybd_event(VK_MENU, 0, 2, 0);
        }
    }
}

unsafe extern "system" fn tray_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let host = GetWindowLongPtrW(hwnd, GWLP_USERDATA_INDEX) as *mut Host;
        if host.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        (*host).tray_message(hwnd, msg, wparam, lparam)
    }
}

unsafe extern "system" fn panel_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        let host = GetWindowLongPtrW(hwnd, GWLP_USERDATA_INDEX) as *mut Host;
        if host.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        if msg == windows_sys::Win32::UI::WindowsAndMessaging::WM_GETOBJECT {
            if let Some(result) = access::handle_wm_getobject(host, wparam, lparam) {
                return result;
            }
        }
        (*host).handle_panel_message(hwnd, msg, wparam, lparam)
    }
}

pub fn render_preview(path: &str, lang: &str, lid: bool, popup: bool) -> Result<(), String> {
    let _token = GdiplusGuard::start()?;
    let mut gfx = Gfx::new()?;
    gfx.ensure_images()?;
    let state = PanelState {
        display_minutes: 10,
        sleep_minutes: 0,
        has_lid: lid,
        lid_keep_running: false,
        remembered_sleep_minutes: 15,
        last_custom_minutes: 10,
        language: normalize_language(lang),
        start_with_windows: true,
        awake_active: false,
        awake_minutes: 0,
        awake_minutes_left: 0,
    };
    let mut view = PanelView::new(state.clone());
    view.popup_open = popup;
    let layout = Layout::build(&mut gfx, &state, &state.language);
    let w = WINDOW_WIDTH as i32;
    let h = layout.window_height.round() as i32;
    unsafe {
        let mut bitmap: *mut GpBitmap = null_mut();
        let status = GdipCreateBitmapFromScan0(w, h, 0, PIXEL_FORMAT_32BPP_PARGB, null(), &mut bitmap);
        if status != 0 || bitmap.is_null() {
            return Err("preview bitmap creation failed".into());
        }
        let mut graphics: *mut GpGraphics = null_mut();
        if GdipGetImageGraphicsContext(bitmap as *mut GpImage, &mut graphics) != 0 || graphics.is_null() {
            GdipDisposeImage(bitmap as *mut GpImage);
            return Err("preview graphics creation failed".into());
        }
        render::render(&mut gfx, graphics, &layout, &view, &state.language);
        GdipDeleteGraphics(graphics);

        let wpath = wide(path);
        let clsid = PreviewGuid { data1: 0x557CF406, data2: 0x1A04, data3: 0x11D3, data4: [0x9A, 0x73, 0x00, 0x00, 0xF8, 0x1E, 0xF3, 0x2E] };
        let save_status = GdipSaveImageToFile(bitmap as *mut GpImage, wpath.as_ptr(), &clsid as *const PreviewGuid as *const _, null());
        GdipDisposeImage(bitmap as *mut GpImage);
        if save_status != 0 {
            return Err(format!("preview save failed status={save_status}"));
        }
    }
    Ok(())
}


