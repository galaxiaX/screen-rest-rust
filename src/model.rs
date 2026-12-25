use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

pub const APP_NAME: &str = "Screen Rest Rust";
pub const APP_VERSION: &str = "0.3.0";
pub const MUTEX_NAME: &str = "Local\\ScreenRestRust.Tray.SingleInstance";
pub const TRAY_CLASS: &str = "ScreenRestRustTrayWindow";
pub const PANEL_CLASS: &str = "ScreenRestRustPanelWindow";
pub const MAX_TIMEOUT_MINUTES: i32 = 1440;

#[derive(Clone, Copy)]
pub struct LanguageOption {
    pub code: &'static str,
    pub name: &'static str,
}

pub const LANGUAGES: [LanguageOption; 13] = [
    LanguageOption { code: "en", name: "English" },
    LanguageOption { code: "th", name: "ไทย" },
    LanguageOption { code: "zh", name: "简体中文" },
    LanguageOption { code: "zht", name: "繁體中文" },
    LanguageOption { code: "ja", name: "日本語" },
    LanguageOption { code: "ko", name: "한국어" },
    LanguageOption { code: "es", name: "Español" },
    LanguageOption { code: "fr", name: "Français" },
    LanguageOption { code: "de", name: "Deutsch" },
    LanguageOption { code: "pt", name: "Português" },
    LanguageOption { code: "ru", name: "Русский" },
    LanguageOption { code: "vi", name: "Tiếng Việt" },
    LanguageOption { code: "id", name: "Indonesia" },
];

pub fn normalize_language(code: &str) -> String {
    let value = code.trim().to_lowercase().replace('_', "-");
    if let Some(lang) = LANGUAGES.iter().find(|l| l.code == value) {
        return lang.code.to_string();
    }
    if value.starts_with("zh-tw") || value.starts_with("zh-hk") || value.starts_with("zh-hant") || value.starts_with("zh-mo") {
        return "zht".to_string();
    }
    if value.starts_with("zh") {
        return "zh".to_string();
    }
    if value == "in" {
        return "id".to_string();
    }
    let prefix = value.split('-').next().unwrap_or("");
    if LANGUAGES.iter().any(|l| l.code == prefix) {
        prefix.to_string()
    } else {
        "en".to_string()
    }
}

pub fn language_name(code: &str) -> &'static str {
    let normalized = normalize_language(code);
    LANGUAGES
        .iter()
        .find(|l| l.code == normalized)
        .map(|l| l.name)
        .unwrap_or("English")
}

static LOCALES: OnceLock<HashMap<String, HashMap<String, String>>> = OnceLock::new();

fn locales() -> &'static HashMap<String, HashMap<String, String>> {
    LOCALES.get_or_init(|| {
        serde_json::from_str::<HashMap<String, HashMap<String, String>>>(include_str!("../assets/locales.json"))
            .unwrap_or_default()
    })
}

/// Returns the localized string for a key, falling back to English and then to the key itself.
pub fn tr(lang: &str, key: &str) -> &'static str {
    let all = locales();
    let code = normalize_language(lang);
    if let Some(value) = all.get(&code).and_then(|m| m.get(key)) {
        return value.as_str();
    }
    if let Some(value) = all.get("en").and_then(|m| m.get(key)) {
        return value.as_str();
    }
    // Keys are compile-time literals in every call site; leak only on a missing key.
    Box::leak(key.to_string().into_boxed_str())
}

pub fn trf(lang: &str, key: &str, args: &[&str]) -> String {
    let mut text = tr(lang, key).to_string();
    for (i, arg) in args.iter().enumerate() {
        text = text.replace(&format!("{{{i}}}"), arg);
    }
    text
}

fn ru_minute_unit(minutes: i32) -> &'static str {
    let m100 = minutes % 100;
    let m10 = minutes % 10;
    if m10 == 1 && m100 != 11 { "минута" } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) { "минуты" } else { "минут" }
}

fn ru_hour_unit(hours: i32) -> &'static str {
    let m100 = hours % 100;
    let m10 = hours % 10;
    if m10 == 1 && m100 != 11 { "час" } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) { "часа" } else { "часов" }
}

