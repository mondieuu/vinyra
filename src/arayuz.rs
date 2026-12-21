//! Tarayicida acilan arayuz: 127.0.0.1 uzerinde kucuk bir web sunucusu.
//! Sayfa (arayuz.html) programin icine gomulu gelir.

use crate::indirici::{self, Ayarlar, Format, Gorev, Isim, Sonuc};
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

const SAYFA: &str = include_str!("arayuz.html");
const KIMLIK: &str = "vinyra-arayuz";
const SIMGE_PNG: &[u8] = include_bytes!("../kaynaklar/vinyra-128.png");

#[derive(Serialize, Clone)]
struct Oge {
    satir: String,
    arama: String,
    format: Format,
    dosya_adi: Option<String>,
    playlist: bool,
    baslik: Option<String>,
    /// bekliyor | aciliyor | araniyor | indiriliyor | isleniyor | dogrulaniyor | tamam | atlandi | hata | iptal
    durum: &'static str,
    yuzde: f32,
    mesaj: String,
    /// Kacinci deneme (otomatik tekrar icin)
    tur: u32,
    #[serde(skip)]
    yol: Option<PathBuf>,
    #[serde(skip)]
    id: String,
    dogrulama: Option<indirici::Dogrulama>,
}

#[derive(Default, Serialize)]
struct Durum {
    calisiyor: bool,
    durdur_istendi: bool,
    /// indirme | tekrar | dogrulama
    asama: &'static str,
    klasor: String,
    ogeler: Vec<Oge>,
    /// Playlist acilirken cikan notlar (or. Spotify'da ilk 100 sarki)
    uyarilar: Vec<String>,
}

struct Uygulama {
    port: u16,
    /// Kendi penceresinde mi calisiyor (tarayicisiz)?
    uygulama_modu: bool,
    goster: Arc<Mutex<Option<Box<dyn Fn() + Send>>>>,
    guncelleme: crate::guncelleme::Paylasilan,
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
struct BaslatIstek {
    metin: String,
    format: Format,
    isim: Isim,
    ses_kalite: String,
    video_kalite: u32,
    klasor: String,
    paralel: usize,
    #[serde(default = "evet")]
    otomatik_tekrar: bool,
    #[serde(default = "evet")]
    sansursuz: bool,
}

fn evet() -> bool {
    true
}

#[derive(Deserialize)]
struct KlasorIstek {
    klasor: String,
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
        bail!("{port} portu baska bir program tarafindan kullaniliyor. --port 7879 gibi baska bir port deneyin.");
    };
    let url = format!("http://127.0.0.1:{port}/");

    let (yt_dlp, ffmpeg) = indirici::araclari_bul(yt_dlp_arg);
    if indirici::ytdlp_surumu(&yt_dlp).is_none() {
        eprintln!("UYARI: {}", indirici::YTDLP_KURULUM);
    }
    let uygulama = Uygulama {
        port,
        uygulama_modu,
        araclar: Arc::new(Mutex::new((yt_dlp, ffmpeg))),
        kurulum: Arc::new(Mutex::new(Kurulum::default())),
        durum: Arc::new(Mutex::new(Durum {
            klasor: varsayilan_klasor(),
            ..Default::default()
        })),
        son_istek: Arc::new(Mutex::new(Instant::now())),
        goster: Arc::new(Mutex::new(None)),
        guncelleme: Default::default(),
    };
    if uygulama_modu {
        let calisma = Arc::clone(&uygulama.durum);
        crate::guncelleme::baslat(Arc::clone(&uygulama.guncelleme), move || calisma.lock().unwrap().calisiyor);
        ytdlp_guncelle(&uygulama.araclar.lock().unwrap().0);
    }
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
            isle(&uygulama, istek);
        }
    });
    Ok(Acilis::Yeni(disari))
}

