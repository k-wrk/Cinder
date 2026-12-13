use crate::engine::{self, CleanableItem, ScanCategory};
use crate::gui::state::{CinderAppState, SortOption};
use crate::gui::theme::{self, Palette};
use crate::scanners;
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use egui_phosphor::regular;

pub struct WorkspaceActions {
    pub rescan: bool,
    pub open_confirm_clean: bool,
}

impl Default for WorkspaceActions {
    fn default() -> Self {
        Self {
            rescan: false,
            open_confirm_clean: false,
        }
    }
}

fn shorten_home_path(path: &str) -> String {
    if let Some(home) = dirs::home_dir() {
        let home_str = home.to_string_lossy();
        if let Some(rest) = path.strip_prefix(home_str.as_ref()) {
            if rest.is_empty() {
                return "~".to_string();
            }
            if rest.starts_with('/') {
                return format!("~{}", rest);
            }
        }
    }
    path.to_string()
}

fn compact_action_label(action: &str) -> &str {
    match action {
        "SAFE CLEAN" => "SAFE",
        other => other,
    }
}

pub fn show_top_header(
    ui: &mut egui::Ui,
    state: &mut CinderAppState,
    focus_search: bool,
    actions: &mut WorkspaceActions,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(state.selected_category.title())
                    .size(18.0)
                    .strong()
                    .color(Palette::TEXT_PRIMARY),
            );
            ui.label(
                RichText::new(state.selected_category.subtitle())
                    .size(12.0)
                    .color(Palette::TEXT_SECONDARY),
            );
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let rescan_label = if state.is_scanning {
                "Scanning...".to_string()
            } else {
                format!("{} Rescan", regular::ARROWS_CLOCKWISE)
            };
            let rescan_btn = egui::Button::new(
                RichText::new(rescan_label)
                    .size(12.0)
                    .strong()
                    .color(Palette::TEXT_PRIMARY),
            )
            .fill(Palette::BG_ELEVATED)
            .stroke(Stroke::new(1.0_f32, Palette::BORDER))
            .corner_radius(CornerRadius::same(6))
            .min_size(Vec2::new(92.0, 30.0));

            if ui
                .add_enabled(!state.is_scanning && !state.is_cleaning, rescan_btn)
                .on_hover_text("Rescan current category (Cmd+R)")
                .clicked()
            {
                actions.rescan = true;
            }

            ui.add_space(6.0);

            // Search Box
            egui::Frame::new()
                .fill(Palette::BG_PANEL)
                .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(regular::MAGNIFYING_GLASS)
                                .size(13.5)
                                .color(Palette::TEXT_MUTED),
                        );
                        let edit = ui.add(
                            egui::TextEdit::singleline(&mut state.search_query)
                                .desired_width(210.0)
                                .frame(false)
                                .hint_text(
                                    RichText::new("Filter items... (Cmd+F)")
                                        .color(Palette::TEXT_MUTED),
                                ),
                        );
                        if focus_search {
                            edit.request_focus();
                        }
                        if !state.search_query.is_empty() {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(regular::X)
                                            .size(12.0)
                                            .color(Palette::TEXT_MUTED),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                state.search_query.clear();
                            }
                        }
                    });
                });
        });
    });
}