pub fn short_timeout(minutes: i32, lang: &str) -> String {
    let n = minutes.to_string();
    match normalize_language(lang).as_str() {
        "th" => format!("{n} นาที"),
        "zh" => format!("{n} 分钟"),
        "zht" => format!("{n} 分鐘"),
        "ja" => format!("{n} 分"),
        "ko" => format!("{n}분"),
        "de" => format!("{n} Min."),
        "ru" => format!("{n} мин"),
        "vi" => format!("{n} phút"),
        "id" => format!("{n} menit"),
        _ => format!("{n} min"),
    }
}

pub fn duration(minutes: i32, lang: &str) -> String {
    let code = normalize_language(lang);
    let n = minutes.to_string();
    if minutes < 60 {
        return match code.as_str() {
            "th" => format!("{n} นาที"),
            "zh" => format!("{n} 分钟"),
            "zht" => format!("{n} 分鐘"),
            "ja" => format!("{n} 分"),
            "ko" => format!("{n}분"),
            "es" | "pt" => if minutes == 1 { "1 minuto".into() } else { format!("{n} minutos") },
            "fr" => if minutes == 1 { "1 minute".into() } else { format!("{n} minutes") },
            "de" => if minutes == 1 { "1 Minute".into() } else { format!("{n} Minuten") },
            "ru" => format!("{n} {}", ru_minute_unit(minutes)),
            "vi" => format!("{n} phút"),
            "id" => format!("{n} menit"),
            _ => if minutes == 1 { "1 minute".into() } else { format!("{n} minutes") },
        };
    }
    let hours = minutes / 60;
    let remainder = minutes % 60;
    let h = hours.to_string();
    let r = remainder.to_string();
    match code.as_str() {
        "th" => if remainder == 0 { format!("{h} ชั่วโมง") } else { format!("{h} ชม. {r} นาที") },
        "zh" => if remainder == 0 { format!("{h} 小时") } else { format!("{h} 小时 {r} 分钟") },
        "zht" => if remainder == 0 { format!("{h} 小時") } else { format!("{h} 小時 {r} 分鐘") },
        "ja" => if remainder == 0 { format!("{h} 時間") } else { format!("{h} 時間 {r} 分") },
        "ko" => if remainder == 0 { format!("{h}시간") } else { format!("{h}시간 {r}분") },
        "es" | "pt" => if remainder == 0 {
            if hours == 1 { "1 hora".into() } else { format!("{h} horas") }
        } else { format!("{h} h {r} min") },
        "fr" => if remainder == 0 {
            if hours == 1 { "1 heure".into() } else { format!("{h} heures") }
        } else { format!("{h} h {r} min") },
        "de" => if remainder == 0 {
            if hours == 1 { "1 Stunde".into() } else { format!("{h} Stunden") }
        } else { format!("{h} Std. {r} Min.") },
        "ru" => if remainder == 0 { format!("{h} {}", ru_hour_unit(hours)) } else { format!("{h} ч {r} мин") },
        "vi" => if remainder == 0 { format!("{h} giờ") } else { format!("{h} giờ {r} phút") },
        "id" => if remainder == 0 { format!("{h} jam") } else { format!("{h} jam {r} menit") },
        _ => if remainder == 0 {
            if hours == 1 { "1 hour".into() } else { format!("{h} hours") }
        } else { format!("{h} hr {r} min") },
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Settings {
    #[serde(rename = "StartWithWindows")]
    pub start_with_windows: bool,
    #[serde(rename = "LastCustomMinutes")]
    pub last_custom_minutes: i32,
    #[serde(rename = "SleepMinutes")]
    pub sleep_minutes: i32,
    #[serde(rename = "Language")]
    pub language: String,
    #[serde(rename = "LidPreviousAc")]
    pub lid_previous_ac: i32,
    #[serde(rename = "LidPreviousDc")]
    pub lid_previous_dc: i32,
    #[serde(rename = "LidPrevented")]
    pub lid_prevented: bool,
    #[serde(rename = "HotkeysEnabled")]
    pub hotkeys_enabled: bool,
    /// Daily auto screen-off time; hour -1 disables the schedule.
    #[serde(rename = "ScheduleHour")]
    pub schedule_hour: i32,
    #[serde(rename = "ScheduleMinute")]
    pub schedule_minute: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            last_custom_minutes: 1,
            sleep_minutes: 15,
            language: "en".to_string(),
            lid_previous_ac: 1,
            lid_previous_dc: 1,
            lid_prevented: false,
            hotkeys_enabled: false,
            schedule_hour: -1,
            schedule_minute: 0,
        }
    }
}

