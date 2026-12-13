pub mod dialogs;
pub mod sidebar;
pub mod state;
pub mod theme;
pub mod workspace;

use crate::engine::{
    self, CleanProgress, CleanResult, DiskInfo, ScanCategory, ScanResult, TrashEmptyResult,
};
use dialogs::{CleanResultDialogAction, ConfirmDialogAction};
use eframe::egui::{self, Margin, Stroke};
use state::CinderAppState;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use theme::Palette;
use workspace::WorkspaceActions;

enum WorkerEvent {
    DiskInfoLoaded(DiskInfo),
    ScanCompleted {
        generation: u64,
        result: ScanResult,
    },
    CleanProgressUpdate(CleanProgress),
    CleanCompleted {
        category: ScanCategory,
        result: CleanResult,
        trash_size_bytes: u64,
    },
    TrashEmptied {
        result: TrashEmptyResult,
        remaining_trash_bytes: u64,
    },
}

pub struct CinderApp {
    state: CinderAppState,
    logo_texture: Option<egui::TextureHandle>,
    flame_texture: Option<egui::TextureHandle>,
    tx: Sender<WorkerEvent>,
    rx: Receiver<WorkerEvent>,
    scan_generation: u64,
}

impl CinderApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_artcraft_theme(&cc.egui_ctx);
        let logo_texture = theme::load_logo_texture(&cc.egui_ctx);
        let flame_texture = theme::load_flame_texture(&cc.egui_ctx);

        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            state: CinderAppState::default(),
            logo_texture,
            flame_texture,
            tx,
            rx,
            scan_generation: 0,
        };

        app.spawn_disk_info(cc.egui_ctx.clone());
        app.spawn_scan(ScanCategory::SmartScan, cc.egui_ctx.clone());
        app
    }

    fn spawn_disk_info(&self, ctx: egui::Context) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            let info = engine::get_disk_info();
            let _ = tx.send(WorkerEvent::DiskInfoLoaded(info));
            ctx.request_repaint();
        });
    }

    fn spawn_scan(&mut self, category: ScanCategory, ctx: egui::Context) {
        self.scan_generation += 1;
        let generation = self.scan_generation;
        self.state.is_scanning = true;
        self.state.error_message = None;

        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = engine::run_scan(category);
            let _ = tx.send(WorkerEvent::ScanCompleted { generation, result });
            ctx.request_repaint();
        });
    }

    fn spawn_clean(&mut self, ctx: egui::Context) {
        let items = self.state.selected_items_in_current_view();
        if items.is_empty() || self.state.is_cleaning {
            return;
        }
        let category = self.state.selected_category;
        let first_name = items
            .first()
            .map(|i| i.name.clone())
            .unwrap_or_else(|| "Preparing cleanup...".to_string());
        self.state.is_cleaning = true;
        self.state.clean_progress = Some(CleanProgress {
            current: 0,
            total: items.len(),
            current_item: first_name,
            freed_bytes: 0,
        });
        self.state.show_confirm_dialog = false;
        self.state.confirm_empty_trash_inline = false;
        self.state.last_trash_result = None;
        self.state.trash_size_bytes = None;
        self.state.error_message = None;

        let tx = self.tx.clone();
        thread::spawn(move || {
            let tx_prog = tx.clone();
            let ctx_prog = ctx.clone();
            let result = engine::run_clean_items_with_progress(&items, false, |progress| {
                let _ = tx_prog.send(WorkerEvent::CleanProgressUpdate(progress));
                ctx_prog.request_repaint();
            });
            let trash_size_bytes = engine::get_trash_size();
            let _ = tx.send(WorkerEvent::CleanCompleted {
                category,
                result,
                trash_size_bytes,
            });
            ctx.request_repaint();
        });
    }

    fn spawn_empty_trash(&mut self, ctx: egui::Context) {
        if self.state.is_emptying_trash {
            return;
        }
        self.state.is_emptying_trash = true;
        self.state.confirm_empty_trash_inline = false;

        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = engine::empty_trash();
            let remaining_trash_bytes = engine::get_trash_size();
            let _ = tx.send(WorkerEvent::TrashEmptied {
                result,
                remaining_trash_bytes,
            });
            ctx.request_repaint();
        });
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                WorkerEvent::DiskInfoLoaded(info) => {
                    self.state.disk_info = Some(info);
                }
                WorkerEvent::ScanCompleted { generation, result } => {
                    if generation == self.scan_generation {
                        self.state.apply_scan_result(result);
                    }
                }
                WorkerEvent::CleanProgressUpdate(progress) => {
                    self.state.clean_progress = Some(progress);
                }
                WorkerEvent::CleanCompleted {
                    category,
                    result,
                    trash_size_bytes,
                } => {
                    self.state.is_cleaning = false;
                    self.state.clean_progress = None;
                    self.state.last_clean_result = Some(result);
                    self.state.trash_size_bytes = Some(trash_size_bytes);
                    self.state.confirm_empty_trash_inline = false;
                    self.state.last_trash_result = None;
                    self.state.scan_cache.clear();
                    self.state.selected_keys.clear();
                    self.state.inspected_key = None;
                    self.spawn_disk_info(ctx.clone());
                    self.spawn_scan(category, ctx.clone());
                }
                WorkerEvent::TrashEmptied {
                    result,
                    remaining_trash_bytes,
                } => {
                    self.state.is_emptying_trash = false;
                    self.state.trash_size_bytes = Some(remaining_trash_bytes);
                    self.state.last_trash_result = Some(result);
                    self.spawn_disk_info(ctx.clone());
                }
            }
        }
    }
}

