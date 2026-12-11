mod engine;
mod generators;
mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1150.0, 740.0]),
        ..Default::default()
    };
    eframe::run_native(
        "PBR Texture Generator",
        options,
        Box::new(|cc| Box::new(ui::App::new(cc))),
    )
}
