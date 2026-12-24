use crate::gfx::*;
use crate::layout::{Layout, Rect};
use crate::model::*;
use windows_sys::Win32::Graphics::GdiPlus::*;

const WHITE: u32 = 0xFFFFFFFF;
const TEXT_PRIMARY: u32 = 0xFFF5F8FF;
const TEXT_SECONDARY: u32 = 0xFFAAB7DA;
const TEXT_MUTED: u32 = 0xFF7F8DB4;
const GOOD: u32 = 0xFF7EF0C0;
const INFO: u32 = 0xFF9BD2FF;
const SUBTLE: u32 = 0xFF8E9DC4;
const IDLE_WARNING: u32 = 0xFFFFB86B;
const DISABLED_WARNING: u32 = 0xFFFFBE78;

const fn rgb(v: u32) -> u32 { 0xFF000000 | (v & 0x00FFFFFF) }

fn with_alpha(color: u32, a: i32) -> u32 {
    let a = a.clamp(0, 255) as u32;
    (a << 24) | (color & 0x00FFFFFF)
}

pub fn render(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    unsafe {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHighQuality);
        GdipSetCompositingQuality(g, CompositingQualityDefault);
        GdipSetTextRenderingHint(g, TextRenderingHintAntiAliasGridFit);
        GdipSetCompositingMode(g, CompositingModeSourceOver);
        GdipGraphicsClear(g, 0x00000000);
    }

    let bg = match gfx.images.as_ref() {
        Some(images) => if view.state.has_lid { images.tall } else { images.compact },
        None => return,
    };
    unsafe {
        GdipSetCompositingMode(g, CompositingModeSourceCopy);
        draw_image_rect(g, bg, Rect::new(0.0, 0.0, 460.0, layout.window_height));
        GdipSetCompositingMode(g, CompositingModeSourceOver);
    }

    draw_header(gfx, g, layout, view, lang);
    draw_hero(gfx, g, layout, view, lang);
    draw_preset_section(gfx, g, layout, view, lang);
    draw_slider_row(gfx, g, layout, view, lang);
    draw_power_card(gfx, g, layout, view, lang);
    draw_awake_card(gfx, g, layout, view, lang);
    draw_turn_off_now(gfx, g, layout, view, lang);
    draw_hint(gfx, g, layout, view, lang);
    draw_footer(gfx, g, layout, view, lang);
    if view.popup_open {
        draw_language_popup(gfx, g, layout, view, lang);
    }
}

fn draw_header(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let logo = gfx.images.as_ref().map(|i| i.logo).unwrap_or(std::ptr::null_mut());
    draw_image_rect(g, logo, Rect::new(51.0, 51.0, 44.0, 44.0));

    let title_font = gfx.font(lang, Weight::Bold, 21.0);
    let sub_font = gfx.font(lang, Weight::Regular, 12.5);
    let title_h = gfx.font_height(title_font);
    let sub_h = gfx.font_height(sub_font);
    let start_y = 51.0 + (46.0 - (title_h + 2.0 + sub_h)) / 2.0;
    gfx.draw_text(g, tr(lang, "AppTitle"), title_font, TEXT_PRIMARY, Rect::new(107.0, start_y, 170.0, title_h), StringAlignmentNear, false);
    gfx.draw_text(g, tr(lang, "Subtitle"), sub_font, rgb(0x8B99BF), Rect::new(107.0, start_y + title_h + 2.0, 170.0, sub_h), StringAlignmentNear, true);

    // Language pill
    let lang_rect = layout.language_button;
    let hover = view.hover == UiElement::LanguageButton;
    let pressed = hover && view.pressed == UiElement::LanguageButton;
    let focus = view.focused == UiElement::LanguageButton;
    let fill = if pressed { with_alpha(WHITE, 0x10) } else if hover { with_alpha(WHITE, 0x22) } else { with_alpha(WHITE, 0x12) };
    let border = if focus { rgb(0xBFD3FF) } else if hover { with_alpha(WHITE, 0x55) } else { with_alpha(WHITE, 0x28) };
    fill_rounded(g, lang_rect, 14.0, fill);
    stroke_rounded(g, lang_rect, 14.0, border, 1.0);

    let lang_name = language_name(lang);
    let lang_font = gfx.font(lang, Weight::SemiBold, 12.0);
    let text_w = gfx.measure_text(lang_name, lang_font).0;
    let content_w = 13.0 + 6.0 + text_w + 5.0 + 8.0;
    let start_x = lang_rect.x + (lang_rect.w - content_w) / 2.0;
    let center_y = lang_rect.y + lang_rect.h / 2.0;
    draw_globe(g, Rect::new(start_x, center_y - 6.5, 13.0, 13.0), rgb(0xC9D6FA), 1.2);
    let lang_text = if hover { WHITE } else { rgb(0xD7E2FF) };
    gfx.draw_text(g, lang_name, lang_font, lang_text, Rect::new(start_x + 19.0, lang_rect.y, text_w + 4.0, lang_rect.h), StringAlignmentNear, false);
    draw_chevron(g, start_x + 19.0 + text_w + 5.0, center_y - 2.0, 8.0, 4.0, rgb(0xA9B7DB), 1.4);

    // Close button
    let close_rect = layout.close_button;
    let close_hover = view.hover == UiElement::CloseButton;
    let close_pressed = close_hover && view.pressed == UiElement::CloseButton;
    let close_focus = view.focused == UiElement::CloseButton;
    if close_hover || close_pressed {
        let bg = if close_pressed { with_alpha(WHITE, 0x12) } else { with_alpha(WHITE, 0x1C) };
        fill_rounded(g, close_rect, 16.0, bg);
    }
    if close_focus {
        stroke_rounded(g, close_rect, 16.0, rgb(0x8FA9E8), 1.0);
    }
    draw_close_cross(g, Rect::new(close_rect.x + (close_rect.w - 10.0) / 2.0, close_rect.y + (close_rect.h - 10.0) / 2.0, 10.0, 10.0), rgb(0xA9B6D8), 1.8);
}