pub fn show_workspace_body(
    ui: &mut egui::Ui,
    state: &mut CinderAppState,
    logo_texture: Option<&egui::TextureHandle>,
) {
    // Optional Error Banner
    if let Some(err) = state.error_message.clone() {
        egui::Frame::new()
            .fill(Palette::ROSE_SOFT)
            .stroke(Stroke::new(1.0_f32, Palette::ROSE.gamma_multiply(0.6)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(err).size(12.0).color(Palette::ROSE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Dismiss")
                                        .size(11.0)
                                        .color(Palette::TEXT_PRIMARY),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            state.error_message = None;
                        }
                    });
                });
            });
        ui.add_space(12.0);
    }

    // 1. Summary Metric Cards Row
    show_summary_cards(ui, state);

    // Generous bottom margin below cards (ArtCraft clean visual separation)
    ui.add_space(22.0);

    // 2. Filter, Sort & Batch Selection Toolbar
    let filtered = state.filtered_items();
    let visible_count = filtered.len();
    let selected_count = state.selected_items_in_current_view().len();

    show_selection_toolbar(ui, state, visible_count, selected_count);

    ui.add_space(10.0);

    // 3. Main High-Density Item List (or Animated Cleaning View) + Optional Bottom Inspector
    let inspector_item = if state.is_cleaning {
        None
    } else {
        state.inspected_item()
    };
    let inspector_height = if inspector_item.is_some() { 76.0 } else { 0.0 };
    let list_height = (ui.available_height() - inspector_height).max(120.0);

    show_item_list(ui, state, &filtered, list_height, logo_texture);

    if let Some(item) = inspector_item {
        ui.add_space(8.0);
        show_item_inspector(ui, &item, state);
    }
}

fn show_summary_cards(ui: &mut egui::Ui, state: &CinderAppState) {
    let total_reclaimable = state
        .current_scan()
        .map(|s| s.total_size_formatted.as_str())
        .unwrap_or("—");
    let scan_subtitle = match state.current_scan() {
        Some(s) => format!("Scanned in {} ms", s.duration_ms),
        None if state.is_scanning => "Scanning...".to_string(),
        None => "Not scanned yet".to_string(),
    };

    let selected_bytes = state.selected_size_bytes();
    let selected_fmt = scanners::format_size(selected_bytes);
    let selected_sub = format!(
        "{} item(s) checked",
        state.selected_items_in_current_view().len()
    );

    let item_count = state
        .current_scan()
        .map(|s| s.items.len().to_string())
        .unwrap_or_else(|| "—".to_string());
    let item_sub = if !state.search_query.trim().is_empty() {
        format!("{} matching filter", state.filtered_items().len())
    } else {
        state.selected_category.title().to_string()
    };

    let total_width = ui.available_width();
    let gap = 12.0;
    let card_width = ((total_width - gap * 2.0) / 3.0).max(140.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        metric_card(
            ui,
            card_width,
            "Total Reclaimable",
            total_reclaimable,
            &scan_subtitle,
            Palette::MAGENTA_TEXT,
        );
        metric_card(
            ui,
            card_width,
            "Selected to Clean",
            &selected_fmt,
            &selected_sub,
            Palette::CYAN,
        );
        metric_card(
            ui,
            card_width,
            "Items Found",
            &item_count,
            &item_sub,
            Palette::TEXT_PRIMARY,
        );
    });
}

fn metric_card(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    value: &str,
    subtitle: &str,
    accent: Color32,
) {
    egui::Frame::new()
        .fill(Palette::BG_PANEL)
        .stroke(Stroke::new(1.0_f32, Palette::BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(width - 28.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(
                    RichText::new(label)
                        .size(11.0)
                        .strong()
                        .color(Palette::TEXT_SECONDARY),
                );
                ui.label(
                    RichText::new(value)
                        .monospace()
                        .size(20.0)
                        .strong()
                        .color(accent),
                );
                ui.label(
                    RichText::new(subtitle)
                        .size(11.0)
                        .color(Palette::TEXT_MUTED),
                );
            });
        });
}

