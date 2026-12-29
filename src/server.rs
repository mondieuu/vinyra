//! Tarayicida acilan arayuz: 127.0.0.1 uzerinde kucuk bir web sunucusu.
//! Sayfa (index.html) programin icine gomulu gelir.

use crate::downloader::{self, Ayarlar, Format, Gorev, Isim, Sonuc};
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tiny_http::{Header, Method, Request, Response, Server};

mod index;
mod jellyfin;
mod library;
mod playing;
mod store;
mod thumbs;
const SAYFA: &str = include_str!("index.html");
const KIMLIK: &str = "vinyra-arayuz";
const SIMGE_PNG: &[u8] = include_bytes!("../assets/vinyra-128.png");

#[derive(Serialize, Clone)]
struct Oge {
    #[serde(flatten)]
    gorev: Gorev,
    /// bekliyor | araniyor | indiriliyor | isleniyor | dogrulaniyor | tamam | atlandi | hata | iptal
    durum: &'static str,
    yuzde: f32,
    mesaj: String,
    /// Kacinci deneme (otomatik tekrar icin)
    tur: u32,
    #[serde(skip)]
    yol: Option<PathBuf>,
    #[serde(skip)]
    id: String,
    /// Its own settings, because songs can join a running download with other ones.
    #[serde(skip)]
    ayarlar: Arc<Ayarlar>,
    #[serde(skip)]
    cancel: downloader::Cancel,
    dogrulama: Option<downloader::Dogrulama>,
    /// Library id of the finished file. The page plays the song with it.
    medya: Option<String>,
}

/// A downloaded playlist the page can recreate in the library.
#[derive(Serialize, Deserialize)]
struct Liste {
    ad: String,
    #[serde(default)]
    album: bool,
    aciklama: String,
    kaynak: String,
    #[serde(default)]
    kapak: Option<String>,
    /// Positions in `ogeler`, in playlist order.
    uyeler: Vec<usize>,
}

#[derive(Default, Serialize)]
struct Durum {
    calisiyor: bool,
    /// Counts the downloads, so the page can tell a new one from the last.
    no: u64,
    /// Files newer than this may still be unfinished while it runs.
    #[serde(skip)]
    basladi: Option<std::time::SystemTime>,
    durdur_istendi: bool,
    /// indirme | tekrar | dogrulama
    asama: &'static str,
    klasor: String,
    ogeler: Vec<Oge>,
    listeler: Vec<Liste>,
    /// Playlist acilirken cikan notlar (or. Spotify'da ilk 100 sarki)
    uyarilar: Vec<String>,
}

struct Uygulama {
    medya: library::Medya,
    port: u16,
    /// Kendi penceresinde mi calisiyor (tarayicisiz)?
    uygulama_modu: bool,
    goster: Arc<Mutex<Option<Box<dyn Fn() + Send>>>>,
    guncelleme: crate::updater::Paylasilan,
    /// (yt-dlp, ffmpeg) - kurulumdan sonra yeniden bulunur
    araclar: Arc<Mutex<(String, Option<PathBuf>)>>,
    kurulum: Arc<Mutex<Kurulum>>,
    durum: Arc<Mutex<Durum>>,
    /// Sayfadan son istek ne zaman geldi (sayfa kapaninca program da kapansin)
    son_istek: Arc<Mutex<Instant>>,
}

#[derive(Deserialize)]
struct OnizleIstek {
    metin: String,
    format: Format,
    isim: Isim,
}

#[derive(Deserialize)]
struct EslesmeIstek {
    song: Gorev,
    #[serde(default = "evet")]
    sansursuz: bool,
    #[serde(default)]
    sources: Vec<String>,
}

#[derive(Deserialize)]
struct BaslatIstek {
    /// The reviewed list. `metin` is used only when this is empty.
    #[serde(default)]
    songs: Vec<Gorev>,
    #[serde(default)]
    lists: Vec<Liste>,
    #[serde(default)]
    versions: std::collections::HashMap<String, String>,
    #[serde(default)]
    album_tracks: Vec<downloader::AlbumTrack>,
    metin: String,
    format: Format,
    isim: Isim,
    ses_kalite: String,
    klasor: String,
    paralel: usize,
    #[serde(default = "evet")]
    otomatik_tekrar: bool,
    #[serde(default = "evet")]
    sansursuz: bool,
    #[serde(default)]
    sources: Vec<String>,
}

fn evet() -> bool {
    true
}

#[derive(Deserialize)]
struct KlasorIstek {
    klasor: String,
}

/// Songs of the running download that are not wanted any more.
#[derive(Deserialize)]
struct CancelRequest {
    no: u64,
    songs: Vec<usize>,
}

/// Another music folder. Without `move` this only asks whether tools are somewhere else.
#[derive(Deserialize)]
struct ToolsFolder {
    klasor: String,
    #[serde(rename = "move")]
    bring: Option<bool>,
}

/// First-launch choices.
#[derive(Deserialize)]
struct KurIstek {
    klasor: String,
    /// Also download the tools that are missing
    araclar: bool,
}

/// Calisan arayuz sunucusu (arka plandaki bir thread'de istekleri karsilar).
pub struct Sunucu {
    pub url: String,
    durum: Arc<Mutex<Durum>>,
    goster: Arc<Mutex<Option<Box<dyn Fn() + Send>>>>,
}

impl Sunucu {
    /// Indirme suruyor mu? (Pencere kapatilirken sormak icin)
    pub fn indirme_suruyor(&self) -> bool {
        self.durum.lock().unwrap().calisiyor
    }

    /// Keeps the position of the playing song for the next start.
    pub fn save_playing(&self) {
        playing::save();
    }

    /// Program ikinci kez acilinca mevcut pencereyi one getirecek fonksiyon.
    pub fn goster_ayarla(&self, f: impl Fn() + Send + 'static) {
        *self.goster.lock().unwrap() = Some(Box::new(f));
    }
}

pub enum Acilis {
    Yeni(Sunucu),
    /// Program zaten acik; adresi
    ZatenAcik(String),
}