fn draw_hero(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let hero_bg = gfx.images.as_ref().map(|i| i.hero).unwrap_or(std::ptr::null_mut());
    let hero = layout.hero;
    draw_image_rect(g, hero_bg, hero);

    let minutes = view.state.display_minutes;
    let (dot_color, eyebrow, main, sub, max_main) = if minutes < 0 {
        (IDLE_WARNING, tr(lang, "HeroReadErrorEyebrow").to_string(), tr(lang, "HeroReadErrorMain").to_string(), tr(lang, "HeroReadErrorSub").to_string(), 29.0)
    } else if minutes == 0 {
        (DISABLED_WARNING, tr(lang, "HeroAutoOffDisabled").to_string(), tr(lang, "HeroDisplayStaysOn").to_string(), tr(lang, "HeroDisplayStaysOnSub").to_string(), 31.0)
    } else {
        (GOOD, tr(lang, "HeroActive").to_string(), trf(lang, "HeroScreenOffFormat", &[&duration(minutes, lang)]), tr(lang, "HeroActiveSub").to_string(), 29.0)
    };
    let main_size = fit_hero_font_size(gfx, lang, &main, max_main);
    let eyebrow_font = gfx.font(lang, Weight::SemiBold, 11.5);
    let main_font = gfx.font(lang, Weight::Bold, main_size);
    let sub_font = gfx.font(lang, Weight::Regular, 12.5);
    let eyebrow_h = gfx.font_height(eyebrow_font).max(7.0);
    let main_h = gfx.font_height(main_font);
    let sub_h = gfx.font_height(sub_font);
    let total_h = eyebrow_h + 5.0 + main_h + 4.0 + sub_h;
    let top = hero.y + (hero.h - total_h) / 2.0;

    let dot_x = hero.x + 20.0;
    let dot_y = top + (eyebrow_h - 7.0) / 2.0;
    fill_ellipse(g, Rect::new(dot_x, dot_y, 7.0, 7.0), dot_color);
    gfx.draw_text(g, &eyebrow, eyebrow_font, rgb(0xCDD9F7), Rect::new(dot_x + 7.0 + 7.0, top, hero.w - 43.0, eyebrow_h), StringAlignmentNear, true);
    let main_top = top + eyebrow_h + 5.0;
    gfx.draw_text(g, &main, main_font, WHITE, Rect::new(hero.x + 20.0, main_top, 322.0, main_h), StringAlignmentNear, false);
    gfx.draw_text(g, &sub, sub_font, rgb(0xBDCAF0), Rect::new(hero.x + 20.0, main_top + main_h + 4.0, 322.0, sub_h), StringAlignmentNear, true);
}

