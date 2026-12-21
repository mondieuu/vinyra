//! Masaustu uygulamasi: arayuz tarayicida degil, programin kendi penceresinde
//! (Windows'un WebView2 motoruyla) acilir. Pencere kapaninca program kapanir.

use crate::{arayuz, pencere};
use anyhow::{anyhow, Result};
use std::path::PathBuf;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::{WebContext, WebViewBuilder};

/// 64x64 RGBA uygulama simgesi (pencere ve gorev cubugu icin)
const SIMGE: &[u8] = include_bytes!("../kaynaklar/simge-64.rgba");

enum Olay {
    /// Program ikinci kez acildi: pencereyi one getir
    Goster,
}

pub fn calistir(yt_dlp: Option<&str>, port: u16) -> Result<()> {
    let sunucu = match arayuz::sunucuyu_baslat(yt_dlp, port, true)? {
        arayuz::Acilis::ZatenAcik(url) => {
            arayuz::mevcut_ornegi_goster(&url);
            return Ok(());
        }
        arayuz::Acilis::Yeni(s) => s,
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
        .with_window_icon(Icon::from_rgba(SIMGE.to_vec(), 64, 64).ok())
        .build(&olay_dongusu)
        .map_err(|e| anyhow!("Pencere oluşturulamadı: {e}"))?;

    // Ayarlarin (localStorage) saklandigi yer; program klasoru yazilamaz olabilir
    let mut baglam = WebContext::new(Some(veri_klasoru()));
    let gorunum = WebViewBuilder::with_web_context(&mut baglam)
        .with_url(&sunucu.url)
        .with_devtools(false)
        .build(&pencere)
        .map_err(|e| {
            anyhow!(
                "Uygulama penceresi açılamadı ({e}).\n\nVinyra, Windows'un \"Microsoft Edge WebView2 Runtime\" \
                 bileşenine ihtiyaç duyar. Microsoft'un sitesinden kurup tekrar deneyin."
            )
        })?;

    olay_dongusu.run(move |olay, _, akis| {
        *akis = ControlFlow::Wait;
        let _ = &gorunum;
        match olay {
            Event::UserEvent(Olay::Goster) => {
                pencere.set_minimized(false);
                pencere.set_visible(true);
                pencere.set_focus();
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if !sunucu.indirme_suruyor() {
                    std::process::exit(0);
                }
                if pencere::soru(
                    "İndirme sürüyor. Kapatırsanız inmekte olan şarkılar yarıda kalır.\n\nYine de kapatılsın mı?",
                ) {
                    pencere::tum_agaci_kapat();
                }
            }
            _ => {}
        }
    })
}

fn veri_klasoru() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Vinyra")
        .join("WebView2")
}