/// Sunucuyu baslatir. Uygulama modunda port doluysa sonraki portlar denenir
/// ve sayfa kapaninca kendiliginden kapanma kullanilmaz (pencere vardir).
pub fn sunucuyu_baslat(yt_dlp_arg: Option<&str>, port: u16, uygulama_modu: bool) -> Result<Acilis> {
    let denenecek = if uygulama_modu { 10 } else { 1 };
    let mut sunucu = None;
    for p in port..port.saturating_add(denenecek) {
        match Server::http(("127.0.0.1", p)) {
            Ok(s) => {
                sunucu = Some((s, p));
                break;
            }
            Err(_) => {
                if baska_ornek_calisiyor(p) {
                    return Ok(Acilis::ZatenAcik(format!("http://127.0.0.1:{p}/")));
                }
            }
        }
    }
    let Some((sunucu, port)) = sunucu else {
        bail!("Port {port} is used by another program. Try a different one, such as --port 7879.");
    };
    let url = format!("http://127.0.0.1:{port}/");
    // Only now, because another Vinyra that is open would still be using the files.
    crate::tools::prepare();
    crate::updater::tidy();

    let uygulama = Arc::new(Uygulama {
        medya: Default::default(),
        port,
        uygulama_modu,
        araclar: Default::default(),
        kurulum: Arc::new(Mutex::new(Kurulum::default())),
        durum: Arc::new(Mutex::new(Durum {
            klasor: varsayilan_klasor(),
            ..Default::default()
        })),
        son_istek: Arc::new(Mutex::new(Instant::now())),
        goster: Arc::new(Mutex::new(None)),
        guncelleme: Default::default(),
    });
    prepare_tools(Arc::clone(&uygulama), yt_dlp_arg.map(String::from));
    if !uygulama_modu {
        kendiliginden_kapanma(Arc::clone(&uygulama.durum), Arc::clone(&uygulama.son_istek));
    }
    let disari = Sunucu {
        url,
        durum: Arc::clone(&uygulama.durum),
        goster: Arc::clone(&uygulama.goster),
    };
    thread::spawn(move || {
        for istek in sunucu.incoming_requests() {
            // These may wait for the tools, which must not hold up the page.
            let waits = ["/api/bilgi", "/api/kitaplik", "/api/open", "/api/match", "/api/versions", "/api/baslat"];
            if waits.contains(&istek.url()) {
                let uygulama = Arc::clone(&uygulama);
                thread::spawn(move || isle(&uygulama, istek));
            } else {
                isle(&uygulama, istek);
            }
        }
    });
    Ok(Acilis::Yeni(disari))
}

/// Finds and updates the download tools while the window is already opening.
/// Whoever needs `araclar` waits until they are found, and downloads wait for GUNCELLEME.
fn prepare_tools(app: Arc<Uygulama>, yt_dlp: Option<String>) {
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let updating = GUNCELLEME.lock().unwrap_or_else(|e| e.into_inner());
        let mut tools = app.araclar.lock().unwrap();
        let _ = ready_tx.send(());
        *tools = downloader::araclari_bul(yt_dlp.as_deref());
        let yt_dlp = tools.0.clone();
        drop(tools);
        let missing = !downloader::ytdlp_var_mi(&yt_dlp);
        if missing {
            eprintln!("WARNING: {}", downloader::YTDLP_KURULUM);
        }
        if !app.uygulama_modu {
            return;
        }
        crate::updater::baslat(Arc::clone(&app.guncelleme));
        if missing || !downloader::ffmpeg_var_mi(&ayarlar_taslagi(&app)) {
            // The page asks where to save songs and tools before it fetches them.
            return;
        }
        update_ffmpeg(Arc::clone(&app.durum));
        ytdlp_guncelle(&yt_dlp);
        drop(updating);
    });
    // Only until the locks are taken, so no request can see the tools too early.
    let _ = ready_rx.recv_timeout(Duration::from_secs(2));
}

/// Is this tool in one of Vinyra's own folders? Copies from PATH or winget are left alone.
fn owned_tool(tool: &std::path::Path, own: &[PathBuf]) -> bool {
    tool.parent().is_some_and(|dir| own.iter().any(|o| o == dir))
}

/// Kurulumla gelen yt-dlp arka planda kendini gunceller. Tasinabilir surum de
/// kurulum klasorundeki yt-dlp'yi kullandigi icin orasi da sayilir.
/// YouTube sik degisir; eski yt-dlp bir sure sonra indiremez hale gelir.
fn ytdlp_guncelle(yt_dlp: &str) {
    let yol = PathBuf::from(yt_dlp);
    let own: Vec<PathBuf> = std::env::current_exe().ok()
        .and_then(|p| p.parent().map(|k| k.to_path_buf()))
        .into_iter()
        .chain(downloader::installed_dir())
        .chain(crate::tools::dirs())
        .collect();
    if !yol.is_file() || !owned_tool(&yol, &own) {
        return;
    }
    let _ = downloader::komut(&yol).arg("-U").stdin(std::process::Stdio::null()).output();
}

/// Looks for a new FFmpeg in the background and swaps it in between downloads.
fn update_ffmpeg(durum: Arc<Mutex<Durum>>) {
    thread::spawn(move || {
        crate::tools::update_ffmpeg(&|replace| loop {
            {
                let _lock = GUNCELLEME.lock().unwrap_or_else(|e| e.into_inner());
                // New downloads wait for this lock before they start.
                if !durum.lock().unwrap().calisiyor {
                    return replace();
                }
            }
            thread::sleep(Duration::from_secs(2));
        });
    });
}

/// yt-dlp kendini guncellerken (dosya degistirilirken) kullanilamaz.
static GUNCELLEME: Mutex<()> = Mutex::new(());

fn guncellemeyi_bekle() {
    drop(GUNCELLEME.lock().unwrap_or_else(|e| e.into_inner()));
}

/// Eski tarayici modu (komut satirindan --tarayici ile).
pub fn calistir(yt_dlp_arg: Option<&str>, port: u16, tarayici: bool) -> Result<()> {
    match sunucuyu_baslat(yt_dlp_arg, port, false)? {
        Acilis::ZatenAcik(url) => {
            println!("Vinyra is already open, showing it in the browser: {url}");
            tarayici_ac(&url);
            thread::sleep(Duration::from_secs(2));
        }
        Acilis::Yeni(s) => {
            println!("Vinyra is running at: {}", s.url);
            println!("Close the page or use its Quit button to stop the program.\n");
            if tarayici {
                tarayici_ac(&s.url);
            }
            loop {
                thread::park();
            }
        }
    }
    Ok(())
}

/// Calisan ornege "pencereni one getir" der.
pub fn mevcut_ornegi_goster(url: &str) {
    let adres = url.trim_start_matches("http://").trim_end_matches('/');
    if let Ok(mut s) = TcpStream::connect(adres) {
        let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
        let istek = format!("GET /api/goster HTTP/1.0\r\nHost: {adres}\r\n\r\n");
        let _ = s.write_all(istek.as_bytes());
        let _ = s.read_to_string(&mut String::new());
    }
}
/// Program penceresiz calistigi icin: sayfa 3 dakikadir hic istek gondermediyse
/// (sekme/tarayici kapandi) ve indirme surmuyorsa program kendini kapatir.
/// Acik sayfa her 20 saniyede bir haber verir; arka plandaki sekmeler bile
/// en az dakikada bir istek gonderebilir.
fn kendiliginden_kapanma(durum: Arc<Mutex<Durum>>, son_istek: Arc<Mutex<Instant>>) {
    const BEKLEME: Duration = Duration::from_secs(180);
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(15));
        let sessiz = son_istek.lock().unwrap().elapsed() > BEKLEME;
        if sessiz && !durum.lock().unwrap().calisiyor {
            println!("Page closed, shutting down.");
            std::process::exit(0);
        }
    });
}