fn fit_hero_font_size(gfx: &mut Gfx, lang: &str, text: &str, maximum: f32) -> f32 {
    let mut size = maximum;
    while size >= 16.0 {
        let font = gfx.font(lang, Weight::Bold, size);
        if gfx.measure_text(text, font).0 <= 302.0 {
            return size;
        }
        size -= 1.0;
    }
    maximum.min(17.0)
}

fn draw_preset_section(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let label_font = gfx.font(lang, Weight::SemiBold, 14.0);
    gfx.draw_text(g, tr(lang, "DisplayTimeoutLabel"), label_font, rgb(0xCFD9F3), layout.section_label, StringAlignmentNear, true);
    if view.saved_opacity > 0.001 && !view.saved_text.is_empty() {
        let saved_font = gfx.font(lang, Weight::SemiBold, 12.0);
        let color = with_alpha(view.saved_color, (255.0 * view.saved_opacity.clamp(0.0, 1.0)).round() as i32);
        gfx.draw_text(g, &view.saved_text, saved_font, color, layout.section_label, StringAlignmentFar, true);
    }
    let chip_font = gfx.font(lang, Weight::SemiBold, 14.0);
    for i in 0..8 {
        let element = UiElement::Preset(i);
        let text = tr(lang, PRESET_KEYS[i]);
        let selected = layout.preset_selected(view, i);
        draw_pill(gfx, g, layout.preset_chips[i], text, chip_font, 14.0,
            view.hover == element, view.pressed == element, view.focused == element, selected, 1.5);
    }
}

fn draw_slider_row(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let custom_font = gfx.font(lang, Weight::Regular, 13.5);
    let value_font = gfx.font(lang, Weight::SemiBold, 13.5);
    gfx.draw_text(g, tr(lang, "Custom"), custom_font, TEXT_SECONDARY, layout.custom_label, StringAlignmentNear, true);
    gfx.draw_text(g, &short_timeout(view.slider_value, lang), value_font, INFO, layout.custom_label, StringAlignmentFar, true);

    draw_step_button(g, layout.decrease_display, false, 30.0, view.hover == UiElement::DecreaseDisplay, view.pressed == UiElement::DecreaseDisplay, view.focused == UiElement::DecreaseDisplay);
    draw_step_button(g, layout.increase_display, true, 30.0, view.hover == UiElement::IncreaseDisplay, view.pressed == UiElement::IncreaseDisplay, view.focused == UiElement::IncreaseDisplay);

    let track = layout.slider_track;
    fill_rounded(g, track, 3.0, with_alpha(WHITE, 0x22));
    let fraction = if view.slider_max <= 1 { 0.0 } else { (view.slider_value - 1) as f32 / (view.slider_max - 1) as f32 };
    let fraction = fraction.clamp(0.0, 1.0);
    let thumb = layout.thumb_rect(fraction);
    let thumb_center_x = thumb.x + thumb.w / 2.0;
    let filled_w = (thumb_center_x - track.x).max(6.0);
    if filled_w > 6.0 {
        fill_rounded_accent(g, Rect::new(track.x, track.y, filled_w, track.h), 3.0, 1.0);
    }
    let slider_active = view.hover == UiElement::Slider || view.pressed == UiElement::Slider;
    fill_ellipse(g, thumb, 0x446C8DFF);
    let inner = Rect::new(thumb.x + 2.0, thumb.y + 2.0, 18.0, 18.0);
    fill_ellipse(g, inner, WHITE);
    let ring = create_pen(rgb(0xCCD9FF), 1.5, false, false);
    if !ring.is_null() {
        unsafe { GdipDrawEllipse(g, ring, inner.x, inner.y, inner.w, inner.h) };
        delete_pen(ring);
    }
    let dot_color = if slider_active { rgb(0x3E8BFF) } else { rgb(0x6B78FF) };
    fill_ellipse(g, Rect::new(thumb.x + 7.5, thumb.y + 7.5, 7.0, 7.0), dot_color);
    if view.focused == UiElement::Slider {
        stroke_rounded(g, layout.slider_hit, 16.0, rgb(0x8FA9E8), 1.0);
    }
}

