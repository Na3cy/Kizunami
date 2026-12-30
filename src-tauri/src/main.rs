#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[derive(Debug, thiserror::Error)]
enum StartupError {
    #[error("Could not open Kizunami. Check WebView2 and try again. {0}")]
    Window(#[from] tauri::Error),
}

fn main() {
    if let Err(error) = tauri::Builder::default().run(tauri::generate_context!()) {
        eprintln!("{}", StartupError::from(error));
        std::process::exit(1);
    }
}
