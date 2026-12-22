//! Ortak indirme cekirdegi: liste cozumleme, dosya adi uretme ve yt-dlp cagrisi.
//! Hem komut satiri hem de arayuz bu modulu kullanir.

use anyhow::{bail, Result};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    // Ses
    Mp3,
    M4a,
    Opus,
    Flac,
    Wav,
    // Video
    Mp4,
    Mkv,
    Webm,
}

impl Format {
    pub const HEPSI: [Format; 8] = [
        Format::Mp3,
        Format::M4a,
        Format::Opus,
        Format::Flac,
        Format::Wav,
        Format::Mp4,
        Format::Mkv,
        Format::Webm,
    ];

    pub fn is_audio(self) -> bool {
        matches!(
            self,
            Format::Mp3 | Format::M4a | Format::Opus | Format::Flac | Format::Wav
        )
    }

    pub fn ext(self) -> &'static str {
        match self {
            Format::Mp3 => "mp3",
            Format::M4a => "m4a",
            Format::Opus => "opus",
            Format::Flac => "flac",
            Format::Wav => "wav",
            Format::Mp4 => "mp4",
            Format::Mkv => "mkv",
            Format::Webm => "webm",
        }
    }

    pub fn from_ext(s: &str) -> Option<Format> {
        let s = s.trim().trim_start_matches('.');
        Self::HEPSI
            .iter()
            .copied()
            .find(|f| f.ext().eq_ignore_ascii_case(s))
    }
}

/// Indirilen dosyanin adi nereden gelsin
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Isim {
    /// Listede yazdiginiz metin: "tarkan kuzu kuzu mp3" -> "Tarkan Kuzu Kuzu.mp3"
    #[default]
    Liste,
    /// YouTube'daki video basligi
    Youtube,
}