fn show_selection_toolbar(
    ui: &mut egui::Ui,
    state: &mut CinderAppState,
    visible_count: usize,
    selected_count: usize,
) {
    ui.horizontal(|ui| {
        // Left: count + Selected Only toggle
        ui.label(
            RichText::new(format!(
                "{} item(s) shown  •  {} selected",
                visible_count, selected_count
            ))
            .size(12.0)
            .color(Palette::TEXT_SECONDARY),
        );

        ui.add_space(6.0);

        let sel_only_active = state.show_selected_only;
        if toggle_chip(
            ui,
            &format!("{} Selected Only", regular::FUNNEL),
            sel_only_active,
            Palette::MAGENTA_TEXT,
            Palette::MAGENTA_SOFT,
            Palette::MAGENTA_BORDER,
        ) {
            state.show_selected_only = !state.show_selected_only;
        }

        // Right: Sort chips + Batch actions
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            if action_chip(ui, "Deselect All") {
                state.deselect_all_visible();
            }
            if action_chip(ui, "Safe Only") {
                state.select_safe_only_visible();
            }
            if action_chip(ui, "Select All") {
                state.select_all_visible();
            }

            // Hairline vertical separator
            let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 16.0), Sense::hover());
            ui.painter().rect_filled(sep_rect, 0.0, Palette::BORDER);

            let name_label = if state.sort_by == SortOption::Name && !state.sort_ascending {
                "Name Z-A"
            } else {
                "Name A-Z"
            };
            if toggle_chip(
                ui,
                name_label,
                state.sort_by == SortOption::Name,
                Palette::CYAN,
                Palette::CYAN_SOFT,
                Palette::CYAN,
            ) {
                state.set_sort_by(SortOption::Name);
            }

            let size_label = if state.sort_by == SortOption::Size && state.sort_ascending {
                format!("Size {}", regular::ARROW_UP)
            } else {
                format!("Size {}", regular::ARROW_DOWN)
            };
            if toggle_chip(
                ui,
                &size_label,
                state.sort_by == SortOption::Size,
                Palette::CYAN,
                Palette::CYAN_SOFT,
                Palette::CYAN,
            ) {
                state.set_sort_by(SortOption::Size);
            }
        });
    });
}