/// Varsayilan kayit yeri: Windows'un Muzik klasoru icinde "Vinyra".
pub(crate) fn varsayilan_klasor() -> String {
    muzik_klasoru()
        .join("Vinyra")
        .to_string_lossy()
        .into_owned()
}

/// Windows'un Muzik klasorunu bulur (OneDrive'a ya da baska diske tasinmis olabilir).
fn muzik_klasoru() -> PathBuf {
    let ev = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into()));
    #[cfg(windows)]
    unsafe {
        use windows::Win32::{Foundation::HANDLE, System::Com::CoTaskMemFree, UI::Shell::*};
        if let Ok(path) = SHGetKnownFolderPath(&FOLDERID_Music, KF_FLAG_DEFAULT, HANDLE::default()) {
            let folder = path.to_string();
            CoTaskMemFree(Some(path.0.cast()));
            if let Ok(folder) = folder {
                return folder.into();
            }
        }
    }
    ev.join("Music")
}

fn tarayici_ac(url: &str) {
    let _ = downloader::komut("cmd").args(["/C", "start", "", url]).spawn();
}

fn baska_ornek_calisiyor(port: u16) -> bool {
    let Ok(mut s) = TcpStream::connect_timeout(
        &([127, 0, 0, 1], port).into(),
        Duration::from_millis(500),
    ) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
    let istek = format!("GET /api/kimlik HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    if s.write_all(istek.as_bytes()).is_err() {
        return false;
    }
    let mut cevap = String::new();
    let _ = s.read_to_string(&mut cevap);
    cevap.contains(KIMLIK)
}

fn baslik(istek: &Request, ad: &'static str) -> Option<String> {
    istek
        .headers()
        .iter()
        .find(|h| h.field.equiv(ad))
        .map(|h| h.value.as_str().to_string())
}

/// Baska sitelerin bu yerel sunucuya istek gondermesini engeller.
fn guvenli_mi(istek: &Request, port: u16) -> bool {
    let izinli = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let host_dogru = baslik(istek, "Host").is_some_and(|h| izinli.contains(&h));
    if !host_dogru {
        return false;
    }
    if *istek.method() == Method::Get {
        return true;
    }
    let origin_dogru = match baslik(istek, "Origin") {
        None => true,
        Some(o) => izinli.iter().any(|i| o == format!("http://{i}")),
    };
    let json_mu = baslik(istek, "Content-Type").is_some_and(|c| c.starts_with("application/json"));
    origin_dogru && json_mu
}

fn yanit(istek: Request, kod: u16, tur: &str, govde: String) {
    let tur = Header::from_bytes(&b"Content-Type"[..], tur.as_bytes()).expect("baslik");
    let onbellek = Header::from_bytes(&b"Cache-Control"[..], &b"no-store"[..]).expect("baslik");
    let _ = istek.respond(
        Response::from_string(govde)
            .with_status_code(kod)
            .with_header(tur)
            .with_header(onbellek),
    );
}

fn json(istek: Request, deger: &impl Serialize) {
    let govde = serde_json::to_string(deger).unwrap_or_else(|_| "{}".into());
    yanit(istek, 200, "application/json; charset=utf-8", govde);
}

fn hata(istek: Request, kod: u16, mesaj: &str) {
    let govde = serde_json::json!({ "hata": mesaj }).to_string();
    yanit(istek, kod, "application/json; charset=utf-8", govde);
}

fn govde_oku<T: for<'de> Deserialize<'de>>(istek: &mut Request) -> Result<T, String> {
    let mut metin = String::new();
    istek
        .as_reader()
        .take(10_000_000)
        .read_to_string(&mut metin)
        .map_err(|e| format!("Could not read the request: {e}"))?;
    serde_json::from_str(&metin).map_err(|e| format!("Invalid request: {e}"))
}

