use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, TextStyle, Visuals};

/// ArtCraft-inspired Pro-Tool Dark Palette:
/// Neutral obsidian/charcoal surfaces with crisp 1px hairline borders
/// and restrained Magenta Dark (#8B008B) brand accents.
pub struct Palette;

impl Palette {
    // Surfaces
    pub const BG_WINDOW: Color32 = Color32::from_rgb(0x10, 0x10, 0x13);
    pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x14, 0x14, 0x18);
    pub const BG_PANEL: Color32 = Color32::from_rgb(0x19, 0x19, 0x1F);
    pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x22, 0x22, 0x2A);
    pub const BG_HOVER: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x34);

    // Borders
    pub const BORDER: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x36);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x22, 0x22, 0x2B);

    // Brand Accent — Magenta Dark
    pub const MAGENTA_DARK: Color32 = Color32::from_rgb(0x8B, 0x00, 0x8B);
    pub const MAGENTA_HOVER: Color32 = Color32::from_rgb(0xA3, 0x0F, 0xA3);
    pub const MAGENTA_BORDER: Color32 = Color32::from_rgb(0xB8, 0x2E, 0xB8);
    pub const MAGENTA_SOFT: Color32 = Color32::from_rgba_premultiplied(0x30, 0x0A, 0x30, 0xFF);
    pub const MAGENTA_TEXT: Color32 = Color32::from_rgb(0xE8, 0x79, 0xF9);

    // Functional Semantic Accents (restrained)
    pub const CYAN: Color32 = Color32::from_rgb(0x38, 0xBD, 0xF8);
    pub const CYAN_SOFT: Color32 = Color32::from_rgba_premultiplied(0x12, 0x2A, 0x38, 0xFF);
    pub const EMERALD: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
    pub const EMERALD_SOFT: Color32 = Color32::from_rgba_premultiplied(0x10, 0x2C, 0x23, 0xFF);
    pub const AMBER: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);
    pub const AMBER_SOFT: Color32 = Color32::from_rgba_premultiplied(0x32, 0x27, 0x10, 0xFF);
    pub const ROSE: Color32 = Color32::from_rgb(0xF4, 0x3F, 0x5E);
    pub const ROSE_SOFT: Color32 = Color32::from_rgba_premultiplied(0x34, 0x13, 0x1B, 0xFF);

    // Typography
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF7);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xB0);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x6E, 0x6E, 0x7E);
}

pub fn apply_artcraft_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    // Also register Phosphor as fallback for Monospace so icons in logs never render as □
    if let Some(mono) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        mono.push("phosphor".to_owned());
    }
    ctx.set_fonts(fonts);

    let mut visuals = Visuals::dark();

    visuals.dark_mode = true;
    visuals.panel_fill = Palette::BG_WINDOW;
    visuals.window_fill = Palette::BG_PANEL;
    visuals.faint_bg_color = Palette::BG_SIDEBAR;
    visuals.extreme_bg_color = Palette::BG_WINDOW;
    visuals.code_bg_color = Palette::BG_ELEVATED;

    visuals.window_stroke = Stroke::new(1.0_f32, Palette::BORDER);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(8);

    // Subtle, precise workstation widget states
    visuals.widgets.noninteractive.bg_fill = Palette::BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = Palette::BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Palette::BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Palette::TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = Palette::BG_PANEL;
    visuals.widgets.inactive.weak_bg_fill = Palette::BG_PANEL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Palette::BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Palette::TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Palette::BG_ELEVATED;
    visuals.widgets.hovered.weak_bg_fill = Palette::BG_ELEVATED;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Palette::MAGENTA_BORDER);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Palette::TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = Palette::BG_HOVER;
    visuals.widgets.active.weak_bg_fill = Palette::BG_HOVER;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, Palette::MAGENTA_BORDER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Palette::MAGENTA_DARK;
    visuals.selection.stroke = Stroke::new(1.0_f32, Palette::MAGENTA_BORDER);

    visuals.override_text_color = None;
    visuals.striped = false;

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.interaction.selectable_labels = false;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 6.0;
    style.spacing.scroll.bar_outer_margin = 2.0;

    style.text_styles.insert(TextStyle::Heading, FontId::proportional(19.0));
    style.text_styles.insert(TextStyle::Body, FontId::proportional(13.0));
    style.text_styles.insert(TextStyle::Button, FontId::proportional(12.5));
    style.text_styles.insert(TextStyle::Small, FontId::proportional(11.0));
    style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.0));

    ctx.set_style(style);
}

/// Paints a compact, vertically-centered ArtCraft pill badge anchored to `right_x`
/// and returns its drawn `Rect`. Never stretches vertically.
pub fn paint_compact_badge_right(
    ui: &egui::Ui,
    right_x: f32,
    center_y: f32,
    text: &str,
    fg: Color32,
    bg: Color32,
    border: Color32,
) -> egui::Rect {
    let font = FontId::proportional(10.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font, fg);
    let pad_x = 7.0;
    let badge_h = 20.0;
    let badge_w = (galley.size().x + pad_x * 2.0).max(46.0);

    let rect = egui::Rect::from_min_size(
        egui::pos2(right_x - badge_w, center_y - badge_h * 0.5),
        egui::vec2(badge_w, badge_h),
    );

    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(4),
        bg,
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
    painter.galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );

    rect
}

const SIDEBAR_LOGO_PNG: &[u8] = include_bytes!("../../assets/icon_128.png");
const DOCK_ICON_PNG: &[u8] = include_bytes!("../../assets/dock_icon_256.png");
const FLAME_ONLY_PNG: &[u8] = include_bytes!("../../assets/flame_only.png");

fn decode_png_rgba(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

pub fn app_icon_data() -> Option<egui::IconData> {
    let (rgba, width, height) = decode_png_rgba(DOCK_ICON_PNG)?;
    Some(egui::IconData {
        rgba,
        width,
        height,
    })
}

pub fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let (rgba, width, height) = decode_png_rgba(SIDEBAR_LOGO_PNG)?;
    let color_image = egui::ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        &rgba,
    );
    Some(ctx.load_texture(
        "cinder_app_logo",
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}

pub fn load_flame_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let (rgba, width, height) = decode_png_rgba(FLAME_ONLY_PNG)?;
    let color_image = egui::ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        &rgba,
    );
    Some(ctx.load_texture(
        "cinder_flame_only",
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}
