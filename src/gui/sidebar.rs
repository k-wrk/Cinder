use crate::engine::{self, ScanCategory};
use crate::gui::state::CinderAppState;
use crate::gui::theme::Palette;
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, RichText, Sense, Stroke, Vec2};

pub fn show_sidebar(
    ui: &mut egui::Ui,
    state: &CinderAppState,
    logo_texture: Option<&egui::TextureHandle>,
    on_select_category: &mut Option<ScanCategory>,
) {
    ui.vertical(|ui| {
        ui.add_space(4.0);

        // Brand Header — ArtCraft Workstation Logo (Magenta Dark)
        ui.horizontal(|ui| {
            draw_cinder_logo(ui, logo_texture);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(
                    RichText::new("Cinder")
                        .size(16.0)
                        .strong()
                        .color(Palette::TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new("macOS Storage Utility")
                        .size(11.0)
                        .color(Palette::TEXT_MUTED),
                );
            });
        });

        ui.add_space(14.0);

        // Disk Usage Card
        draw_disk_usage_card(ui, state);

        ui.add_space(16.0);

        ui.label(
            RichText::new("CATEGORIES")
                .size(10.0)
                .strong()
                .color(Palette::TEXT_MUTED),
        );
        ui.add_space(6.0);

        // Scrollable Category List
        let footer_height = 54.0;
        let list_height = (ui.available_height() - footer_height).max(120.0);

        egui::ScrollArea::vertical()
            .id_salt("sidebar_categories")
            .max_height(list_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for &cat in ScanCategory::ALL {
                    let is_selected = state.selected_category == cat;
                    let cached_size = state
                        .scan_cache
                        .get(&cat)
                        .map(|r| r.total_size_formatted.as_str());

                    if draw_category_row(ui, cat, is_selected, cached_size) {
                        *on_select_category = Some(cat);
                    }
                }
            });

        // Push footer to bottom
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(4.0);
            let fda_frame = egui::Frame::new()
                .fill(Palette::BG_PANEL)
                .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                .corner_radius(CornerRadius::same(7))
                .inner_margin(Margin::symmetric(10, 8));

            let resp = fda_frame
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(egui_phosphor::regular::SHIELD_CHECK)
                                .size(16.0)
                                .color(Palette::EMERALD),
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new("Full Disk Access")
                                    .size(12.0)
                                    .strong()
                                    .color(Palette::TEXT_PRIMARY),
                            );
                            ui.label(
                                RichText::new("Open macOS Privacy Settings")
                                    .size(10.5)
                                    .color(Palette::TEXT_MUTED),
                            );
                        });
                    });
                })
                .response
                .interact(Sense::click());

            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                engine::open_full_disk_access_settings();
            }
        });
    });
}

fn draw_cinder_logo(ui: &mut egui::Ui, logo_texture: Option<&egui::TextureHandle>) {
    let size = Vec2::splat(36.0);
    if let Some(tex) = logo_texture {
        ui.add(
            egui::Image::new(tex)
                .fit_to_exact_size(size)
                .corner_radius(CornerRadius::same(8)),
        );
        return;
    }

    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(8),
        Palette::MAGENTA_SOFT,
        Stroke::new(1.0_f32, Palette::MAGENTA_BORDER.gamma_multiply(0.75)),
        egui::StrokeKind::Inside,
    );
}

fn draw_disk_usage_card(ui: &mut egui::Ui, state: &CinderAppState) {
    egui::Frame::new()
        .fill(Palette::BG_PANEL)
        .stroke(Stroke::new(1.0_f32, Palette::BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (percent, free_str, total_str) = match &state.disk_info {
                Some(info) => (
                    info.used_percent as f32,
                    format!("{} free", info.available_formatted),
                    info.total_formatted.clone(),
                ),
                None => (0.0, "Reading...".to_string(), "—".to_string()),
            };

            let bar_color = if percent >= 88.0 {
                Palette::ROSE
            } else if percent >= 75.0 {
                Palette::AMBER
            } else {
                Palette::CYAN
            };

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Macintosh HD")
                        .size(12.0)
                        .strong()
                        .color(Palette::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{:.0}% used", percent))
                            .monospace()
                            .size(11.0)
                            .strong()
                            .color(bar_color),
                    );
                });
            });

            ui.add_space(7.0);

            // Sleek 5px progress bar
            let desired = Vec2::new(ui.available_width(), 5.0);
            let (bar_rect, _) = ui.allocate_exact_size(desired, Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(bar_rect, CornerRadius::same(3), Palette::BG_ELEVATED);
            let fraction = (percent / 100.0).clamp(0.0, 1.0);
            let fill_rect = egui::Rect::from_min_size(
                bar_rect.min,
                Vec2::new(bar_rect.width() * fraction, bar_rect.height()),
            );
            painter.rect_filled(fill_rect, CornerRadius::same(3), bar_color);

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(free_str)
                        .monospace()
                        .size(10.5)
                        .color(Palette::TEXT_SECONDARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(total_str)
                            .monospace()
                            .size(10.5)
                            .color(Palette::TEXT_MUTED),
                    );
                });
            });
        });
}

fn draw_category_row(
    ui: &mut egui::Ui,
    cat: ScanCategory,
    is_selected: bool,
    cached_size: Option<&str>,
) -> bool {
    let desired = Vec2::new(ui.available_width(), 32.0);
    let (rect, response) = ui.allocate_exact_size(desired, Sense::click());

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let bg = if is_selected {
        Palette::BG_ELEVATED
    } else if response.hovered() {
        Palette::BG_PANEL
    } else {
        Color32::TRANSPARENT
    };

    let border = if is_selected {
        Stroke::new(1.0_f32, Palette::BORDER)
    } else {
        Stroke::NONE
    };

    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(6), bg, border, egui::StrokeKind::Inside);

    // ArtCraft active indicator accent bar on left edge (Magenta Dark)
    if is_selected {
        let accent_bar = egui::Rect::from_min_size(
            Pos2::new(rect.min.x + 1.0, rect.min.y + 6.0),
            Vec2::new(3.0, rect.height() - 12.0),
        );
        painter.rect_filled(accent_bar, CornerRadius::same(2), Palette::MAGENTA_BORDER);
    }

    let mut content_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(10.0, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );

    let icon_color = if is_selected {
        Palette::MAGENTA_TEXT
    } else {
        Palette::TEXT_MUTED
    };
    let text_color = if is_selected {
        Palette::TEXT_PRIMARY
    } else {
        Palette::TEXT_SECONDARY
    };

    content_ui.label(
        RichText::new(cat.icon_glyph())
            .size(14.0)
            .color(icon_color),
    );
    content_ui.add_space(6.0);
    content_ui.add(
        egui::Label::new(
            RichText::new(cat.title())
                .size(12.5)
                .color(text_color)
                .strong(),
        )
        .truncate(),
    );

    if let Some(size_str) = cached_size {
        content_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(size_str)
                    .monospace()
                    .size(10.5)
                    .color(if is_selected {
                        Palette::MAGENTA_TEXT
                    } else {
                        Palette::TEXT_MUTED
                    }),
            );
        });
    }

    response.clicked()
}
