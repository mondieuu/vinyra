//! Masaustu uygulamasi: arayuz tarayicida degil, programin kendi penceresinde
//! (Windows'un WebView2 motoruyla) acilir. Pencere kapaninca program kapanir.

use crate::{server, window};
use anyhow::{anyhow, Result};
use std::path::PathBuf;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, ResizeDirection, Theme, WindowBuilder};
use wry::{WebContext, WebViewBuilder};
#[cfg(windows)]
use wry::{MemoryUsageLevel, WebViewBuilderExtWindows, WebViewExtWindows};

/// wry's own arguments, which are replaced when others are given, and a limit for the files
/// the page keeps on the disk, such as covers from the internet.
#[cfg(windows)]
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --autoplay-policy=no-user-gesture-required --disk-cache-size=67108864";

/// 64x64 RGBA uygulama simgesi (pencere ve gorev cubugu icin)
const SIMGE: &[u8] = include_bytes!("../assets/icon-64.rgba");

/// The page's own background, so nothing white shows while it loads.
const BACKGROUND: (u8, u8, u8, u8) = (0x19, 0x17, 0x16, 0xff);

#[cfg(windows)]
mod place;
#[cfg(windows)]
mod taskbar;
enum Olay {
    #[cfg(windows)]
    Folder,
    Toolbar,
    Media(&'static str),
    Playing(bool),
    Liked(bool),
    /// Program ikinci kez acildi: pencereyi one getir
    Goster,
    Hazir,
    Tasi,
    Boyut(ResizeDirection),
    Kucult,
    Buyut,
    Kapat,
}

pub fn calistir(yt_dlp: Option<&str>, port: u16) -> Result<()> {
    let sunucu = match server::sunucuyu_baslat(yt_dlp, port, true)? {
        server::Acilis::ZatenAcik(url) => {
            server::mevcut_ornegi_goster(&url);
            return Ok(());
        }
        server::Acilis::Yeni(s) => s,
    };

    let olay_dongusu = EventLoopBuilder::<Olay>::with_user_event().build();
    let vekil = olay_dongusu.create_proxy();
    sunucu.goster_ayarla(move || {
        let _ = vekil.send_event(Olay::Goster);
    });

    let pencere = WindowBuilder::new()
        .with_title("Vinyra")
        .with_inner_size(LogicalSize::new(1180.0, 860.0))
        .with_min_inner_size(LogicalSize::new(420.0, 520.0))
        .with_theme(Some(Theme::Dark))
        .with_background_color(BACKGROUND)
        // Shown once it is where it was the last time.
        .with_visible(false)
        .with_window_icon(Icon::from_rgba(SIMGE.to_vec(), 64, 64).ok())
        .build(&olay_dongusu)
        .map_err(|e| anyhow!("Could not create the window: {e}"))?;

    #[cfg(windows)]
    use tao::platform::windows::WindowExtWindows;
    #[cfg(windows)]
    if place::restore(pencere.hwnd()) {
        pencere.set_maximized(true);
    }
    pencere.set_visible(true);
    pencere.set_focus();
    #[cfg(windows)]
    taskbar::install(pencere.hwnd(), olay_dongusu.create_proxy());
    let mut playing = false;
    let mut liked = false;

    // Ayarlarin (localStorage) saklandigi yer; program klasoru yazilamaz olabilir
    let mut baglam = WebContext::new(Some(veri_klasoru()));
    let kontroller = olay_dongusu.create_proxy();
    let adres = sunucu.url.clone();
    let mut tries = 0;
    let gorunum = loop {
        let (address, controls) = (adres.clone(), kontroller.clone());
        let builder = WebViewBuilder::with_web_context(&mut baglam);
        #[cfg(windows)]
        let builder = builder.with_additional_browser_args(BROWSER_ARGS);
        let result = builder
            .with_background_color(BACKGROUND)
            .with_url(&sunucu.url)
            .with_navigation_handler(move |url| url == address)
            .with_ipc_handler(move |istek| {
                use ResizeDirection::*;
                let olay = match istek.body().as_str() {
                    "ready" => Olay::Hazir,
                    #[cfg(windows)]
                    "folder" => Olay::Folder,
                    "playing" => Olay::Playing(true),
                    "liked" => Olay::Liked(true),
                    "unliked" => Olay::Liked(false),
                    "paused" => Olay::Playing(false),
                    "drag" => Olay::Tasi,
                    "min" => Olay::Kucult,
                    "max" => Olay::Buyut,
                    "close" => Olay::Kapat,
                    "n" => Olay::Boyut(North),
                    "s" => Olay::Boyut(South),
                    "e" => Olay::Boyut(East),
                    "w" => Olay::Boyut(West),
                    "ne" => Olay::Boyut(NorthEast),
                    "nw" => Olay::Boyut(NorthWest),
                    "se" => Olay::Boyut(SouthEast),
                    "sw" => Olay::Boyut(SouthWest),
                    _ => return,
                };
                let _ = controls.send_event(olay);
            })
            .with_devtools(false)
            .build(&pencere);
        let error = match result {
            Ok(view) => break view,
            Err(error) => error,
        };
        if wry::webview_version().is_err() {
            return Err(anyhow!(
                "Could not open the app window ({error}).\n\nVinyra needs the \"Microsoft Edge WebView2 Runtime\". \
                 Install it from Microsoft's website and try again."
            ));
        }
        // It is installed, so this can pass, for example while the browser part of a Vinyra
        // that was just closed is still ending.
        tries += 1;
        if tries == 10 {
            return Err(anyhow!(
                "Could not open the app window ({error}).\n\nWait a few seconds and open Vinyra again. \
                 If this stays, restart the computer."
            ));
        }
        #[cfg(windows)]
        remove_failed_view(pencere.hwnd());
        std::thread::sleep(std::time::Duration::from_millis(500));
    };

    #[cfg(windows)]
    let mut small = false;
    olay_dongusu.run(move |olay, _, akis| {
        *akis = ControlFlow::Wait;

        match olay {
            #[cfg(windows)]
            Event::UserEvent(Olay::Folder) => {
                if let Ok(folder) = choose_folder(pencere.hwnd()) {
                    let path = serde_json::Value::String(folder);
                    let _ = gorunum.evaluate_script(&format!(
                        "window.setMusicFolder({path})"
                    ));
                }
            }
            Event::UserEvent(Olay::Goster) => {
                pencere.set_minimized(false);
                pencere.set_visible(true);
                pencere.set_focus();
            }
            // Keep the system frame until the web controls are ready.
            Event::UserEvent(Olay::Hazir) => {
                pencere.set_decorations(false);
                #[cfg(windows)]
                taskbar::update(pencere.hwnd(),pencere.scale_factor(),playing,liked,taskbar::Refresh::Register);
            }
            #[cfg(windows)]
            Event::UserEvent(Olay::Toolbar) => taskbar::update(pencere.hwnd(),pencere.scale_factor(),playing,liked,taskbar::Refresh::Register),
            #[cfg(windows)]
            Event::WindowEvent { event: WindowEvent::ScaleFactorChanged { scale_factor, .. }, .. } =>
                taskbar::update(pencere.hwnd(),scale_factor,playing,liked,taskbar::Refresh::Scale),
            Event::UserEvent(Olay::Playing(value)) if value != playing => {
                playing=value;
                #[cfg(windows)]
                taskbar::update(pencere.hwnd(),pencere.scale_factor(),playing,liked,taskbar::Refresh::Playback);
            }
            #[cfg(target_os = "windows")]
            Event::UserEvent(Olay::Liked(value)) if value != liked => {
                liked=value;
                taskbar::update(pencere.hwnd(),pencere.scale_factor(),playing,liked,taskbar::Refresh::Like);
            }
            Event::UserEvent(Olay::Media(action)) => {

                let _=gorunum.evaluate_script(&format!("window.taskbarAction?.('{action}')"));
            }
            Event::UserEvent(Olay::Tasi) => { let _ = pencere.drag_window(); }
            Event::UserEvent(Olay::Boyut(yon)) if !pencere.is_maximized() => {
                let _ = pencere.drag_resize_window(yon);
            }
            Event::UserEvent(Olay::Kucult) => pencere.set_minimized(true),
            Event::UserEvent(Olay::Buyut) => pencere.set_maximized(!pencere.is_maximized()),
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                // A minimized window gives back memory it does not need. Music plays on.
                #[cfg(windows)]
                if pencere.is_minimized() != small {
                    small = !small;
                    let _ = gorunum.set_memory_usage_level(if small { MemoryUsageLevel::Low } else { MemoryUsageLevel::Normal });
                }
                let _ = gorunum.evaluate_script(&format!(
                    "document.documentElement.classList.toggle('maximized', {})",
                    pencere.is_maximized()
                ));
            }
            // Also kept when leaving the window, in case it is not closed normally.
            #[cfg(windows)]
            Event::WindowEvent { event: WindowEvent::Focused(false), .. } => place::save(pencere.hwnd()),
            Event::UserEvent(Olay::Kapat) |
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                #[cfg(windows)]
                place::save(pencere.hwnd());
                sunucu.save_playing();
                if !sunucu.indirme_suruyor() {
                    std::process::exit(0);
                }
                if window::soru(
                    "A download is still running. If you quit, songs in progress will not finish.\n\nQuit anyway?",
                ) {
                    window::tum_agaci_kapat();
                }
            }
            _ => {}
        }
    })
}

/// A view that could not be opened leaves its empty window behind, which would cover the
/// next one.
#[cfg(windows)]
fn remove_failed_view(hwnd: isize) {
    use windows::core::{w, PCWSTR};
    use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::{DestroyWindow, FindWindowExW}};
    unsafe {
        while let Ok(view) = FindWindowExW(HWND(hwnd as _), HWND::default(), w!("WRY_WEBVIEW"), PCWSTR::null()) {
            if view.is_invalid() || DestroyWindow(view).is_err() {
                break;
            }
        }
    }
}

#[cfg(windows)]
fn choose_folder(hwnd: isize) -> windows::core::Result<String> {
    use windows::Win32::{Foundation::HWND, System::Com::*, UI::Shell::*};
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
        dialog.Show(HWND(hwnd as _))?;
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let result = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(result?)
    }
}

fn veri_klasoru() -> PathBuf {
    crate::tools::data_dir().unwrap_or_else(std::env::temp_dir).join("WebView2")
}