fn draw_power_card(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let card = layout.power_card;
    fill_rounded(g, card, 18.0, with_alpha(WHITE, 0x12));
    stroke_rounded(g, card, 18.0, with_alpha(WHITE, 0x24), 1.0);

    let sleep_on = view.state.sleep_minutes > 0;
    let shown_sleep = if sleep_on { view.state.sleep_minutes } else { view.state.remembered_sleep_minutes };
    let right_limit = if sleep_on { layout.sleep_decrease.x - 8.0 } else { layout.sleep_toggle.x - 8.0 };
    let text_w = (right_limit - (card.x + 16.0)).max(40.0);

    let title_font = gfx.font(lang, Weight::SemiBold, 14.0);
    let sub_font = gfx.font(lang, Weight::Regular, 11.5);
    let title_h = gfx.font_height(title_font);
    let sub_h = gfx.font_height(sub_font);
    let block_top = card.y + (56.0 - (title_h + 2.0 + sub_h)) / 2.0;
    gfx.draw_text(g, tr(lang, "SleepTitle"), title_font, rgb(0xEAF0FF), Rect::new(card.x + 16.0, block_top, text_w, title_h), StringAlignmentNear, true);
    let sleep_sub = if sleep_on {
        trf(lang, "SleepAfterFormat", &[&short_timeout(view.state.sleep_minutes, lang)])
    } else {
        tr(lang, "SleepOffSub").to_string()
    };
    gfx.draw_text(g, &sleep_sub, sub_font, SUBTLE, Rect::new(card.x + 16.0, block_top + title_h + 2.0, text_w, sub_h), StringAlignmentNear, true);

    if sleep_on {
        draw_step_button(g, layout.sleep_decrease, false, 26.0, view.hover == UiElement::SleepDecrease, view.pressed == UiElement::SleepDecrease, view.focused == UiElement::SleepDecrease);
        draw_step_button(g, layout.sleep_increase, true, 26.0, view.hover == UiElement::SleepIncrease, view.pressed == UiElement::SleepIncrease, view.focused == UiElement::SleepIncrease);
        let value_font = gfx.font(lang, Weight::SemiBold, 12.5);
        gfx.draw_text(g, &short_timeout(shown_sleep, lang), value_font, INFO, layout.sleep_value, StringAlignmentCenter, true);
    }
    draw_toggle(g, layout.sleep_toggle, sleep_on, view.hover == UiElement::SleepToggle, view.focused == UiElement::SleepToggle, 0x263252, 0x3AFFFFFF);

    if view.state.has_lid {
        fill_rect(g, layout.lid_separator, with_alpha(WHITE, 0x16));
        let lid_title_font = gfx.font(lang, Weight::SemiBold, 13.5);
        let title_max = (layout.lid_keep_running.x - 8.0 - (card.x + 16.0)).max(40.0);
        gfx.draw_text(g, tr(lang, "LidTitle"), lid_title_font, rgb(0xEAF0FF), Rect::new(card.x + 16.0, layout.lid_row.y, title_max, layout.lid_row.h), StringAlignmentNear, true);
        let option_font = gfx.font(lang, Weight::SemiBold, 12.5);
        draw_pill(gfx, g, layout.lid_keep_running, tr(lang, "LidKeepRunning"), option_font, 10.0,
            view.hover == UiElement::LidKeepRunning, view.pressed == UiElement::LidKeepRunning, view.focused == UiElement::LidKeepRunning,
            view.state.lid_keep_running, 1.0);
        draw_pill(gfx, g, layout.lid_sleep, tr(lang, "LidSleep"), option_font, 10.0,
            view.hover == UiElement::LidSleep, view.pressed == UiElement::LidSleep, view.focused == UiElement::LidSleep,
            !view.state.lid_keep_running, 1.0);
    }
}

fn draw_awake_card(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let card = layout.awake_card;
    fill_rounded(g, card, 18.0, with_alpha(WHITE, 0x12));
    stroke_rounded(g, card, 18.0, with_alpha(WHITE, 0x24), 1.0);

    let title_y = card.y + 13.0;
    let title_font = gfx.font(lang, Weight::SemiBold, 14.0);
    let status_font = gfx.font(lang, Weight::Regular, 11.5);
    gfx.draw_text(g, tr(lang, "KeepAwakeTitle"), title_font, rgb(0xEAF0FF), Rect::new(card.x + 15.0, title_y, 160.0, 20.0), StringAlignmentNear, true);
    let (status, status_color) = if view.state.awake_active {
        (trf(lang, "KeepAwakeOnFormat", &[&short_timeout(view.state.awake_minutes_left, lang)]), INFO)
    } else {
        (tr(lang, "KeepAwakeOffStatus").to_string(), SUBTLE)
    };
    gfx.draw_text(g, &status, status_font, status_color, Rect::new(card.x + 15.0, title_y, card.w - 27.0, 20.0), StringAlignmentFar, true);

    let seg_font = gfx.font(lang, Weight::SemiBold, 12.5);
    for i in 0..4 {
        let element = UiElement::Awake(i);
        let selected = Layout::awake_selected(view, i);
        draw_pill(gfx, g, layout.awake_segments[i], tr(lang, AWAKE_KEYS[i]), seg_font, 10.0,
            view.hover == element, view.pressed == element, view.focused == element, selected, 1.0);
    }
}