/// Seconds since local midnight for a daily screen-off target.
pub fn schedule_target_secs(hour: i32, minute: i32) -> Option<u32> {
    if (0..=23).contains(&hour) {
        Some(hour as u32 * 3600 + minute.clamp(0, 59) as u32 * 60)
    } else {
        None
    }
}

/// Milliseconds until the next occurrence of `target_secs` strictly after `now_secs`.
pub fn schedule_delay_ms(now_secs: u32, target_secs: u32) -> u32 {
    let now = now_secs % 86_400;
    let target = target_secs % 86_400;
    let mut diff = if target > now { target - now } else { target + 86_400 - now };
    if diff == 0 { diff = 86_400; }
    (diff * 1000).saturating_add(250).min(u32::MAX - 1)
}

/// True when a fired timer is close to its target (also across midnight),
/// so a laptop waking hours later does not suddenly turn the screen off.
pub fn schedule_due_on_time(now_secs: u32, target_secs: u32, tolerance_secs: u32) -> bool {
    let now = now_secs % 86_400;
    let target = target_secs % 86_400;
    let d = now.abs_diff(target);
    d <= tolerance_secs || 86_400 - d <= tolerance_secs
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let dir = base.join("ScreenRestRust");
    let _ = fs::create_dir_all(&dir);
    dir
}

impl Settings {
    pub fn sanitize(&mut self) {
        self.last_custom_minutes = self.last_custom_minutes.clamp(1, MAX_TIMEOUT_MINUTES);
        self.sleep_minutes = self.sleep_minutes.clamp(5, MAX_TIMEOUT_MINUTES);
        self.language = normalize_language(&self.language);
        self.lid_previous_ac = self.lid_previous_ac.clamp(1, 4);
        self.lid_previous_dc = self.lid_previous_dc.clamp(1, 4);
        if !(0..=23).contains(&self.schedule_hour) {
            self.schedule_hour = -1;
            self.schedule_minute = 0;
        } else {
            self.schedule_minute = self.schedule_minute.clamp(0, 59);
        }
    }

    pub fn load() -> Self {
        let path = data_dir().join("settings.json");
        let loaded = fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok());
        let mut s = loaded.unwrap_or_default();
        s.sanitize();
        s
    }

    pub fn save(&self) {
        let dir = data_dir();
        let path = dir.join("settings.json");
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, text);
        }
    }
}

pub fn log_line(message: &str) {
    use std::io::Write;
    let path = data_dir().join("app.log");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", message);
    }
}

