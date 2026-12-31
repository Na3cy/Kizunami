use tauri::{AppHandle, Manager};

pub fn open(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main")
        && let Err(error) = restore(&window)
    {
        eprintln!("Could not bring Kizunami forward. Try the taskbar. {error}");
    }
}

fn restore(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    if window.is_minimized()? {
        window.unminimize()?;
    }
    window.set_focus()
}
