#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::PathBuf;

use bouture::ui::app::App;
use eframe::egui;

fn main() -> eframe::Result {
    let folder = std::env::args_os().nth(1).map(PathBuf::from).filter(|p| p.is_dir());
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Bouture")
        .with_inner_size([1240.0, 740.0])
        .with_min_inner_size([980.0, 600.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")) {
        viewport = viewport.with_icon(icon);
    }
    let open = |renderer| {
        let options =
            eframe::NativeOptions { viewport: viewport.clone(), centered: true, renderer, ..Default::default() };
        let folder = folder.clone();
        eframe::run_native("Bouture", options, Box::new(|cc| Ok(Box::new(App::new(cc, folder)))))
    };
    let result = open(eframe::Renderer::Glow);
    // Sans pilote OpenGL (machine virtuelle, bureau à distance), Windows sait toujours dessiner avec DirectX 12.
    #[cfg(windows)]
    let result = result.or_else(|_| open(eframe::Renderer::Wgpu));
    if let Err(e) = &result {
        // Sans console, seule une boîte de dialogue peut expliquer l'échec.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Bouture")
            .set_description(format!(
                "La fenêtre n'a pas pu s'ouvrir. Mettez à jour le pilote de votre carte graphique, puis relancez Bouture.\n\n{e}"
            ))
            .show();
    }
    result
}