#[derive(Clone)]
pub struct PanelState {
    pub display_minutes: i32,
    pub sleep_minutes: i32,
    pub has_lid: bool,
    pub lid_keep_running: bool,
    pub remembered_sleep_minutes: i32,
    pub last_custom_minutes: i32,
    pub language: String,
    pub start_with_windows: bool,
    pub awake_active: bool,
    pub awake_minutes: i32,
    pub awake_minutes_left: i32,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            display_minutes: 10,
            sleep_minutes: 15,
            has_lid: false,
            lid_keep_running: false,
            remembered_sleep_minutes: 15,
            last_custom_minutes: 10,
            language: "en".to_string(),
            start_with_windows: false,
            awake_active: false,
            awake_minutes: 0,
            awake_minutes_left: 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UiElement {
    None,
    DragArea,
    LanguageButton,
    CloseButton,
    Preset(usize),
    DecreaseDisplay,
    Slider,
    IncreaseDisplay,
    SleepToggle,
    SleepDecrease,
    SleepIncrease,
    LidKeepRunning,
    LidSleep,
    Awake(usize),
    TurnOffNow,
    StartupToggle,
    ResetDefaults,
    Quit,
    LanguageItem(usize),
}

impl UiElement {
    pub fn is_interactive(self) -> bool {
        !matches!(self, UiElement::None | UiElement::DragArea)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Regular,
    SemiBold,
    Bold,
}

pub const PRESET_MINUTES: [i32; 8] = [1, 2, 5, 10, 15, 30, 60, 0];
pub const PRESET_KEYS: [&str; 8] = [
    "Preset1Min", "Preset2Min", "Preset5Min", "Preset10Min",
    "Preset15Min", "Preset30Min", "Preset60Min", "PresetNever",
];
pub const AWAKE_MINUTES: [i32; 4] = [0, 30, 60, 120];
pub const AWAKE_KEYS: [&str; 4] = ["KeepAwakeOff", "KeepAwake30", "KeepAwake60", "KeepAwake120"];

pub const COLOR_GOOD: u32 = 0xFF7EF0C0;
pub const COLOR_INFO: u32 = 0xFF9BD2FF;
pub const COLOR_ERROR: u32 = 0xFFFF9CB0;

pub struct PanelView {
    pub state: PanelState,
    pub slider_max: i32,
    pub slider_value: i32,
    pub selected_chip_minutes: i32,
    pub hover: UiElement,
    pub pressed: UiElement,
    pub focused: UiElement,
    pub popup_open: bool,
    pub saved_text: String,
    pub saved_color: u32,
    pub saved_opacity: f32,
}

impl PanelView {
    pub fn new(state: PanelState) -> Self {
        let current = state.display_minutes;
        let slider_max = if current > 180 { current.min(MAX_TIMEOUT_MINUTES).max(180) } else { 180 };
        let slider_value = if current > 0 {
            current.clamp(1, slider_max)
        } else {
            state.last_custom_minutes.clamp(1, slider_max)
        };
        Self {
            slider_max,
            slider_value,
            selected_chip_minutes: current,
            hover: UiElement::None,
            pressed: UiElement::None,
            focused: UiElement::None,
            popup_open: false,
            saved_text: String::new(),
            saved_color: COLOR_GOOD,
            saved_opacity: 0.0,
            state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_codes_normalize_and_fall_back_to_english() {
        assert_eq!(normalize_language("TH"), "th");
        assert_eq!(normalize_language("zh-TW"), "zht");
        assert_eq!(normalize_language("zh_HK"), "zht");
        assert_eq!(normalize_language("zh-CN"), "zh");
        assert_eq!(normalize_language("fr-CA"), "fr");
        assert_eq!(normalize_language("in"), "id");
        assert_eq!(normalize_language("xx-YY"), "en");
        assert_eq!(normalize_language("  "), "en");
    }

    #[test]
    fn every_language_has_the_core_labels_and_missing_keys_fall_back() {
        let all = locales();
        assert_eq!(all.len(), LANGUAGES.len());
        for lang in LANGUAGES {
            let map = all.get(lang.code).expect("language table");
            for key in ["AppTitle", "Preset10Min", "TurnOffNow", "Quit", "KeepAwake60"] {
                assert!(map.get(key).map(|v| !v.trim().is_empty()).unwrap_or(false), "{} missing {}", lang.code, key);
            }
        }
        assert_eq!(tr("th", "definitely_missing_key"), "definitely_missing_key");
        assert_eq!(tr("en", "Quit"), "Quit");
    }

    #[test]
    fn durations_use_singular_plural_and_hour_forms() {
        assert_eq!(duration(1, "en"), "1 minute");
        assert_eq!(duration(15, "en"), "15 minutes");
        assert_eq!(duration(60, "en"), "1 hour");
        assert_eq!(duration(125, "en"), "2 hr 5 min");
        assert_eq!(duration(1, "th"), "1 นาที");
        assert_eq!(duration(120, "th"), "2 ชั่วโมง");
        assert_eq!(duration(90, "th"), "1 ชม. 30 นาที");
        assert_eq!(duration(21, "ru"), "21 минута");
        assert_eq!(duration(22, "ru"), "22 минуты");
        assert_eq!(duration(25, "ru"), "25 минут");
        assert_eq!(duration(61, "ru"), "1 ч 1 мин");
        assert_eq!(short_timeout(30, "th"), "30 นาที");
        assert_eq!(short_timeout(30, "en"), "30 min");
    }

    #[test]
    fn template_formatting_replaces_every_placeholder() {
        assert_eq!(trf("en", "TrayOffFormat", &["10 min"]), "Off in 10 min");
        assert_eq!(trf("th", "TrayAwakeFormat", &["30 นาที"]), "กันหลับ 30 นาที");
    }

    #[test]
    fn settings_sanitize_clamps_out_of_range_values() {
        let mut s = Settings {
            start_with_windows: true,
            last_custom_minutes: -99,
            sleep_minutes: 99999,
            language: "zh-HK".into(),
            lid_previous_ac: 0,
            lid_previous_dc: 9,
            lid_prevented: true,
            hotkeys_enabled: true,
            schedule_hour: 23,
            schedule_minute: 75,
        };
        s.sanitize();
        assert!(s.hotkeys_enabled);
        assert_eq!(s.schedule_hour, 23);
        assert_eq!(s.schedule_minute, 59);
        assert_eq!(s.last_custom_minutes, 1);
        assert_eq!(s.sleep_minutes, MAX_TIMEOUT_MINUTES);
        assert_eq!(s.language, "zht");
        assert_eq!(s.lid_previous_ac, 1);
        assert_eq!(s.lid_previous_dc, 4);
        assert!(s.lid_prevented);
    }

    #[test]
    fn schedule_delay_handles_same_day_next_day_and_midnight() {
        assert_eq!(schedule_target_secs(23, 0), Some(82_800));
        assert_eq!(schedule_target_secs(-1, 0), None);
        assert_eq!(schedule_target_secs(24, 0), None);
        assert_eq!(schedule_delay_ms(22 * 3600, 23 * 3600), 3_600_250);
        // 23:30 to 00:00 is 30 minutes later.
        assert_eq!(schedule_delay_ms(23 * 3600 + 1800, 0), 1_800_250);
        // Exactly at the target, the next occurrence is tomorrow.
        assert_eq!(schedule_delay_ms(23 * 3600, 23 * 3600), 86_400_250);
    }

    #[test]
    fn schedule_fires_only_when_close_to_target_including_across_midnight() {
        assert!(schedule_due_on_time(23 * 3600 + 1, 23 * 3600, 180));
        assert!(schedule_due_on_time(10, 86_395, 180)); // 00:00:10 vs 23:59:55 target
        assert!(!schedule_due_on_time(8 * 3600, 23 * 3600, 180));
        assert!(!schedule_due_on_time(23 * 3600 + 600, 23 * 3600, 180));
    }

    #[test]
    fn settings_json_roundtrips_with_pascal_case_fields() {
        let s = Settings { last_custom_minutes: 25, sleep_minutes: 40, language: "th".into(), ..Settings::default() };
        let text = serde_json::to_string(&s).unwrap();
        assert!(text.contains("\"LastCustomMinutes\":25"));
        let mut back: Settings = serde_json::from_str(&text).unwrap();
        back.sanitize();
        assert_eq!(back.last_custom_minutes, 25);
        assert_eq!(back.sleep_minutes, 40);
        assert_eq!(back.language, "th");
        assert_eq!(back.schedule_hour, -1);
        assert_eq!(back.hotkeys_enabled, false);
    }

    #[test]
    fn panel_view_clamps_slider_and_presets() {
        let mut state = PanelState { display_minutes: 300, last_custom_minutes: 10, ..PanelState::default() };
        let view = PanelView::new(state.clone());
        assert_eq!(view.slider_max, 300);
        assert_eq!(view.slider_value, 300);
        assert_eq!(view.selected_chip_minutes, 300);

        state.display_minutes = 0;
        let view = PanelView::new(state);
        assert_eq!(view.slider_max, 180);
        assert_eq!(view.slider_value, 10);
        assert_eq!(view.selected_chip_minutes, 0);

        assert_eq!(PRESET_MINUTES.len(), PRESET_KEYS.len());
        assert_eq!(AWAKE_MINUTES.len(), AWAKE_KEYS.len());
        assert_eq!(PRESET_MINUTES[PRESET_MINUTES.len() - 1], 0);
        assert_eq!(AWAKE_MINUTES, [0, 30, 60, 120]);
    }

    #[test]
    fn ui_interactive_classification() {
        assert!(!UiElement::None.is_interactive());
        assert!(!UiElement::DragArea.is_interactive());
        assert!(UiElement::ResetDefaults.is_interactive());
        assert!(UiElement::TurnOffNow.is_interactive());
    }
}
