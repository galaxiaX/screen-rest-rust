use crate::layout::Rect;
use crate::model::Weight;
use std::collections::HashMap;
use std::ffi::c_void;
use std::result::Result::{Err, Ok};
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::UI::Shell::SHCreateMemStream;
use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

pub const PIXEL_FORMAT_32BPP_PARGB: i32 = 0xE200B;

#[link(name = "gdiplus")]
unsafe extern "system" {
    fn GdipCreateBitmapFromStream(stream: *mut c_void, bitmap: *mut *mut GpBitmap) -> Status;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub struct GdiplusGuard {
    token: usize,
}

impl GdiplusGuard {
    pub fn start() -> Result<Self, &'static str> {
        let mut input: GdiplusStartupInput = unsafe { std::mem::zeroed() };
        input.GdiplusVersion = 1;
        let mut token = 0usize;
        let status = unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
        if status != 0 || token == 0 {
            return Err("GdiplusStartup failed");
        }
        Ok(Self { token })
    }
}

impl Drop for GdiplusGuard {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.token) };
    }
}

pub struct PanelImages {
    pub tall: *mut GpBitmap,
    pub compact: *mut GpBitmap,
    pub hero: *mut GpBitmap,
    pub logo: *mut GpBitmap,
}

impl Drop for PanelImages {
    fn drop(&mut self) {
        for img in [self.tall, self.compact, self.hero, self.logo] {
            if !img.is_null() {
                unsafe { GdipDisposeImage(img as *mut GpImage) };
            }
        }
    }
}

struct Family {
    ptr: *mut GpFontFamily,
    system: bool,
}

pub struct Gfx {
    families: Vec<Family>,
    inter: [*mut GpFontFamily; 3],
    sarabun: [*mut GpFontFamily; 3],
    zh: *mut GpFontFamily,
    zht: *mut GpFontFamily,
    ja: *mut GpFontFamily,
    ko: *mut GpFontFamily,
    fonts: HashMap<(String, u8, i32), *mut GpFont>,
    measure_bitmap: *mut GpBitmap,
    measure_graphics: *mut GpGraphics,
    measure_format: *mut GpStringFormat,
    draw_formats: [[*mut GpStringFormat; 2]; 3],
    pub images: Option<PanelImages>,
}

unsafe fn release_istream(stream: *mut c_void) {
    if stream.is_null() { return; }
    unsafe {
        let vtable = *(stream as *mut *mut *const c_void);
        let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtable.add(2));
        release(stream);
    }
}

unsafe fn load_bitmap_from_bytes(bytes: &'static [u8]) -> *mut GpBitmap {
    unsafe {
        let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
        if stream.is_null() { return std::ptr::null_mut(); }
        let mut bitmap: *mut GpBitmap = std::ptr::null_mut();
        let status = GdipCreateBitmapFromStream(stream, &mut bitmap);
        release_istream(stream);
        if status != 0 {
            std::ptr::null_mut()
        } else {
            bitmap
        }
    }
}

impl Gfx {
    pub fn new() -> Result<Self, String> {
        let mut families: Vec<Family> = Vec::new();
        let mut pfc_list: Vec<*mut GpFontCollection> = Vec::new();

        let mut add_private = |bytes: &'static [u8], family_name: &str| -> *mut GpFontFamily {
            unsafe {
                let mut pfc: *mut GpFontCollection = std::ptr::null_mut();
                if GdipNewPrivateFontCollection(&mut pfc) != 0 || pfc.is_null() {
                    return std::ptr::null_mut();
                }
                if GdipPrivateAddMemoryFont(pfc, bytes.as_ptr() as *const c_void, bytes.len() as i32) != 0 {
                    return std::ptr::null_mut();
                }
                pfc_list.push(pfc);
                let name = wide(family_name);
                let mut fam: *mut GpFontFamily = std::ptr::null_mut();
                let status = GdipCreateFontFamilyFromName(name.as_ptr(), pfc, &mut fam);
                if status != 0 || fam.is_null() {
                    crate::model::log_line(&format!("font family create failed: {family_name} status={status}"));
                    std::ptr::null_mut()
                } else {
                    families.push(Family { ptr: fam, system: false });
                    fam
                }
            }
        };