fn draw_turn_off_now(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let button = layout.turn_off_now;
    let hover = view.hover == UiElement::TurnOffNow;
    let pressed = hover && view.pressed == UiElement::TurnOffNow;
    let focus = view.focused == UiElement::TurnOffNow;
    let glow_opacity = if hover { 0.55 } else { 0.26 };
    let glow = Rect::new(button.x + 4.0, button.y + 5.0, button.w - 8.0, button.h);
    fill_rounded_accent(g, glow, 16.0, glow_opacity);
    let bg_opacity = if pressed { 0.82 } else if hover { 0.9 } else { 1.0 };
    fill_rounded_accent(g, button, 16.0, bg_opacity);
    stroke_rounded(g, button, 16.0, if focus { WHITE } else { with_alpha(WHITE, 0x66) }, if focus { 2.0 } else { 1.0 });

    let font = gfx.font(lang, Weight::Bold, 15.5);
    let text = tr(lang, "TurnOffNow");
    let text_w = gfx.measure_text(text, font).0;
    let content_w = 20.0 + 9.0 + text_w;
    let start_x = button.x + (button.w - content_w) / 2.0;
    let press_opacity: f32 = if pressed { 0.86 } else { 1.0 };
    let content_color = with_alpha(WHITE, (255.0 * press_opacity).round() as i32);
    let icon_rect = Rect::new(start_x, button.y + (button.h - 20.0) / 2.0, 20.0, 20.0);
    let moon = build_moon_path(icon_rect);
    if !moon.is_null() {
        let brush = solid_brush(content_color);
        if !brush.is_null() {
            unsafe { GdipFillPath(g, brush as *mut GpBrush, moon) };
            delete_brush(brush);
        }
        unsafe { GdipDeletePath(moon) };
    }
    gfx.draw_text(g, text, font, content_color, Rect::new(start_x + 29.0, button.y, text_w + 10.0, button.h), StringAlignmentNear, false);
}

fn draw_hint(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let _ = view;
    let font = gfx.font(lang, Weight::Regular, 11.5);
    gfx.draw_text(g, tr(lang, "TurnOffNowHint"), font, TEXT_MUTED, layout.hint, StringAlignmentCenter, true);
}

fn draw_footer(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let startup_on = view.state.start_with_windows;
    let startup_switch_hit = Rect::new(layout.footer.x, layout.footer.y, 40.0, 32.0);
    draw_toggle(g, startup_switch_hit, startup_on, view.hover == UiElement::StartupToggle, view.focused == UiElement::StartupToggle, 0x222C4B, 0x2CFFFFFF);
    let startup_font = gfx.font(lang, Weight::Regular, 12.5);
    let mut startup_color = if startup_on { rgb(0xE7EDFF) } else { rgb(0xA9B7DA) };
    if view.hover == UiElement::StartupToggle { startup_color = WHITE; }
    gfx.draw_text(g, tr(lang, "StartWithWindows"), startup_font, startup_color,
        Rect::new(layout.footer.x + 50.0, layout.footer.y, layout.startup_toggle.w - 50.0, layout.footer.h), StringAlignmentNear, true);

    let reset = layout.reset_button;
    let reset_hover = view.hover == UiElement::ResetDefaults;
    let reset_pressed = reset_hover && view.pressed == UiElement::ResetDefaults;
    let reset_focus = view.focused == UiElement::ResetDefaults;
    if reset_hover || reset_pressed {
        fill_rounded(g, reset, 10.0, with_alpha(WHITE, if reset_pressed { 0x22 } else { 0x14 }));
    }
    if reset_focus {
        stroke_rounded(g, reset, 10.0, rgb(0x8FA9E8), 1.0);
    }
    let reset_font = gfx.font(lang, Weight::Regular, 11.5);
    let reset_color = if reset_hover || reset_pressed { WHITE } else { rgb(0x8E9CC2) };
    gfx.draw_text(g, tr(lang, "ResetDefaults"), reset_font, reset_color, reset, StringAlignmentCenter, true);

    let quit = layout.quit_button;
    let quit_hover = view.hover == UiElement::Quit;
    let quit_pressed = quit_hover && view.pressed == UiElement::Quit;
    let quit_focus = view.focused == UiElement::Quit;
    if quit_hover || quit_pressed {
        fill_rounded(g, quit, 10.0, with_alpha(WHITE, if quit_pressed { 0x22 } else { 0x14 }));
    }
    if quit_focus {
        stroke_rounded(g, quit, 10.0, rgb(0x8FA9E8), 1.0);
    }
    let quit_font = gfx.font(lang, Weight::Regular, 12.5);
    let quit_color = if quit_hover || quit_pressed { WHITE } else { rgb(0x8E9CC2) };
    gfx.draw_text(g, tr(lang, "Quit"), quit_font, quit_color, quit, StringAlignmentCenter, true);
}