fn isle(app: &Uygulama, mut istek: Request) {
    if !guvenli_mi(&istek, app.port) {
        return hata(istek, 403, "Not allowed");
    }
    let yol = istek.url().split('?').next().unwrap_or("/").to_string();
    let get = *istek.method() == Method::Get;
    *app.son_istek.lock().unwrap() = Instant::now();

    match (get, yol.as_str()) {
        (true, "/") => yanit(istek, 200, "text/html; charset=utf-8", SAYFA.to_string()),
        (true, "/library.js") => yanit(istek, 200, "text/javascript; charset=utf-8", include_str!("library.js").into()),
        (true, "/library.css") => yanit(istek, 200, "text/css", include_str!("library.css").into()),
        (false, "/api/kitaplik") => library::tara(app, istek),
        (false, "/api/katalog") => library::katalog(istek),
        (false, "/api/find") => library::find(istek),
        (true, "/search.js") => yanit(istek, 200, "text/javascript; charset=utf-8", include_str!("search.js").into()),
        (true, p) if p.starts_with("/medya/") => library::sun(app, istek, p),
        (true, "/icon.png") => {
            let tur = Header::from_bytes(&b"Content-Type"[..], &b"image/png"[..]).expect("baslik");
            let _ = istek.respond(Response::from_data(SIMGE_PNG).with_header(tur));
        }
        (true, "/api/kimlik") => yanit(istek, 200, "text/plain", KIMLIK.to_string()),
        (true, "/api/bilgi") => {
            guncellemeyi_bekle();
            let yt_dlp = app.araclar.lock().unwrap().0.clone();
            let ytdlp = downloader::ytdlp_surumu(&yt_dlp);
            let settings = ayarlar_taslagi(app);
            let ffmpeg = downloader::ffmpeg_works(&settings);
            // A tool that is there but does not start, such as a damaged file.
            let broken = (ytdlp.is_none() && PathBuf::from(&yt_dlp).is_file())
                || (!ffmpeg && settings.ffmpeg.is_some_and(|path| path.is_file()));
            let klasor = app.durum.lock().unwrap().klasor.clone();
            json(
                istek,
                &serde_json::json!({ "ytdlp": ytdlp, "ffmpeg": ffmpeg, "broken": broken, "klasor": klasor, "uygulama": app.uygulama_modu }),
            )
        }
        (true, "/api/durum") => {
            let d = app.durum.lock().unwrap();
            let govde = serde_json::to_string(&*d).unwrap_or_default();
            drop(d);
            yanit(istek, 200, "application/json; charset=utf-8", govde)
        }
        (false, "/api/versions") => match govde_oku::<String>(&mut istek) {
            Ok(query) if !query.is_empty() && query.len() <= 1000 => {
                let settings = ayarlar_taslagi(app);
                thread::spawn(move || match downloader::versions(&settings, &query) {
                    Ok(rows) => json(istek, &rows),
                    Err(e) => hata(istek, 502, &e.to_string()),
                });
            }
            _ => hata(istek, 400, "Invalid search"),
        },
        (false, "/api/open") => match govde_oku::<Gorev>(&mut istek) {
            Ok(task) => {
                guncellemeyi_bekle();
                let settings = ayarlar_taslagi(app);
                thread::spawn(move || match downloader::playlisti_ac(&settings, &task) {
                    Ok(list) => json(istek, &serde_json::json!({
                        "songs": list.sarkilar, "list": list.liste, "note": list.uyari,
                    })),
                    Err(e) => hata(istek, 502, &e),
                });
            }
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/match") => match govde_oku::<EslesmeIstek>(&mut istek) {
            Ok(mut i) => {
                let settings = Ayarlar { sansursuz: i.sansursuz, sources: i.sources, ..ayarlar_taslagi(app) };
                thread::spawn(move || {
                    crate::matcher::match_song(&settings, &mut i.song);
                    json(istek, &i.song);
                });
            }
            Err(e) => hata(istek, 400, &e),
        },
        (_, p) if p.starts_with("/api/jellyfin") => jellyfin::handle(app, istek, p[13..].trim_start_matches('/')),
        (true, "/api/scan") => library::scan_progress(istek),
        (true, "/api/library") => store::send(istek),
        (false, "/api/library") => store::keep(istek),
        (true, "/api/playing") => playing::send(istek),
        (false, "/api/playing") => playing::keep(istek),
        (false, "/api/delete") => library::delete(app, istek),
        (false, "/api/restore") => library::restore(app, istek),
        (false, "/api/cover") => library::save_cover(istek),
        (true, p) if p.starts_with("/cover/") => library::send_cover(istek, &p[7..]),
        (false, "/api/onizle") => match govde_oku::<OnizleIstek>(&mut istek) {
            Ok(i) => json(istek, &downloader::listeyi_coz(&i.metin, i.format, i.isim)),
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/baslat") => match govde_oku::<BaslatIstek>(&mut istek) {
            Ok(i) => match baslat(app, i) {
                Ok(started) => json(istek, &started),
                Err(e) => hata(istek, 400, &format!("{e:#}")),
            },
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/durdur") => {
            let running = {
                let mut d = app.durum.lock().unwrap();
                if d.calisiyor {
                    d.durdur_istendi = true;
                    for o in &mut d.ogeler {
                        if matches!(o.durum, "bekliyor" | "araniyor" | "indiriliyor" | "isleniyor") {
                            o.durum = "iptal";
                            o.mesaj.clear();
                        }
                    }
                    downloader::stop_jobs()
                } else {
                    vec![]
                }
            };
            json(istek, &serde_json::json!({ "tamam": true }));
            thread::spawn(move || downloader::kill_trees(&running));
        }
        (false, "/api/cancel") => match govde_oku::<CancelRequest>(&mut istek) {
            Ok(i) => {
                let running = {
                    let mut d = app.durum.lock().unwrap();
                    let mut songs = vec![];
                    if d.calisiyor && d.no == i.no {
                        for k in i.songs {
                            let Some(o) = d.ogeler.get_mut(k) else { continue };
                            if matches!(o.durum, "bekliyor" | "araniyor" | "indiriliyor" | "isleniyor") {
                                o.durum = "iptal";
                                o.yuzde = 0.0;
                                o.mesaj.clear();
                                songs.push(o.cancel.clone());
                            }
                        }
                    }
                    downloader::cancel_jobs(&songs)
                };
                json(istek, &serde_json::json!({ "tamam": true }));
                thread::spawn(move || downloader::kill_trees(&running));
            }
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/temizle") => {
            let mut d = app.durum.lock().unwrap();
            if !d.calisiyor {
                d.ogeler.clear();
                d.listeler.clear();
            }
            drop(d);
            json(istek, &serde_json::json!({ "tamam": true }))
        }
        (false, "/api/show") => match govde_oku::<String>(&mut istek) {
            Ok(id) => library::show_file(app, istek, &id),
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/klasor-ac") => match govde_oku::<KlasorIstek>(&mut istek) {
            Ok(i) => {
                let klasor = PathBuf::from(i.klasor.trim());
                match std::fs::create_dir_all(&klasor) {
                    Ok(()) => {
                        let opened = std::path::absolute(&klasor)
                            .and_then(|path| downloader::komut("explorer").arg(path).spawn());
                        match opened {
                            Ok(_) => json(istek, &serde_json::json!({ "tamam": true })),
                            Err(e) => hata(istek, 500, &format!("Could not open the folder: {e}")),
                        }
                    }
                    Err(e) => hata(istek, 400, &format!("Could not open the folder: {e}")),
                }
            }
            Err(e) => hata(istek, 400, &e),
        },
        (true, "/api/guncelleme") => {
            let g = app.guncelleme.lock().unwrap().clone();
            json(istek, &serde_json::json!({ "surum": crate::updater::SURUM, "guncelleme": g }))
        }
        (true, "/api/goster") => {
            if let Some(f) = app.goster.lock().unwrap().as_ref() {
                f();
            }
            yanit(istek, 200, "text/plain", "tamam".into())
        }
        (true, "/api/kurulum") => {
            let k = app.kurulum.lock().unwrap().clone();
            json(istek, &k)
        }
        (false, "/api/tools-folder") => match govde_oku::<ToolsFolder>(&mut istek) {
            Ok(i) => {
                let folder = PathBuf::from(i.klasor.trim());
                if !folder.is_absolute() {
                    return hata(istek, 400, "Choose a full folder path, such as D:\\Music.");
                }
                let Some(bring) = i.bring else {
                    return json(istek, &serde_json::json!({ "tools": crate::tools::elsewhere(&folder) }));
                };
                let (state, tools) = (Arc::clone(&app.durum), Arc::clone(&app.araclar));
                // Copying to another drive takes a moment.
                thread::spawn(move || {
                    // No download and no update of the tools starts before this is done.
                    let _lock = GUNCELLEME.lock().unwrap_or_else(|e| e.into_inner());
                    if state.lock().unwrap().calisiyor {
                        return hata(istek, 409, "Songs are still downloading. Change the folder when they are done.");
                    }
                    if let Err(e) = crate::tools::change_dir(&folder, bring) {
                        return hata(istek, 400, &e);
                    }
                    *tools.lock().unwrap() = downloader::araclari_bul(None);
                    json(istek, &serde_json::json!({ "tamam": true }))
                });
            }
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/kur") => match govde_oku::<KurIstek>(&mut istek) {
            Ok(i) => {
                let klasor = PathBuf::from(i.klasor.trim());
                let made = if klasor.is_absolute() {
                    std::fs::create_dir_all(&klasor).map_err(|e| format!("Could not create the folder: {e}"))
                } else {
                    Err("Choose a full folder path, such as D:\\Music.".into())
                };
                match made.and_then(|_| if i.araclar { crate::tools::choose_dir(&klasor) } else { Ok(()) }) {
                    Ok(()) => {
                        app.durum.lock().unwrap().klasor = klasor.to_string_lossy().into_owned();
                        if i.araclar {
                            kurulumu_baslat(app);
                        }
                        json(istek, &serde_json::json!({ "tamam": true }))
                    }
                    Err(e) => hata(istek, 400, &e),
                }
            }
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/update") => {
            crate::updater::install(Arc::clone(&app.guncelleme));
            json(istek, &serde_json::json!({ "tamam": true }))
        }
        // Only when nothing is downloading: the page asks again after that.
        (false, "/api/restart") => {
            let busy = {
                let mut d = app.durum.lock().unwrap();
                let busy = d.calisiyor;
                // No download may start any more.
                d.durdur_istendi |= !busy;
                busy
            };
            if busy {
                return hata(istek, 409, "Songs are still downloading. Try again when they are done.");
            }
            playing::save();
            match crate::updater::start_new() {
                Ok(()) => {
                    json(istek, &serde_json::json!({ "tamam": true }));
                    thread::spawn(|| {
                        thread::sleep(Duration::from_millis(300));
                        std::process::exit(0);
                    });
                }
                Err(e) => hata(istek, 500, &e),
            }
        }
        (false, "/api/release") => {
            tarayici_ac(crate::updater::PAGE);
            json(istek, &serde_json::json!({ "tamam": true }))
        }
        (false, "/api/kapat") => {
            // Suren indirmeler yarida kalir; sayfa once kullaniciya sorar
            app.durum.lock().unwrap().durdur_istendi = true;
            playing::save();
            json(istek, &serde_json::json!({ "tamam": true }));
            println!("Quit requested, shutting down.");
            thread::spawn(|| {
                thread::sleep(Duration::from_millis(300));
                std::process::exit(0);
            });
        }
        _ => hata(istek, 404, "Not found"),
    }
}

