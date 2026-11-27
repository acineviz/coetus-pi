mod models;
mod scanner;
mod settings;
mod ui;

use eframe::egui;
use settings::{parse_resolution, settings_path, Settings};

fn main() -> eframe::Result<()> {
    let path = settings_path();
    let settings = Settings::load(&path).unwrap_or_else(|error| {
        eprintln!("Could not load settings from {}: {error}", path.display());
        Settings::default()
    });

    let (width, height) = parse_resolution(&settings.resolution).unwrap_or((1280.0, 720.0));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Coetus Pi")
            .with_inner_size([width, height])
            .with_min_inner_size([640.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Coetus Pi",
        options,
        Box::new(move |_cc| Ok(Box::new(ui::CoetusApp::new(settings)))),
    )
}