fn draw_language_popup(gfx: &mut Gfx, g: *mut GpGraphics, layout: &Layout, view: &PanelView, lang: &str) {
    let popup = layout.popup;
    let shadow_path = rounded_rect_path(Rect::new(popup.x, popup.y + 6.0, popup.w, popup.h), 18.0);
    if !shadow_path.is_null() {
        fill_polygon(g, shadow_path, 0x37000000);
        unsafe { GdipDeletePath(shadow_path) };
    }
    fill_rounded(g, popup, 18.0, rgb(0x131B32));
    stroke_rounded(g, popup, 18.0, with_alpha(WHITE, 0x3A), 1.0);

    for i in 0..LANGUAGES.len() {
        let option = LANGUAGES[i];
        let element = UiElement::LanguageItem(i);
        let selected = option.code == normalize_language(lang);
        let hover = view.hover == element;
        let pressed = hover && view.pressed == element;
        let focus = view.focused == element;
        let rect = layout.language_items[i];
        if selected {
            fill_rounded_accent(g, rect, 10.0, if pressed { 0.84 } else { 1.0 });
        } else if hover {
            fill_rounded(g, rect, 10.0, with_alpha(WHITE, if pressed { (0x18 as f32 * 0.84) as i32 } else { 0x18 }));
        }
        if selected {
            stroke_rounded(g, rect, 10.0, if focus { WHITE } else { with_alpha(WHITE, 0x80) }, 1.0);
        } else if focus {
            stroke_rounded(g, rect, 10.0, WHITE, 1.0);
        }
        let mut text_color = if selected || hover { WHITE } else { rgb(0xCAD5F1) };
        if pressed { text_color = with_alpha(text_color, (255.0 * 0.84) as i32); }
        let item_font = gfx.font(option.code, Weight::Regular, 12.5);
        gfx.draw_text(g, option.name, item_font, text_color, rect, StringAlignmentCenter, true);
    }
}

// ---- Shared controls -------------------------------------------------------

fn draw_pill(gfx: &mut Gfx, g: *mut GpGraphics, rect: Rect, text: &str, font: *mut GpFont, radius: f32,
    hover: bool, pressed: bool, focus: bool, selected: bool, focus_width: f32) {
    let pressed = pressed && hover;
    let opacity = if pressed { 0.84 } else { 1.0 };
    if selected {
        fill_rounded_accent(g, rect, radius, opacity);
    } else {
        let mut bg = with_alpha(WHITE, if hover { 0x1E } else { 0x10 });
        let mut border = with_alpha(WHITE, if hover { 0x42 } else { 0x1F });
        if opacity < 1.0 {
            bg = with_alpha(WHITE, ((if hover { 0x1E } else { 0x10 }) as f32 * opacity).round() as i32);
            border = with_alpha(WHITE, ((if hover { 0x42 } else { 0x1F }) as f32 * opacity).round() as i32);
        }
        fill_rounded(g, rect, radius, bg);
        stroke_rounded(g, rect, radius, border, 1.0);
    }
    if focus {
        stroke_rounded(g, rect, radius, WHITE, focus_width);
    } else if selected {
        stroke_rounded(g, rect, radius, with_alpha(WHITE, 0x80), 1.0);
    }
    let mut text_color = if selected || hover { WHITE } else { rgb(0xCAD5F1) };
    if opacity < 1.0 { text_color = with_alpha(text_color, (255.0 * opacity).round() as i32); }
    gfx.draw_text(g, text, font, text_color, rect, StringAlignmentCenter, true);
}