fn ayarlar_taslagi(app: &Uygulama) -> Ayarlar {
    // Kilit tek sefer alinir (ayni ifadede iki kez almak kilitlenmeye yol acar)
    let (yt_dlp, ffmpeg) = app.araclar.lock().unwrap().clone();
    Ayarlar {
        yt_dlp,
        ffmpeg,
        output: PathBuf::new(),
        ses_kalite: "0".into(),
        dry_run: false,
        arsiv: true,
        sansursuz: true,
        sources: Vec::new(),
    }
}

/// The download the songs are in, and the place of each one in its list.
#[derive(Serialize)]
struct Baslayan {
    no: u64,
    places: Vec<usize>,
}

/// Is it the same song, saved as the same file? Then it is not downloaded twice.
fn same_song(o: &Oge, song: &Gorev, ayarlar: &Ayarlar) -> bool {
    let g = &o.gorev;
    // The same song on two albums is two files.
    let album = |g: &Gorev| g.album_track.as_ref().map(|t| t.album.to_lowercase());
    g.format == song.format
        && album(g) == album(song)
        && g.arama == song.arama
        && g.kaynak == song.kaynak
        && (g.spotify.is_none() || song.spotify.is_none() || g.spotify == song.spotify)
        && o.ayarlar.output == ayarlar.output
        && (song.video.is_none() || g.video.is_none() || g.video == song.video)
}

/// Starts a download, or adds the songs to the one that is running.
fn baslat(app: &Uygulama, istek: BaslatIstek) -> Result<Baslayan> {
    let mut gorevler = if istek.songs.is_empty() {
        downloader::listeyi_coz(&istek.metin, istek.format, istek.isim)
    } else {
        istek.songs.into_iter().map(clean_song).collect()
    };
    if gorevler.iter().any(|g| g.playlist) {
        bail!("Open the playlist before downloading it.");
    }
    if !istek.album_tracks.is_empty() {
        if istek.album_tracks.len() != gorevler.len() {
            bail!("The number of album tracks does not match.");
        }
        for (g, track) in gorevler.iter_mut().zip(istek.album_tracks) {
            g.album_track = Some(track);
        }
    }
    if gorevler.is_empty() {
        bail!("The list is empty. Write one song per line, such as 'tarkan kuzu kuzu mp3'.");
    }
    if app.kurulum.lock().unwrap().calisiyor {
        bail!("The download tools are still being set up. Try again when that finishes.");
    }
    guncellemeyi_bekle();
    let yt_dlp = app.araclar.lock().unwrap().0.clone();
    if !downloader::ytdlp_var_mi(&yt_dlp) {
        bail!(downloader::YTDLP_KURULUM);
    }
    let ses_kalite = downloader::kalite_coz(&istek.ses_kalite)?;
    let klasor = PathBuf::from(istek.klasor.trim());
    if istek.klasor.trim().is_empty() {
        bail!("Choose a save folder first.");
    }
    std::fs::create_dir_all(&klasor)
        .map_err(|e| anyhow::anyhow!("Could not create the folder ({}): {e}", klasor.display()))?;

    let ayarlar = Ayarlar {
        output: klasor.clone(),
        ses_kalite,
        sansursuz: istek.sansursuz,
        sources: istek.sources,
        ..ayarlar_taslagi(app)
    };

    for task in &mut gorevler {
        if let Some(id) = istek.versions.get(&task.arama).filter(|id| downloader::video_id(id)) {
            task.video = Some(id.clone());
            // A typed name is replaced by the real one once the song is known.
            let typed = downloader::typed_name(task);
            if let Some(name) = task.dosya_adi.as_mut().filter(|_| !typed) {
                if ayarlar.output.join(format!("{name}.{}", task.format.ext())).exists() {
                    name.push_str(&format!(" [{id}]"));
                }
            }
        }
    }
    let ayarlar = Arc::new(ayarlar);
    let items: Vec<Oge> = gorevler.iter().map(|song| {
        let item = oge_yap(song, &ayarlar);
        match song.own.as_ref().and_then(|id| own_file(&app.medya, id)) {
            // It only takes its place in the playlist. Its file is not checked again, because
            // a file that fails the check is deleted.
            Some((path, tags)) => Oge {
                durum: "atlandi", yuzde: 100.0, mesaj: "Already downloaded".into(),
                medya: song.own.clone(), yol: Some(path), dogrulama: Some(tags), ..item
            },
            None => item,
        }
    }).collect();
    println!("Downloading {} songs -> {}", gorevler.len(), klasor.display());

    let mut d = app.durum.lock().unwrap();
    if d.calisiyor && d.durdur_istendi {
        bail!("The downloads are stopping. Try again in a moment.");
    }
    let running = d.calisiyor;
    if !running {
        d.calisiyor = true;
        d.no += 1;
        d.basladi = Some(std::time::SystemTime::now());
        d.durdur_istendi = false;
        downloader::allow_jobs();
        // Songs that failed stay in the list, so they can still be tried again.
        d.ogeler.retain(|o| matches!(o.durum, "hata" | "iptal"));
        for o in &mut d.ogeler {
            o.tur = o.tur.max(2);
        }
        d.listeler.clear();
        d.uyarilar.clear();
    }
    d.klasor = klasor.to_string_lossy().into_owned();
    d.asama = "indirme";
    let known = d.ogeler.len();
    let mut places = vec![];
    for item in items {
        let place = d.ogeler[..known].iter().position(|o| same_song(o, &item.gorev, &ayarlar));
        match place {
            Some(i) => {
                if matches!(d.ogeler[i].durum, "hata" | "iptal") {
                    d.ogeler[i] = item;
                }
                places.push(i);
            }
            None => {
                places.push(d.ogeler.len());
                d.ogeler.push(item);
            }
        }
    }
    for mut list in istek.lists {
        list.uyeler = list.uyeler.iter().filter_map(|&i| places.get(i).copied()).collect();
        d.listeler.push(list);
    }
    let started = Baslayan { no: d.no, places };
    drop(d);

    if !running {
        let paralel = istek.paralel.clamp(1, downloader::MAX_AT_ONCE);
        let otomatik_tekrar = istek.otomatik_tekrar;
        let durum = Arc::clone(&app.durum);
        let medya = Arc::clone(&app.medya);
        thread::spawn(move || calistir_is(durum, medya, paralel, otomatik_tekrar));
    }
    Ok(started)
}