        let inter_regular = add_private(include_bytes!("../assets/fonts/Inter-Regular.ttf"), "Inter");
        let inter_semi = add_private(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"), "Inter SemiBold");
        let inter_bold = add_private(include_bytes!("../assets/fonts/Inter-Bold.ttf"), "Inter");
        let sarabun_regular = add_private(include_bytes!("../assets/fonts/Sarabun-Regular.ttf"), "Sarabun");
        let sarabun_semi = add_private(include_bytes!("../assets/fonts/Sarabun-SemiBold.ttf"), "Sarabun SemiBold");
        let sarabun_bold = add_private(include_bytes!("../assets/fonts/Sarabun-Bold.ttf"), "Sarabun");

        let fallback = if !inter_regular.is_null() {
            inter_regular
        } else if !inter_semi.is_null() {
            inter_semi
        } else if !inter_bold.is_null() {
            inter_bold
        } else {
            // Last-resort system font.
            let mut sysfam = add_system_family(&mut families, "Segoe UI");
            if sysfam.is_null() {
                sysfam = std::ptr::null_mut();
            }
            sysfam
        };

        let inter = [inter_regular, inter_semi, inter_bold].map(|p| if p.is_null() { fallback } else { p });
        let sarabun = [
            if sarabun_regular.is_null() { inter[0] } else { sarabun_regular },
            if sarabun_semi.is_null() { inter[1] } else { sarabun_semi },
            if sarabun_bold.is_null() { inter[2] } else { sarabun_bold },
        ];

        let mut try_system = |name: &str| -> *mut GpFontFamily {
            let fam = add_system_family(&mut families, name);
            if fam.is_null() { fallback } else { fam }
        };
        let zh = try_system("Microsoft YaHei UI");
        let zht = try_system("Microsoft JhengHei UI");
        let ja = try_system("Yu Gothic UI");
        let ko = try_system("Malgun Gothic");

        // Keep the private font collection handles alive for the whole process (leaked on exit).
        // They own the memory-font registrations referenced by the family pointers above.
        std::mem::forget(pfc_list);

        unsafe {
            let mut measure_bitmap: *mut GpBitmap = std::ptr::null_mut();
            if GdipCreateBitmapFromScan0(1, 1, 0, PIXEL_FORMAT_32BPP_PARGB, std::ptr::null(), &mut measure_bitmap) != 0 || measure_bitmap.is_null() {
                return Err("measure bitmap creation failed".into());
            }
            let mut measure_graphics: *mut GpGraphics = std::ptr::null_mut();
            if GdipGetImageGraphicsContext(measure_bitmap as *mut GpImage, &mut measure_graphics) != 0 || measure_graphics.is_null() {
                return Err("measure graphics creation failed".into());
            }
            let _ = GdipSetTextRenderingHint(measure_graphics, TextRenderingHintAntiAliasGridFit);

            // GDI+ returns a shared static StringFormat from GetGenericTypographic;
            // never mutate or delete it. Each drawn layout needs its own clone.
            let mut generic: *mut GpStringFormat = std::ptr::null_mut();
            if GdipStringFormatGetGenericTypographic(&mut generic) != 0 || generic.is_null() {
                return Err("generic typographic format failed".into());
            }
            let mut measure_format: *mut GpStringFormat = std::ptr::null_mut();
            let _ = GdipCloneStringFormat(generic, &mut measure_format);

            let mut draw_formats = [[std::ptr::null_mut(); 2]; 3];
            for align in 0..3usize {
                for ellipsis in 0..2usize {
                    let mut fmt: *mut GpStringFormat = std::ptr::null_mut();
                    let _ = GdipCloneStringFormat(generic, &mut fmt);
                    let _ = GdipSetStringFormatAlign(fmt, align as StringAlignment);
                    let _ = GdipSetStringFormatLineAlign(fmt, StringAlignmentCenter);
                    let _ = GdipSetStringFormatTrimming(fmt, if ellipsis == 1 { StringTrimmingEllipsisCharacter } else { StringTrimmingNone });
                    let flags = StringFormatFlagsNoWrap | if ellipsis == 1 { 0 } else { StringFormatFlagsNoClip };
                    let _ = GdipSetStringFormatFlags(fmt, flags);
                    draw_formats[align][ellipsis] = fmt;
                }
            }

            Ok(Self {
                families,
                inter,
                sarabun,
                zh,
                zht,
                ja,
                ko,
                fonts: HashMap::new(),
                measure_bitmap,
                measure_graphics,
                measure_format,
                draw_formats,
                images: None,
            })
        }
    }