fn draw_step_button(g: *mut GpGraphics, rect: Rect, plus: bool, size: f32, hover: bool, pressed: bool, focus: bool) {
    let pressed = pressed && hover;
    let radius = size / 2.0;
    let bg = if pressed { with_alpha(WHITE, 0x3C) } else if hover { with_alpha(WHITE, 0x25) } else { with_alpha(WHITE, 0x12) };
    let border = if focus { rgb(0xBFD3FF) } else if hover { with_alpha(WHITE, 0x55) } else { with_alpha(WHITE, 0x24) };
    fill_rounded(g, rect, radius, bg);
    stroke_rounded(g, rect, radius, border, 1.0);

    let w = if size >= 30.0 { 10.0 } else { 8.0 };
    let stroke = if size >= 30.0 { 1.8 } else { 1.6 };
    let cx = rect.x + rect.w / 2.0;
    let cy = rect.y + rect.h / 2.0;
    let pen = create_pen(rgb(0xD8E1FA), stroke, true, false);
    if !pen.is_null() {
        unsafe {
            GdipDrawLine(g, pen, cx - w / 2.0, cy, cx + w / 2.0, cy);
            if plus {
                GdipDrawLine(g, pen, cx, cy - w / 2.0, cx, cy + w / 2.0);
            }
        }
        delete_pen(pen);
    }
}

fn draw_toggle(g: *mut GpGraphics, hit_rect: Rect, on: bool, hover: bool, focus: bool, off_track_rgb: u32, off_border_alpha: u32) {
    let track = Rect::new(hit_rect.x + (hit_rect.w - 40.0) / 2.0, hit_rect.y + (hit_rect.h - 23.0) / 2.0, 40.0, 23.0);
    if on {
        fill_rounded_accent(g, track, 11.5, 1.0);
    } else {
        fill_rounded(g, track, 11.5, 0xFF000000 | (off_track_rgb & 0x00FFFFFF));
    }
    let border = if focus { WHITE } else if on {
        if hover { with_alpha(WHITE, 0x75) } else { with_alpha(WHITE, 0x66) }
    } else if hover { with_alpha(WHITE, 0x66) } else { with_alpha(WHITE, (off_border_alpha & 0xFF) as i32) };
    stroke_rounded(g, track, 11.5, border, 1.0);

    let knob_size = 17.0;
    let knob_x = if on { track.right() - 2.0 - knob_size } else { track.x + 2.0 };
    let knob_y = track.y + (track.h - knob_size) / 2.0;
    let knob_color = if on { WHITE } else { rgb(0xD8E1FA) };
    fill_ellipse(g, Rect::new(knob_x, knob_y, knob_size, knob_size), knob_color);
}

// ---- Icons -----------------------------------------------------------------

fn draw_globe(g: *mut GpGraphics, rect: Rect, color: u32, width: f32) {
    let pen = create_pen(color, width, true, true);
    if pen.is_null() { return; }
    unsafe {
        GdipDrawEllipse(g, pen, rect.x + 0.6, rect.y + 0.6, 11.8, 11.8);
        GdipDrawLine(g, pen, rect.x + 0.6, rect.y + 6.5, rect.x + 12.4, rect.y + 6.5);
        for (x2, x3, x4) in [(3.6, 3.6, 6.5), (9.4, 9.4, 6.5)] {
            let mut path: *mut GpPath = std::ptr::null_mut();
            if GdipCreatePath(FillModeAlternate, &mut path) == 0 && !path.is_null() {
                GdipAddPathBezier(path, rect.x + 6.5, rect.y + 0.6, rect.x + x2, rect.y + 3.6, rect.x + x3, rect.y + 9.4, rect.x + x4, rect.y + 12.4);
                GdipDrawPath(g, pen, path);
                GdipDeletePath(path);
            }
        }
    }
    delete_pen(pen);
}

fn draw_chevron(g: *mut GpGraphics, start_x: f32, start_y: f32, width: f32, height: f32, color: u32, stroke: f32) {
    let pen = create_pen(color, stroke, true, true);
    if pen.is_null() { return; }
    let pts = [
        PointF { X: start_x, Y: start_y },
        PointF { X: start_x + width / 2.0, Y: start_y + height },
        PointF { X: start_x + width, Y: start_y },
    ];
    unsafe { GdipDrawLines(g, pen, pts.as_ptr(), 3) };
    delete_pen(pen);
}