/// The file of a song in the library, when it is still there.
fn own_file(medya: &library::Medya, id: &str) -> Option<(PathBuf, downloader::Dogrulama)> {
    let index = medya.lock().unwrap();
    let song = index.get(id).filter(|song| song.path.is_file())?;
    Some((song.path.clone(), song.tags.clone()))
}

/// The page may edit songs, so names and ids are checked like any other input.
fn clean_song(mut song: Gorev) -> Gorev {
    song.dosya_adi = song.dosya_adi.map(|n| downloader::dosya_adi_temizle(&n)).filter(|n| !n.is_empty());
    song.video = song.video.filter(|id| downloader::video_id(id));
    song.kaynak = song.kaynak.filter(|url| url.starts_with("https://www.youtube.com/watch?v="));
    song
}

fn oge_yap(g: &Gorev, ayarlar: &Arc<Ayarlar>) -> Oge {
    Oge {
        gorev: g.clone(),
        durum: "bekliyor",
        yuzde: 0.0,
        mesaj: String::new(),
        tur: 1,
        yol: None,
        id: String::new(),
        ayarlar: Arc::clone(ayarlar),
        cancel: Default::default(),
        dogrulama: None,
        medya: None,
    }
}

fn durdur_istendi_mi(durum: &Mutex<Durum>) -> bool {
    durum.lock().unwrap().durdur_istendi
}

/// Runs until every song is finished, including those added in the meantime.
fn calistir_is(durum: Arc<Mutex<Durum>>, medya: library::Medya, paralel: usize, otomatik_tekrar: bool) {
    loop {
        // Each song is verified right after it was downloaded. Files that were already
        // there are verified afterwards and downloaded again when they are broken.
        tur_calistir(&durum, &medya, paralel);
        listeyi_dogrula(&durum, &medya);

        // Every failed song gets one more try.
        let retry = {
            let mut d = durum.lock().unwrap();
            let stopping = d.durdur_istendi;
            let mut count = 0;
            for o in d.ogeler.iter_mut().filter(|o| otomatik_tekrar && !stopping && o.durum == "hata" && o.tur == 1) {
                o.durum = "bekliyor";
                o.tur += 1;
                o.yuzde = 0.0;
                o.mesaj = format!("Previous error: {}", o.mesaj);
                count += 1;
            }
            if count > 0 {
                d.asama = "tekrar";
            }
            count
        };
        if retry > 0 {
            println!("Retrying {retry} failed songs...");
            thread::sleep(Duration::from_secs(2));
            continue;
        }

        // The lock is held to the end, so a song is either in this download or in the next.
        let mut d = durum.lock().unwrap();
        if !d.durdur_istendi && d.ogeler.iter().any(|o| o.durum == "bekliyor") {
            d.asama = "indirme";
            continue;
        }
        finish(&mut d, &medya);
        return;
    }
}

fn finish(d: &mut Durum, medya: &library::Medya) {
    d.asama = "";
    let mut failed = std::collections::BTreeMap::<PathBuf, Vec<String>>::new();
    for o in &mut d.ogeler {
        if o.durum == "bekliyor" {
            o.durum = "iptal";
        }
        if matches!(o.durum, "tamam" | "atlandi") && o.medya.is_none() {
            o.medya = o.yol.clone()
                .or_else(|| downloader::beklenen_yol(&o.ayarlar, &o.gorev))
                .and_then(|yol| library::add(medya, &yol, o.gorev.format));
        }
        let lines = failed.entry(o.ayarlar.output.clone()).or_default();
        if o.durum == "hata" {
            lines.push(o.gorev.satir.clone());
        }
    }
    for (folder, lines) in failed {
        let file = folder.join("failed-downloads.txt");
        let _ = if lines.is_empty() {
            std::fs::remove_file(&file)
        } else {
            std::fs::write(&file, lines.join("\n") + "\n")
        };
    }
    downloader::allow_jobs();
    d.calisiyor = false;
    println!("Done.");
}

