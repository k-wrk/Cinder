use cinder::gui::{theme, CinderApp};
use eframe::egui;

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Cinder — macOS Storage Utility")
        .with_inner_size([1160.0, 760.0])
        .with_min_inner_size([920.0, 620.0]);

    if let Some(icon) = theme::app_icon_data() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Cinder",
        options,
        Box::new(|cc| Ok(Box::new(CinderApp::new(cc)))),
    )
}