fn draw_close_cross(g: *mut GpGraphics, rect: Rect, color: u32, width: f32) {
    let pen = create_pen(color, width, true, false);
    if pen.is_null() { return; }
    unsafe {
        GdipDrawLine(g, pen, rect.x, rect.y, rect.right(), rect.bottom());
        GdipDrawLine(g, pen, rect.x, rect.bottom(), rect.right(), rect.y);
    }
    delete_pen(pen);
}

fn build_moon_path(target: Rect) -> *mut GpPath {
    unsafe {
        let mut raw: *mut GpPath = std::ptr::null_mut();
        if GdipCreatePath(FillModeAlternate, &mut raw) != 0 || raw.is_null() { return std::ptr::null_mut(); }
        let p1 = (13.0f32, 3.0f32);
        let p2 = (21.0f32, 15.5f32);
        add_arc(raw, p1, p2, 8.5, true, false);
        add_arc(raw, p2, p1, 7.0, true, true);
        GdipClosePathFigure(raw);

        let mut bounds = RectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 };
        GdipGetPathWorldBounds(raw, &mut bounds, std::ptr::null(), std::ptr::null());
        let scale = (target.w / bounds.Width).min(target.h / bounds.Height);
        let offset_x = target.x + (target.w - bounds.Width * scale) / 2.0 - bounds.X * scale;
        let offset_y = target.y + (target.h - bounds.Height * scale) / 2.0 - bounds.Y * scale;
        let mut matrix: *mut Matrix = std::ptr::null_mut();
        GdipCreateMatrix2(scale, 0.0, 0.0, scale, offset_x, offset_y, &mut matrix);
        let mut result: *mut GpPath = std::ptr::null_mut();
        GdipClonePath(raw, &mut result);
        if !result.is_null() && !matrix.is_null() {
            GdipTransformPath(result, matrix);
        }
        if !matrix.is_null() { GdipDeleteMatrix(matrix); }
        GdipDeletePath(raw);
        result
    }
}

fn add_arc(path: *mut GpPath, p1: (f32, f32), p2: (f32, f32), radius: f32, large_arc: bool, sweep_clockwise: bool) {
    let dx = (p2.0 - p1.0) as f64;
    let dy = (p2.1 - p1.1) as f64;
    let half = (dx * dx + dy * dy).sqrt() / 2.0;
    let r = (radius as f64).max(half);
    let h = (r * r - half * half).max(0.0).sqrt();
    let mx = (p1.0 + p2.0) as f64 / 2.0;
    let my = (p1.1 + p2.1) as f64 / 2.0;
    let ux = -dy / (2.0 * half);
    let uy = dx / (2.0 * half);

    let mut chosen_cx = mx;
    let mut chosen_cy = my;
    let mut chosen_start = 0.0f32;
    let mut chosen_sweep = 0.0f32;
    let mut found = false;
    for sign in [-1.0f64, 1.0] {
        if found { break; }
        let cx = mx + sign * h * ux;
        let cy = my + sign * h * uy;
        let a1 = ((p1.1 as f64 - cy).atan2(p1.0 as f64 - cx) * 180.0 / std::f64::consts::PI) as f32;
        let a2 = ((p2.1 as f64 - cy).atan2(p2.0 as f64 - cx) * 180.0 / std::f64::consts::PI) as f32;
        let mut delta = a2 - a1;
        while delta < 0.0 { delta += 360.0; }
        while delta >= 360.0 { delta -= 360.0; }
        let sweep = if sweep_clockwise { delta } else { delta - 360.0 };
        let magnitude = sweep.abs();
        let is_large = magnitude > 180.0001 || ((magnitude - 180.0).abs() < 0.01 && large_arc);
        if is_large == large_arc {
            chosen_cx = cx;
            chosen_cy = cy;
            chosen_start = a1;
            chosen_sweep = sweep;
            found = true;
        }
    }
    if !found {
        chosen_start = ((p1.1 as f64 - chosen_cy).atan2(p1.0 as f64 - chosen_cx) * 180.0 / std::f64::consts::PI) as f32;
        chosen_sweep = if sweep_clockwise { 180.0 } else { -180.0 };
    }
    unsafe {
        GdipAddPathArc(path, (chosen_cx - r) as f32, (chosen_cy - r) as f32, (2.0 * r) as f32, (2.0 * r) as f32, chosen_start, chosen_sweep);
    }
}
