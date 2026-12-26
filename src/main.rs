#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod config;
mod os;
mod ui;

use app::SoundDashboardApp;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

fn main() -> eframe::Result<()> {
    // Inicializar COM en el hilo principal (STA requerido por eframe/Win32 y Core Audio)
    let com_hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };

    let icon = egui::IconData {
        rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
        width: 64,
        height: 64,
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Sound Dashboard")
            .with_inner_size([1160.0, 560.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Sound Dashboard",
        native_options,
        Box::new(|cc| Ok(Box::new(SoundDashboardApp::new(cc)))),
    );

    if com_hr.is_ok() {
        unsafe { CoUninitialize() };
    }

    result
}
