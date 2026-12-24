use crate::gfx::Gfx;
use crate::model::{language_name, tr, PanelState, UiElement, Weight, AWAKE_MINUTES, LANGUAGES, PRESET_MINUTES};
use windows_sys::Win32::Graphics::GdiPlus::RectF;

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn inflate(&self, dx: f32, dy: f32) -> Self {
        Self::new(self.x - dx, self.y - dy, self.w + dx * 2.0, self.h + dy * 2.0)
    }
    pub fn to_gp(&self) -> RectF {
        RectF { X: self.x, Y: self.y, Width: self.w, Height: self.h }
    }
    pub fn zeroed() -> Self { Self::default() }
}

pub const WINDOW_WIDTH: f32 = 460.0;
pub const TALL_HEIGHT: f32 = 880.0;
pub const COMPACT_HEIGHT: f32 = 826.0;

#[derive(Clone)]
#[allow(dead_code)] // Geometry is kept in parity with the WinForms layout for future accessibility work.
pub struct Layout {
    pub window_height: f32,
    pub has_lid: bool,
    pub card_content: Rect,
    pub header: Rect,
    pub drag_area: Rect,
    pub language_button: Rect,
    pub close_button: Rect,
    pub hero: Rect,
    pub section_label: Rect,
    pub preset_chips: [Rect; 8],
    pub custom_label: Rect,
    pub decrease_display: Rect,
    pub slider_hit: Rect,
    pub slider_track: Rect,
    pub increase_display: Rect,
    pub power_card: Rect,
    pub sleep_toggle: Rect,
    pub sleep_decrease: Rect,
    pub sleep_increase: Rect,
    pub sleep_value: Rect,
    pub lid_separator: Rect,
    pub lid_row: Rect,
    pub lid_keep_running: Rect,
    pub lid_sleep: Rect,
    pub awake_card: Rect,
    pub awake_segments: [Rect; 4],
    pub turn_off_now: Rect,
    pub hint: Rect,
    pub footer: Rect,
    pub startup_toggle: Rect,
    pub reset_button: Rect,
    pub quit_button: Rect,
    pub popup: Rect,
    pub popup_inner: Rect,
    pub language_items: [Rect; 13],
}