fn toggle_chip(
    ui: &mut egui::Ui,
    text: &str,
    active: bool,
    active_fg: Color32,
    active_bg: Color32,
    active_border: Color32,
) -> bool {
    let (fg, bg, border) = if active {
        (active_fg, active_bg, active_border)
    } else {
        (Palette::TEXT_SECONDARY, Palette::BG_PANEL, Palette::BORDER)
    };

    let btn = egui::Button::new(RichText::new(text).size(11.5).strong().color(fg))
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(5))
        .min_size(Vec2::new(0.0, 24.0));

    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn action_chip(ui: &mut egui::Ui, text: &str) -> bool {
    let btn = egui::Button::new(
        RichText::new(text)
            .size(11.5)
            .color(Palette::TEXT_PRIMARY),
    )
    .fill(Palette::BG_PANEL)
    .stroke(Stroke::new(1.0_f32, Palette::BORDER))
    .corner_radius(CornerRadius::same(5))
    .min_size(Vec2::new(0.0, 24.0));

    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn show_cleaning_animation_panel(
    ui: &mut egui::Ui,
    state: &CinderAppState,
    max_height: f32,
    logo_texture: Option<&egui::TextureHandle>,
) {
    // Request continuous smooth repaint for the pulsing logo aura
    ui.ctx().request_repaint();

    let (box_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), max_height), Sense::hover());
    let painter = ui.painter();
    painter.rect(
        box_rect,
        CornerRadius::same(8),
        Palette::BG_PANEL,
        Stroke::new(1.0_f32, Palette::BORDER),
        egui::StrokeKind::Inside,
    );

    let t = ui.input(|i| i.time) as f32;
    let center = Pos2::new(box_rect.center().x, box_rect.center().y - 60.0);

    // Two staggered expanding magenta pulse rings with generous breathing room around the flame
    for ring_idx in 0..2 {
        let phase = (t * 0.65 + (ring_idx as f32) * 0.5) % 1.0;
        let radius = 40.0 + phase * 24.0;
        let alpha = ((1.0 - phase).powf(1.5) * 155.0) as u8;
        let ring_color = Color32::from_rgba_unmultiplied(0xC0, 0x26, 0xD3, alpha);
        painter.circle_stroke(center, radius, Stroke::new(1.5_f32, ring_color));
    }

    // Subtle soft ambient magenta glow behind the flame
    let breathe = 0.5 + 0.5 * (t * 3.0).sin();
    let glow_alpha = (22.0 + breathe * 22.0) as u8;
    painter.circle_filled(
        center,
        42.0,
        Color32::from_rgba_unmultiplied(0x8B, 0x00, 0x8B, glow_alpha),
    );

    // Centered floating 60x60 faceted flame (ample padding inside the 40-64px rings)
    let flame_size = 60.0;
    let flame_rect = Rect::from_center_size(center, Vec2::splat(flame_size));
    if let Some(tex) = logo_texture {
        let mut flame_ui = ui.new_child(egui::UiBuilder::new().max_rect(flame_rect));
        flame_ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(flame_size)));
    } else {
        painter.circle_filled(center, 24.0, Palette::MAGENTA_DARK);
    }

    // Text + live progress bar positioned cleanly BELOW the outermost pulse ring (max radius = 64)
    let info_top_y = center.y + 78.0;
    let info_rect = Rect::from_min_size(
        Pos2::new(box_rect.center().x - 190.0, info_top_y),
        Vec2::new(380.0, 96.0),
    );
    let mut info_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(info_rect)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    info_ui.spacing_mut().item_spacing.y = 6.0;

    info_ui.label(
        RichText::new("Cleaning selected items...")
            .size(15.0)
            .strong()
            .color(Palette::TEXT_PRIMARY),
    );

    let (current, total, item_label, freed_bytes) = match &state.clean_progress {
        Some(p) => (p.current, p.total.max(1), p.current_item.as_str(), p.freed_bytes),
        None => (0, 1, "Preparing cleanup...", 0),
    };

    info_ui.add(
        egui::Label::new(
            RichText::new(item_label)
                .monospace()
                .size(11.5)
                .color(Palette::TEXT_SECONDARY),
        )
        .truncate(),
    );

    info_ui.add_space(2.0);

    // Sleek 6px magenta progress bar
    let bar_desired = Vec2::new(320.0, 6.0);
    let (bar_rect, _) = info_ui.allocate_exact_size(bar_desired, Sense::hover());
    let bar_painter = info_ui.painter();
    bar_painter.rect_filled(bar_rect, CornerRadius::same(3), Palette::BG_ELEVATED);

    let fraction = if total > 0 {
        (current as f32 / total as f32).clamp(0.08, 1.0)
    } else {
        0.15
    };
    let fill_rect = Rect::from_min_size(
        bar_rect.min,
        Vec2::new(bar_rect.width() * fraction, bar_rect.height()),
    );
    bar_painter.rect_filled(fill_rect, CornerRadius::same(3), Palette::MAGENTA_BORDER);

    let stats = format!(
        "{} / {} item(s)  •  {} moved to Trash",
        current,
        total,
        scanners::format_size(freed_bytes)
    );
    info_ui.label(
        RichText::new(stats)
            .monospace()
            .size(11.5)
            .color(Palette::MAGENTA_TEXT),
    );
}