    pub fn font(&mut self, lang: &str, weight: Weight, size: f32) -> *mut GpFont {
        let key = (crate::model::normalize_language(lang), match weight { Weight::Regular => 0, Weight::SemiBold => 1, Weight::Bold => 2 }, (size * 1000.0).round() as i32);
        if let Some(ptr) = self.fonts.get(&key) {
            return *ptr;
        }
        let (family, style) = match key.0.as_str() {
            "th" => (self.sarabun[key.1 as usize], FontStyleRegular),
            "zh" => (self.zh, if key.1 == 0 { FontStyleRegular } else { FontStyleBold }),
            "zht" => (self.zht, if key.1 == 0 { FontStyleRegular } else { FontStyleBold }),
            "ja" => (self.ja, if key.1 == 0 { FontStyleRegular } else { FontStyleBold }),
            "ko" => (self.ko, if key.1 == 0 { FontStyleRegular } else { FontStyleBold }),
            _ => (self.inter[key.1 as usize], FontStyleRegular),
        };
        let mut font: *mut GpFont = std::ptr::null_mut();
        let status = unsafe { GdipCreateFont(family, size, style, UnitPixel, &mut font) };
        if status != 0 || font.is_null() {
            crate::model::log_line(&format!("font create failed lang={} weight={:?} size={} status={}", key.0, weight, size, status));
        }
        self.fonts.insert(key, font);
        font
    }

    pub fn font_height(&self, font: *mut GpFont) -> f32 {
        if font.is_null() { return 16.0; }
        let mut height = 0f32;
        unsafe { GdipGetFontHeight(font, self.measure_graphics, &mut height) };
        if height > 0.0 { height } else { 16.0 }
    }

    pub fn measure_text(&self, text: &str, font: *mut GpFont) -> (f32, f32) {
        if text.is_empty() || font.is_null() { return (0.0, 0.0); }
        let utf16: Vec<u16> = text.encode_utf16().collect();
        let layout = RectF { X: 0.0, Y: 0.0, Width: 10000.0, Height: 1000.0 };
        let mut bounds = RectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 };
        let mut fitted = 0i32;
        let mut lines = 0i32;
        unsafe {
            GdipMeasureString(self.measure_graphics, utf16.as_ptr(), utf16.len() as i32, font, &layout, self.measure_format, &mut bounds, &mut fitted, &mut lines);
        }
        (bounds.Width + 0.5, bounds.Height)
    }

    pub fn ensure_images(&mut self) -> Result<(), String> {
        if self.images.is_some() { return Ok(()); }
        unsafe {
            let tall = load_bitmap_from_bytes(include_bytes!("../assets/images/panel-bg-tall.png"));
            let compact = load_bitmap_from_bytes(include_bytes!("../assets/images/panel-bg-compact.png"));
            let hero = load_bitmap_from_bytes(include_bytes!("../assets/images/hero-bg.png"));
            let logo = load_bitmap_from_bytes(include_bytes!("../assets/images/logo-256.png"));
            if tall.is_null() || compact.is_null() || hero.is_null() || logo.is_null() {
                for img in [tall, compact, hero, logo] {
                    if !img.is_null() { GdipDisposeImage(img as *mut GpImage); }
                }
                return Err("unable to decode embedded PNG images".into());
            }
            self.images = Some(PanelImages { tall, compact, hero, logo });
        }
        Ok(())
    }

    pub fn unload_images(&mut self) {
        self.images = None;
    }

    pub fn create_tray_icon(&self) -> HICON {
        unsafe {
            let logo = load_bitmap_from_bytes(include_bytes!("../assets/images/logo-256.png"));
            if logo.is_null() { return std::ptr::null_mut(); }
            let mut bmp: *mut GpBitmap = std::ptr::null_mut();
            if GdipCreateBitmapFromScan0(32, 32, 0, PIXEL_FORMAT_32BPP_PARGB, std::ptr::null(), &mut bmp) != 0 || bmp.is_null() {
                GdipDisposeImage(logo as *mut GpImage);
                return std::ptr::null_mut();
            }
            let mut g: *mut GpGraphics = std::ptr::null_mut();
            GdipGetImageGraphicsContext(bmp as *mut GpImage, &mut g);
            if !g.is_null() {
                GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
                GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
                GdipSetPixelOffsetMode(g, PixelOffsetModeHighQuality);
                GdipGraphicsClear(g, 0x00000000);
                GdipDrawImageRectRect(g, logo as *mut GpImage, 0.0, 0.0, 32.0, 32.0, 0.0, 0.0, 256.0, 256.0, UnitPixel, std::ptr::null(), 0, std::ptr::null_mut());
                GdipDeleteGraphics(g);
            }
            let mut icon: HICON = std::ptr::null_mut();
            GdipCreateHICONFromBitmap(bmp, &mut icon);
            GdipDisposeImage(bmp as *mut GpImage);
            GdipDisposeImage(logo as *mut GpImage);
            icon
        }
    }

    pub fn draw_text(&self, g: *mut GpGraphics, text: &str, font: *mut GpFont, color: u32, rect: Rect, align: StringAlignment, ellipsis: bool) {
        if text.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 || font.is_null() { return; }
        let u16s: Vec<u16> = text.encode_utf16().collect();
        let color = if (color >> 24) == 0 { (color & 0x00FFFFFF) | 0x01000000 } else { color };
        let align_idx = if align == StringAlignmentCenter { 1 } else if align == StringAlignmentFar { 2 } else { 0 };
        let fmt = self.draw_formats[align_idx][if ellipsis { 1 } else { 0 }];
        unsafe {
            let mut brush: *mut GpSolidFill = std::ptr::null_mut();
            if GdipCreateSolidFill(color, &mut brush) == 0 && !brush.is_null() {
                let rectf = rect.to_gp();
                GdipDrawString(g, u16s.as_ptr(), u16s.len() as i32, font, &rectf, fmt, brush as *const GpBrush);
                GdipDeleteBrush(brush as *mut GpBrush);
            }
        }
    }
}