impl Layout {
    pub fn build(gfx: &mut Gfx, state: &PanelState, language: &str) -> Self {
        let has_lid = state.has_lid;
        let height = if has_lid { TALL_HEIGHT } else { COMPACT_HEIGHT };
        let card_height = if has_lid { 826.0 } else { 772.0 };
        let content_x = 51.0f32;
        let content_w = 358.0f32;
        let mut y = 51.0f32;

        // Header
        let header = Rect::new(content_x, y, content_w, 46.0);
        let close = Rect::new(content_x + content_w - 32.0, y + 1.0, 32.0, 32.0);
        let lang_name = language_name(language);
        let lang_font = gfx.font(language, Weight::SemiBold, 12.0);
        let lang_text_w = gfx.measure_text(lang_name, lang_font).0;
        let lang_w = (49.0 + lang_text_w).ceil();
        let lang_x = close.x - 8.0 - lang_w;
        let lang = Rect::new(lang_x, y + 7.0, lang_w, 30.0);
        let drag_area = Rect::new(content_x, y, content_w, 46.0);

        // Current state card
        y = 51.0 + 46.0 + 19.0;
        let hero = Rect::new(content_x, y, content_w, 134.0);

        // Section label
        y += 134.0 + 18.0;
        let section_label = Rect::new(content_x + 2.0, y, content_w - 4.0, 22.0);

        // Presets grid
        y += 22.0 + 8.0;
        let grid_x = content_x - 4.0;
        let grid_y = y;
        let grid_w = content_w + 8.0;
        let grid_h = 98.0f32;
        let cell_w = grid_w / 4.0;
        let cell_h = grid_h / 2.0;
        let mut chips = [Rect::zeroed(); 8];
        for i in 0..8 {
            let row = (i / 4) as f32;
            let col = (i % 4) as f32;
            chips[i] = Rect::new(
                grid_x + col * cell_w + 4.0,
                grid_y + row * cell_h + 3.0,
                cell_w - 8.0,
                43.0,
            );
        }

        // Custom time label + slider row
        y += grid_h + 16.0;
        let custom_label = Rect::new(content_x + 2.0, y, content_w - 4.0, 22.0);
        y += 22.0 + 2.0;
        let dec = Rect::new(content_x, y + 1.0, 30.0, 30.0);
        let inc = Rect::new(content_x + content_w - 30.0, y + 1.0, 30.0, 30.0);
        let slider_hit = Rect::new(dec.right() + 12.0, y, content_w - 60.0 - 24.0, 32.0);
        let slider_track = Rect::new(slider_hit.x, y + 16.0 - 3.0, slider_hit.w, 6.0);

        // Sleep + laptop lid card
        y += 32.0 + 14.0;
        let power_h = if has_lid { 112.0 } else { 58.0 };
        let power_card = Rect::new(content_x, y, content_w, power_h);
        let sleep_toggle = Rect::new(power_card.right() - 14.0 - 44.0, power_card.y + (56.0 - 32.0) / 2.0, 44.0, 32.0);
        let stepper_right = sleep_toggle.x - 10.0;
        let stepper_left = stepper_right - 106.0;
        let stepper_y = power_card.y + (56.0 - 26.0) / 2.0;
        let sleep_dec = Rect::new(stepper_left, stepper_y, 26.0, 26.0);
        let sleep_value = Rect::new(stepper_left + 26.0, power_card.y, 54.0, 56.0);
        let sleep_inc = Rect::new(stepper_left + 26.0 + 54.0, stepper_y, 26.0, 26.0);
        let lid_separator = Rect::new(power_card.x + 16.0, power_card.y + 56.0, power_card.w - 30.0, 1.0);
        let lid_row = Rect::new(power_card.x + 16.0, power_card.y + 57.0, power_card.w - 30.0, if has_lid { 55.0 } else { 0.0 });

        let keep_font = gfx.font(language, Weight::SemiBold, 12.5);
        let keep_text_w = gfx.measure_text(tr(language, "LidKeepRunning"), keep_font).0;
        let sleep_text_w = gfx.measure_text(tr(language, "LidSleep"), keep_font).0;
        let keep_w = (keep_text_w + 22.0).ceil();
        let sleep_w = (sleep_text_w + 22.0).ceil();
        let options_total = keep_w + sleep_w + 8.0;
        let stack_left = lid_row.right() - options_total;
        let option_y = lid_row.y + (lid_row.h - 32.0) / 2.0;
        let lid_keep = Rect::new(stack_left + 2.0, option_y, keep_w, 32.0);
        let lid_sleep = Rect::new(stack_left + keep_w + 6.0, option_y, sleep_w, 32.0);

        // Keep awake card
        y += power_h + 12.0;
        let awake_card = Rect::new(content_x, y, content_w, 88.0);
        let awake_content_top = awake_card.y + 13.0;
        let seg_start_x = awake_card.x + 15.0 - 3.0;
        let seg_total_w = awake_card.w - 27.0 + 6.0;
        let seg_cell_w = seg_total_w / 4.0;
        let mut awake_segments = [Rect::zeroed(); 4];
        for i in 0..4 {
            awake_segments[i] = Rect::new(
                seg_start_x + i as f32 * seg_cell_w + 3.0,
                awake_content_top + 20.0 + 8.0 + 2.0,
                seg_cell_w - 6.0,
                30.0,
            );
        }

        // Primary action
        y += 88.0 + 12.0;
        let turn_off_now = Rect::new(content_x, y, content_w, 54.0);
        y += 54.0 + 9.0;
        let hint = Rect::new(content_x, y, content_w, 17.0);
        y += 17.0 + 14.0;
        let footer = Rect::new(content_x, y, content_w, 32.0);

        let startup_font = gfx.font(language, Weight::Regular, 12.5);
        let startup_label_w = gfx.measure_text(tr(language, "StartWithWindows"), startup_font).0;
        let startup_w = 40.0 + 10.0 + startup_label_w + 2.0;
        let startup_toggle = Rect::new(footer.x, footer.y, startup_w, 32.0);
        let quit_text_w = gfx.measure_text(tr(language, "Quit"), startup_font).0;
        let quit_w = (quit_text_w + 20.0).ceil();
        let quit_h = 26.0;
        let quit_button = Rect::new(footer.right() - quit_w, footer.y + (footer.h - quit_h) / 2.0, quit_w, quit_h);
        let reset_text_w = gfx.measure_text(tr(language, "ResetDefaults"), startup_font).0;
        let reset_w = (reset_text_w + 20.0).ceil();
        let reset_button = Rect::new(quit_button.x - 6.0 - reset_w, quit_button.y, reset_w, quit_h);

        // Language popup (252 x 288), right-aligned to the language button
        let popup = Rect::new(lang.right() - 252.0, lang.bottom() + 14.0, 252.0, 288.0);
        let popup_inner = Rect::new(popup.x + 11.0, popup.y + 11.0, 230.0, 266.0);
        let mut language_items = [Rect::zeroed(); 13];
        let item_col_w = popup_inner.w / 2.0;
        let item_row_h = popup_inner.h / 7.0;
        for i in 0..LANGUAGES.len() {
            let row = (i / 2) as f32;
            let col = (i % 2) as f32;
            language_items[i] = Rect::new(
                popup_inner.x + col * item_col_w + 3.0,
                popup_inner.y + row * item_row_h + 2.0,
                item_col_w - 6.0,
                34.0,
            );
        }

        Self {
            window_height: height,
            has_lid,
            card_content: Rect::new(27.0, 27.0, 406.0, card_height),
            header,
            drag_area,
            language_button: lang,
            close_button: close,
            hero,
            section_label,
            preset_chips: chips,
            custom_label,
            decrease_display: dec,
            slider_hit,
            slider_track,
            increase_display: inc,
            power_card,
            sleep_toggle,
            sleep_decrease: sleep_dec,
            sleep_increase: sleep_inc,
            sleep_value,
            lid_separator,
            lid_row,
            lid_keep_running: lid_keep,
            lid_sleep,
            awake_card,
            awake_segments,
            turn_off_now,
            hint,
            footer,
            startup_toggle,
            reset_button,
            quit_button,
            popup,
            popup_inner,
            language_items,
        }
    }