fn show_item_list(
    ui: &mut egui::Ui,
    state: &mut CinderAppState,
    items: &[CleanableItem],
    max_height: f32,
    logo_texture: Option<&egui::TextureHandle>,
) {
    if state.is_cleaning {
        show_cleaning_animation_panel(ui, state, max_height, logo_texture);
        return;
    }

    if state.is_scanning && state.current_scan().is_none() {
        let (box_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), max_height), Sense::hover());
        ui.painter().rect(
            box_rect,
            CornerRadius::same(8),
            Palette::BG_PANEL,
            Stroke::new(1.0_f32, Palette::BORDER),
            egui::StrokeKind::Inside,
        );

        let content_rect = Rect::from_center_size(box_rect.center(), Vec2::new(320.0, 64.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        child.add(egui::Spinner::new().size(24.0).color(Palette::MAGENTA_TEXT));
        child.add_space(10.0);
        child.label(
            RichText::new(format!("Scanning {}...", state.selected_category.title()))
                .size(13.0)
                .color(Palette::TEXT_SECONDARY),
        );
        return;
    }

    let mut effective_height = max_height;

    // Sleek inline scanning strip when rescanning an already-populated category
    if state.is_scanning {
        egui::Frame::new()
            .fill(Palette::MAGENTA_SOFT)
            .stroke(Stroke::new(1.0_f32, Palette::MAGENTA_BORDER.gamma_multiply(0.6)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(13.0).color(Palette::MAGENTA_TEXT));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "Rescanning {}...",
                            state.selected_category.title()
                        ))
                        .size(12.0)
                        .color(Palette::TEXT_PRIMARY),
                    );
                });
            });
        ui.add_space(6.0);
        effective_height = (effective_height - 36.0).max(100.0);
    }

    if items.is_empty() {
        let (box_rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), effective_height),
            Sense::hover(),
        );
        ui.painter().rect(
            box_rect,
            CornerRadius::same(8),
            Palette::BG_PANEL,
            Stroke::new(1.0_f32, Palette::BORDER),
            egui::StrokeKind::Inside,
        );
        let msg = if state.show_selected_only {
            "No selected items in this view".to_string()
        } else if !state.search_query.trim().is_empty() {
            format!("No items match \"{}\"", state.search_query.trim())
        } else {
            format!("Everything looks clean in {}", state.selected_category.title())
        };
        ui.painter().text(
            box_rect.center(),
            egui::Align2::CENTER_CENTER,
            msg,
            egui::FontId::proportional(13.5),
            Palette::TEXT_SECONDARY,
        );
        return;
    }

    let is_smart_scan = state.selected_category == ScanCategory::SmartScan;

    egui::ScrollArea::vertical()
        .id_salt("main_item_list")
        .max_height(effective_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for item in items {
                let key = item.unique_key();
                let is_checked = state.selected_keys.contains(&key);
                let is_inspected = state.inspected_key.as_deref() == Some(key.as_str());

                let (toggle, inspect) =
                    draw_item_row(ui, item, is_checked, is_inspected, is_smart_scan);
                if toggle {
                    state.toggle_item(item);
                }
                if inspect {
                    state.inspected_key = if is_inspected { None } else { Some(key) };
                }
            }
        });
}

