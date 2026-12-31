use std::io::Cursor;
use tauri::AppHandle;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::window;

const ICON: &[u8] = include_bytes!("../icons/kizunami-tray.ico");

#[derive(Debug, thiserror::Error)]
pub enum TrayError {
    #[error(transparent)]
    Icon(#[from] IconError),
    #[error("Could not set up the Windows tray. Restart Kizunami and try again. {0}")]
    Setup(#[from] tauri::Error),
}

pub fn install(app: &AppHandle) -> Result<(), TrayError> {
    // The Windows notification area normally lives on the primary display.
    let scale = app
        .primary_monitor()?
        .map_or(1.0, |screen| screen.scale_factor());
    let icon = icon_at(ICON, scale)?;
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    TrayIconBuilder::new()
        .icon(icon)
        .tooltip("Kizunami")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => window::open(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                window::open(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum IconError {
    #[error("Could not read the Kizunami tray icon. Check kizunami-tray.ico and rebuild. {0}")]
    Read(#[source] std::io::Error),
    #[error("The tray icon has no square images. Restore the approved ICO and rebuild.")]
    Empty,
    #[error("Could not decode the selected tray image. Restore the approved ICO and rebuild. {0}")]
    Decode(#[source] std::io::Error),
}

fn icon_at(bytes: &[u8], scale: f64) -> Result<Image<'static>, IconError> {
    let directory = ico::IconDir::read(Cursor::new(bytes)).map_err(IconError::Read)?;
    // Windows uses a 16 pixel tray slot at 100%. Prefer the larger image on a tie.
    let target = (16.0 * scale).round() as u32;
    let entry = directory
        .entries()
        .iter()
        .filter(|entry| entry.width() == entry.height())
        .min_by_key(|entry| {
            (
                entry.width().abs_diff(target),
                std::cmp::Reverse(entry.width()),
            )
        })
        .ok_or(IconError::Empty)?;
    let image = entry.decode().map_err(IconError::Decode)?;
    Ok(Image::new_owned(
        image.rgba_data().to_vec(),
        image.width(),
        image.height(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_the_nearest_tray_size() {
        for size in [16, 20, 24, 32, 40, 48, 64] {
            let icon = icon_at(ICON, f64::from(size) / 16.0).unwrap();
            assert_eq!((icon.width(), icon.height()), (size, size));
        }
        assert_eq!(icon_at(ICON, 1.75).unwrap().width(), 32);
    }

    #[test]
    fn unreadable_icon_returns_a_read_error() {
        assert!(matches!(icon_at(b"broken", 1.0), Err(IconError::Read(_))));
    }
}