/// Kurulumla gelen yt-dlp (program klasorunde) arka planda kendini gunceller.
/// YouTube sik degisir; eski yt-dlp bir sure sonra indiremez hale gelir.
fn ytdlp_guncelle(yt_dlp: &str) {
    let yol = PathBuf::from(yt_dlp);
    let program_klasoru = std::env::current_exe().ok().and_then(|p| p.parent().map(|k| k.to_path_buf()));
    if !yol.is_file() || yol.parent() != program_klasoru.as_deref() {
        return;
    }
    // Kilit thread icinde alinir; guncelleme bitene kadar indirme baslamaz
    let (hazir_tx, hazir_rx) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let _kilit = GUNCELLEME.lock().unwrap_or_else(|e| e.into_inner());
        let _ = hazir_tx.send(());
        let _ = indirici::komut(&yol).arg("-U").stdin(std::process::Stdio::null()).output();
    });
    let _ = hazir_rx.recv_timeout(Duration::from_secs(2));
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
            println!("Vinyra zaten acik, tarayicida gosteriliyor: {url}");
            tarayici_ac(&url);
            thread::sleep(Duration::from_secs(2));
        }
        Acilis::Yeni(s) => {
            println!("Vinyra arayuzu acildi: {}", s.url);
            println!("Sayfadaki Kapat dugmesiyle ya da sayfayi kapatinca program da kapanir.\n");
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
            println!("Sayfa kapandi, program kapaniyor.");
            std::process::exit(0);
        }
    });
}

/// Varsayilan kayit yeri: Windows'un Muzik klasoru icinde "Vinyra".
fn varsayilan_klasor() -> String {
    muzik_klasoru()
        .join("Vinyra")
        .to_string_lossy()
        .into_owned()
}

/// Windows'un Muzik klasorunu bulur (OneDrive'a ya da baska diske tasinmis olabilir).
fn muzik_klasoru() -> PathBuf {
    let ev = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into()));
    let kayit = indirici::komut("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders",
            "/v",
            "My Music",
        ])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();

    // Satir bicimi: "    My Music    REG_EXPAND_SZ    %USERPROFILE%\Music"
    let yol = kayit
        .lines()
        .find(|l| l.contains("My Music"))
        .and_then(|l| l.split("REG_").nth(1))
        .and_then(|l| l.split_once(char::is_whitespace))
        .map(|(_, deger)| ortam_degiskenlerini_ac(deger.trim()))
        .filter(|y| !y.is_empty() && !y.contains('\u{FFFD}') && !y.contains('%'))
        .map(PathBuf::from);

    yol.unwrap_or_else(|| ev.join("Music"))
}

/// "%USERPROFILE%\Music" -> "C:\Users\...\Music"
fn ortam_degiskenlerini_ac(metin: &str) -> String {
    let mut sonuc = String::new();
    let mut parcalar = metin.split('%');
    sonuc.push_str(parcalar.next().unwrap_or(""));
    let mut degisken_mi = true;
    for parca in parcalar {
        if degisken_mi {
            match std::env::var(parca) {
                Ok(v) => sonuc.push_str(&v),
                Err(_) => {
                    sonuc.push('%');
                    sonuc.push_str(parca);
                    sonuc.push('%');
                }
            }
        } else {
            sonuc.push_str(parca);
        }
        degisken_mi = !degisken_mi;
    }
    sonuc
}

fn tarayici_ac(url: &str) {
    let _ = indirici::komut("cmd").args(["/C", "start", "", url]).spawn();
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
        .map_err(|e| format!("istek okunamadi: {e}"))?;
    serde_json::from_str(&metin).map_err(|e| format!("gecersiz istek: {e}"))
}