/// Verifies every file on the list that has not been checked yet. New songs go first.
fn listeyi_dogrula(
    durum: &Arc<Mutex<Durum>>,
    medya: &library::Medya,
) {
    durum.lock().unwrap().asama = "dogrulama";
    let count = durum.lock().unwrap().ogeler.len();
    for i in 0..count {
        // The matched song, so its file can be found without another search.
        let (gorev, ayarlar) = {
            let d = durum.lock().unwrap();
            if d.durdur_istendi || d.ogeler.iter().any(|o| o.durum == "bekliyor") {
                break;
            }
            (d.ogeler[i].gorev.clone(), Arc::clone(&d.ogeler[i].ayarlar))
        };
        let (gorev, ayarlar) = (&gorev, &*ayarlar);
        let (onceki, yol, dogrulandi, id) = {
            let d = durum.lock().unwrap();
            let o = &d.ogeler[i];
            (
                o.durum,
                o.yol.clone().or_else(|| downloader::beklenen_yol(ayarlar, gorev)),
                o.dogrulama.is_some(),
                o.id.clone(),
            )
        };
        if !matches!(onceki, "tamam" | "atlandi") || dogrulandi {
            continue;
        }
        guncelle(durum, i, |o| o.durum = "dogrulaniyor");
        // Dosya adi YouTube basligindan geliyorsa yerini yt-dlp'ye soruyoruz
        let (mut id, yol) = match yol {
            Some(y) => (id, Some(y)),
            None => match downloader::kimlik_ve_yol(ayarlar, gorev) {
                Some((k, y)) => (k, Some(y)),
                None => (id, None),
            },
        };
        let Some(yol) = yol else {
            guncelle(durum, i, |o| o.durum = onceki);
            continue;
        };
        let sonuc = downloader::dogrula(ayarlar, &yol, gorev.format);
        // Bozuk dosyanin arsiv kaydini silebilmek icin video kimligi gerekir
        if sonuc.durum == "hata" && id.is_empty() {
            id = downloader::kimlik_ve_yol(ayarlar, gorev)
                .map(|(k, _)| k)
                .unwrap_or_default();
        }
        if sonuc.durum == "hata" {
            eprintln!("CHECK FAILED: {}  {}", gorev.satir, sonuc.sorunlar.join(", "));
        }
        guncelle(durum, i, |o| {
            o.id = id;
            dogrulamayi_isle(medya, ayarlar, gorev, o, yol, sonuc);
            if onceki == "atlandi" && o.durum == "tamam" {
                o.durum = "atlandi";
                if !o.mesaj.starts_with("Already downloaded") {
                    o.mesaj = format!("Already downloaded · {}", o.mesaj);
                }
            }
        });
    }
}

/// Limits how many songs use the connection at once. A song gives its place back when
/// its file has arrived, so converting it does not hold up the next download.
struct Gate {
    free: Mutex<usize>,
    changed: std::sync::Condvar,
}

struct Pass<'a> {
    gate: &'a Gate,
    used: std::sync::atomic::AtomicBool,
}

impl Gate {
    fn enter(&self) -> Pass<'_> {
        let mut free = self.free.lock().unwrap();
        while *free == 0 {
            free = self.changed.wait(free).unwrap();
        }
        *free -= 1;
        Pass { gate: self, used: false.into() }
    }
}

impl Pass<'_> {
    fn leave(&self) {
        if !self.used.swap(true, Ordering::SeqCst) {
            *self.gate.free.lock().unwrap() += 1;
            self.gate.changed.notify_one();
        }
    }
}

impl Drop for Pass<'_> {
    fn drop(&mut self) {
        self.leave();
    }
}

