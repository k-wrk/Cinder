use crate::engine::{CleanResult, CleanableItem, TrashEmptyResult};
use crate::gui::theme::Palette;
use crate::scanners;
use eframe::egui::{self, Align2, Color32, CornerRadius, Margin, RichText, Stroke};
use egui_phosphor::regular;

pub enum ConfirmDialogAction {
    None,
    Confirm,
    Cancel,
}

pub enum CleanResultDialogAction {
    None,
    Dismiss,
    RequestEmptyTrashConfirm,
    ConfirmEmptyTrash,
    CancelEmptyTrashConfirm,
}

pub fn show_confirm_clean_dialog(
    ctx: &egui::Context,
    selected_items: &[CleanableItem],
) -> ConfirmDialogAction {
    let mut action = ConfirmDialogAction::None;
    let total_bytes: u64 = selected_items.iter().map(|i| i.size_bytes).sum();
    let total_fmt = scanners::format_size(total_bytes);
    let has_review = selected_items.iter().any(|i| !i.safe_to_clean);

    // Dimmed modal backdrop
    egui::Area::new(egui::Id::new("confirm_backdrop"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let screen = ctx.screen_rect();
            ui.allocate_rect(screen, egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
        });

    egui::Window::new("Move Selected Items to Trash?")
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size([440.0, 0.0])
        .order(egui::Order::Foreground)
        .frame(
            egui::Frame::new()
                .fill(Palette::BG_PANEL)
                .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Move Selected Items to Trash?")
                    .size(16.0)
                    .strong()
                    .color(Palette::TEXT_PRIMARY),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "Cinder will safely clean {} item(s) and free up to {} (moving deleted files to ~/.Trash).",
                    selected_items.len(),
                    total_fmt
                ))
                .size(13.0)
                .color(Palette::TEXT_SECONDARY),
            );

            if has_review {
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(Palette::AMBER_SOFT)
                    .stroke(Stroke::new(1.0_f32, Palette::AMBER.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} Selection includes user files, AI models, or applications. Please verify before continuing.",
                                egui_phosphor::regular::WARNING
                            ))
                                .size(12.0)
                                .color(Palette::AMBER),
                        );
                    });
            }

            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let confirm_btn = egui::Button::new(
                        RichText::new(format!("Clean {}", total_fmt))
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(Palette::MAGENTA_DARK)
                    .stroke(Stroke::new(1.0_f32, Palette::MAGENTA_BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(egui::vec2(120.0, 32.0));

                    if ui.add(confirm_btn).clicked() {
                        action = ConfirmDialogAction::Confirm;
                    }

                    ui.add_space(6.0);

                    let cancel_btn = egui::Button::new(
                        RichText::new("Cancel").color(Palette::TEXT_SECONDARY),
                    )
                    .fill(Palette::BG_ELEVATED)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(egui::vec2(84.0, 32.0));

                    if ui.add(cancel_btn).clicked() {
                        action = ConfirmDialogAction::Cancel;
                    }
                });
            });
        });

    action
}