impl Drop for Gfx {
    fn drop(&mut self) {
        unsafe {
            for (_, font) in self.fonts.drain() {
                if !font.is_null() { GdipDeleteFont(font); }
            }
            for fmt in self.draw_formats.iter().flatten() {
                if !fmt.is_null() { GdipDeleteStringFormat(*fmt); }
            }
            if !self.measure_format.is_null() { GdipDeleteStringFormat(self.measure_format); }
            if !self.measure_graphics.is_null() { GdipDeleteGraphics(self.measure_graphics); }
            if !self.measure_bitmap.is_null() { GdipDisposeImage(self.measure_bitmap as *mut GpImage); }
            for fam in &self.families {
                if !fam.system && !fam.ptr.is_null() {
                    GdipDeleteFontFamily(fam.ptr);
                }
            }
        }
    }
}

fn add_system_family(families: &mut Vec<Family>, name: &str) -> *mut GpFontFamily {
    unsafe {
        let wname = wide(name);
        let mut fam: *mut GpFontFamily = std::ptr::null_mut();
        let status = GdipCreateFontFamilyFromName(wname.as_ptr(), std::ptr::null_mut(), &mut fam);
        if status == 0 && !fam.is_null() {
            families.push(Family { ptr: fam, system: true });
            fam
        } else {
            std::ptr::null_mut()
        }
    }
}

// ---- Low-level GDI+ drawing helpers ----------------------------------------

pub fn solid_brush(color: u32) -> *mut GpSolidFill {
    unsafe {
        let mut brush: *mut GpSolidFill = std::ptr::null_mut();
        if GdipCreateSolidFill(color, &mut brush) != 0 { std::ptr::null_mut() } else { brush }
    }
}

pub fn delete_brush(brush: *mut GpSolidFill) {
    if !brush.is_null() { unsafe { GdipDeleteBrush(brush as *mut GpBrush) }; }
}

pub fn fill_rect(g: *mut GpGraphics, rect: Rect, color: u32) {
    let brush = solid_brush(color);
    if brush.is_null() { return; }
    unsafe { GdipFillRectangle(g, brush as *mut GpBrush, rect.x, rect.y, rect.w, rect.h) };
    delete_brush(brush);
}

pub fn fill_ellipse(g: *mut GpGraphics, rect: Rect, color: u32) {
    let brush = solid_brush(color);
    if brush.is_null() { return; }
    unsafe { GdipFillEllipse(g, brush as *mut GpBrush, rect.x, rect.y, rect.w, rect.h) };
    delete_brush(brush);
}

pub fn fill_polygon(g: *mut GpGraphics, path: *mut GpPath, color: u32) {
    let brush = solid_brush(color);
    if brush.is_null() { return; }
    unsafe { GdipFillPath(g, brush as *mut GpBrush, path) };
    delete_brush(brush);
}