/// Counts as working until it is dropped, even when a worker fails.
struct Busy(Arc<AtomicUsize>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Downloads the waiting songs, `paralel` at a time, and converts beside that. Songs
/// that are added while it works are taken too.
fn tur_calistir(durum: &Arc<Mutex<Durum>>, medya: &library::Medya, paralel: usize) {
    let busy = Arc::new(AtomicUsize::new(0));
    let gate = Arc::new(Gate { free: Mutex::new(paralel), changed: Default::default() });
    let converting = thread::available_parallelism().map_or(2, |n| n.get() / 3).clamp(1, 4);

    let isciler: Vec<_> = (0..paralel + converting)
        .map(|_| {
            let (gate, durum, medya, busy) =
                (Arc::clone(&gate), Arc::clone(durum), Arc::clone(medya), Arc::clone(&busy));
            thread::spawn(move || loop {
                let next = {
                    let mut d = durum.lock().unwrap();
                    if d.durdur_istendi {
                        break;
                    }
                    let toplam = d.ogeler.len();
                    d.ogeler.iter_mut().enumerate().find(|(_, o)| o.durum == "bekliyor").map(|(i, o)| {
                        o.durum = "araniyor";
                        busy.fetch_add(1, Ordering::SeqCst);
                        (i, toplam, Arc::clone(&o.ayarlar), o.cancel.clone(), Busy(Arc::clone(&busy)))
                    })
                };
                let Some((i, toplam, ayarlar, cancel, _busy)) = next else {
                    if busy.load(Ordering::SeqCst) == 0 {
                        break;
                    }
                    // More songs may be added while the others are still downloading.
                    thread::sleep(Duration::from_millis(250));
                    continue;
                };
                downloader::work_on(&cancel);
                let mut gorev = durum.lock().unwrap().ogeler[i].gorev.clone();
                let asked = gorev.clone();
                crate::matcher::match_song(&ayarlar, &mut gorev);
                // Another song under this name would be worse than none. The next try searches again.
                let nothing = gorev.video.is_none() && gorev.kaynak.is_none() && !gorev.arama.contains("://");
                if gorev.unsure || nothing {
                    if !downloader::is_cancelled(&cancel) {
                        guncelle(&durum, i, |o| if o.durum == "araniyor" {
                            o.durum = "hata";
                            o.mesaj = match &gorev.found {
                                Some(name) => format!("Not found on YouTube. The closest match is {name}"),
                                None => "Not found on YouTube".into(),
                            };
                            o.gorev = Gorev { video: None, matched: false, unsure: true, found: gorev.found.clone(), ..asked };
                        });
                    }
                    continue;
                }
                let gorev_format = gorev.format;
                {
                    // Named while the list is locked, so two songs never get the same file.
                    let mut d = durum.lock().unwrap();
                    downloader::name_after_song(&ayarlar, &mut gorev, |name| {
                        d.ogeler.iter().enumerate().any(|(k, o)| {
                            k != i
                                && matches!(o.durum, "araniyor" | "indiriliyor" | "isleniyor" | "dogrulaniyor")
                                && o.gorev.format == gorev_format
                                && o.ayarlar.output == ayarlar.output
                                && o.gorev.dosya_adi.as_ref().is_some_and(|n| n.to_lowercase() == name.to_lowercase())
                        })
                    });
                    d.ogeler[i].gorev = gorev.clone();
                }
                let gorev = &gorev;
                let pass = gate.enter();
                if durdur_istendi_mi(&durum) {
                    guncelle(&durum, i, |o| o.durum = "iptal");
                    break;
                }
                // It is marked already, and may have been added again since.
                if downloader::is_cancelled(&cancel) {
                    continue;
                }

                let ilerleme = |y: f32| {
                    if y >= 100.0 {
                        pass.leave();
                    }
                    guncelle(&durum, i, |o| if o.durum != "iptal" && !downloader::is_cancelled(&cancel) {
                        o.yuzde = y;
                        o.durum = if y >= 100.0 { "isleniyor" } else { "indiriliyor" };
                    })
                };
                let sonuc = downloader::indir(&ayarlar, gorev, &ilerleme);

                let etiket = format!("[{}/{}]", i + 1, toplam);
                match sonuc {
                    Sonuc::Indirildi { yol, id } => {
                        guncelle(&durum, i, |o| {
                            o.durum = "dogrulaniyor";
                            o.id = id;
                        });
                        // Her sarki iner inmez dogrulanir
                        let d = downloader::dogrula(&ayarlar, &yol, gorev.format);
                        let ad = dosya_adi(&yol);
                        if d.durum == "hata" {
                            eprintln!("{etiket} CHECK FAILED: {ad}  {}", d.sorunlar.join(", "));
                        } else {
                            println!("{etiket} OK  -> {ad}");
                        }
                        guncelle(&durum, i, |o| dogrulamayi_isle(&medya, &ayarlar, gorev, o, yol, d));
                    }
                    Sonuc::Bulundu(bilgi) => guncelle(&durum, i, |o| {
                        o.durum = "tamam";
                        o.mesaj = bilgi;
                    }),
                    Sonuc::ZatenVar => guncelle(&durum, i, |o| {
                        println!("{etiket} SKIPPED: {}", o.gorev.satir);
                        o.durum = "atlandi";
                        o.yuzde = 100.0;
                        o.mesaj = "Already downloaded".into();
                        o.medya = downloader::beklenen_yol(&ayarlar, gorev)
                            .and_then(|yol| library::add(&medya, &yol, gorev.format));
                    }),
                    Sonuc::Hata(_) if downloader::is_cancelled(&cancel) => {}
                    Sonuc::Hata(_) if durdur_istendi_mi(&durum) => guncelle(&durum, i, |o| {
                        o.durum = "iptal";
                        o.yuzde = 0.0;
                    }),
                    Sonuc::Hata(m) => guncelle(&durum, i, |o| {
                        eprintln!("{etiket} ERROR: {}  {m}", o.gorev.satir);
                        o.durum = "hata";
                        o.mesaj = m;
                    }),
                }
            })
        })
        .collect();

    for t in isciler {
        let _ = t.join();
    }
}

fn dosya_adi(yol: &std::path::Path) -> String {
    yol.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Dogrulama sonucunu ogeye yazar. Dosya bozuksa siler ve arsivden cikarir ki
/// tekrar indirilebilsin.
fn dogrulamayi_isle(
    medya: &library::Medya,
    ayarlar: &Ayarlar,
    gorev: &Gorev,
    o: &mut Oge,
    yol: PathBuf,
    d: downloader::Dogrulama,
) {
    if d.durum == "hata" {
        let _ = std::fs::remove_file(&yol);
        downloader::arsivden_sil(ayarlar, gorev.format, &o.id);
        o.durum = "hata";
        o.mesaj = format!("File check failed: {}", d.sorunlar.join(", "));
        o.yol = None;
    } else {
        if o.durum != "atlandi" {
            o.durum = "tamam";
            o.mesaj = dosya_adi(&yol);
        }
        o.yuzde = 100.0;
        // From now on the song can be played from the list.
        o.medya = library::add(medya, &yol, gorev.format);
        o.yol = Some(yol);
    }
    o.dogrulama = Some(d);
}

fn guncelle(durum: &Mutex<Durum>, i: usize, f: impl FnOnce(&mut Oge)) {
    if let Some(o) = durum.lock().unwrap().ogeler.get_mut(i) {
        f(o);
    }
}

#[derive(Default, Clone, Serialize)]
struct Kurulum {
    calisiyor: bool,
    mesaj: String,
    /// How much is done, from 0 to 1
    oran: f32,
    /// Son kurulum: None = hic denenmedi, Some(true) = basarili
    basarili: Option<bool>,
}

/// Eksik yt-dlp / ffmpeg'i arka planda indirir, sonra araclari yeniden bulur.
fn kurulumu_baslat(app: &Uygulama) {
    {
        let mut k = app.kurulum.lock().unwrap();
        if k.calisiyor {
            return;
        }
        *k = Kurulum { calisiyor: true, mesaj: "Starting setup…".into(), oran: 0.0, basarili: None };
    }
    let ayarlar = ayarlar_taslagi(app);
    let araclar = Arc::clone(&app.araclar);
    let kurulum = Arc::clone(&app.kurulum);
    thread::spawn(move || {
        let ytdlp_eksik = downloader::ytdlp_surumu(&ayarlar.yt_dlp).is_none();
        let ffmpeg_eksik = !downloader::ffmpeg_works(&ayarlar);
        let bildir = |m: String, oran: f32| {
            println!("{m}");
            let mut k = kurulum.lock().unwrap();
            k.mesaj = m;
            k.oran = oran;
        };
        let sonuc = crate::tools::install_missing(ytdlp_eksik, ffmpeg_eksik, &bildir);
        let yeni = downloader::araclari_bul(None);
        let ytdlp_tamam = downloader::ytdlp_surumu(&yeni.0).is_some();
        let ffmpeg_tamam = yeni.1.is_some() || !ffmpeg_eksik;
        *araclar.lock().unwrap() = yeni;
        let mut k = kurulum.lock().unwrap();
        k.calisiyor = false;
        match sonuc {
            Err(e) => {
                k.mesaj = e;
                k.basarili = Some(false);
            }
            Ok(()) if ytdlp_tamam && ffmpeg_tamam => {
                k.mesaj = "Tools are ready.".into();
                k.basarili = Some(true);
            }
            Ok(()) => {
                k.mesaj = "Setup finished but the tools were not found. Try closing and reopening Vinyra.".into();
                k.basarili = Some(false);
            }
        }
    });
}

#[test]
fn updates_only_vinyras_own_ytdlp() {
    let own = [PathBuf::from(r"C:\Portable"), PathBuf::from(r"C:\Programs\Vinyra")];
    assert!(owned_tool(&own[0].join("yt-dlp.exe"), &own));
    assert!(owned_tool(&own[1].join("yt-dlp.exe"), &own));
    assert!(!owned_tool(std::path::Path::new(r"C:\WinGet\Links\yt-dlp.exe"), &own));
    assert!(!owned_tool(std::path::Path::new("yt-dlp"), &own));
}