fn isle(app: &Uygulama, mut istek: Request) {
    if !guvenli_mi(&istek, app.port) {
        return hata(istek, 403, "izin verilmedi");
    }
    let yol = istek.url().split('?').next().unwrap_or("/").to_string();
    let get = *istek.method() == Method::Get;
    *app.son_istek.lock().unwrap() = Instant::now();

    match (get, yol.as_str()) {
        (true, "/") => yanit(istek, 200, "text/html; charset=utf-8", SAYFA.to_string()),
        (true, "/simge.png") => {
            let tur = Header::from_bytes(&b"Content-Type"[..], &b"image/png"[..]).expect("baslik");
            let _ = istek.respond(Response::from_data(SIMGE_PNG).with_header(tur));
        }
        (true, "/api/kimlik") => yanit(istek, 200, "text/plain", KIMLIK.to_string()),
        (true, "/api/bilgi") => {
            guncellemeyi_bekle();
            let yt_dlp = app.araclar.lock().unwrap().0.clone();
            let ytdlp = indirici::ytdlp_surumu(&yt_dlp);
            let ffmpeg = indirici::ffmpeg_var_mi(&ayarlar_taslagi(app));
            let klasor = app.durum.lock().unwrap().klasor.clone();
            json(
                istek,
                &serde_json::json!({ "ytdlp": ytdlp, "ffmpeg": ffmpeg, "klasor": klasor, "uygulama": app.uygulama_modu }),
            )
        }
        (true, "/api/durum") => {
            let d = app.durum.lock().unwrap();
            let govde = serde_json::to_string(&*d).unwrap_or_default();
            drop(d);
            yanit(istek, 200, "application/json; charset=utf-8", govde)
        }
        (false, "/api/onizle") => match govde_oku::<OnizleIstek>(&mut istek) {
            Ok(i) => json(istek, &indirici::listeyi_coz(&i.metin, i.format, i.isim)),
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/baslat") => match govde_oku::<BaslatIstek>(&mut istek) {
            Ok(i) => match baslat(app, i) {
                Ok(n) => json(istek, &serde_json::json!({ "adet": n })),
                Err(e) => hata(istek, 400, &format!("{e:#}")),
            },
            Err(e) => hata(istek, 400, &e),
        },
        (false, "/api/durdur") => {
            app.durum.lock().unwrap().durdur_istendi = true;
            json(istek, &serde_json::json!({ "tamam": true }))
        }
        (false, "/api/temizle") => {
            let mut d = app.durum.lock().unwrap();
            if !d.calisiyor {
                d.ogeler.clear();
            }
            drop(d);
            json(istek, &serde_json::json!({ "tamam": true }))
        }
        (false, "/api/klasor-ac") => match govde_oku::<KlasorIstek>(&mut istek) {
            Ok(i) => {
                let klasor = PathBuf::from(i.klasor.trim());
                match std::fs::create_dir_all(&klasor) {
                    Ok(()) => {
                        let _ = indirici::komut("explorer").arg(&klasor).spawn();
                        json(istek, &serde_json::json!({ "tamam": true }))
                    }
                    Err(e) => hata(istek, 400, &format!("klasor acilamadi: {e}")),
                }
            }
            Err(e) => hata(istek, 400, &e),
        },
        (true, "/api/guncelleme") => {
            let g = app.guncelleme.lock().unwrap().clone();
            json(istek, &serde_json::json!({ "surum": crate::guncelleme::SURUM, "guncelleme": g }))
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
        (false, "/api/kur") => {
            kurulumu_baslat(app);
            json(istek, &serde_json::json!({ "tamam": true }))
        }
        (false, "/api/kapat") => {
            // Suren indirmeler yarida kalir; sayfa once kullaniciya sorar
            app.durum.lock().unwrap().durdur_istendi = true;
            json(istek, &serde_json::json!({ "tamam": true }));
            println!("Kapat istendi, program kapaniyor.");
            thread::spawn(|| {
                thread::sleep(Duration::from_millis(300));
                std::process::exit(0);
            });
        }
        _ => hata(istek, 404, "bulunamadi"),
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
        video_kalite: 1080,
        dry_run: false,
        arsiv: true,
        sansursuz: true,
    }
}

fn baslat(app: &Uygulama, istek: BaslatIstek) -> Result<usize> {
    let gorevler = indirici::listeyi_coz(&istek.metin, istek.format, istek.isim);
    if gorevler.is_empty() {
        bail!("Liste bos. Her satira bir sarki yazin, or. 'tarkan kuzu kuzu mp3'.");
    }
    if app.kurulum.lock().unwrap().calisiyor {
        bail!("Gerekli araçlar kuruluyor; kurulum bitince tekrar deneyin.");
    }
    guncellemeyi_bekle();
    let yt_dlp = app.araclar.lock().unwrap().0.clone();
    if indirici::ytdlp_surumu(&yt_dlp).is_none() {
        bail!(indirici::YTDLP_KURULUM);
    }
    let ses_kalite = match indirici::kalite_coz(&istek.ses_kalite)? {
        indirici::Kalite::Ses(s) => s,
        indirici::Kalite::Video(_) => bail!("Ses kalitesi gecersiz: {}", istek.ses_kalite),
    };
    let klasor = PathBuf::from(istek.klasor.trim());
    if istek.klasor.trim().is_empty() {
        bail!("Kayit klasoru bos olamaz.");
    }
    std::fs::create_dir_all(&klasor)
        .map_err(|e| anyhow::anyhow!("Klasor olusturulamadi ({}): {e}", klasor.display()))?;

    let ayarlar = Ayarlar {
        output: klasor.clone(),
        ses_kalite,
        video_kalite: istek.video_kalite.clamp(144, 4320),
        sansursuz: istek.sansursuz,
        ..ayarlar_taslagi(app)
    };

    {
        let mut d = app.durum.lock().unwrap();
        if d.calisiyor {
            bail!("Zaten bir indirme devam ediyor.");
        }
        d.calisiyor = true;
        d.durdur_istendi = false;
        d.klasor = klasor.to_string_lossy().into_owned();
        d.ogeler = gorevler.iter().map(oge_yap).collect();
        d.uyarilar.clear();
        d.asama = if gorevler.iter().any(|g| g.playlist) { "playlist" } else { "indirme" };
    }

    let adet = gorevler.len();
    let paralel = istek.paralel.clamp(1, 8);
    let otomatik_tekrar = istek.otomatik_tekrar;
    let durum = Arc::clone(&app.durum);
    println!("{adet} sarki indiriliyor -> {}", klasor.display());
    thread::spawn(move || calistir_is(durum, ayarlar, gorevler, paralel, otomatik_tekrar));
    Ok(adet)
}

fn oge_yap(g: &Gorev) -> Oge {
    Oge {
        satir: g.satir.clone(),
        arama: g.arama.clone(),
        format: g.format,
        dosya_adi: g.dosya_adi.clone(),
        playlist: g.playlist,
        baslik: g.baslik.clone(),
        durum: "bekliyor",
        yuzde: 0.0,
        mesaj: String::new(),
        tur: 1,
        yol: None,
        id: String::new(),
        dogrulama: None,
    }
}

fn durdur_istendi_mi(durum: &Mutex<Durum>) -> bool {
    durum.lock().unwrap().durdur_istendi
}

/// Playlist satirlarini sarkilarina acar ve tabloyu yeniden kurar.
/// Acilamayan playlist tabloda "hata" olarak kalir (tekrar turuna girmez).
fn playlistleri_ac(durum: &Mutex<Durum>, ayarlar: &Ayarlar, gorevler: Vec<Gorev>) -> Vec<Gorev> {
    if !gorevler.iter().any(|g| g.playlist) {
        return gorevler;
    }
    let mut yeni_gorevler: Vec<Gorev> = Vec::new();
    let mut yeni_ogeler: Vec<Oge> = Vec::new();
    let mut uyarilar: Vec<String> = Vec::new();
    for (i, g) in gorevler.into_iter().enumerate() {
        if !g.playlist {
            if !yeni_gorevler.iter().any(|x| x.ayni_mi(&g)) {
                yeni_ogeler.push(oge_yap(&g));
                yeni_gorevler.push(g);
            }
            continue;
        }
        if durdur_istendi_mi(durum) {
            let mut o = oge_yap(&g);
            o.durum = "iptal";
            yeni_ogeler.push(o);
            yeni_gorevler.push(g);
            continue;
        }
        guncelle(durum, i, |o| o.durum = "aciliyor");
        println!("Playlist aciliyor: {}", g.arama);
        match indirici::playlisti_ac(ayarlar, &g) {
            Ok(acilim) => {
                println!("  {} sarki bulundu", acilim.sarkilar.len());
                if let Some(u) = acilim.uyari {
                    uyarilar.push(u);
                }
                for s in acilim.sarkilar {
                    if !yeni_gorevler.iter().any(|x| x.ayni_mi(&s)) {
                        yeni_ogeler.push(oge_yap(&s));
                        yeni_gorevler.push(s);
                    }
                }
            }
            Err(e) => {
                eprintln!("  HATA: {e}");
                let mut o = oge_yap(&g);
                o.durum = "hata";
                o.mesaj = format!("Playlist açılamadı: {e}");
                yeni_ogeler.push(o);
                yeni_gorevler.push(g);
            }
        }
    }
    let mut d = durum.lock().unwrap();
    d.ogeler = yeni_ogeler;
    d.uyarilar = uyarilar;
    d.asama = "indirme";
    yeni_gorevler
}

fn calistir_is(
    durum: Arc<Mutex<Durum>>,
    ayarlar: Ayarlar,
    gorevler: Vec<Gorev>,
    paralel: usize,
    otomatik_tekrar: bool,
) {
    // 0) Playlist linklerini sarkilarina ac
    let gorevler = playlistleri_ac(&durum, &ayarlar, gorevler);
    let gorevler = Arc::new(gorevler);
    let ayarlar = Arc::new(ayarlar);

    // 1) Tum listeyi indir (her sarki inince hemen dogrulanir)
    let hepsi: Vec<usize> = {
        let d = durum.lock().unwrap();
        (0..gorevler.len())
            .filter(|&i| d.ogeler[i].durum == "bekliyor" && !gorevler[i].playlist)
            .collect()
    };
    tur_calistir(&durum, &ayarlar, &gorevler, hepsi, paralel);

    // 2) Daha once inmis (atlanan) dosyalari da kontrol et; bozuksa tekrar turuna girer
    if !ayarlar.dry_run {
        listeyi_dogrula(&durum, &ayarlar, &gorevler, true);
    }

    // 3) Hata verenleri bir kez daha otomatik indir
    if otomatik_tekrar && !durdur_istendi_mi(&durum) {
        let hatalilar: Vec<usize> = {
            let mut d = durum.lock().unwrap();
            let liste: Vec<usize> = d
                .ogeler
                .iter()
                .enumerate()
                // Acilamayan playlist tekrar denenmez (tek video olarak inmesin)
                .filter(|(_, o)| o.durum == "hata" && !o.playlist)
                .map(|(i, _)| i)
                .collect();
            if !liste.is_empty() {
                d.asama = "tekrar";
                for &i in &liste {
                    let o = &mut d.ogeler[i];
                    o.durum = "bekliyor";
                    o.tur += 1;
                    o.yuzde = 0.0;
                    o.mesaj = format!("Önceki hata: {}", o.mesaj);
                }
            }
            liste
        };
        if !hatalilar.is_empty() {
            println!("{} hatali sarki tekrar indiriliyor...", hatalilar.len());
            thread::sleep(Duration::from_secs(5));
            tur_calistir(&durum, &ayarlar, &gorevler, hatalilar, paralel);
        }
    }

    // 4) Son olarak listedeki her sarkiyi bastan dogrula
    if !ayarlar.dry_run {
        listeyi_dogrula(&durum, &ayarlar, &gorevler, false);
    }

    let mut d = durum.lock().unwrap();
    d.asama = "";
    for o in d.ogeler.iter_mut().filter(|o| o.durum == "bekliyor") {
        o.durum = "iptal";
    }
    let hatalilar: Vec<String> = d
        .ogeler
        .iter()
        .filter(|o| o.durum == "hata")
        .map(|o| o.satir.clone())
        .collect();
    let basarisiz = ayarlar.output.join("basarisiz.txt");
    if hatalilar.is_empty() {
        let _ = std::fs::remove_file(&basarisiz);
    } else {
        let _ = std::fs::write(&basarisiz, hatalilar.join("\n") + "\n");
    }
    d.calisiyor = false;
    println!("Bitti.");
}

/// Listedeki (inmis ya da daha once inmis) her dosyayi dogrular.
/// `sadece_yeni`: yalnizca henuz dogrulanmamis olanlar.
fn listeyi_dogrula(
    durum: &Arc<Mutex<Durum>>,
    ayarlar: &Ayarlar,
    gorevler: &[Gorev],
    sadece_yeni: bool,
) {
    durum.lock().unwrap().asama = "dogrulama";
    for (i, gorev) in gorevler.iter().enumerate() {
        if durdur_istendi_mi(durum) && sadece_yeni {
            break;
        }
        let (onceki, yol, dogrulandi, id) = {
            let d = durum.lock().unwrap();
            let o = &d.ogeler[i];
            (
                o.durum,
                o.yol.clone().or_else(|| indirici::beklenen_yol(ayarlar, gorev)),
                o.dogrulama.is_some(),
                o.id.clone(),
            )
        };
        if !matches!(onceki, "tamam" | "atlandi") || (sadece_yeni && dogrulandi) {
            continue;
        }
        guncelle(durum, i, |o| o.durum = "dogrulaniyor");
        // Dosya adi YouTube basligindan geliyorsa yerini yt-dlp'ye soruyoruz
        let (mut id, yol) = match yol {
            Some(y) => (id, Some(y)),
            None => match indirici::kimlik_ve_yol(ayarlar, gorev) {
                Some((k, y)) => (k, Some(y)),
                None => (id, None),
            },
        };
        let Some(yol) = yol else {
            guncelle(durum, i, |o| o.durum = onceki);
            continue;
        };
        let sonuc = indirici::dogrula(ayarlar, &yol, gorev.format);
        // Bozuk dosyanin arsiv kaydini silebilmek icin video kimligi gerekir
        if sonuc.durum == "hata" && id.is_empty() {
            id = indirici::kimlik_ve_yol(ayarlar, gorev)
                .map(|(k, _)| k)
                .unwrap_or_default();
        }
        if sonuc.durum == "hata" {
            eprintln!("DOGRULAMA HATASI: {}  {}", gorev.satir, sonuc.sorunlar.join(", "));
        }
        guncelle(durum, i, |o| {
            o.id = id;
            dogrulamayi_isle(ayarlar, gorev, o, yol, sonuc);
            if onceki == "atlandi" && o.durum == "tamam" {
                o.durum = "atlandi";
                if !o.mesaj.starts_with("Daha önce") {
                    o.mesaj = format!("Daha önce indirilmiş · {}", o.mesaj);
                }
            }
        });
    }
}

/// Verilen siradaki sarkilari `paralel` isci ile indirir.
fn tur_calistir(
    durum: &Arc<Mutex<Durum>>,
    ayarlar: &Arc<Ayarlar>,
    gorevler: &Arc<Vec<Gorev>>,
    sira: Vec<usize>,
    paralel: usize,
) {
    let sira = Arc::new(sira);
    let siradaki = Arc::new(AtomicUsize::new(0));
    let toplam = gorevler.len();

    let isciler: Vec<_> = (0..paralel.min(sira.len()).max(1))
        .map(|_| {
            let (durum, gorevler, ayarlar, sira, siradaki) = (
                Arc::clone(durum),
                Arc::clone(gorevler),
                Arc::clone(ayarlar),
                Arc::clone(&sira),
                Arc::clone(&siradaki),
            );
            thread::spawn(move || loop {
                if durdur_istendi_mi(&durum) {
                    break;
                }
                let k = siradaki.fetch_add(1, Ordering::SeqCst);
                let Some(&i) = sira.get(k) else { break };
                let gorev = &gorevler[i];
                guncelle(&durum, i, |o| o.durum = "araniyor");

                let ses = gorev.format.is_audio();
                let ilerleme = |y: f32| {
                    guncelle(&durum, i, |o| {
                        o.yuzde = y;
                        o.durum = if y >= 100.0 && ses { "isleniyor" } else { "indiriliyor" };
                    })
                };
                let sonuc = indirici::indir(&ayarlar, gorev, &ilerleme);

                let etiket = format!("[{}/{}]", i + 1, toplam);
                match sonuc {
                    Sonuc::Indirildi { yol, id } => {
                        guncelle(&durum, i, |o| {
                            o.durum = "dogrulaniyor";
                            o.id = id;
                        });
                        // Her sarki iner inmez dogrulanir
                        let d = indirici::dogrula(&ayarlar, &yol, gorev.format);
                        let ad = dosya_adi(&yol);
                        if d.durum == "hata" {
                            eprintln!("{etiket} DOGRULAMA HATASI: {ad}  {}", d.sorunlar.join(", "));
                        } else {
                            println!("{etiket} OK  -> {ad}");
                        }
                        guncelle(&durum, i, |o| dogrulamayi_isle(&ayarlar, gorev, o, yol, d));
                    }
                    Sonuc::Bulundu(bilgi) => guncelle(&durum, i, |o| {
                        o.durum = "tamam";
                        o.mesaj = bilgi;
                    }),
                    Sonuc::ZatenVar => guncelle(&durum, i, |o| {
                        println!("{etiket} ATLANDI: {}", o.satir);
                        o.durum = "atlandi";
                        o.yuzde = 100.0;
                        o.mesaj = "Daha önce indirilmiş".into();
                    }),
                    Sonuc::Hata(m) => guncelle(&durum, i, |o| {
                        eprintln!("{etiket} HATA: {}  {m}", o.satir);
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
    ayarlar: &Ayarlar,
    gorev: &Gorev,
    o: &mut Oge,
    yol: PathBuf,
    d: indirici::Dogrulama,
) {
    if d.durum == "hata" {
        let _ = std::fs::remove_file(&yol);
        indirici::arsivden_sil(ayarlar, gorev.format, &o.id);
        o.durum = "hata";
        o.mesaj = format!("Doğrulama başarısız: {}", d.sorunlar.join(", "));
        o.yol = None;
    } else {
        if o.durum != "atlandi" {
            o.durum = "tamam";
            o.mesaj = dosya_adi(&yol);
        }
        o.yuzde = 100.0;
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
    /// Son kurulum: None = hic denenmedi, Some(true) = basarili
    basarili: Option<bool>,
}

/// Eksik yt-dlp / ffmpeg'i arka planda winget ile kurar, sonra araclari yeniden bulur.
fn kurulumu_baslat(app: &Uygulama) {
    {
        let mut k = app.kurulum.lock().unwrap();
        if k.calisiyor {
            return;
        }
        *k = Kurulum { calisiyor: true, mesaj: "Kurulum başlıyor…".into(), basarili: None };
    }
    let ayarlar = ayarlar_taslagi(app);
    let araclar = Arc::clone(&app.araclar);
    let kurulum = Arc::clone(&app.kurulum);
    thread::spawn(move || {
        let ytdlp_eksik = indirici::ytdlp_surumu(&ayarlar.yt_dlp).is_none();
        let ffmpeg_eksik = !indirici::ffmpeg_var_mi(&ayarlar);
        let bildir = |m: String| {
            println!("{m}");
            kurulum.lock().unwrap().mesaj = m;
        };
        let sonuc = indirici::eksikleri_kur(ytdlp_eksik, ffmpeg_eksik, &bildir);
        let yeni = indirici::araclari_bul(None);
        let ytdlp_tamam = indirici::ytdlp_surumu(&yeni.0).is_some();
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
                k.mesaj = "Araçlar kuruldu.".into();
                k.basarili = Some(true);
            }
            Ok(()) => {
                k.mesaj = "Kurulum bitti ama araçlar bulunamadı. Vinyra'yı kapatıp yeniden açmayı deneyin.".into();
                k.basarili = Some(false);
            }
        }
    });
}