impl eframe::App for CinderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events(ctx);

        // Workstation keyboard shortcuts
        let mut focus_search = false;
        let mut shortcut_rescan = false;
        ctx.input(|i| {
            if i.modifiers.command && i.key_pressed(egui::Key::F) {
                focus_search = true;
            }
            if i.modifiers.command && i.key_pressed(egui::Key::R) {
                shortcut_rescan = true;
            }
            if i.key_pressed(egui::Key::Escape) {
                if self.state.show_confirm_dialog {
                    self.state.show_confirm_dialog = false;
                } else if self.state.last_clean_result.is_some() && !self.state.is_emptying_trash {
                    self.state.last_clean_result = None;
                    self.state.confirm_empty_trash_inline = false;
                    self.state.last_trash_result = None;
                } else {
                    self.state.inspected_key = None;
                }
            }
        });

        let mut selected_category_change: Option<ScanCategory> = None;
        let mut actions = WorkspaceActions::default();
        if shortcut_rescan && !self.state.is_scanning && !self.state.is_cleaning {
            actions.rescan = true;
        }

        // Left Sidebar
        egui::SidePanel::left("cinder_sidebar")
            .resizable(false)
            .exact_width(248.0)
            .frame(
                egui::Frame::new()
                    .fill(Palette::BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(14, 14)),
            )
            .show(ctx, |ui| {
                sidebar::show_sidebar(
                    ui,
                    &self.state,
                    self.logo_texture.as_ref(),
                    &mut selected_category_change,
                );
            });

        // Top Header Bar
        egui::TopBottomPanel::top("cinder_top_bar")
            .frame(
                egui::Frame::new()
                    .fill(Palette::BG_WINDOW)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(22, 14)),
            )
            .show(ctx, |ui| {
                workspace::show_top_header(ui, &mut self.state, focus_search, &mut actions);
            });

        // Bottom Action Bar
        egui::TopBottomPanel::bottom("cinder_bottom_bar")
            .frame(
                egui::Frame::new()
                    .fill(Palette::BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, Palette::BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(22, 12)),
            )
            .show(ctx, |ui| {
                workspace::show_bottom_action_bar(ui, &self.state, &mut actions);
            });

        // Main Central Workspace
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Palette::BG_WINDOW)
                    .inner_margin(Margin::symmetric(22, 18)),
            )
            .show(ctx, |ui| {
                workspace::show_workspace_body(
                    ui,
                    &mut self.state,
                    self.flame_texture.as_ref(),
                );
            });

        // Handle Sidebar Category Switch
        if let Some(cat) = selected_category_change {
            if cat != self.state.selected_category {
                self.state.selected_category = cat;
                self.state.search_query.clear();
                self.state.inspected_key = None;
                self.state.error_message = None;
                self.state.status_toast = None;
                if !self.state.scan_cache.contains_key(&cat) {
                    self.spawn_scan(cat, ctx.clone());
                }
            }
        }

        // Handle Rescan / Clean Actions
        if actions.rescan {
            self.state.status_toast = None;
            self.spawn_disk_info(ctx.clone());
            self.spawn_scan(self.state.selected_category, ctx.clone());
        }
        if actions.open_confirm_clean {
            self.state.show_confirm_dialog = true;
        }

        // Modals
        if self.state.show_confirm_dialog {
            let selected = self.state.selected_items_in_current_view();
            match dialogs::show_confirm_clean_dialog(ctx, &selected) {
                ConfirmDialogAction::Confirm => {
                    self.spawn_clean(ctx.clone());
                }
                ConfirmDialogAction::Cancel => {
                    self.state.show_confirm_dialog = false;
                }
                ConfirmDialogAction::None => {}
            }
        }

        if let Some(result) = self.state.last_clean_result.clone() {
            let last_trash = self.state.last_trash_result.clone();
            match dialogs::show_clean_result_dialog(
                ctx,
                &result,
                self.state.trash_size_bytes,
                self.state.confirm_empty_trash_inline,
                self.state.is_emptying_trash,
                last_trash.as_ref(),
            ) {
                CleanResultDialogAction::Dismiss => {
                    self.state.last_clean_result = None;
                    self.state.confirm_empty_trash_inline = false;
                    self.state.last_trash_result = None;
                }
                CleanResultDialogAction::RequestEmptyTrashConfirm => {
                    self.state.confirm_empty_trash_inline = true;
                }
                CleanResultDialogAction::CancelEmptyTrashConfirm => {
                    self.state.confirm_empty_trash_inline = false;
                }
                CleanResultDialogAction::ConfirmEmptyTrash => {
                    self.spawn_empty_trash(ctx.clone());
                }
                CleanResultDialogAction::None => {}
            }
        }
    }
}