#[derive(Clone, Debug)]
pub struct Ayarlar {
    pub yt_dlp: String,
    pub ffmpeg: Option<PathBuf>,
    pub output: PathBuf,
    /// 0 (en iyi) .. 10 veya bitrate (or. 192K)
    pub ses_kalite: String,
    /// Maksimum video yuksekligi
    pub video_kalite: u32,
    pub dry_run: bool,
    pub arsiv: bool,
    /// Sansursuz (explicit) surumu ara; kapaliysa ilk YouTube sonucu
    pub sansursuz: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Gorev {
    /// Listedeki satir (oldugu gibi)
    pub satir: String,
    /// YouTube'da aranacak metin ya da link
    pub arama: String,
    pub format: Format,
    /// Uretilecek dosya adi (uzantisiz). Link ise veya isim=youtube ise None.
    pub dosya_adi: Option<String>,
    /// Satir bir playlist linki: indirmeden once sarkilarina acilir
    pub playlist: bool,
    /// Playlist'ten gelen sarkinin basligi (ekranda gostermek icin)
    pub baslik: Option<String>,
    /// YouTube playlist'inden gelen sarkinin kendi videosu. Sansursuz surum
    /// bulunamazsa (ya da tercih kapaliysa) bu indirilir.
    pub kaynak: Option<String>,
}

impl Gorev {
    /// Iki gorev ayni sarkiyi ayni formatta mi indiriyor? (Listede tekrar engellemek icin)
    pub fn ayni_mi(&self, diger: &Gorev) -> bool {
        self.format == diger.format
            && self.kaynak.as_deref().unwrap_or(&self.arama)
                == diger.kaynak.as_deref().unwrap_or(&diger.arama)
    }
}

pub enum Sonuc {
    /// Tam dosya yolu ve YouTube video kimligi
    Indirildi { yol: PathBuf, id: String },
    ZatenVar,
    Bulundu(String),
    Hata(String),
}

/// Kalite metnini yorumlar: 144 ve ustu bir sayi (veya "720p") video yuksekligi,
/// digerleri ("0".."10", "192K") ses kalitesidir.
pub enum Kalite {
    Ses(String),
    Video(u32),
}

pub fn kalite_coz(q: &str) -> Result<Kalite> {
    let q = q.trim();
    if let Ok(n) = q.trim_end_matches(['p', 'P']).parse::<u32>() {
        if n >= 144 {
            return Ok(Kalite::Video(n));
        }
        if n <= 10 {
            return Ok(Kalite::Ses(n.to_string()));
        }
    }
    let ust = q.to_ascii_uppercase();
    if let Some(sayi) = ust.strip_suffix('K') {
        if sayi.parse::<u32>().is_ok() {
            return Ok(Kalite::Ses(ust));
        }
    }
    bail!("Gecersiz kalite: '{q}'. Ses icin 0-10 veya 192K, video icin 720 / 1080 gibi yazin.")
}

fn link_mi(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

/// Listeyi gorevlere cevirir. Bos satirlar ve '#' ile baslayanlar atlanir.
pub fn listeyi_coz(icerik: &str, varsayilan: Format, isim: Isim) -> Vec<Gorev> {
    icerik
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .filter_map(|s| satiri_coz(s, varsayilan, isim))
        .collect()
}

/// "tarkan kuzu kuzu mp3", "Tarkan - Kuzu Kuzu.mp3", "link mp4" bicimlerini cozer.
/// Sonda bilinen bir uzanti yoksa varsayilan format kullanilir.
pub fn satiri_coz(satir: &str, varsayilan: Format, isim: Isim) -> Option<Gorev> {
    let satir = satir.trim();
    let (arama, format) = match satir.rsplit_once(|c: char| c.is_whitespace() || c == '.') {
        Some((bas, son)) => match Format::from_ext(son) {
            Some(f) if !bas.trim().is_empty() => (bas.trim_end_matches([' ', '\t', '.', '-']).trim(), f),
            _ => (satir, varsayilan),
        },
        None => (satir, varsayilan),
    };
    if arama.is_empty() {
        return None;
    }
    let dosya_adi = if isim == Isim::Liste && !link_mi(arama) {
        Some(dosya_adi_yap(arama)).filter(|s| !s.is_empty())
    } else {
        None
    };
    Some(Gorev {
        satir: satir.to_string(),
        arama: arama.to_string(),
        format,
        dosya_adi,
        playlist: playlist_mi(arama),
        baslik: None,
        kaynak: None,
    })
}

/// youtube.com/playlist?list=..., music.youtube.com/playlist?list=... ve
/// list= iceren video linkleri. "RD..." ile baslayan otomatik karisiklar (mix)
/// sonsuz olabilecegi icin playlist sayilmaz; o linkteki tek sarki iner.
pub fn playlist_mi(s: &str) -> bool {
    if spotify_coz(s).is_some() {
        return true;
    }
    if !link_mi(s) {
        return false;
    }
    if s.contains("/playlist?") {
        return true;
    }
    match s.split_once("list=") {
        Some((_, kalan)) => {
            let id = kalan.split(['&', '#']).next().unwrap_or("");
            !id.is_empty() && !id.starts_with("RD")
        }
        None => false,
    }
}

/// Bir playlist'in acilmis hali: sarkilar ve kullaniciya gosterilecek not.
pub struct Acilim {
    pub sarkilar: Vec<Gorev>,
    pub uyari: Option<String>,
}

/// Playlist linkini (YouTube ya da Spotify) icindeki sarkilara acar.
/// Her sarki, playlist satirindaki formatla ayri bir gorev olur.
pub fn playlisti_ac(ayarlar: &Ayarlar, gorev: &Gorev) -> std::result::Result<Acilim, String> {
    if let Some((tur, id)) = spotify_coz(&gorev.arama) {
        return spotify_ac(gorev, tur, &id);
    }
    youtube_playlist_ac(ayarlar, gorev)
}

fn youtube_playlist_ac(ayarlar: &Ayarlar, gorev: &Gorev) -> std::result::Result<Acilim, String> {
    let cikti = ytdlp_komutu(ayarlar)
        .args(["--flat-playlist", "--yes-playlist", "--print", "%(id)s|%(channel,uploader|)s|%(title)s"])
        .arg(&gorev.arama)
        .output()
        .map_err(|e| format!("yt-dlp calistirilamadi: {e}"))?;
    let metin = String::from_utf8_lossy(&cikti.stdout);
    let mut sarkilar: Vec<Gorev> = Vec::new();
    for satir in metin.lines() {
        let mut p = satir.trim().splitn(3, '|');
        let (Some(id), Some(kanal), Some(baslik)) = (p.next(), p.next(), p.next()) else {
            continue;
        };
        let gizli = ["[Private video]", "[Deleted video]", "[Unavailable video]"]
            .iter()
            .any(|g| baslik.starts_with(g));
        let url = format!("https://www.youtube.com/watch?v={id}");
        if id.len() != 11 || gizli || sarkilar.iter().any(|s| s.kaynak.as_deref() == Some(&url)) {
            continue;
        }
        sarkilar.push(Gorev {
            satir: format!("{url} {}", gorev.format.ext()),
            arama: youtube_sorgusu(kanal, baslik),
            format: gorev.format,
            // Hangi surum inerse insin dosya adi sabit kalsin (eski dosyanin ustune yazilsin).
            // "(Official Video - Clean Version)" gibi ekler atilir; inen surume uymayabilirler.
            dosya_adi: Some(dosya_adi_temizle(&baslik_sadele(baslik)))
                .filter(|s| !s.is_empty())
                .or_else(|| Some(dosya_adi_temizle(baslik)).filter(|s| !s.is_empty())),
            playlist: false,
            baslik: Some(baslik.to_string()),
            kaynak: Some(url),
        });
    }
    if sarkilar.is_empty() {
        let hata = String::from_utf8_lossy(&cikti.stderr)
            .lines()
            .filter(|l| l.contains("ERROR"))
            .last()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Playlist boş ya da açılamadı (gizli olabilir)".into());
        return Err(hata);
    }
    Ok(Acilim { sarkilar, uyari: None })
}

/// Video basligindan "(Official Video)" gibi ekleri atar.
fn baslik_sadele(baslik: &str) -> String {
    let mut s = String::new();
    let mut derinlik = 0;
    for c in baslik.chars() {
        match c {
            '(' | '[' | '【' => derinlik += 1,
            ')' | ']' | '】' => derinlik = (derinlik - 1).max(0),
            _ if derinlik == 0 => s.push(c),
            _ => {}
        }
    }
    let s = s.split(['|', '｜']).next().unwrap_or("");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Playlist videosu icin YouTube Music sorgusu: "Sanatci Sarki".
fn youtube_sorgusu(kanal: &str, baslik: &str) -> String {
    let sade = baslik_sadele(baslik);
    let sade = if sade.is_empty() { baslik.to_string() } else { sade };
    if sade.contains(" - ") || sade.contains(" – ") {
        return sade.replacen(" - ", " ", 1).replacen(" – ", " ", 1);
    }
    let kanal = kanal
        .trim_end_matches(" - Topic")
        .trim_end_matches("VEVO")
        .trim_end_matches("Official")
        .trim();
    if kanal.is_empty() { sade } else { format!("{kanal} {sade}") }
}

/// Karsilastirma icin: kucuk harf, sadece harf ve rakam.
fn sade_anahtar(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// YouTube Music'te bulunan sarki, playlist'teki videoyla ayni sarki mi?
/// (Basligin " - " sonrasi kisminin ya da tamaminin eslesmesine bakar.)
fn ayni_sarki_mi(muzik_basligi: &str, video_basligi: &str) -> bool {
    let m = sade_anahtar(&baslik_sadele(muzik_basligi));
    if m.len() < 2 {
        return false;
    }
    let sade = baslik_sadele(video_basligi);
    let sarki = sade
        .split_once(" - ")
        .or_else(|| sade.split_once(" – "))
        .map(|(_, s)| s)
        .unwrap_or(&sade);
    let v = sade_anahtar(sarki);
    !v.is_empty() && (v == m || v.starts_with(&m) || m.starts_with(&v))
}

/// Windows'ta yasak karakterleri temizler; buyuk/kucuk harfe dokunmaz.
pub fn dosya_adi_temizle(metin: &str) -> String {
    let temiz: String = metin
        .chars()
        .map(|c| if r#"<>:"/\|?*"#.contains(c) || c.is_control() { ' ' } else { c })
        .collect();
    let ad = temiz.split_whitespace().collect::<Vec<_>>().join(" ");
    let ad = ad.trim_end_matches(['.', ' ']).to_string();
    ad.chars().take(150).collect()
}

// ------------------------------------------------------------- Spotify

/// open.spotify.com/(intl-tr/)playlist|album|track/ID ve spotify:playlist:ID
/// bicimlerini cozer.
pub fn spotify_coz(s: &str) -> Option<(&'static str, String)> {
    let s = s.trim();
    let yol = if let Some(k) = s.strip_prefix("spotify:") {
        k.replacen(':', "/", 1)
    } else {
        let k = s
            .strip_prefix("https://")
            .or_else(|| s.strip_prefix("http://"))?;
        let k = k.strip_prefix("open.spotify.com/")?;
        k.to_string()
    };
    let mut parcalar = yol.split('/').filter(|p| !p.is_empty() && !p.starts_with("intl-"));
    let tur = match parcalar.next()? {
        "playlist" => "playlist",
        "album" => "album",
        "track" => "track",
        _ => return None,
    };
    let id: String = parcalar
        .next()?
        .split(['?', '#'])
        .next()?
        .to_string();
    (id.len() >= 10 && id.chars().all(|c| c.is_ascii_alphanumeric())).then_some((tur, id))
}

/// Spotify'in herkese acik "gomulu oynatici" sayfasindan sarki adlarini okur
/// (hesap ya da anahtar gerekmez). Her sarki "sanatci + sarki" aramasina doner.
fn spotify_ac(gorev: &Gorev, tur: &str, id: &str) -> std::result::Result<Acilim, String> {
    let url = format!("https://open.spotify.com/embed/{tur}/{id}");
    let cikti = komut("curl.exe")
        .args(["-sL", "--max-time", "30", "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"])
        .arg(&url)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Spotify'a bağlanılamadı (curl): {e}"))?;
    let sayfa = String::from_utf8_lossy(&cikti.stdout);
    let veri = spotify_verisi(&sayfa).ok_or_else(|| {
        "Spotify listesi okunamadı (link gizli ya da hatalı olabilir)".to_string()
    })?;
    let (sarkilar_ham, ad) = spotify_sarkilari(&veri, tur);
    let mut sarkilar: Vec<Gorev> = Vec::new();
    for (sanatci, sarki) in &sarkilar_ham {
        let ilk_sanatci = sanatci.split(',').next().unwrap_or("").trim();
        let arama = format!("{ilk_sanatci} {sarki}").trim().to_string();
        if arama.is_empty() || sarkilar.iter().any(|s| s.arama == arama) {
            continue;
        }
        let gorunen = if sanatci.is_empty() { sarki.clone() } else { format!("{sanatci} - {sarki}") };
        sarkilar.push(Gorev {
            satir: format!("{arama} {}", gorev.format.ext()),
            arama,
            format: gorev.format,
            dosya_adi: Some(dosya_adi_temizle(&gorunen)).filter(|s| !s.is_empty()),
            playlist: false,
            baslik: Some(gorunen),
            kaynak: None,
        });
    }
    if sarkilar.is_empty() {
        return Err("Spotify listesinde şarkı bulunamadı".into());
    }
    let uyari = (tur == "playlist" && sarkilar_ham.len() >= 100).then(|| {
        format!(
            "Spotify \"{}\" listesinden ilk 100 şarkı alınabildi (Spotify'ın açık sayfası en fazla 100 gösteriyor).",
            ad
        )
    });
    Ok(Acilim { sarkilar, uyari })
}

fn spotify_verisi(sayfa: &str) -> Option<serde_json::Value> {
    let bas = r#"<script id="__NEXT_DATA__" type="application/json">"#;
    let i = sayfa.find(bas)? + bas.len();
    let son = sayfa[i..].find("</script>")?;
    let v: serde_json::Value = serde_json::from_str(&sayfa[i..i + son]).ok()?;
    let e = v["props"]["pageProps"]["state"]["data"]["entity"].clone();
    e.is_object().then_some(e)
}

/// (sanatcilar, sarki adi) listesi ve playlist/albumun adi.
fn spotify_sarkilari(e: &serde_json::Value, tur: &str) -> (Vec<(String, String)>, String) {
    let ad = e["name"].as_str().or(e["title"].as_str()).unwrap_or("").to_string();
    let mut liste = Vec::new();
    if tur == "track" {
        let sarki = e["name"].as_str().or(e["title"].as_str()).unwrap_or("").to_string();
        let sanatcilar: Vec<&str> = e["artists"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x["name"].as_str()).collect())
            .unwrap_or_default();
        if !sarki.is_empty() {
            liste.push((sanatcilar.join(", "), sarki));
        }
    } else if let Some(a) = e["trackList"].as_array() {
        for t in a {
            let sarki = t["title"].as_str().unwrap_or("").trim().to_string();
            let sanatci = t["subtitle"].as_str().unwrap_or("").replace('\u{a0}', " ").trim().to_string();
            if !sarki.is_empty() {
                liste.push((sanatci, sarki));
            }
        }
    }
    (liste, ad)
}

/// "tarkan kuzu kuzu" -> "Tarkan Kuzu Kuzu" (Turkce i/ı dogru), Windows'ta yasak karakterler temizlenir.
pub fn dosya_adi_yap(metin: &str) -> String {
    let temiz: String = metin
        .chars()
        .map(|c| {
            if r#"<>:"/\|?*"#.contains(c) || c.is_control() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut ad = temiz
        .split_whitespace()
        .map(buyuk_harfle)
        .collect::<Vec<_>>()
        .join(" ");
    if ad.chars().count() > 150 {
        ad = ad.chars().take(150).collect();
    }
    ad.trim_end_matches(['.', ' ']).to_string()
}

fn buyuk_harfle(kelime: &str) -> String {
    let mut ch = kelime.chars();
    match ch.next() {
        None => String::new(),
        Some(ilk) => {
            let bas: String = match ilk {
                'i' => "İ".into(),
                'ı' => "I".into(),
                c => c.to_uppercase().collect(),
            };
            bas + ch.as_str()
        }
    }
}

/// yt-dlp ve ffmpeg'i bulur: once programin yanindaki klasore, sonra PATH'e,
/// en son winget'in kurdugu yerlere bakar (program acikken yeni kurulan
/// araclar PATH'e henuz yansimaz).
pub fn araclari_bul(yt_dlp_arg: Option<&str>) -> (String, Option<PathBuf>) {
    let exe_klasoru = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let yaninda = |ad: &str| {
        exe_klasoru
            .as_ref()
            .map(|k| k.join(ad))
            .filter(|p| p.is_file())
    };

    let yt_dlp = match yt_dlp_arg {
        Some(y) => y.to_string(),
        None => yaninda("yt-dlp.exe")
            .or_else(|| (!calisiyor_mu("yt-dlp", "--version")).then(|| winget_araci("yt-dlp.exe")).flatten())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "yt-dlp".to_string()),
    };
    let ffmpeg = yaninda("ffmpeg.exe")
        .or_else(|| (!calisiyor_mu("ffmpeg", "-version")).then(|| winget_araci("ffmpeg.exe")).flatten());
    (yt_dlp, ffmpeg)
}

fn calisiyor_mu(program: &str, arguman: &str) -> bool {
    komut(program)
        .arg(arguman)
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success())
}

/// winget'in kullanici klasorune kurdugu araci bulur:
/// %LOCALAPPDATA%\Microsoft\WinGet\Links\ad ya da Packages\...\(bin\)ad
fn winget_araci(ad: &str) -> Option<PathBuf> {
    let kok = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Microsoft").join("WinGet");
    let link = kok.join("Links").join(ad);
    if link.is_file() {
        return Some(link);
    }
    let on_ek = if ad.starts_with("yt-dlp") { "yt-dlp.yt-dlp_" } else { "Gyan.FFmpeg" };
    for paket in std::fs::read_dir(kok.join("Packages")).ok()?.flatten() {
        if !paket.file_name().to_string_lossy().starts_with(on_ek) {
            continue;
        }
        let dogrudan = paket.path().join(ad);
        if dogrudan.is_file() {
            return Some(dogrudan);
        }
        // Gyan.FFmpeg: Packages\Gyan.FFmpeg_...\ffmpeg-9.1-full_build\bin\ffmpeg.exe
        for alt in std::fs::read_dir(paket.path()).ok()?.flatten() {
            let yol = alt.path().join("bin").join(ad);
            if yol.is_file() {
                return Some(yol);
            }
        }
    }
    None
}

/// Eksik araclari Windows'un winget'iyle kurar. `bildir` ilerleme yazilarini alir.
/// Kurulum bittiginde araclarin yeniden bulunmasi gerekir (araclari_bul).
pub fn eksikleri_kur(ytdlp_eksik: bool, ffmpeg_eksik: bool, bildir: &dyn Fn(String)) -> Result<(), String> {
    if !calisiyor_mu("winget", "--version") {
        return Err("Windows'un paket yükleyicisi (winget) bulunamadı. Microsoft Store'dan \
                    \"Uygulama Yükleyicisi\"ni (App Installer) kurup tekrar deneyin."
            .into());
    }
    let mut paketler = Vec::new();
    if ytdlp_eksik {
        paketler.push(("yt-dlp.yt-dlp", "yt-dlp"));
    }
    if ffmpeg_eksik {
        paketler.push(("Gyan.FFmpeg", "FFmpeg"));
    }
    for (i, (kimlik, ad)) in paketler.iter().enumerate() {
        bildir(format!("{ad} kuruluyor ({}/{})… Bu birkaç dakika sürebilir.", i + 1, paketler.len()));
        let cikti = komut("winget")
            .args(["install", "--id", kimlik, "--exact", "--source", "winget"])
            .args(["--accept-source-agreements", "--accept-package-agreements", "--disable-interactivity"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("winget çalıştırılamadı: {e}"))?;
        if !cikti.status.success() {
            let metin = String::from_utf8_lossy(&cikti.stdout);
            // Zaten kuruluysa sorun yok; sonuc araclar yeniden aranarak anlasilir
            if !metin.to_lowercase().contains("already installed") && !metin.contains("zaten yüklü") {
                let son = metin
                    .lines()
                    .map(str::trim)
                    .filter(|l| l.len() > 3)
                    .last()
                    .unwrap_or("bilinmeyen hata")
                    .to_string();
                return Err(format!("{ad} kurulamadı: {son}"));
            }
        }
    }
    Ok(())
}

/// Pencere acmadan calisan komut: arka planda siyah konsol penceresi gorunmesin.
pub fn komut(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut k = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        k.creation_flags(CREATE_NO_WINDOW);
    }
    k
}

/// yt-dlp surumunu dondurur; bulunamazsa None.
pub fn ytdlp_surumu(yt_dlp: &str) -> Option<String> {
    komut(yt_dlp)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

pub fn ffmpeg_var_mi(ayarlar: &Ayarlar) -> bool {
    ayarlar.ffmpeg.is_some()
        || komut("ffmpeg")
            .arg("-version")
            .stdin(Stdio::null())
            .output()
            .is_ok()
}

pub const YTDLP_KURULUM: &str = "yt-dlp bulunamadi. Kurmak icin:  winget install yt-dlp.yt-dlp  \
     (veya yt-dlp.exe dosyasini bu programin yanina koyun)";
pub const FFMPEG_KURULUM: &str = "ffmpeg bulunamadi; ses donusumu ve video birlestirme icin gerekli. \
     Kurmak icin:  winget install Gyan.FFmpeg";

/// Tek bir gorevi arar ve indirir. `ilerleme` 0-100 arasi yuzde ile cagrilir.
/// YouTube'un ara sira verdigi gecici hatalarda (403, zaman asimi) 2 kez daha dener.
pub fn indir(ayarlar: &Ayarlar, gorev: &Gorev, ilerleme: &(dyn Fn(f32) + Sync)) -> Sonuc {
    const DENEME: u64 = 3;
    let mut deneme = 1;
    // Hangi videonun inecegi bir kez belirlenir (sansursuz surum secimi dahil)
    let hedef = hedef_coz(ayarlar, gorev);
    loop {
        let sonuc = bir_kez_indir(ayarlar, gorev, &hedef, ilerleme);
        match &sonuc {
            Sonuc::Hata(m) if deneme < DENEME && gecici_hata_mi(m) => {
                std::thread::sleep(std::time::Duration::from_secs(3 * deneme));
                ilerleme(0.0);
                deneme += 1;
            }
            _ => return sonuc,
        }
    }
}

fn gecici_hata_mi(mesaj: &str) -> bool {
    let m = mesaj.to_ascii_lowercase();
    ["http error 403", "http error 5", "timed out", "connection", "incomplete", "temporarily"]
        .iter()
        .any(|k| m.contains(k))
}

fn bir_kez_indir(
    ayarlar: &Ayarlar,
    gorev: &Gorev,
    hedef: &str,
    ilerleme: &(dyn Fn(f32) + Sync),
) -> Sonuc {
    let args = arguman_olustur(ayarlar, gorev, hedef);

    let mut cocuk = match komut(&ayarlar.yt_dlp)
        .args(&args)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => return Sonuc::Hata(format!("yt-dlp calistirilamadi: {e}")),
    };

    let stdout = cocuk.stdout.take().expect("stdout");
    let stderr = cocuk.stderr.take().expect("stderr");

    // Iki akisi ayni anda okuyoruz (biri dolup digerini kilitlemesin diye).
    let (cikti_satirlari, hata_satirlari) = std::thread::scope(|s| {
        let h = s.spawn(|| satirlari_oku(stderr, ilerleme));
        let o = satirlari_oku(stdout, ilerleme);
        (o, h.join().unwrap_or_default())
    });

    let durum = match cocuk.wait() {
        Ok(d) => d,
        Err(e) => return Sonuc::Hata(format!("yt-dlp beklenemedi: {e}")),
    };

    let hata_mesaji = || {
        hata_satirlari
            .iter()
            .filter(|l| l.contains("ERROR"))
            .last()
            .or_else(|| hata_satirlari.last())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "bilinmeyen hata".into())
    };

    if ayarlar.dry_run {
        if !durum.success() {
            return Sonuc::Hata(hata_mesaji());
        }
        return match cikti_satirlari.last() {
            Some(bilgi) => Sonuc::Bulundu(bilgi.trim().to_string()),
            None => Sonuc::Hata("sonuc bulunamadi".into()),
        };
    }

    let bul = |on_ek: &str| {
        cikti_satirlari
            .iter()
            .rev()
            .find_map(|l| l.strip_prefix(on_ek))
            .and_then(|l| l.split_once('|'))
            .map(|(id, yol)| (id.trim().to_string(), PathBuf::from(yol.trim())))
    };

    // 1) Her sey yolundaysa yt-dlp son dosya yolunu yazar.
    if let Some((id, yol)) = bul(DOSYA_ON_EKI) {
        if yol.is_file() {
            return Sonuc::Indirildi { yol, id };
        }
    }

    // 2) Ses inip sadece kapak/etiket gibi bir son islem hata verdiyse dosya yine de
    //    yerindedir. Indirmeyi bozmamak icin bunu basari sayariz; eksikleri dogrulama gosterir.
    if let Some((id, ham)) = bul(BILGI_ON_EKI) {
        let beklenen = ham.with_extension(gorev.format.ext());
        if beklenen.is_file() && !beklenen_yarim_mi(&beklenen) {
            return Sonuc::Indirildi { yol: beklenen, id };
        }
    }

    if !durum.success() {
        return Sonuc::Hata(hata_mesaji());
    }
    if ayarlar.arsiv {
        // Basarili ama dosya yazdirilmadi: arsivde oldugu icin atlandi
        return Sonuc::ZatenVar;
    }
    Sonuc::Hata("sonuc bulunamadi".into())
}

fn beklenen_yarim_mi(yol: &Path) -> bool {
    yol.metadata().map(|m| m.len() < 10_000).unwrap_or(true)
}

const DOSYA_ON_EKI: &str = "YTR-FILE ";
const BILGI_ON_EKI: &str = "YTR-INFO ";

// ------------------------------------------------- sansursuz surum secimi

/// Indirilecek videoyu belirler. Sansursuz tercih acikken:
/// ses icin YouTube Music'te "E" (explicit) isaretli surumu, olmazsa
/// YouTube aramasinda "sansurlu/clean" olmayan en uygun sonucu secer.
/// Bir sey ters giderse eski davranisa (ilk YouTube sonucu) doner.
pub fn hedef_coz(ayarlar: &Ayarlar, gorev: &Gorev) -> String {
    // YouTube playlist'inden gelen sarki: kendi videosu var. Ses icin
    // YouTube Music'te ayni sarkinin sansursuz surumu bulunursa o iner.
    if let Some(kaynak) = &gorev.kaynak {
        if ayarlar.sansursuz && gorev.format.is_audio() {
            let baslik = gorev.baslik.as_deref().unwrap_or("");
            if let Some(a) = muzik_ara(ayarlar, &gorev.arama) {
                if ayni_sarki_mi(&a.baslik, baslik) {
                    return format!("https://music.youtube.com/watch?v={}", a.id);
                }
            }
        }
        return kaynak.clone();
    }
    if link_mi(&gorev.arama) {
        return gorev.arama.clone();
    }
    let eski = format!("ytsearch1:{}", gorev.arama);
    if !ayarlar.sansursuz {
        return eski;
    }
    if gorev.format.is_audio() {
        if let Some(a) = muzik_ara(ayarlar, &gorev.arama) {
            return format!("https://music.youtube.com/watch?v={}", a.id);
        }
    }
    if let Some(id) = youtube_ara(ayarlar, &gorev.arama) {
        return format!("https://www.youtube.com/watch?v={id}");
    }
    eski
}

fn ytdlp_komutu(ayarlar: &Ayarlar) -> Command {
    let mut k = komut(&ayarlar.yt_dlp);
    k.args(["--no-warnings", "--encoding", "utf-8"])
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::null());
    k
}

const ACIK_KELIMELER: &[&str] = &[
    "explicit", "dirty", "uncensored", "sansürsüz", "sansursuz", "unedited",
];
// "Clean Bandit" gibi adlar elenmesin diye "clean" sadece etiket olarak aranir
const SANSURLU_KELIMELER: &[&str] = &[
    "sansürlü", "sansurlu", "censored", "(clean", "[clean", "clean version", "clean edit",
    "- clean", "radio edit", "radio version", "(edited", "[edited", "edited version",
    "kidz bop", "family friendly",
];

/// Basliga gore puan: sansurlu isaretliler cok duser, sansursuz isaretliler one cikar.
fn baslik_puani(baslik: &str, sira: usize, ses: bool) -> i32 {
    let b = baslik.to_lowercase();
    let acik = ACIK_KELIMELER.iter().any(|k| b.contains(k));
    let sansurlu = !acik && SANSURLU_KELIMELER.iter().any(|k| b.contains(k));
    let mut puan = -(sira as i32) * 2;
    if acik {
        puan += 5;
    }
    if sansurlu {
        puan -= 40;
    }
    // Soz videolari kanallari genelde sansurlu yukler
    if b.contains("lyric") || b.contains("sözleri") {
        puan -= 3;
    }
    if ses && (b.contains("official audio") || b.contains("(audio)")) {
        puan += 1;
    }
    puan
}

fn youtube_ara(ayarlar: &Ayarlar, sorgu: &str) -> Option<String> {
    let cikti = ytdlp_komutu(ayarlar)
        .args(["--flat-playlist", "--print", "%(id)s|%(title)s"])
        .arg(format!("ytsearch6:{sorgu}"))
        .output()
        .ok()?;
    let metin = String::from_utf8_lossy(&cikti.stdout);
    let adaylar: Vec<(String, String)> = metin
        .lines()
        .filter_map(|l| l.trim().split_once('|'))
        .map(|(id, b)| (id.to_string(), b.to_string()))
        .filter(|(id, _)| !id.is_empty())
        .collect();
    youtube_sec(&adaylar, true)
}

fn youtube_sec(adaylar: &[(String, String)], ses: bool) -> Option<String> {
    adaylar
        .iter()
        .enumerate()
        .max_by_key(|(i, (_, b))| (baslik_puani(b, *i, ses), -(*i as i32)))
        .map(|(_, (id, _))| id.clone())
}

#[derive(Debug, Clone)]
struct MuzikAdayi {
    id: String,
    baslik: String,
    acik: bool,
}

static ARAMA_SAYACI: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// YouTube Music "sarkilar" aramasini yapar ve sansursuz surumu secer.
fn muzik_ara(ayarlar: &Ayarlar, sorgu: &str) -> Option<MuzikAdayi> {
    let no = ARAMA_SAYACI.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let klasor = std::env::temp_dir().join(format!("vinyra-{}-{no}", std::process::id()));
    std::fs::create_dir_all(&klasor).ok()?;

    // yt-dlp ham arama yanitini klasore yazar; "E" isareti sadece orada var.
    let url = format!("https://music.youtube.com/search?q={}#songs", yuzde_kodla(sorgu));
    let _ = ytdlp_komutu(ayarlar)
        .current_dir(&klasor)
        .args(["--flat-playlist", "--playlist-end", "5", "--write-pages", "--print", "id"])
        .arg(&url)
        .output();

    let mut adaylar = Vec::new();
    if let Ok(dosyalar) = std::fs::read_dir(&klasor) {
        for d in dosyalar.flatten() {
            if !d.file_name().to_string_lossy().contains("youtubei") {
                continue;
            }
            if let Ok(icerik) = std::fs::read(d.path()) {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&icerik) {
                    muzik_adaylari(&v, &mut adaylar);
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&klasor);
    muzik_sec(&adaylar)
}

fn muzik_adaylari(v: &serde_json::Value, cikti: &mut Vec<MuzikAdayi>) {
    match v {
        serde_json::Value::Object(o) => {
            if let Some(r) = o.get("musicResponsiveListItemRenderer") {
                let id = r["playlistItemData"]["videoId"]
                    .as_str()
                    .map(String::from)
                    .or_else(|| ilk_video_id(r));
                let baslik = r["flexColumns"][0]["musicResponsiveListItemFlexColumnRenderer"]
                    ["text"]["runs"][0]["text"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                if let Some(id) = id {
                    if !cikti.iter().any(|a| a.id == id) {
                        let acik = r.to_string().contains("MUSIC_EXPLICIT_BADGE");
                        cikti.push(MuzikAdayi { id, baslik, acik });
                    }
                }
                return;
            }
            for deger in o.values() {
                muzik_adaylari(deger, cikti);
            }
        }
        serde_json::Value::Array(a) => {
            for deger in a {
                muzik_adaylari(deger, cikti);
            }
        }
        _ => {}
    }
}

fn ilk_video_id(v: &serde_json::Value) -> Option<String> {
    match v {
        serde_json::Value::Object(o) => o
            .get("videoId")
            .and_then(|x| x.as_str())
            .map(String::from)
            .or_else(|| o.values().find_map(ilk_video_id)),
        serde_json::Value::Array(a) => a.iter().find_map(ilk_video_id),
        _ => None,
    }
}

/// Ilk sonuc arananla en alakali sarkidir. Ayni sarkinin (ayni baslik) birden
/// fazla surumu varsa "E" isaretli olani secer.
fn muzik_sec(adaylar: &[MuzikAdayi]) -> Option<MuzikAdayi> {
    let ilk = adaylar.first()?;
    let normal = |s: &str| s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    let ana = normal(&ilk.baslik);
    adaylar
        .iter()
        .take(5)
        .filter(|a| normal(&a.baslik) == ana)
        .find(|a| a.acik)
        .or(Some(ilk))
        .cloned()
}

fn yuzde_kodla(s: &str) -> String {
    let mut sonuc = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            sonuc.push(b as char);
        } else {
            sonuc.push_str(&format!("%{b:02X}"));
        }
    }
    sonuc
}

fn cikti_sablonu(ayarlar: &Ayarlar, gorev: &Gorev) -> PathBuf {
    let ad = match &gorev.dosya_adi {
        // yt-dlp sablonunda % ozel karakterdir
        Some(ad) => format!("{}.%(ext)s", ad.replace('%', "%%")),
        None => "%(title)s.%(ext)s".to_string(),
    };
    ayarlar.output.join(ad)
}

/// Indirmeden video kimligini ve dosyanin diskte olmasi gereken yerini bulur.
/// (Daha once inmis dosyalari dogrulamak ve bozuksa arsivden silmek icin.)
pub fn kimlik_ve_yol(ayarlar: &Ayarlar, gorev: &Gorev) -> Option<(String, PathBuf)> {
    let cikti = komut(&ayarlar.yt_dlp)
        .args(["--no-playlist", "--no-warnings", "--encoding", "utf-8"])
        .args(["--print", "%(id)s|%(filename)s", "-o"])
        .arg(cikti_sablonu(ayarlar, gorev))
        .arg(hedef_coz(ayarlar, gorev))
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let satir = String::from_utf8_lossy(&cikti.stdout).lines().last()?.to_string();
    let (id, yol) = satir.trim().split_once('|')?;
    let yol = PathBuf::from(yol).with_extension(gorev.format.ext());
    (!id.is_empty()).then(|| (id.to_string(), yol))
}

/// Arsivden bir videoyu siler (bozuk cikan dosya tekrar indirilebilsin diye).
pub fn arsivden_sil(ayarlar: &Ayarlar, format: Format, id: &str) {
    if id.is_empty() {
        return;
    }
    let yol = arsiv_yolu(ayarlar, format);
    let Ok(icerik) = std::fs::read_to_string(&yol) else { return };
    let kalan: Vec<&str> = icerik
        .lines()
        .filter(|l| l.split_whitespace().nth(1) != Some(id))
        .collect();
    let _ = std::fs::write(&yol, kalan.join("\n") + "\n");
}

fn arsiv_yolu(ayarlar: &Ayarlar, format: Format) -> PathBuf {
    // Formata gore ayri arsiv: ayni sarki hem mp3 hem mp4 indirilebilsin
    ayarlar.output.join(format!(".arsiv-{}.txt", format.ext()))
}

/// Listeden ad verilen gorevler icin dosyanin olmasi gereken yer.
pub fn beklenen_yol(ayarlar: &Ayarlar, gorev: &Gorev) -> Option<PathBuf> {
    gorev
        .dosya_adi
        .as_ref()
        .map(|ad| ayarlar.output.join(format!("{ad}.{}", gorev.format.ext())))
}

// ---------------------------------------------------------------- dogrulama

#[derive(Clone, Debug, Default, Serialize)]
pub struct Dogrulama {
    /// tamam | uyari | hata
    pub durum: &'static str,
    pub sanatci: Option<String>,
    pub baslik: Option<String>,
    pub album: Option<String>,
    pub kapak: bool,
    pub sure: f64,
    pub sorunlar: Vec<String>,
}

fn ffprobe_yolu(ayarlar: &Ayarlar) -> PathBuf {
    ayarlar
        .ffmpeg
        .as_ref()
        .map(|f| f.with_file_name("ffprobe.exe"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("ffprobe"))
}

/// Inen dosyayi kontrol eder: var mi, acilabiliyor mu, sesi/sure'si, sanatci ve kapak etiketleri.
pub fn dogrula(ayarlar: &Ayarlar, yol: &Path, format: Format) -> Dogrulama {
    let hata = |m: &str| Dogrulama {
        durum: "hata",
        sorunlar: vec![m.to_string()],
        ..Default::default()
    };

    let boyut = match std::fs::metadata(yol) {
        Ok(m) => m.len(),
        Err(_) => return hata("Dosya bulunamadı"),
    };
    if boyut < 10_000 {
        return hata("Dosya boş ya da yarım");
    }

    let cikti = match komut(ffprobe_yolu(ayarlar))
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(yol)
        .stdin(Stdio::null())
        .output()
    {
        Ok(c) => c,
        Err(_) => {
            return Dogrulama {
                durum: "uyari",
                sorunlar: vec!["ffprobe bulunamadı, içerik kontrol edilemedi".into()],
                ..Default::default()
            }
        }
    };
    if !cikti.status.success() {
        return hata("Dosya bozuk, açılamıyor");
    }
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&cikti.stdout) else {
        return hata("Dosya bilgisi okunamadı");
    };

    let akislar = v["streams"].as_array().cloned().unwrap_or_default();
    let kapak_akisi = |s: &serde_json::Value| s["disposition"]["attached_pic"] == 1;
    let ses_var = akislar.iter().any(|s| s["codec_type"] == "audio");
    let goruntu_var = akislar
        .iter()
        .any(|s| s["codec_type"] == "video" && !kapak_akisi(s));
    let kapak = akislar.iter().any(kapak_akisi) || etiket(&v, "METADATA_BLOCK_PICTURE").is_some();
    let sure = v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let mut d = Dogrulama {
        sanatci: etiket(&v, "artist"),
        baslik: etiket(&v, "title"),
        album: etiket(&v, "album"),
        kapak,
        sure,
        ..Default::default()
    };

    let mut agir = Vec::new();
    if !ses_var {
        agir.push("Ses yok".to_string());
    }
    if sure < 5.0 {
        agir.push(format!("Süre çok kısa ({sure:.0} sn)"));
    }
    if !format.is_audio() && !goruntu_var {
        agir.push("Görüntü yok".to_string());
    }

    let mut hafif = Vec::new();
    if format.is_audio() && format != Format::Wav {
        if d.sanatci.is_none() {
            hafif.push("Sanatçı etiketi yok".to_string());
        }
        if !d.kapak {
            hafif.push("Albüm kapağı yok".to_string());
        }
    }

    d.durum = if !agir.is_empty() {
        "hata"
    } else if !hafif.is_empty() {
        "uyari"
    } else {
        "tamam"
    };
    d.sorunlar = agir.into_iter().chain(hafif).collect();
    d
}

/// Etiketi hem dosya hem akis seviyesinde, buyuk/kucuk harf gozetmeden arar.
fn etiket(v: &serde_json::Value, ad: &str) -> Option<String> {
    let mut yerler = vec![&v["format"]["tags"]];
    if let Some(akislar) = v["streams"].as_array() {
        yerler.extend(akislar.iter().map(|s| &s["tags"]));
    }
    yerler.into_iter().find_map(|t| {
        t.as_object()?
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(ad))
            .and_then(|(_, d)| d.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    })
}

const ILERLEME_ON_EKI: &str = "YTR-PROG ";

/// Ilerleme satirlarini geri cagirir, digerlerini (bos olmayanlari) dondurur.
fn satirlari_oku(akis: impl Read, ilerleme: &(dyn Fn(f32) + Sync)) -> Vec<String> {
    let mut satirlar = Vec::new();
    let mut okuyucu = BufReader::new(akis);
    let mut tampon = Vec::new();
    loop {
        tampon.clear();
        match okuyucu.read_until(b'\n', &mut tampon) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let satir = String::from_utf8_lossy(&tampon);
        // Bazi surumler ilerlemeyi \r ile ayni satira yazar
        for parca in satir.split('\r') {
            let parca = parca.trim();
            if let Some(i) = parca.find(ILERLEME_ON_EKI) {
                let deger = parca[i + ILERLEME_ON_EKI.len()..]
                    .trim()
                    .trim_end_matches('%')
                    .trim();
                if let Ok(y) = deger.parse::<f32>() {
                    ilerleme(y.clamp(0.0, 100.0));
                }
            } else if !parca.is_empty() {
                satirlar.push(parca.to_string());
            }
        }
    }
    satirlar
}

/// yt-dlp'ye verilecek argumanlari hazirlar.
fn arguman_olustur(ayarlar: &Ayarlar, gorev: &Gorev, hedef: &str) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut ekle = |xs: &[&str]| a.extend(xs.iter().map(|s| s.to_string()));

    ekle(&[
        "--no-playlist",
        "--no-warnings",
        "--retries",
        "5",
        "--encoding",
        "utf-8",
    ]);

    if ayarlar.dry_run {
        // --print varsayilan olarak simule eder (indirmez)
        ekle(&[
            "--print",
            "%(title)s  [%(duration_string)s]  %(webpage_url)s",
            &hedef,
        ]);
        return a;
    }

    let sablon = cikti_sablonu(ayarlar, gorev);
    let fmt = gorev.format.ext();

    ekle(&["--no-simulate"]);
    // Indirme oncesi: video kimligi ve tahmini dosya adi; sonra: gercek dosya yolu
    ekle(&["--print", &format!("video:{BILGI_ON_EKI}%(id)s|%(filename)s")]);
    ekle(&["--print", &format!("after_move:{DOSYA_ON_EKI}%(id)s|%(filepath)s")]);
    ekle(&[
        "--newline",
        "--progress",
        "--progress-template",
        &format!("download:{ILERLEME_ON_EKI}%(progress._percent_str)s"),
    ]);
    // Kapak/etiket gibi son islemlerdeki bir hata indirmeyi durdurmasin
    ekle(&["--ignore-errors"]);
    ekle(&["-o", &sablon.to_string_lossy()]);
    // Arsivde olmayan (yeni secilen, or. sansursuz) surum ayni adli eski dosyanin
    // uzerine yazilsin; arsivdekiler zaten hic indirilmez.
    ekle(&["--force-overwrites"]);
    etiket_argumanlari(&mut a);
    let mut ekle = |xs: &[&str]| a.extend(xs.iter().map(|s| s.to_string()));

    if let Some(ff) = &ayarlar.ffmpeg {
        ekle(&["--ffmpeg-location", &ff.to_string_lossy()]);
    }

    if ayarlar.arsiv {
        ekle(&[
            "--download-archive",
            &arsiv_yolu(ayarlar, gorev.format).to_string_lossy(),
        ]);
    }

    if gorev.format.is_audio() {
        ekle(&[
            "-f",
            "bestaudio/best",
            "-x",
            "--audio-format",
            fmt,
            "--audio-quality",
            &ayarlar.ses_kalite,
        ]);
        if gorev.format != Format::Wav {
            // Albüm kapagi: video kapak resmini ortadan kare kirpip dosyaya gom.
            // PNG'ye ceviriyoruz cunku kapak zaten JPG ise yt-dlp donusturmeyi
            // (ve dolayisiyla kirpmayi) atliyor.
            ekle(&[
                "--embed-thumbnail",
                "--convert-thumbnails",
                "png",
                "--ppa",
                r#"ThumbnailsConvertor+ffmpeg_o:-vf crop="'min(iw,ih)':'min(iw,ih)'""#,
            ]);
        }
    } else {
        let h = ayarlar.video_kalite;
        let siralama = if gorev.format == Format::Mp4 {
            // H.264 + AAC: her oynaticida acilir
            format!("res:{h},vcodec:h264,acodec:m4a")
        } else {
            format!("res:{h}")
        };
        ekle(&[
            "-f",
            "bv*+ba/b",
            "-S",
            &siralama,
            "--merge-output-format",
            fmt,
            "--remux-video",
            fmt,
        ]);
    }

    ekle(&[&hedef]);
    a
}

/// Sanatci, sarki adi ve album etiketleri. Sira onemli: sonraki kurallar
/// eslesirse oncekini ezer, eslesmezse dokunmaz.
fn etiket_argumanlari(a: &mut Vec<String>) {
    let kurallar: &[(&str, &str, &str)] = &[
        // 1) Varsayilan: sarki adi = video basligi, sanatci = kanal adi
        ("--parse-metadata", "%(title)s:%(meta_title)s", ""),
        ("--parse-metadata", "%(uploader|)s:^(?P<meta_artist>.+)$", ""),
        // 2) Baslik "Sanatci - Sarki" bicimindeyse ikiye bol
        (
            "--parse-metadata",
            r"%(title)s:^(?P<meta_artist>.+?)\s+[-–—|]\s+(?P<meta_title>.+)$",
            "",
        ),
        // 3) YouTube Music bilgisi varsa (resmi sarkilar) en dogrusu odur
        ("--parse-metadata", "%(artist|)s:^(?P<meta_artist>.+)$", ""),
        ("--parse-metadata", "%(track|)s:^(?P<meta_title>.+)$", ""),
        ("--parse-metadata", "%(album|)s:^(?P<meta_album>.+)$", ""),
        // 4) Temizlik: "(Official Video)", "[Lyrics]", "VEVO", "- Topic" vb.
        (
            "--replace-in-metadata",
            "meta_title",
            r"(?i)\s*[\(\[][^\)\]]*(official|video|audio|lyric|klip|clip|hd|4k|remaster|visualizer|music)[^\)\]]*[\)\]]",
        ),
        (
            "--replace-in-metadata",
            "meta_artist",
            r"(?i)(\s*-\s*topic|vevo|\s+official)$",
        ),
        ("--parse-metadata", "%(meta_artist|)s:^(?P<meta_album_artist>.+)$", ""),
        // Uzun video aciklamasi yerine kaynak link
        ("--parse-metadata", "%(webpage_url)s:%(meta_comment)s", ""),
        ("--parse-metadata", "%(webpage_url)s:%(meta_description)s", ""),
        // YouTube'un kategorisi ("Music") muzik turu degil: tur bos kalsin ki
        // calarlar butun sarkilari tek turde toplamasin, gercegini bulabilsin
        ("--parse-metadata", ":(?P<meta_genre>)", ""),
    ];
    a.push("--embed-metadata".into());
    for (secenek, x, y) in kurallar {
        a.push(secenek.to_string());
        a.push(x.to_string());
        if *secenek == "--replace-in-metadata" {
            a.push(y.to_string());
            a.push(String::new()); // yerine bos metin
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn satir_bicimleri() {
        let g = satiri_coz("tarkan kuzu kuzu mp3", Format::Mp4, Isim::Liste).unwrap();
        assert_eq!(g.arama, "tarkan kuzu kuzu");
        assert_eq!(g.format, Format::Mp3);
        assert_eq!(g.dosya_adi.as_deref(), Some("Tarkan Kuzu Kuzu"));

        let g = satiri_coz("Tarkan - Kuzu Kuzu.MP4", Format::Mp3, Isim::Liste).unwrap();
        assert_eq!(g.arama, "Tarkan - Kuzu Kuzu");
        assert_eq!(g.format, Format::Mp4);

        let g = satiri_coz("sezen aksu gidiyorum", Format::Flac, Isim::Liste).unwrap();
        assert_eq!(g.format, Format::Flac);
        assert_eq!(g.arama, "sezen aksu gidiyorum");

        let g = satiri_coz("ibrahim tatlıses ayağında kundura .mp3", Format::Mp4, Isim::Liste).unwrap();
        assert_eq!(g.dosya_adi.as_deref(), Some("İbrahim Tatlıses Ayağında Kundura"));

        let g = satiri_coz("https://www.youtube.com/watch?v=abc mp4", Format::Mp3, Isim::Liste).unwrap();
        assert_eq!(g.arama, "https://www.youtube.com/watch?v=abc");
        assert_eq!(g.format, Format::Mp4);
        assert!(g.dosya_adi.is_none());

        assert!(satiri_coz("mp3", Format::Mp3, Isim::Liste).unwrap().arama == "mp3");
        assert_eq!(dosya_adi_yap("ac/dc: back to black?"), "Ac Dc Back To Black");
        assert_eq!(dosya_adi_yap("MFÖ ele güne karşı"), "MFÖ Ele Güne Karşı");
    }

    #[test]
    fn sansursuz_secim() {
        let a = |id: &str, b: &str, acik: bool| MuzikAdayi { id: id.into(), baslik: b.into(), acik };
        // Ayni sarkinin sansurlu surumu once gelse de E isaretli secilir
        let l = [a("temiz", "WAP (feat. Megan)", false), a("acik", "WAP (feat. Megan)", true), a("x", "Wop", true)];
        assert_eq!(muzik_sec(&l).map(|a| a.id).as_deref(), Some("acik"));
        // Isaretli surum baska bir sarkiysa ilk sonuc korunur
        let l = [a("ilk", "Geceler", false), a("baska", "Kedi", true)];
        assert_eq!(muzik_sec(&l).map(|a| a.id).as_deref(), Some("ilk"));
        assert!(muzik_sec(&[]).is_none());

        let y = |id: &str, b: &str| (id.to_string(), b.to_string());
        let l = [
            y("klip", "Geceler - Ezhel (Official Video) - (Sansürlü)"),
            y("asil", "Ezhel - Geceler"),
        ];
        assert_eq!(youtube_sec(&l, true).as_deref(), Some("asil"));
        let l = [y("1", "Eminem - Without Me (Official Music Video)"), y("2", "Eminem - Without Me (Dirty Version)")];
        assert_eq!(youtube_sec(&l, true).as_deref(), Some("2"));
        // "Clean Bandit" sanatci adi elenmemeli
        let l = [y("cb", "Clean Bandit - Rather Be"), y("lyr", "Clean Bandit - Rather Be (Lyrics)")];
        assert_eq!(youtube_sec(&l, true).as_deref(), Some("cb"));
        assert_eq!(yuzde_kodla("ezhel geçe"), "ezhel%20ge%C3%A7e");
    }

    #[test]
    fn playlist_tanima() {
        assert!(playlist_mi("https://www.youtube.com/playlist?list=PL123"));
        assert!(playlist_mi("https://music.youtube.com/playlist?list=OLAK5uy_abc"));
        assert!(playlist_mi("https://www.youtube.com/watch?v=abcdefghijk&list=PL123&index=2"));
        // Otomatik karisik (mix) playlist sayilmaz, tek sarki iner
        assert!(!playlist_mi("https://www.youtube.com/watch?v=abcdefghijk&list=RDabcdefghijk"));
        assert!(!playlist_mi("https://www.youtube.com/watch?v=abcdefghijk"));
        assert!(!playlist_mi("tarkan list= kuzu"));
        let g = satiri_coz("https://www.youtube.com/playlist?list=PL123 flac", Format::Mp3, Isim::Liste).unwrap();
        assert!(g.playlist);
        assert_eq!(g.format, Format::Flac);
        assert_eq!(g.arama, "https://www.youtube.com/playlist?list=PL123");

        // Spotify linkleri
        assert_eq!(
            spotify_coz("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc"),
            Some(("playlist", "37i9dQZF1DXcBWIGoYBM5M".to_string()))
        );
        assert_eq!(
            spotify_coz("https://open.spotify.com/intl-tr/album/2cWBwpqMsDJC1ZUwz813lo"),
            Some(("album", "2cWBwpqMsDJC1ZUwz813lo".to_string()))
        );
        assert_eq!(
            spotify_coz("spotify:track:7lQ8MOhq6IN2w8EYcFNSUk"),
            Some(("track", "7lQ8MOhq6IN2w8EYcFNSUk".to_string()))
        );
        assert!(spotify_coz("https://open.spotify.com/artist/abc").is_none());
        let g = satiri_coz("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=x mp3", Format::Flac, Isim::Liste).unwrap();
        assert!(g.playlist);
        assert_eq!(g.format, Format::Mp3);
    }

    #[test]
    fn playlist_sarki_eslesme() {
        assert_eq!(youtube_sorgusu("EminemVEVO", "Eminem - Without Me (Official Music Video)"), "Eminem Without Me");
        assert_eq!(youtube_sorgusu("Eminem - Topic", "Without Me"), "Eminem Without Me");
        assert_eq!(youtube_sorgusu("Barış Manço", "Dönence"), "Barış Manço Dönence");
        assert!(ayni_sarki_mi("Without Me", "Eminem - Without Me (Official Music Video)"));
        assert!(ayni_sarki_mi("WAP (feat. Megan Thee Stallion)", "Cardi B - WAP feat. Megan Thee Stallion [Official Music Video]"));
        assert!(ayni_sarki_mi("Dönence", "Dönence"));
        assert!(!ayni_sarki_mi("Kuzu Kuzu", "Tarkan - Şımarık"));
        assert_eq!(dosya_adi_temizle("AC/DC - T.N.T."), "AC DC - T.N.T");
    }

    #[test]
    fn kalite() {
        assert!(matches!(kalite_coz("720p").unwrap(), Kalite::Video(720)));
        assert!(matches!(kalite_coz("0").unwrap(), Kalite::Ses(_)));
        assert!(matches!(kalite_coz("192k").unwrap(), Kalite::Ses(s) if s == "192K"));
        assert!(kalite_coz("abc").is_err());
    }
}