pub fn rounded_rect_path(rect: Rect, radius: f32) -> *mut GpPath {
    unsafe {
        let mut path: *mut GpPath = std::ptr::null_mut();
        if GdipCreatePath(FillModeAlternate, &mut path) != 0 { return std::ptr::null_mut(); }
        let diameter = (radius * 2.0).min(rect.w).min(rect.h);
        if diameter <= 0.01 {
            GdipAddPathRectangle(path, rect.x, rect.y, rect.w, rect.h);
            return path;
        }
        GdipAddPathArc(path, rect.x, rect.y, diameter, diameter, 180.0, 90.0);
        GdipAddPathArc(path, rect.right() - diameter, rect.y, diameter, diameter, 270.0, 90.0);
        GdipAddPathArc(path, rect.right() - diameter, rect.bottom() - diameter, diameter, diameter, 0.0, 90.0);
        GdipAddPathArc(path, rect.x, rect.bottom() - diameter, diameter, diameter, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }
}

pub fn fill_rounded(g: *mut GpGraphics, rect: Rect, radius: f32, color: u32) {
    if rect.w <= 0.0 || rect.h <= 0.0 { return; }
    let path = rounded_rect_path(rect, radius);
    if path.is_null() { return; }
    fill_polygon(g, path, color);
    unsafe { GdipDeletePath(path) };
}

pub fn create_pen(color: u32, width: f32, round_caps: bool, round_join: bool) -> *mut GpPen {
    unsafe {
        let mut pen: *mut GpPen = std::ptr::null_mut();
        if GdipCreatePen1(color, width, UnitPixel, &mut pen) != 0 { return std::ptr::null_mut(); }
        if round_caps {
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
        }
        if round_join {
            GdipSetPenLineJoin(pen, LineJoinRound);
        }
        pen
    }
}

pub fn delete_pen(pen: *mut GpPen) {
    if !pen.is_null() { unsafe { GdipDeletePen(pen) }; }
}

pub fn stroke_rounded(g: *mut GpGraphics, rect: Rect, radius: f32, color: u32, width: f32) {
    if width <= 0.0 || rect.w <= 0.0 || rect.h <= 0.0 { return; }
    let inset = width / 2.0;
    let r = rect.inflate(inset, inset);
    if r.w <= 0.0 || r.h <= 0.0 { return; }
    let path = rounded_rect_path(r, (radius - inset).max(0.5));
    if path.is_null() { return; }
    let pen = create_pen(color, width, false, true);
    if !pen.is_null() {
        unsafe { GdipDrawPath(g, pen, path) };
        delete_pen(pen);
    }
    unsafe { GdipDeletePath(path) };
}

pub fn create_accent_brush(rect: Rect, opacity: f32) -> *mut GpLineGradient {
    let mut r = rect;
    if r.w < 0.01 { r.w = 0.01; }
    if r.h < 0.01 { r.h = 0.01; }
    let stops = [0xFF8E6BFFu32, 0xFF5B8CFFu32, 0xFF38D3FFu32];
    let positions = [0.0f32, 0.52f32, 1.0f32];
    let alpha = (255.0 * opacity.clamp(0.0, 1.0)).round() as u32;
    let colors = stops.map(|c| ((c >> 24) * alpha / 255) << 24 | (c & 0x00FFFFFF));
    unsafe {
        let mut brush: *mut GpLineGradient = std::ptr::null_mut();
        let rectf = r.to_gp();
        let status = GdipCreateLineBrushFromRectWithAngle(&rectf, colors[0], colors[2], 45.0, 0, WrapModeTile, &mut brush);
        if status != 0 || brush.is_null() { return std::ptr::null_mut(); }
        let _ = GdipSetLinePresetBlend(brush, colors.as_ptr(), positions.as_ptr(), 3);
        brush
    }
}

pub fn fill_rounded_accent(g: *mut GpGraphics, rect: Rect, radius: f32, opacity: f32) {
    if rect.w <= 0.0 || rect.h <= 0.0 { return; }
    let path = rounded_rect_path(rect, radius);
    if path.is_null() { return; }
    let brush = create_accent_brush(rect, opacity);
    if !brush.is_null() {
        unsafe { GdipFillPath(g, brush as *mut GpBrush, path) };
        delete_brush(brush as *mut GpSolidFill);
    }
    unsafe { GdipDeletePath(path) };
}

pub fn draw_image_rect(g: *mut GpGraphics, image: *mut GpBitmap, dst: Rect) {
    if image.is_null() { return; }
    unsafe {
        let mut w = 0u32;
        let mut h = 0u32;
        GdipGetImageWidth(image as *mut GpImage, &mut w);
        GdipGetImageHeight(image as *mut GpImage, &mut h);
        GdipDrawImageRectRect(
            g,
            image as *mut GpImage,
            dst.x, dst.y, dst.w, dst.h,
            0.0, 0.0, w as f32, h as f32,
            UnitPixel,
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
        );
    }
}