    pub fn hit_test(&self, x: f32, y: f32, popup_open: bool, sleep_on: bool, has_lid: bool, awake_active: bool, awake_minutes: i32) -> UiElement {
        if popup_open {
            for (i, item) in self.language_items.iter().enumerate() {
                if item.contains(x, y) {
                    return UiElement::LanguageItem(i);
                }
            }
            // The popup is an overlay; outside clicks just close it.
            return UiElement::None;
        }
        if self.close_button.contains(x, y) { return UiElement::CloseButton; }
        if self.language_button.contains(x, y) { return UiElement::LanguageButton; }
        for (i, chip) in self.preset_chips.iter().enumerate() {
            if chip.contains(x, y) { return UiElement::Preset(i); }
        }
        if self.decrease_display.contains(x, y) { return UiElement::DecreaseDisplay; }
        if self.slider_hit.contains(x, y) { return UiElement::Slider; }
        if self.increase_display.contains(x, y) { return UiElement::IncreaseDisplay; }
        if self.sleep_toggle.contains(x, y) { return UiElement::SleepToggle; }
        if sleep_on {
            if self.sleep_decrease.contains(x, y) { return UiElement::SleepDecrease; }
            if self.sleep_increase.contains(x, y) { return UiElement::SleepIncrease; }
        }
        if has_lid {
            if self.lid_keep_running.contains(x, y) { return UiElement::LidKeepRunning; }
            if self.lid_sleep.contains(x, y) { return UiElement::LidSleep; }
        }
        for (i, seg) in self.awake_segments.iter().enumerate() {
            if seg.contains(x, y) {
                let selected = if awake_active { awake_minutes } else { 0 };
                let _ = selected;
                return UiElement::Awake(i);
            }
        }
        if self.turn_off_now.contains(x, y) { return UiElement::TurnOffNow; }
        if self.startup_toggle.contains(x, y) { return UiElement::StartupToggle; }
        if self.reset_button.contains(x, y) { return UiElement::ResetDefaults; }
        if self.quit_button.contains(x, y) { return UiElement::Quit; }
        if self.drag_area.contains(x, y) { return UiElement::DragArea; }
        UiElement::None
    }

    pub fn bounds_for(&self, element: UiElement) -> Rect {
        match element {
            UiElement::Preset(index) => self.preset_chips.get(index).copied().unwrap_or_default(),
            UiElement::Awake(index) => self.awake_segments.get(index).copied().unwrap_or_default(),
            UiElement::LanguageItem(index) => self.language_items.get(index).copied().unwrap_or_default(),
            UiElement::DragArea => self.drag_area,
            UiElement::LanguageButton => self.language_button,
            UiElement::CloseButton => self.close_button,
            UiElement::DecreaseDisplay => self.decrease_display,
            UiElement::Slider => self.slider_hit,
            UiElement::IncreaseDisplay => self.increase_display,
            UiElement::SleepToggle => self.sleep_toggle,
            UiElement::SleepDecrease => self.sleep_decrease,
            UiElement::SleepIncrease => self.sleep_increase,
            UiElement::LidKeepRunning => self.lid_keep_running,
            UiElement::LidSleep => self.lid_sleep,
            UiElement::TurnOffNow => self.turn_off_now,
            UiElement::StartupToggle => self.startup_toggle,
            UiElement::ResetDefaults => self.reset_button,
            UiElement::Quit => self.quit_button,
            UiElement::None => Rect::zeroed(),
        }
    }

    pub fn thumb_rect(&self, fraction: f32) -> Rect {
        let f = fraction.clamp(0.0, 1.0);
        let center_x = self.slider_hit.x + 11.0 + f * (self.slider_hit.w - 22.0);
        let center_y = self.slider_hit.y + self.slider_hit.h / 2.0;
        Rect::new(center_x - 11.0, center_y - 11.0, 22.0, 22.0)
    }

    pub fn slider_value_from_x(&self, logical_x: f32, slider_max: i32) -> i32 {
        let usable = self.slider_hit.w - 22.0;
        let fraction = if usable <= 0.0 { 0.0 } else { ((logical_x - (self.slider_hit.x + 11.0)) / usable).clamp(0.0, 1.0) };
        let value = (1.0 + fraction * (slider_max - 1) as f32).round() as i32;
        value.clamp(1, slider_max)
    }

    pub fn preset_selected(&self, view: &crate::model::PanelView, index: usize) -> bool {
        view.selected_chip_minutes >= 0 && PRESET_MINUTES[index] == view.selected_chip_minutes
    }

    pub fn awake_selected(view: &crate::model::PanelView, index: usize) -> bool {
        let selected = if view.state.awake_active { view.state.awake_minutes } else { 0 };
        selected == AWAKE_MINUTES[index]
    }
}