fn draw_item_row(
    ui: &mut egui::Ui,
    item: &CleanableItem,
    is_checked: bool,
    is_inspected: bool,
    is_smart_scan: bool,
) -> (bool, bool) {
    let row_height = 46.0;
    let total_width = (ui.available_width() - 4.0).max(200.0);
    let (row_rect, row_resp) =
        ui.allocate_exact_size(Vec2::new(total_width, row_height), Sense::click());

    // Skip painting completely off-screen rows inside ScrollArea
    if !ui.is_rect_visible(row_rect) {
        return (false, false);
    }

    let bg = if is_inspected {
        Palette::BG_HOVER
    } else if is_checked {
        Palette::BG_ELEVATED
    } else if row_resp.hovered() {
        Palette::BG_ELEVATED.gamma_multiply(0.85)
    } else {
        Palette::BG_PANEL
    };

    let border_color = if is_inspected {
        Palette::CYAN.gamma_multiply(0.7)
    } else if is_checked {
        Palette::MAGENTA_BORDER.gamma_multiply(0.75)
    } else {
        Palette::BORDER_SUBTLE
    };

    let painter = ui.painter();
    painter.rect(
        row_rect,
        CornerRadius::same(7),
        bg,
        Stroke::new(1.0_f32, border_color),
        egui::StrokeKind::Inside,
    );

    // Deterministic 3-zone horizontal split (zero overlap guaranteed)
    let pad_x = 12.0;
    let cb_size = 16.0;
    let cb_rect = Rect::from_center_size(
        Pos2::new(row_rect.min.x + pad_x + cb_size * 0.5, row_rect.center().y),
        Vec2::splat(cb_size),
    );
    let cb_hit_rect = cb_rect.expand(6.0);
    let cb_resp = ui.interact(
        cb_hit_rect,
        ui.id().with(("cb", &item.id, &item.path)),
        Sense::click(),
    );

    if cb_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if is_checked {
        painter.rect(
            cb_rect,
            CornerRadius::same(4),
            Palette::MAGENTA_DARK,
            Stroke::new(1.0_f32, Palette::MAGENTA_BORDER),
            egui::StrokeKind::Inside,
        );
        painter.text(
            cb_rect.center(),
            egui::Align2::CENTER_CENTER,
            regular::CHECK,
            egui::FontId::proportional(11.5),
            Color32::WHITE,
        );
    } else {
        painter.rect(
            cb_rect,
            CornerRadius::same(4),
            Palette::BG_WINDOW,
            Stroke::new(1.0_f32, Palette::BORDER),
            egui::StrokeKind::Inside,
        );
    }

    // Right column: right-aligned monospace size + compact 20px pill badge
    let size_col_width = 88.0;
    let size_right_x = row_rect.max.x - pad_x;
    let badge_right_x = size_right_x - size_col_width - 10.0;

    let size_color = if is_checked {
        Palette::TEXT_PRIMARY
    } else {
        Palette::TEXT_SECONDARY
    };
    painter.text(
        Pos2::new(size_right_x, row_rect.center().y),
        egui::Align2::RIGHT_CENTER,
        &item.size_formatted,
        egui::FontId::monospace(12.5),
        size_color,
    );

    let (a_fg, a_bg, a_border) = if !item.safe_to_clean {
        (
            Palette::AMBER,
            Palette::AMBER_SOFT,
            Palette::AMBER.gamma_multiply(0.5),
        )
    } else if item.action_type.starts_with("CLI") {
        (
            Palette::CYAN,
            Palette::CYAN_SOFT,
            Palette::CYAN.gamma_multiply(0.5),
        )
    } else {
        (
            Palette::EMERALD,
            Palette::EMERALD_SOFT,
            Palette::EMERALD.gamma_multiply(0.45),
        )
    };

    let badge_rect = theme::paint_compact_badge_right(
        ui,
        badge_right_x,
        row_rect.center().y,
        compact_action_label(&item.action_type),
        a_fg,
        a_bg,
        a_border,
    );

    // Middle column: strictly bounded between checkbox and badge, intersected with ScrollArea clip rect!
    let middle_min_x = cb_rect.max.x + 12.0;
    let middle_max_x = (badge_rect.min.x - 14.0).max(middle_min_x + 40.0);
    let middle_rect = Rect::from_min_max(
        Pos2::new(middle_min_x, row_rect.min.y + 6.0),
        Pos2::new(middle_max_x, row_rect.max.y - 6.0),
    );

    let mut middle_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(middle_rect)
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
    );
    // CRITICAL: intersect with parent ScrollArea clip_rect so scrolled rows NEVER bleed out!
    middle_ui.set_clip_rect(middle_rect.intersect(ui.clip_rect()));
    middle_ui.spacing_mut().item_spacing.y = 2.0;

    // Line 1: Clean item name only
    middle_ui.add(
        egui::Label::new(
            RichText::new(&item.name)
                .size(13.0)
                .strong()
                .color(Palette::TEXT_PRIMARY),
        )
        .truncate(),
    );

    // Line 2: Compact subtitle (optional category prefix in Smart Scan + ~/shortened path)
    let short_path = shorten_home_path(&item.path);
    let subtitle = if is_smart_scan {
        format!(
            "{}  ·  {}",
            engine::category_display_name(&item.category),
            short_path
        )
    } else if let Some(sub) = item
        .subcategory
        .as_deref()
        .filter(|s| s.len() <= 18 && !item.path.ends_with(s))
    {
        format!("{}  ·  {}", sub, short_path)
    } else {
        short_path
    };

    middle_ui.add(
        egui::Label::new(
            RichText::new(subtitle)
                .monospace()
                .size(11.0)
                .color(Palette::TEXT_MUTED),
        )
        .truncate(),
    );

    let toggle = cb_resp.clicked();
    let inspect = row_resp.clicked() && !toggle;
    (toggle, inspect)
}

