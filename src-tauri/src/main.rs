#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;
mod window;

#[derive(Debug, thiserror::Error)]
enum StartupError {
    #[error("Could not open Kizunami. Check WebView2 and try again. {0}")]
    Window(#[from] tauri::Error),
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::open(app)
        }))
        .setup(|app| {
            tray::install(app.handle())?;
            Ok(())
        });
    if let Err(error) = app.run(tauri::generate_context!()) {
        eprintln!("{}", StartupError::from(error));
        std::process::exit(1);
    }
}