pub fn show_clean_result_dialog(
    ctx: &egui::Context,
    result: &CleanResult,
    trash_size_bytes: Option<u64>,
    confirm_empty_trash_inline: bool,
    is_emptying_trash: bool,
    last_trash_result: Option<&TrashEmptyResult>,
) -> CleanResultDialogAction {
    let mut action = CleanResultDialogAction::None;

    egui::Area::new(egui::Id::new("result_backdrop"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            let screen = ctx.screen_rect();
            ui.allocate_rect(screen, egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
        });

    egui::Window::new("Cleanup Result")
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size([490.0, 0.0])
        .order(egui::Order::Foreground)
        .frame(
            egui::Frame::new()
                .fill(Palette::BG_PANEL)
                .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            let (title, accent) = if result.success {
                ("Cleanup Complete", Palette::EMERALD)
            } else {
                ("Cleanup Finished with Warnings", Palette::AMBER)
            };

            ui.label(
                RichText::new(title)
                    .size(16.0)
                    .strong()
                    .color(accent),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Moved {} across {} item(s) to macOS Trash.",
                    result.freed_formatted, result.cleaned_count
                ))
                .size(13.5)
                .strong()
                .color(Palette::TEXT_PRIMARY),
            );

            if !result.messages.is_empty() || !result.errors.is_empty() {
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(Palette::BG_WINDOW)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(145.0)
                            .show(ui, |ui| {
                                for msg in &result.messages {
                                    ui.label(
                                        RichText::new(msg)
                                            .monospace()
                                            .size(11.0)
                                            .color(Palette::TEXT_SECONDARY),
                                    );
                                }
                                for err in &result.errors {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}",
                                            regular::X_CIRCLE,
                                            err
                                        ))
                                        .monospace()
                                        .size(11.0)
                                        .color(Palette::ROSE),
                                    );
                                }
                            });
                    });
            }

            // Trash Callout: offer permanent Empty Trash whenever items were cleaned or Trash > 0
            let show_empty_trash_option =
                result.cleaned_count > 0 || trash_size_bytes.unwrap_or(0) > 0;
            let known_trash_fmt = trash_size_bytes
                .filter(|&b| b > 0)
                .map(scanners::format_size);

            ui.add_space(12.0);
            if let Some(trash_res) = last_trash_result {
                let (bg, border, fg, text) = if trash_res.errors.is_empty() {
                    let msg = if trash_res.freed_bytes > 0 {
                        format!(
                            "{} Trash emptied — permanently freed {} ({} item(s)).",
                            regular::CHECK_CIRCLE,
                            trash_res.freed_formatted,
                            trash_res.removed_count
                        )
                    } else {
                        format!("{} macOS Trash emptied successfully.", regular::CHECK_CIRCLE)
                    };
                    (
                        Palette::EMERALD_SOFT,
                        Palette::EMERALD.gamma_multiply(0.5),
                        Palette::EMERALD,
                        msg,
                    )
                } else {
                    (
                        Palette::AMBER_SOFT,
                        Palette::AMBER.gamma_multiply(0.5),
                        Palette::AMBER,
                        format!(
                            "{} Could not fully empty Trash: {}",
                            regular::WARNING,
                            trash_res.errors.first().cloned().unwrap_or_default()
                        ),
                    )
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(text).size(12.0).color(fg));
                    });
            } else if is_emptying_trash {
                egui::Frame::new()
                    .fill(Palette::BG_ELEVATED)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(13.0).color(Palette::MAGENTA_TEXT));
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("Emptying macOS Trash...")
                                    .size(12.0)
                                    .color(Palette::TEXT_PRIMARY),
                            );
                        });
                    });
            } else if show_empty_trash_option {
                let (bg, border) = if confirm_empty_trash_inline {
                    (Palette::ROSE_SOFT, Palette::ROSE.gamma_multiply(0.6))
                } else {
                    (Palette::BG_ELEVATED, Palette::BORDER)
                };
                egui::Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0_f32, border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if confirm_empty_trash_inline {
                            let warn_text = match &known_trash_fmt {
                                Some(fmt) => format!(
                                    "{} Permanently delete everything in macOS Trash ({})? This cannot be undone.",
                                    regular::WARNING,
                                    fmt
                                ),
                                None => format!(
                                    "{} Permanently empty macOS Trash? This cannot be undone.",
                                    regular::WARNING
                                ),
                            };
                            ui.label(
                                RichText::new(warn_text)
                                    .size(12.0)
                                    .color(Palette::ROSE),
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                let confirm_btn = egui::Button::new(
                                    RichText::new(format!(
                                        "{} Confirm Empty Trash",
                                        regular::TRASH
                                    ))
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::WHITE),
                                )
                                .fill(Palette::ROSE)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(5))
                                .min_size(egui::vec2(0.0, 26.0));
                                if ui.add(confirm_btn).clicked() {
                                    action = CleanResultDialogAction::ConfirmEmptyTrash;
                                }

                                let keep_btn = egui::Button::new(
                                    RichText::new("Keep in Trash")
                                        .size(11.5)
                                        .color(Palette::TEXT_SECONDARY),
                                )
                                .fill(Palette::BG_PANEL)
                                .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                                .corner_radius(CornerRadius::same(5))
                                .min_size(egui::vec2(0.0, 26.0));
                                if ui.add(keep_btn).clicked() {
                                    action = CleanResultDialogAction::CancelEmptyTrashConfirm;
                                }
                            });
                        } else {
                            let prompt = match &known_trash_fmt {
                                Some(fmt) => format!(
                                    "{} Trash currently holds {}. Empty Trash to reclaim disk space now?",
                                    regular::TRASH,
                                    fmt
                                ),
                                None => format!(
                                    "{} Items were moved to macOS Trash. Empty Trash to permanently reclaim disk space?",
                                    regular::TRASH
                                ),
                            };
                            ui.label(
                                RichText::new(prompt)
                                    .size(12.0)
                                    .color(Palette::TEXT_SECONDARY),
                            );
                        }
                    });
            }

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                // Left side: Empty Trash trigger button
                if show_empty_trash_option
                    && last_trash_result.is_none()
                    && !is_emptying_trash
                    && !confirm_empty_trash_inline
                {
                    let btn_label = match &known_trash_fmt {
                        Some(fmt) => format!("{} Empty Trash ({})", regular::TRASH, fmt),
                        None => format!("{} Empty Trash", regular::TRASH),
                    };
                    let empty_btn = egui::Button::new(
                        RichText::new(btn_label)
                            .size(12.0)
                            .strong()
                            .color(Palette::TEXT_PRIMARY),
                    )
                    .fill(Palette::BG_ELEVATED)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(egui::vec2(0.0, 32.0));

                    if ui.add(empty_btn).clicked() {
                        action = CleanResultDialogAction::RequestEmptyTrashConfirm;
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let done_btn = egui::Button::new(
                        RichText::new("Done").strong().color(Color32::WHITE),
                    )
                    .fill(Palette::MAGENTA_DARK)
                    .stroke(Stroke::new(1.0_f32, Palette::MAGENTA_BORDER))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(egui::vec2(96.0, 32.0));

                    if ui.add_enabled(!is_emptying_trash, done_btn).clicked() {
                        action = CleanResultDialogAction::Dismiss;
                    }
                });
            });
        });

    action
}