fn show_item_inspector(
    ui: &mut egui::Ui,
    item: &CleanableItem,
    state: &mut CinderAppState,
) {
    egui::Frame::new()
        .fill(Palette::BG_SIDEBAR)
        .stroke(Stroke::new(1.0_f32, Palette::BORDER))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let actions_width = 250.0;
                let info_width = (ui.available_width() - actions_width).max(160.0);

                ui.allocate_ui_with_layout(
                    Vec2::new(info_width, 40.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("INSPECTOR")
                                    .size(10.0)
                                    .strong()
                                    .color(Palette::CYAN),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&item.name)
                                        .size(12.5)
                                        .strong()
                                        .color(Palette::TEXT_PRIMARY),
                                )
                                .truncate(),
                            );
                            let (safety_text, safety_color) = if item.safe_to_clean {
                                ("Safe to clean", Palette::EMERALD)
                            } else {
                                ("Review before cleaning", Palette::AMBER)
                            };
                            ui.label(
                                RichText::new(format!("• {}", safety_text))
                                    .size(11.0)
                                    .color(safety_color),
                            );
                        });

                        ui.add(
                            egui::Label::new(
                                RichText::new(&item.path)
                                    .monospace()
                                    .size(11.0)
                                    .color(Palette::TEXT_SECONDARY),
                            )
                            .truncate(),
                        );
                    },
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if action_chip(ui, regular::X) {
                        state.inspected_key = None;
                    }
                    if action_chip(ui, &format!("{} Copy Path", regular::COPY)) {
                        ui.ctx().copy_text(item.path.clone());
                        state.status_toast = Some("Path copied to clipboard".to_string());
                    }
                    if action_chip(ui, &format!("{} Finder", regular::FOLDER_OPEN)) {
                        engine::reveal_in_finder(&item.path);
                    }
                });
            });
        });
}

pub fn show_bottom_action_bar(
    ui: &mut egui::Ui,
    state: &CinderAppState,
    actions: &mut WorkspaceActions,
) {
    let selected_count = state.selected_items_in_current_view().len();
    let selected_bytes = state.selected_size_bytes();
    let selected_fmt = scanners::format_size(selected_bytes);
    let can_clean = selected_count > 0 && !state.is_cleaning && !state.is_scanning;

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let headline = if selected_count > 0 {
                format!("{} item(s) selected  •  {}", selected_count, selected_fmt)
            } else {
                "No items selected".to_string()
            };
            ui.label(
                RichText::new(headline)
                    .size(13.5)
                    .strong()
                    .color(Palette::TEXT_PRIMARY),
            );
            let sub = state
                .status_toast
                .as_deref()
                .unwrap_or("Files are safely moved to macOS Trash (~/.Trash)");
            ui.label(RichText::new(sub).size(11.5).color(Palette::TEXT_MUTED));
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if state.is_cleaning {
                "Cleaning...".to_string()
            } else {
                format!("{}  Clean Selected ({})", regular::TRASH, selected_fmt)
            };

            let (fill, stroke, text_color) = if can_clean {
                (
                    Palette::MAGENTA_DARK,
                    Stroke::new(1.0_f32, Palette::MAGENTA_BORDER),
                    Color32::WHITE,
                )
            } else {
                (
                    Palette::BG_ELEVATED,
                    Stroke::new(1.0_f32, Palette::BORDER),
                    Palette::TEXT_MUTED,
                )
            };

            let btn =
                egui::Button::new(RichText::new(label).size(13.0).strong().color(text_color))
                    .fill(fill)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(8))
                    .min_size(Vec2::new(196.0, 36.0));

            let resp = ui.add_enabled(can_clean, btn);
            if can_clean && resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                actions.open_confirm_clean = true;
            }
        });
    });
}
