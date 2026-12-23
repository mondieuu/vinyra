//! Remembers the size and position of the window, and whether it was maximized.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use windows::Win32::{
    Foundation::{HWND, RECT},
    UI::WindowsAndMessaging::*,
};

#[derive(Serialize, Deserialize)]
struct Place {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    maximized: bool,
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Vinyra").join("window.json"))
}

fn read(hwnd: HWND) -> Option<WINDOWPLACEMENT> {
    let mut now = WINDOWPLACEMENT {
        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(hwnd, &mut now) }.ok()?;
    Some(now)
}

pub fn save(hwnd: isize) {
    let hwnd = HWND(hwnd as _);
    let (Some(now), Some(file)) = (read(hwnd), file()) else { return };
    let show = now.showCmd as i32;
    let minimized = show == SW_SHOWMINIMIZED.0;
    let maximized =
        show == SW_SHOWMAXIMIZED.0 || minimized && now.flags.contains(WPF_RESTORETOMAXIMIZED);
    let mut rect = now.rcNormalPosition;
    // A window snapped to a side of the screen only has its real place here.
    if !minimized && !maximized && unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
        return;
    }
    let RECT { left, top, right, bottom } = rect;
    let place = Place { left, top, right, bottom, maximized };
    // Replaced in one step, so closing in the middle never leaves half of it.
    let part = file.with_extension("part");
    if let Ok(text) = serde_json::to_vec(&place) {
        let _ = std::fs::write(&part, text).and_then(|_| std::fs::rename(&part, &file));
    }
}

/// Puts the hidden window where it was. Answers whether it was maximized.
pub fn restore(hwnd: isize) -> bool {
    let hwnd = HWND(hwnd as _);
    let place = file()
        .and_then(|file| std::fs::read(file).ok())
        .and_then(|bytes| serde_json::from_slice::<Place>(&bytes).ok());
    let (Some(Place { left, top, right, bottom, maximized }), Some(mut now)) = (place, read(hwnd)) else {
        return false;
    };
    if right <= left || bottom <= top {
        return maximized;
    }
    now.rcNormalPosition = RECT { left, top, right, bottom };
    now.showCmd = SW_HIDE.0 as u32;
    // Windows moves it back into view when that screen is gone. Arriving on a screen
    // with another scale changes the size, so it is set again there.
    for _ in 0..2 {
        let _ = unsafe { SetWindowPlacement(hwnd, &now) };
    }
    maximized
}
