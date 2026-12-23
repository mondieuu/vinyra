use super::Olay;
use std::cell::RefCell;
use tao::event_loop::EventLoopProxy;
use windows::{
    core::w,
    Win32::{
        Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM},
        System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

thread_local! {
    static EVENTS: RefCell<Option<(u32, EventLoopProxy<Olay>)>> = const { RefCell::new(None) };
}

unsafe extern "system" fn messages(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let handled = EVENTS.with(|slot| {
        let state = slot.borrow();
        let Some((created, proxy)) = state.as_ref() else {
            return false;
        };
        if msg == *created && msg != 0 {
            let _ = proxy.send_event(Olay::Toolbar);
        }
        if msg == WM_COMMAND && (wp.0 >> 16) as u32 == THBN_CLICKED {
            let action = match wp.0 & 0xffff {
                101 => "like",
                102 => "prev",
                103 => "play",
                104 => "next",
                _ => return false,
            };
            let _ = proxy.send_event(Olay::Media(action));
            return true;
        }
        false
    });
    if handled {
        LRESULT(0)
    } else {
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

pub fn install(hwnd: isize, proxy: EventLoopProxy<Olay>) {
    unsafe {
        let msg = RegisterWindowMessageW(w!("TaskbarButtonCreated"));
        EVENTS.with(|slot| *slot.borrow_mut() = Some((msg, proxy)));
        let _ = SetWindowSubclass(HWND(hwnd as _), Some(messages), 1, 0);
    }
}

/// Distance from a point to a line segment.
fn to_line(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - t * dx).hypot(y - a.1 - t * dy)
}

// Coordinates use a 16-unit square. Sample each native pixel on an 8x8 grid
// so diagonals and rounded edges retain partial alpha at any Windows scale.
fn inside(index: usize, active: bool, x: f32, y: f32) -> bool {
    let dy = (y - 8.0).abs();
    match index {
        0 => {
            // Same 24-unit heart as the SVG, folded along its middle: a
            // semicircle, the notch at the top and the slope to the tip.
            let u = (x * 1.5 - 12.0).abs();
            let v = y * 1.5;
            let arc = (u - 5.5).hypot(v - 8.5) - 4.95;
            let lobe = v < u + 3.0;
            let mut edge = to_line(u, v, (0.0, 7.0), (2.0, 5.0))
                .min(to_line(u, v, (9.0, 12.0), (0.0, 21.0)));
            if lobe {
                edge = edge.min(arc.abs());
            }
            let fill = if lobe { arc < 0.0 } else { u + v > 7.0 && u + v < 21.0 };
            edge <= 1.0 || (active && fill)
        }
        2 if active => {
            let dx = ((x - 8.0).abs() - 2.75).abs();
            (dx - 0.75).max(0.0).powi(2) + (dy - 4.75).max(0.0).powi(2) <= 0.75 * 0.75
        }
        2 => x >= 4.0 && dy <= (14.0 - x) * 0.62,
        _ => {
            let u = x;
            (u >= 2.5 && dy <= (10.5 - u) * 0.68) || ((11.0..=13.5).contains(&u) && dy <= 5.5)
        }
    }
}

fn raster(index: usize, active: bool, size: usize) -> (Vec<u32>, Vec<u8>) {
    let stride = size.div_ceil(16) * 2;
    let mut pixels = vec![0u32; size * size];
    let mut mask = vec![0xffu8; stride * size];
    let step = 16.0 / (size * 8) as f32;
    // A liked song has the same coral heart as the player.
    let color = if index == 0 && active { 0xff856f } else { 0xffffff };
    for y in 0..size {
        for x in 0..size {
            // Mirror the integer pixel index before sampling to avoid rounding
            // differences on the sloping edges at fractional scale factors.
            let source_x = if index == 1 { size - 1 - x } else { x };
            let mut hits = 0u32;
            for sy in 0..8 {
                for sx in 0..8 {
                    let u = ((source_x * 8 + sx) as f32 + 0.5) * step;
                    let v = ((y * 8 + sy) as f32 + 0.5) * step;
                    hits += inside(index, active, u, v) as u32;
                }
            }
            if hits > 0 {
                // CreateIcon consumes both masks in top-to-bottom order.
                let row = y;
                // Windows multiplies the color by alpha itself.
                pixels[row * size + x] = ((hits * 255 + 32) / 64) << 24 | color;
                mask[row * stride + x / 8] &= !(128 >> (x % 8));
            }
        }
    }
    (pixels, mask)
}

fn icon(index: usize, active: bool, size: usize) -> HICON {
    let (pixels, mask) = raster(index, active, size);
    unsafe {
        CreateIcon(
            HINSTANCE::default(),
            size as i32,
            size as i32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr().cast(),
        )
        .unwrap_or_default()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Refresh {
    Register,
    Scale,
    Playback,
    Like,
}
pub fn update(hwnd: isize, scale: f64, playing: bool, liked: bool, refresh: Refresh) {
    let size = (16.0 * scale).round().clamp(16.0, 128.0) as usize;
    unsafe {
        let Ok(shell): windows::core::Result<ITaskbarList3> =
            CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)
        else {
            return;
        };
        if shell.HrInit().is_err() {
            return;
        }
        let labels = [
            if liked {
                "Remove from liked songs"
            } else {
                "Like"
            },
            "Previous",
            if playing { "Pause" } else { "Play" },
            "Next",
        ];
        let mut buttons = Vec::new();
        for (i, label) in labels.iter().enumerate() {
            if (refresh == Refresh::Playback && i != 2) || (refresh == Refresh::Like && i != 0) {
                continue;
            }
            let mut tip = [0u16; 260];
            for (to, ch) in tip.iter_mut().zip(label.encode_utf16()) {
                *to = ch
            }
            buttons.push(THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP,
                iId: 101 + i as u32,
                hIcon: icon(i, if i == 0 { liked } else { playing }, size),
                szTip: tip,
                ..Default::default()
            });
        }
        let hwnd = HWND(hwnd as _);
        if refresh != Refresh::Register || shell.ThumbBarAddButtons(hwnd, &buttons).is_err() {
            let _ = shell.ThumbBarUpdateButtons(hwnd, &buttons);
        }
        for button in buttons {
            let _ = DestroyIcon(button.hIcon);
        }
    }
}

#[test]
fn scaled_controls_have_smooth_edges_and_symmetric_transport() {
    for size in [16, 20, 24, 28, 32, 40, 48] {
        let (prev, mask) = raster(1, false, size);
        let (next, _) = raster(3, false, size);
        assert_eq!(mask.len(), size.div_ceil(16) * 2 * size);
        for (a, b) in prev.chunks(size).zip(next.chunks(size)) {
            assert!(a.iter().eq(b.iter().rev()));
        }
        for i in 0..4 {
            let (pixels, _) = raster(i, false, size);
            assert!(pixels.iter().any(|&p| p > 0 && p < u32::MAX));
            assert!(pixels.contains(&u32::MAX));
        }
        assert_ne!(raster(0, true, size), raster(0, false, size));
        let (heart, _) = raster(0, true, size);
        let width = |y: usize| {
            heart[y * size..(y + 1) * size]
                .iter()
                .filter(|&&p| p != 0)
                .count()
        };
        assert!(width(size / 3) > width(size * 3 / 4));
        assert_ne!(raster(2, true, size), raster(2, false, size));
        // The notch between the two lobes stays open. A trace of its edge cannot be seen.
        assert!(heart[size / 8 * size + size / 2] >> 24 < 32);
    }
}
