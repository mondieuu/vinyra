//! Ortak indirme cekirdegi: liste cozumleme, dosya adi uretme ve yt-dlp cagrisi.
//! Hem komut satiri hem de arayuz bu modulu kullanir.

use anyhow::{bail, Result};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Mp3,
    M4a,
    Opus,
    Flac,
    Wav,
}

impl Format {
    pub const HEPSI: [Format; 5] = [Format::Mp3, Format::M4a, Format::Opus, Format::Flac, Format::Wav];

    pub fn ext(self) -> &'static str {
        match self {
            Format::Mp3 => "mp3",
            Format::M4a => "m4a",
            Format::Opus => "opus",
            Format::Flac => "flac",
            Format::Wav => "wav",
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
    /// Text from your list: "tarkan kuzu kuzu mp3" -> "Tarkan Kuzu Kuzu.mp3"
    #[default]
    #[value(name = "list", alias = "liste")]
    Liste,
    /// YouTube video title
    Youtube,
}

#[derive(Clone, Debug)]
pub struct Ayarlar {
    pub yt_dlp: String,
    pub ffmpeg: Option<PathBuf>,
    pub output: PathBuf,
    /// 0 (en iyi) .. 10 veya bitrate (or. 192K)
    pub ses_kalite: String,
    pub dry_run: bool,
    pub arsiv: bool,
    /// Sansursuz (explicit) surumu ara; kapaliysa ilk YouTube sonucu
    pub sansursuz: bool,
    /// The services in the order their covers and details are used. Empty leaves it to Vinyra.
    pub sources: Vec<String>,
}

/// Most songs that download at the same time.
pub const MAX_AT_ONCE: usize = 25;

/// Known details of a song. They are shown before the download and become its tags.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SongInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: Option<String>,
    /// Seconds, 0 when unknown
    pub duration: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AlbumTrack {
    pub album: String,
    pub album_artist: String,
    pub title: String,
    pub artist: String,
    pub track: u32,
    pub disc: u32,
    /// Square album cover from the catalog that supplied the tracklist
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub duration: u32,
}

/// Covers are fetched only from these image servers.
pub fn catalog_cover_url(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(host, _)| {
            host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
                && (host.ends_with(".dzcdn.net") || host.ends_with(".mzstatic.com")
                    || host.ends_with(".spotifycdn.com") || host == "i.scdn.co"
                    || host.ends_with(".googleusercontent.com") || host == "i.ytimg.com")
        })
}

fn is_cover_image(data: &[u8]) -> bool {
    data.starts_with(&[0xff, 0xd8, 0xff]) || data.starts_with(b"\x89PNG\r\n\x1a\n")
}

/// Downloads a cover. A few are kept because songs on an album share theirs.
pub fn catalog_cover(url: &str) -> Option<Vec<u8>> {
    static RECENT: std::sync::Mutex<Vec<(String, Vec<u8>)>> = std::sync::Mutex::new(Vec::new());
    if !catalog_cover_url(url) {
        return None;
    }
    let recent = || RECENT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, data)) = recent().iter().find(|(saved, _)| saved == url) {
        return Some(data.clone());
    }
    let output = run(komut("curl.exe")
        .args(["-fsSg", "--proto", "=https", "--max-time", "15", "--max-filesize", "10000000"])
        .arg(url))
        .ok()
        .filter(|o| o.status.success() && is_cover_image(&o.stdout))?;
    let mut recent = recent();
    recent.truncate(7);
    recent.insert(0, (url.to_string(), output.stdout.clone()));
    Some(output.stdout)
}

impl AlbumTrack {
    /// Writes the known tags and leaves the others alone. The embedded YouTube thumbnail is replaced only
    /// when a usable catalog cover is given.
    fn write(&self, path: &Path, cover: Option<&[u8]>) -> Result<()> {
        use lofty::prelude::{Accessor, ItemKey, TaggedFileExt, TagExt};
        let mut file = lofty::read_from_path(path)?;
        if file.primary_tag().is_none() {
            file.insert_tag(lofty::tag::Tag::new(file.primary_tag_type()));
        }
        let tag = file.primary_tag_mut().ok_or_else(|| anyhow::anyhow!("Tags are not supported for this file"))?;
        if !self.album.is_empty() {
            tag.set_album(self.album.clone());
        }
        if !self.album_artist.is_empty() {
            tag.insert_text(ItemKey::AlbumArtist, self.album_artist.clone());
        }
        if !self.title.is_empty() {
            tag.set_title(self.title.clone());
        }
        if !self.artist.is_empty() {
            tag.set_artist(self.artist.clone());
        }
        if self.track > 0 {
            tag.set_track(self.track);
            tag.set_disk(self.disc.max(1));
        }
        if let Some(mut data) = cover.filter(|data| is_cover_image(data)) {
            let mut picture = lofty::picture::Picture::from_reader(&mut data)?;
            picture.set_pic_type(lofty::picture::PictureType::CoverFront);
            while tag.picture_count() > 0 {
                tag.remove_picture(0);
            }
            tag.push_picture(picture);
        }
        tag.save_to_path(path, Default::default())?;
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Gorev {
    #[serde(default)]
    pub album_track: Option<AlbumTrack>,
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
    /// Seconds from the playlist, 0 when unknown
    #[serde(default)]
    pub duration: u32,
    /// Spotify track id, used for the song's own cover
    #[serde(default)]
    pub spotify: Option<String>,
    /// Where its link came from, also for Spotify songs without an id
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default)]
    pub info: Option<SongInfo>,
    /// The chosen YouTube recording
    #[serde(default)]
    pub video: Option<String>,
    /// Already looked up, so the download does not search again
    #[serde(default)]
    pub matched: bool,
    /// The match may be a different song and should be checked
    #[serde(default)]
    pub unsure: bool,
    /// Name of an uncertain match
    #[serde(default)]
    pub found: Option<String>,
    /// Library id of the file, for a song the page already has. It is not downloaded.
    #[serde(default)]
    pub own: Option<String>,
}

impl Gorev {
    pub fn new(format: Format) -> Self {
        Gorev {
            album_track: None, satir: String::new(), arama: String::new(), format, dosya_adi: None,
            playlist: false, baslik: None, kaynak: None, duration: 0, spotify: None, platform: None, info: None,
            video: None, matched: false, unsure: false, found: None, own: None,
        }
    }

    /// Tags to write after the download.
    fn tags(&self) -> Option<AlbumTrack> {
        self.album_track.clone().or_else(|| {
            let info = self.info.clone()?;
            Some(AlbumTrack {
                album_artist: info.artist.split(',').next().unwrap_or("").trim().to_string(),
                album: info.album, title: info.title, artist: info.artist,
                cover: info.cover, duration: info.duration, track: 0, disc: 0,
            })
        })
    }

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

/// Checks an audio quality: 0 (best) to 10, or a bitrate such as 192K.
pub fn kalite_coz(q: &str) -> Result<String> {
    let q = q.trim().to_ascii_uppercase();
    let bitrate = q.strip_suffix('K').is_some_and(|n| n.parse::<u32>().is_ok());
    if bitrate || q.parse::<u32>().is_ok_and(|n| n <= 10) {
        return Ok(q);
    }
    bail!("Invalid quality: '{q}'. Use 0-10 or a bitrate such as 192K.")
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
        // Vinyra saves audio only, so old lists that ask for video use the default format.
        Some((bas, son)) => match Format::from_ext(son).or_else(|| {
            ["mp4", "mkv", "webm"].iter().any(|x| son.eq_ignore_ascii_case(x)).then_some(varsayilan)
        }) {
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
        dosya_adi,
        playlist: playlist_mi(arama),
        ..Gorev::new(format)
    })
}

/// youtube.com/playlist?list=..., music.youtube.com/playlist?list=... ve
/// list= iceren video linkleri. "RD..." ile baslayan otomatik karisiklar (mix)
/// sonsuz olabilecegi icin playlist sayilmaz; o linkteki tek sarki iner.
pub fn playlist_mi(s: &str) -> bool {
    if spotify_coz(s).is_some() {
        return true;
    }
    if crate::catalog::is_link(s) {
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
    /// None for a single song.
    pub liste: Option<ListeBilgisi>,
}

#[derive(Serialize)]
pub struct ListeBilgisi {
    pub ad: String,
    /// The library already groups albums by itself, so they are only pinned.
    pub album: bool,
    pub aciklama: String,
    pub kapak: Option<String>,
    /// Same value for every form of the link, so a repeat updates the same list.
    pub kaynak: String,
}

/// Playlist linkini (YouTube ya da Spotify) icindeki sarkilara acar.
/// Her sarki, playlist satirindaki formatla ayri bir gorev olur.
pub fn playlisti_ac(ayarlar: &Ayarlar, gorev: &Gorev) -> std::result::Result<Acilim, String> {
    if let Some((tur, id)) = spotify_coz(&gorev.arama) {
        return spotify_ac(gorev, tur, &id);
    }
    if crate::catalog::is_link(&gorev.arama) {
        return crate::catalog::open(gorev);
    }
    youtube_playlist_ac(ayarlar, gorev)
}

fn youtube_playlist_ac(ayarlar: &Ayarlar, gorev: &Gorev) -> std::result::Result<Acilim, String> {
    let cikti = ytdlp_komutu(ayarlar)
        .args(["--flat-playlist", "--yes-playlist", "--dump-single-json"])
        .arg(&gorev.arama)
        .output()
        .map_err(|e| format!("Could not start yt-dlp: {e}"))?;
    let veri: serde_json::Value = serde_json::from_slice(&cikti.stdout).unwrap_or_default();
    let mut sarkilar: Vec<Gorev> = Vec::new();
    for satir in veri["entries"].as_array().into_iter().flatten() {
        let (Some(id), Some(baslik)) = (satir["id"].as_str(), satir["title"].as_str()) else {
            continue;
        };
        let kanal = satir["channel"].as_str().or(satir["uploader"].as_str()).unwrap_or("");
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
            // Hangi surum inerse insin dosya adi sabit kalsin (eski dosyanin ustune yazilsin).
            // "(Official Video - Clean Version)" gibi ekler atilir; inen surume uymayabilirler.
            dosya_adi: Some(dosya_adi_temizle(&baslik_sadele(baslik)))
                .filter(|s| !s.is_empty())
                .or_else(|| Some(dosya_adi_temizle(baslik)).filter(|s| !s.is_empty())),
            baslik: Some(baslik.to_string()),
            kaynak: Some(url),
            duration: satir["duration"].as_f64().unwrap_or(0.0) as u32,
            ..Gorev::new(gorev.format)
        });
    }
    if sarkilar.is_empty() {
        let hata = String::from_utf8_lossy(&cikti.stderr)
            .lines()
            .filter(|l| l.contains("ERROR"))
            .last()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "The playlist is empty or private".into());
        return Err(hata);
    }
    let id = veri["id"].as_str().unwrap_or("");
    let album = id.starts_with("OLAK5uy_");
    let ad = veri["title"].as_str().unwrap_or("").trim();
    let liste = (!id.is_empty()).then(|| ListeBilgisi {
        ad: if album { ad.strip_prefix("Album - ").unwrap_or(ad) } else { ad }.to_string(),
        album,
        aciklama: veri["description"].as_str().unwrap_or("").trim().to_string(),
        // Without a cover of its own YouTube only shows a frame of the first video.
        kapak: veri["thumbnails"].as_array().and_then(|a| a.last())
            .and_then(|t| t["url"].as_str())
            .filter(|url| catalog_cover_url(url) && !url.contains("ytimg.com/vi"))
            .map(String::from),
        kaynak: format!("youtube:{id}"),
    });
    Ok(Acilim { sarkilar, uyari: None, liste })
}

/// Video basligindan "(Official Video)" gibi ekleri atar.
pub fn baslik_sadele(baslik: &str) -> String {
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
pub fn youtube_sorgusu(kanal: &str, baslik: &str) -> String {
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
        .map_err(|e| format!("Could not reach Spotify: {e}"))?;
    let sayfa = String::from_utf8_lossy(&cikti.stdout);
    let veri = spotify_verisi(&sayfa).ok_or_else(|| {
        "Could not read the Spotify page. The link may be private or wrong.".to_string()
    })?;
    let (sarkilar_ham, ad) = spotify_sarkilari(&veri, tur);
    let album_artist = veri["artists"].as_array().map(|a| a.iter()
        .filter_map(|v| v["name"].as_str()).collect::<Vec<_>>().join(", "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| sarkilar_ham.first().map(|s| s.artist.split(',').next().unwrap_or("").trim().to_owned()).unwrap_or_default());
    let mut sarkilar: Vec<Gorev> = Vec::new();
    for SpotifySong { artist: sanatci, title: sarki, id: track_id, duration } in &sarkilar_ham {
        let ilk_sanatci = sanatci.split(',').next().unwrap_or("").trim();
        let arama = format!("{ilk_sanatci} {sarki}").trim().to_string();
        // Two recordings with the same name are both kept, the same one is listed once.
        if arama.is_empty() || sarkilar.iter().any(|s| s.arama == arama && s.spotify == *track_id) {
            continue;
        }
        let gorunen = if sanatci.is_empty() { sarki.clone() } else { format!("{sanatci} - {sarki}") };
        sarkilar.push(Gorev {
            album_track: (tur == "album" && !ad.is_empty()).then(|| AlbumTrack {
                album: ad.clone(), album_artist: album_artist.clone(),
                artist: sanatci.clone(), title: sarki.clone(),
                track: sarkilar.len() as u32 + 1, disc: 1,
                cover: spotify_cover(&veri), duration: *duration,
            }),
            info: Some(SongInfo {
                title: sarki.clone(), artist: sanatci.clone(), duration: *duration,
                album: if tur == "album" { ad.clone() } else { String::new() },
                // Songs in a playlist have covers of their own, fetched while matching.
                cover: spotify_cover(&veri).filter(|_| tur != "playlist"),
            }),
            spotify: track_id.clone(),
            platform: Some("spotify".into()),
            // Tells songs with the same name apart.
            satir: match track_id {
                Some(id) => format!("spotify:track:{id} {}", gorev.format.ext()),
                None => format!("{arama} {}", gorev.format.ext()),
            },
            arama,
            dosya_adi: Some(dosya_adi_temizle(&gorunen)).filter(|s| !s.is_empty()),
            baslik: Some(gorunen),
            ..Gorev::new(gorev.format)
        });
    }
    if sarkilar.is_empty() {
        return Err("No songs found on the Spotify page".into());
    }
    let uyari = (tur == "playlist" && sarkilar_ham.len() >= 100).then(|| {
        format!(
            "Spotify's public page only shows the first 100 songs of \"{}\". For the rest, open it in the Spotify desktop app, press Ctrl+A and Ctrl+C on its songs, and paste them here too.",
            ad
        )
    });
    let liste = (tur != "track").then(|| ListeBilgisi {
        ad: ad.trim().to_string(),
        album: tur == "album",
        aciklama: if tur == "playlist" { spotify_aciklamasi(id) } else { String::new() },
        kapak: spotify_cover(&veri),
        kaynak: format!("spotify:{id}"),
    });
    Ok(Acilim { sarkilar, uyari, liste })
}

/// The description is only on the normal playlist page. Empty when there is none.
fn spotify_aciklamasi(id: &str) -> String {
    komut("curl.exe")
        .args(["-sL", "--max-time", "10", "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"])
        .arg(format!("https://open.spotify.com/playlist/{id}"))
        .stdin(Stdio::null())
        .output()
        .ok()
        .and_then(|o| sayfa_aciklamasi(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

fn sayfa_aciklamasi(sayfa: &str) -> Option<String> {
    let (_, kalan) = sayfa.split_once(r#"property="og:description" content=""#)?;
    let metin = kalan.split('"').next()?;
    // Without a description Spotify writes "Playlist · Owner · 20 items".
    if metin.starts_with("Playlist · ") {
        return None;
    }
    // Spotify sometimes encodes the text twice, so "'" arrives as "&amp;#x27;".
    let coz = |metin: String| {
        [("&quot;", "\""), ("&#x27;", "'"), ("&#39;", "'"), ("&#x2F;", "/"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")]
            .iter()
            .fold(metin, |s, (a, b)| s.replace(a, b))
    };
    let metin = coz(coz(metin.to_string()));
    Some(metin.trim().to_string())
}

fn spotify_verisi(sayfa: &str) -> Option<serde_json::Value> {
    let bas = r#"<script id="__NEXT_DATA__" type="application/json">"#;
    let i = sayfa.find(bas)? + bas.len();
    let son = sayfa[i..].find("</script>")?;
    let v: serde_json::Value = serde_json::from_str(&sayfa[i..i + son]).ok()?;
    let e = v["props"]["pageProps"]["state"]["data"]["entity"].clone();
    e.is_object().then_some(e)
}

/// The song's own cover, from its public Spotify page.
pub fn spotify_track_cover(id: &str) -> Option<String> {
    if !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let page = run(komut("curl.exe")
        .args(["-sL", "--compressed", "--max-time", "10", "-A", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)"])
        .arg(format!("https://open.spotify.com/embed/track/{id}")))
        .ok()?;
    spotify_cover(&spotify_verisi(&String::from_utf8_lossy(&page.stdout))?)
}

/// Title and channel of a YouTube video.
pub fn video_title(id: &str) -> Option<(String, String)> {
    let output = run(komut("curl.exe")
        .args(["-fsS", "--proto", "=https", "--max-time", "10"])
        .arg(format!("https://www.youtube.com/oembed?format=json&url=https://www.youtube.com/watch?v={id}")))
        .ok()?;
    let v: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    Some((v["title"].as_str()?.to_string(), v["author_name"].as_str().unwrap_or("").to_string()))
}

/// Largest square cover on the Spotify page.
fn spotify_cover(entity: &serde_json::Value) -> Option<String> {
    entity["visualIdentity"]["image"]
        .as_array()?
        .iter()
        .max_by_key(|image| image["maxHeight"].as_u64())?["url"]
        .as_str()
        .map(String::from)
}

struct SpotifySong {
    artist: String,
    title: String,
    id: Option<String>,
    duration: u32,
}

/// Songs on the page and the name of the playlist or album.
fn spotify_sarkilari(e: &serde_json::Value, tur: &str) -> (Vec<SpotifySong>, String) {
    let details = |v: &serde_json::Value, artist: String, title: String| SpotifySong {
        artist,
        title,
        id: v["uri"].as_str().and_then(|u| u.strip_prefix("spotify:track:")).map(String::from),
        duration: (v["duration"].as_u64().unwrap_or(0) as f64 / 1000.0).round() as u32,
    };
    let ad = e["name"].as_str().or(e["title"].as_str()).unwrap_or("").to_string();
    let mut liste = Vec::new();
    if tur == "track" {
        let sarki = e["name"].as_str().or(e["title"].as_str()).unwrap_or("").to_string();
        let sanatcilar: Vec<&str> = e["artists"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x["name"].as_str()).collect())
            .unwrap_or_default();
        if !sarki.is_empty() {
            liste.push(details(e, sanatcilar.join(", "), sarki));
        }
    } else if let Some(a) = e["trackList"].as_array() {
        for t in a {
            let sarki = t["title"].as_str().unwrap_or("").trim().to_string();
            let sanatci = t["subtitle"].as_str().unwrap_or("").replace('\u{a0}', " ").trim().to_string();
            if !sarki.is_empty() {
                liste.push(details(t, sanatci, sarki));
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

    let installed = |name: &str| {
        // Tools downloaded by Vinyra itself come before those of an old installed copy.
        crate::tools::dirs().into_iter().chain(installed_dir())
            .map(|dir| dir.join(name)).find(|path| path.is_file())
    };
    let yt_dlp = match yt_dlp_arg {
        Some(y) => y.to_string(),
        None => yaninda("yt-dlp.exe").or_else(|| installed("yt-dlp.exe"))
            .or_else(|| (!calisiyor_mu("yt-dlp", "--version")).then(|| winget_araci("yt-dlp.exe")).flatten())
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "yt-dlp".to_string()),
    };
    let ffmpeg = yaninda("ffmpeg.exe").or_else(|| installed("ffmpeg.exe"))
        .or_else(|| (!calisiyor_mu("ffmpeg", "-version")).then(|| winget_araci("ffmpeg.exe")).flatten());
    (yt_dlp, ffmpeg)
}

/// Folder of Vinyra 1.2.0, which had an installer.
pub fn installed_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Programs").join("Vinyra"))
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

/// Programs started for the current download, so Stop can end them at once.
struct Jobs {
    stopped: bool,
    running: Vec<(u32, Option<Cancel>)>,
}

/// Says that one song is no longer wanted, while the others go on.
pub type Cancel = std::sync::Arc<std::sync::atomic::AtomicBool>;

thread_local! {
    /// The song this thread works on
    static CURRENT: std::cell::RefCell<Option<Cancel>> = const { std::cell::RefCell::new(None) };
}

pub fn work_on(song: &Cancel) {
    CURRENT.with(|c| *c.borrow_mut() = Some(song.clone()));
}

pub fn is_cancelled(song: &Cancel) -> bool {
    song.load(std::sync::atomic::Ordering::SeqCst)
}

/// Blocks new programs for these songs and answers with the ones to end.
pub fn cancel_jobs(songs: &[Cancel]) -> Vec<u32> {
    let jobs = jobs();
    for song in songs {
        song.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    jobs.running.iter()
        .filter(|(_, own)| own.as_ref().is_some_and(is_cancelled))
        .map(|(pid, _)| *pid)
        .collect()
}

static JOBS: Mutex<Jobs> = Mutex::new(Jobs { stopped: false, running: Vec::new() });

fn jobs() -> std::sync::MutexGuard<'static, Jobs> {
    JOBS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Blocks new programs and answers with the ones to end, see `kill_trees`.
pub fn stop_jobs() -> Vec<u32> {
    let mut jobs = jobs();
    jobs.stopped = true;
    jobs.running.iter().map(|(pid, _)| *pid).collect()
}

pub fn allow_jobs() {
    jobs().stopped = false;
}

fn stopped() -> bool {
    jobs().stopped || CURRENT.with(|c| c.borrow().as_ref().is_some_and(is_cancelled))
}

/// Ends these programs and everything they started (yt-dlp runs FFmpeg).
pub fn kill_trees(pids: &[u32]) {
    if pids.is_empty() {
        return;
    }
    let mut command = komut("taskkill");
    command.args(["/F", "/T"]);
    for pid in pids {
        command.args(["/PID", &pid.to_string()]);
    }
    let _ = command.stdin(Stdio::null()).output();
}

struct Running(u32);

impl Running {
    fn add(pid: u32) -> Self {
        let own = CURRENT.with(|c| c.borrow().clone());
        let mut jobs = jobs();
        let late = jobs.stopped || own.as_ref().is_some_and(is_cancelled);
        jobs.running.push((pid, own));
        drop(jobs);
        if late {
            kill_trees(&[pid]);
        }
        Running(pid)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        jobs().running.retain(|(pid, _)| *pid != self.0);
    }
}

/// Like `Command::output`, but Stop can end it.
fn run(command: &mut Command) -> std::io::Result<std::process::Output> {
    if stopped() {
        return Err(std::io::ErrorKind::Interrupted.into());
    }
    let child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let _running = Running::add(child.id());
    child.wait_with_output()
}

/// Removes what a stopped download left behind. `stream` is the file yt-dlp was
/// downloading to. A finished song that was there before is kept.
fn remove_leftovers(stream: &Path, format: Format, started: std::time::SystemTime) {
    let with = |end: &str| {
        let mut name = stream.as_os_str().to_owned();
        name.push(end);
        PathBuf::from(name)
    };
    let mut files = vec![with(".part"), with(".ytdl")];
    let song = stream.with_extension(format.ext());
    if song != stream {
        files.push(stream.to_path_buf());
    }
    let temp = format!("temp.{}", format.ext());
    files.extend(
        [format.ext(), &temp, "webp", "png", "jpg", "jpeg"]
            .into_iter()
            .map(|ext| stream.with_extension(ext))
            .filter(|p| p.metadata().and_then(|m| m.modified()).is_ok_and(|t| t >= started)),
    );
    // Windows can keep a file locked for a moment after its program ends.
    for _ in 0..10 {
        files.retain(|p| p.is_file() && std::fs::remove_file(p).is_err());
        if files.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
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

/// Quick check that avoids starting yt-dlp (over a second) when its path is known.
pub fn ytdlp_var_mi(yt_dlp: &str) -> bool {
    Path::new(yt_dlp).is_file() || ytdlp_surumu(yt_dlp).is_some()
}

pub fn ffmpeg_var_mi(ayarlar: &Ayarlar) -> bool {
    ayarlar.ffmpeg.is_some()
        || komut("ffmpeg")
            .arg("-version")
            .stdin(Stdio::null())
            .output()
            .is_ok()
}

/// Starts FFmpeg, so a damaged file does not count as a working one.
pub fn ffmpeg_works(ayarlar: &Ayarlar) -> bool {
    let tool = ayarlar.ffmpeg.clone().unwrap_or_else(|| "ffmpeg".into());
    komut(tool)
        .arg("-version")
        .stdin(Stdio::null())
        .output()
        .is_ok_and(|o| o.status.success())
}

pub const YTDLP_KURULUM: &str = "yt-dlp was not found. Open Vinyra to download it, or put yt-dlp.exe next to this program.";
pub const FFMPEG_KURULUM: &str = "FFmpeg was not found. It is needed to convert audio. Open Vinyra to download it.";

/// Tek bir gorevi arar ve indirir. `ilerleme` 0-100 arasi yuzde ile cagrilir.
/// YouTube'un ara sira verdigi gecici hatalarda (403, zaman asimi) 2 kez daha dener.
pub fn indir(ayarlar: &Ayarlar, gorev: &Gorev, ilerleme: &(dyn Fn(f32) + Sync)) -> Sonuc {
    const DENEME: u64 = 3;
    let mut deneme = 1;
    // Hangi videonun inecegi bir kez belirlenir (sansursuz surum secimi dahil)
    let hedef = hedef_coz(ayarlar, gorev);
    if zaten_inmis(ayarlar, gorev, &hedef) {
        return Sonuc::ZatenVar;
    }
    let tags = gorev.tags()
        .filter(|_| !ayarlar.dry_run);
    // With an official cover there is no need for a YouTube thumbnail. It is fetched while
    // the song downloads, so the song does not wait for it.
    let official = tags.as_ref().and_then(|track| track.cover.as_deref()).filter(|url| catalog_cover_url(url));
    std::thread::scope(|scope| {
    let mut cover = official.map(|url| scope.spawn(move || catalog_cover(url)));
    loop {
        let sonuc = bir_kez_indir(ayarlar, gorev, &hedef, official.is_none(), ilerleme);
        match &sonuc {
            Sonuc::Indirildi { yol, id } => {
                if let Some(track) = &tags {
                    let cover = cover.take().and_then(|cover| {
                        let found = cover.join().ok().flatten();
                        found.or_else(|| youtube_cover(ayarlar, id).filter(|_| gorev.format != Format::Wav))
                    });
                    if let Err(e) = track.write(yol, cover.as_deref()) {
                        eprintln!("Could not write album tags: {e}");
                    }
                }
                return sonuc;
            }
            Sonuc::Hata(m) if deneme < DENEME && !stopped() && gecici_hata_mi(m) => {
                for _ in 0..30 * deneme {
                    if stopped() {
                        return sonuc;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                ilerleme(0.0);
                deneme += 1;
            }
            _ => return sonuc,
        }
    }
    })
}

/// The picture of the video, cut to a square. Only used when the official cover could not
/// be fetched.
fn youtube_cover(ayarlar: &Ayarlar, id: &str) -> Option<Vec<u8>> {
    if !video_id(id) || stopped() {
        return None;
    }
    let ffmpeg = ayarlar.ffmpeg.clone().unwrap_or_else(|| "ffmpeg".into());
    // The first one does not exist for every video.
    ["maxresdefault", "mqdefault"].iter().find_map(|name| {
        let output = run(komut(&ffmpeg)
            .args(["-nostdin", "-v", "error", "-rw_timeout", "15000000", "-i"])
            .arg(format!("https://i.ytimg.com/vi/{id}/{name}.jpg"))
            .args(["-vf", "crop='min(iw,ih)':'min(iw,ih)'", "-frames:v", "1", "-q:v", "2"])
            .args(["-f", "image2pipe", "-c:v", "mjpeg", "pipe:1"]))
        .ok()?;
        (output.status.success() && is_cover_image(&output.stdout)).then_some(output.stdout)
    })
}

/// Is this exact video already in the archive with its file in place?
/// yt-dlp would reach the same answer, but only after starting up.
fn zaten_inmis(ayarlar: &Ayarlar, gorev: &Gorev, hedef: &str) -> bool {
    if !ayarlar.arsiv || ayarlar.dry_run {
        return false;
    }
    let Some(id) = hedef.split_once("watch?v=").and_then(|(_, rest)| rest.get(..11)).filter(|id| video_id(id)) else {
        return false;
    };
    beklenen_yol(ayarlar, gorev).is_some_and(|yol| yol.is_file()) && archived(ayarlar, gorev.format, id)
}

/// Is this video on the list of downloaded songs?
fn archived(ayarlar: &Ayarlar, format: Format, id: &str) -> bool {
    std::fs::read_to_string(arsiv_yolu(ayarlar, format))
        .is_ok_and(|log| log.lines().any(|l| l.split_whitespace().nth(1) == Some(id)))
}

/// Is the file name only what was typed (or missing, for a link)? Songs from albums and
/// playlists already have their real name.
pub fn typed_name(gorev: &Gorev) -> bool {
    gorev.album_track.is_none() && gorev.kaynak.is_none() && gorev.spotify.is_none()
        && gorev.dosya_adi.as_ref().is_none_or(|name| *name == dosya_adi_yap(&gorev.arama))
}

/// The YouTube video a downloaded song came from, and its album. Downloads keep the link of
/// the video in the tags.
pub fn source_of(path: &Path) -> (Option<String>, Option<String>) {
    use lofty::prelude::{Accessor, TaggedFileExt};
    let Ok(file) = lofty::read_from_path(path) else { return (None, None) };
    let video = file.tags().iter().flat_map(|tag| tag.items()).find_map(|item| {
        let text = item.value().text().or_else(|| item.value().locator())?;
        let id = text.split_once("watch?v=")?.1.get(..11)?;
        video_id(id).then(|| id.to_string())
    });
    let album = file.tags().iter().find_map(|tag| tag.album().map(|name| name.to_string()));
    (video, album)
}

/// Names the file after the song that was found, not after the words that were typed.
/// `busy` tells whether another download is writing a file with that name right now.
pub fn name_after_song(ayarlar: &Ayarlar, gorev: &mut Gorev, busy: impl Fn(&str) -> bool) {
    let typed = typed_name(gorev);
    let real = match &gorev.info {
        _ if !typed => gorev.dosya_adi.clone().unwrap_or_default(),
        Some(i) if !i.title.is_empty() && !i.artist.is_empty() => format!("{} - {}", i.artist, i.title),
        Some(i) if !i.title.is_empty() => i.title.clone(),
        _ => gorev.baslik.clone().unwrap_or_default(),
    };
    let real = dosya_adi_temizle(&real);
    let file = |name: &str| ayarlar.output.join(format!("{name}.{}", gorev.format.ext()));
    let exists = |name: &str| file(name).is_file();
    let id = gorev.video.as_deref().unwrap_or("");
    // Tried again: it has its own name already.
    if !id.is_empty() && real.ends_with(&format!("[{id}]")) {
        return;
    }
    if real.is_empty() {
        // Nothing is known about the song: yt-dlp uses the title of the video.
        gorev.dosya_adi = None;
        return;
    }
    let have = !id.is_empty() && archived(ayarlar, gorev.format, id);
    // Downloaded before under its old name: that file is found again, not downloaded twice.
    if have && !exists(&real) && gorev.dosya_adi.as_deref().is_none_or(exists) {
        return;
    }
    // Another recording with the same name is kept, and so is the same song of another album:
    // each album has its own file, with its own cover.
    let wanted = gorev.album_track.as_ref().map(|t| t.album.trim()).filter(|a| !a.is_empty());
    let free = |name: &str| {
        if busy(name) {
            return false;
        }
        if !exists(name) {
            return true;
        }
        let (video, album) = source_of(&file(name));
        let same_album = match (wanted, &album) {
            (Some(wanted), Some(album)) => wanted.to_lowercase() == album.trim().to_lowercase(),
            _ => true,
        };
        same_album && video.map_or(have, |video| video == id)
    };
    let own = format!("{real} [{id}]");
    let with_album = wanted.map(|album| dosya_adi_temizle(&format!("{real} ({album})")));
    let name = if id.is_empty() || (!exists(&own) && free(&real)) {
        real
    } else {
        with_album.filter(|name| free(name)).unwrap_or(own)
    };
    gorev.dosya_adi = Some(name);
}

/// Downloaded before, but not as this file: the same video belongs to another album too, or
/// the file was renamed. yt-dlp would skip it because of its archive.
fn needed_again(ayarlar: &Ayarlar, gorev: &Gorev) -> bool {
    gorev.video.as_deref().is_some_and(|id| archived(ayarlar, gorev.format, id))
        && beklenen_yol(ayarlar, gorev).is_some_and(|file| !file.is_file())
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
    thumbnail: bool,
    ilerleme: &(dyn Fn(f32) + Sync),
) -> Sonuc {
    if stopped() {
        return Sonuc::Hata("Stopped".into());
    }
    let started = std::time::SystemTime::now();
    let args = arguman_olustur(ayarlar, gorev, hedef, thumbnail);

    let mut command = komut(&ayarlar.yt_dlp);
    #[cfg(windows)]
    {
        // No window, and below normal priority (FFmpeg inherits it) so playback
        // and the app stay smooth while many songs are converted.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    let mut cocuk = match command
        .args(&args)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => return Sonuc::Hata(format!("Could not start yt-dlp: {e}")),
    };

    let _running = Running::add(cocuk.id());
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
        Err(e) => return Sonuc::Hata(format!("yt-dlp stopped unexpectedly: {e}")),
    };

    let hata_mesaji = || {
        hata_satirlari
            .iter()
            .filter(|l| l.contains("ERROR"))
            .last()
            .or_else(|| hata_satirlari.last())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "unknown error".into())
    };

    if ayarlar.dry_run {
        if !durum.success() {
            return Sonuc::Hata(hata_mesaji());
        }
        return match cikti_satirlari.last() {
            Some(bilgi) => Sonuc::Bulundu(bilgi.trim().to_string()),
            None => Sonuc::Hata("no results found".into()),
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

    if stopped() {
        if let Some((_, stream)) = bul(BILGI_ON_EKI) {
            remove_leftovers(&stream, gorev.format, started);
        }
        return Sonuc::Hata("Stopped".into());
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
    Sonuc::Hata("no results found".into())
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
    if let Some(id) = &gorev.video {
        return format!("https://music.youtube.com/watch?v={id}");
    }
    // YouTube playlist'inden gelen sarki: kendi videosu var. Ses icin
    // YouTube Music'te ayni sarkinin sansursuz surumu bulunursa o iner.
    if let Some(kaynak) = &gorev.kaynak {
        if ayarlar.sansursuz {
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
    if let Some(a) = muzik_ara(ayarlar, &gorev.arama) {
        return format!("https://music.youtube.com/watch?v={}", a.id);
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

#[derive(Clone, Copy)]
enum Source {
    /// Songs on YouTube Music
    Songs,
    /// Only videos on YouTube
    Videos,
    /// YouTube without a filter. It finds little known songs the other two leave out.
    Everything,
}

/// Sends a search straight to YouTube's own web API. This takes about half a second,
/// while the same search through yt-dlp takes over two. Callers fall back to yt-dlp.
fn direct_search(source: Source, query: &str) -> Option<serde_json::Value> {
    let (host, client, version, filter) = match source {
        Source::Songs => ("music.youtube.com", "WEB_REMIX", "1.20261201.01.00", "EgWKAQIIAWoMEA4QChADEAQQCRAF"),
        Source::Videos => ("www.youtube.com", "WEB", "2.20261201.01.00", "EgIQAfABAQ=="),
        Source::Everything => ("www.youtube.com", "WEB", "2.20261201.01.00", ""),
    };
    let mut body = serde_json::json!({
        "context": {"client": {"clientName": client, "clientVersion": version, "hl": "en"}},
        "query": query,
    });
    if !filter.is_empty() {
        body["params"] = filter.into();
    }
    let output = run(komut("curl.exe")
        .args(["-fsS", "--compressed", "--proto", "=https", "--max-time", "10", "-A", "Mozilla/5.0"])
        .args(["-H", "Content-Type: application/json", "-H", &format!("Origin: https://{host}")])
        .args(["--data-raw", &ascii_json(&body)])
        .arg(format!("https://{host}/youtubei/v1/search?prettyPrint=false")))
        .ok()
        .filter(|o| o.status.success())?;
    serde_json::from_slice(&output.stdout).ok()
}

/// JSON with every non-ASCII character escaped, safe for any Windows code page.
pub fn ascii_json(value: &serde_json::Value) -> String {
    let mut out = String::new();
    for unit in value.to_string().encode_utf16() {
        match u8::try_from(unit) {
            Ok(b) if b.is_ascii() => out.push(b as char),
            _ => out.push_str(&format!("\\u{unit:04x}")),
        }
    }
    out
}

/// Collects id, title, channel and duration from a YouTube search response.
fn video_rows(v: &serde_json::Value, rows: &mut Vec<serde_json::Value>) {
    match v {
        serde_json::Value::Object(o) => {
            if let Some(r) = o.get("videoRenderer") {
                let Some(id) = r["videoId"].as_str().filter(|id| video_id(id)) else { return };
                let title: String = r["title"]["runs"].as_array().into_iter().flatten()
                    .filter_map(|run| run["text"].as_str()).collect();
                let duration = r["lengthText"]["simpleText"].as_str()
                    .and_then(|t| t.split(':').try_fold(0u32, |sum, part| Some(sum * 60 + part.parse::<u32>().ok()?)));
                rows.push(serde_json::json!({
                    "id": id, "title": title,
                    "channel": r["ownerText"]["runs"][0]["text"], "duration": duration,
                }));
                return;
            }
            o.values().for_each(|x| video_rows(x, rows));
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| video_rows(x, rows)),
        _ => {}
    }
}

pub fn direct_videos(query: &str) -> Vec<serde_json::Value> {
    let read = |source| {
        let mut rows = Vec::new();
        if let Some(v) = direct_search(source, query) {
            video_rows(&v, &mut rows);
        }
        rows
    };
    let (mut rows, more) = std::thread::scope(|s| {
        let more = s.spawn(|| read(Source::Everything));
        (read(Source::Videos), more.join().unwrap_or_default())
    });
    // Live streams have no duration.
    for row in more.into_iter().filter(|r| r["duration"].is_u64()) {
        if !rows.iter().any(|r| r["id"] == row["id"]) {
            rows.push(row);
        }
    }
    sort_by_fit(query, &mut rows);
    rows
}

/// Puts the results that contain the most searched words first and drops the ones
/// that have little to do with the search. The order of the source decides ties,
/// except that official recordings ("Artist - Topic") go before other videos.
fn sort_by_fit(query: &str, rows: &mut Vec<serde_json::Value>) {
    let asked = crate::matcher::search_words(query);
    let fit = |row: &serde_json::Value| {
        let text = format!("{} {}", row["title"].as_str().unwrap_or(""), row["channel"].as_str().unwrap_or(""));
        crate::matcher::words_found(&asked, &text)
    };
    let best = rows.iter().map(fit).max().unwrap_or(0);
    // A misspelled search matches almost nothing. YouTube's own order is better then.
    if best * 2 <= asked.len() {
        return;
    }
    rows.retain(|row| fit(row) * 2 >= best);
    rows.sort_by_key(|row| {
        let official = row["song"] == true || topic_song(row).is_some();
        (std::cmp::Reverse(fit(row)), !official)
    });
}

/// YouTube makes an "Artist - Topic" channel for official recordings, so its title
/// and channel are the exact song and artist.
pub fn topic_song(row: &serde_json::Value) -> Option<MuzikAdayi> {
    Some(MuzikAdayi {
        id: row["id"].as_str()?.to_string(),
        baslik: row["title"].as_str()?.to_string(),
        sanatci: row["channel"].as_str()?.strip_suffix(" - Topic")?.to_string(),
        sure: row["duration"].as_u64().unwrap_or(0) as u32,
        ..Default::default()
    })
}

pub fn video_id(id: &str) -> bool {
    id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn versions(settings: &Ayarlar, query: &str) -> Result<Vec<serde_json::Value>> {
    let (songs, videos) = std::thread::scope(|s| {
        let songs = s.spawn(|| music_search(query));
        let videos = direct_videos(query);
        (songs.join().unwrap_or_default(), videos)
    });
    // Album recordings first, because they come with full details.
    let mut direct: Vec<serde_json::Value> = songs.iter().take(10).map(|c| serde_json::json!({
        "id": c.id, "title": c.baslik, "channel": c.sanatci, "duration": c.sure,
        "album": c.album, "cover": c.kapak, "explicit": c.acik, "song": true,
    })).collect();
    for mut video in videos {
        if direct.iter().any(|row| row["id"] == video["id"]) {
            continue;
        }
        if let Some(song) = topic_song(&video) {
            video["channel"] = song.sanatci.into();
            video["song"] = true.into();
        }
        direct.push(video);
    }
    sort_by_fit(query, &mut direct);
    direct.truncate(14);
    if !direct.is_empty() {
        return Ok(direct);
    }
    let output = ytdlp_komutu(settings)
        .args(["--flat-playlist", "--dump-json", "--socket-timeout", "10", "--retries", "1"])
        .arg(format!("ytsearch8:{query}"))
        .output()?;
    let rows = String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| {
        let item: serde_json::Value = serde_json::from_str(line).ok()?;
        let id = item["id"].as_str()?;
        if !video_id(id) { return None; }
        Some(serde_json::json!({
            "id":id, "title":item["title"], "channel":item["channel"].as_str().or(item["uploader"].as_str()),
            "duration":item["duration"]
        }))
    }).collect::<Vec<_>>();
    if rows.is_empty() { bail!("No versions found. Check your internet connection."); }
    Ok(rows)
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
fn baslik_puani(baslik: &str, sira: usize) -> i32 {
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
    if b.contains("official audio") || b.contains("(audio)") {
        puan += 1;
    }
    puan
}

fn youtube_ara(ayarlar: &Ayarlar, sorgu: &str) -> Option<String> {
    let direct: Vec<(String, String)> = direct_videos(sorgu).iter().take(6)
        .filter_map(|r| Some((r["id"].as_str()?.to_string(), r["title"].as_str()?.to_string())))
        .collect();
    if !direct.is_empty() {
        return youtube_sec(&direct);
    }
    let cikti = run(ytdlp_komutu(ayarlar)
        .args(["--flat-playlist", "--print", "%(id)s|%(title)s"])
        .arg(format!("ytsearch6:{sorgu}")))
        .ok()?;
    let metin = String::from_utf8_lossy(&cikti.stdout);
    let adaylar: Vec<(String, String)> = metin
        .lines()
        .filter_map(|l| l.trim().split_once('|'))
        .map(|(id, b)| (id.to_string(), b.to_string()))
        .filter(|(id, _)| !id.is_empty())
        .collect();
    youtube_sec(&adaylar)
}

pub fn youtube_sec(adaylar: &[(String, String)]) -> Option<String> {
    adaylar
        .iter()
        .enumerate()
        .max_by_key(|(i, (_, b))| (baslik_puani(b, *i), -(*i as i32)))
        .map(|(_, (id, _))| id.clone())
}

/// A song found on YouTube Music.
#[derive(Debug, Clone, Default)]
pub struct MuzikAdayi {
    pub id: String,
    pub baslik: String,
    pub acik: bool,
    pub sanatci: String,
    pub album: String,
    pub kapak: Option<String>,
    /// Seconds, 0 when unknown
    pub sure: u32,
}

/// "3:20" -> 200
fn clock_seconds(text: &str) -> Option<u32> {
    text.contains(':').then_some(())?;
    text.split(':').try_fold(0u32, |sum, part| Some(sum * 60 + part.parse::<u32>().ok()?))
}

pub fn music_search(query: &str) -> Vec<MuzikAdayi> {
    let mut found = Vec::new();
    if let Some(v) = direct_search(Source::Songs, query) {
        muzik_adaylari(&v, &mut found);
    }
    found
}

/// Artist, album, duration and square cover of a YouTube Music search result.
fn music_details(r: &serde_json::Value, song: &mut MuzikAdayi) {
    let runs = r["flexColumns"][1]["musicResponsiveListItemFlexColumnRenderer"]["text"]["runs"]
        .as_array().cloned().unwrap_or_default();
    let mut parts: Vec<Vec<&serde_json::Value>> = vec![Vec::new()];
    for run in &runs {
        if run["text"].as_str().is_some_and(|t| t.trim() == "•") {
            parts.push(Vec::new());
        } else if let Some(part) = parts.last_mut() {
            part.push(run);
        }
    }
    // Names alternate with separators such as ", " and " & ".
    song.sanatci = parts[0].iter().step_by(2).filter_map(|run| run["text"].as_str()).collect::<Vec<_>>().join(", ");
    let kind = |run: &serde_json::Value| run["navigationEndpoint"]["browseEndpoint"]
        ["browseEndpointContextSupportedConfigs"]["browseEndpointContextMusicConfig"]["pageType"] == "MUSIC_PAGE_TYPE_ALBUM";
    song.album = runs.iter().find(|run| kind(run)).and_then(|run| run["text"].as_str()).unwrap_or("").to_string();
    song.sure = runs.iter().rev().find_map(|run| clock_seconds(run["text"].as_str()?)).unwrap_or(0);
    song.kapak = r["thumbnail"]["musicThumbnailRenderer"]["thumbnail"]["thumbnails"]
        .as_array().and_then(|a| a.last()).and_then(|t| t["url"].as_str())
        .filter(|url| url.contains(".googleusercontent.com/"))
        // The size is the last part of the address.
        .and_then(|url| url.rsplit_once("=w"))
        .map(|(image, _)| format!("{image}=w1000-h1000-l90-rj"));
}

static ARAMA_SAYACI: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// YouTube Music "sarkilar" aramasini yapar ve sansursuz surumu secer.
fn muzik_ara(ayarlar: &Ayarlar, sorgu: &str) -> Option<MuzikAdayi> {
    if let Some(v) = direct_search(Source::Songs, sorgu) {
        let mut adaylar = Vec::new();
        muzik_adaylari(&v, &mut adaylar);
        if !adaylar.is_empty() {
            return muzik_sec(&adaylar);
        }
    }
    let no = ARAMA_SAYACI.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let klasor = std::env::temp_dir().join(format!("vinyra-{}-{no}", std::process::id()));
    std::fs::create_dir_all(&klasor).ok()?;

    // yt-dlp ham arama yanitini klasore yazar; "E" isareti sadece orada var.
    let url = format!("https://music.youtube.com/search?q={}#songs", yuzde_kodla(sorgu));
    let _ = run(ytdlp_komutu(ayarlar)
        .current_dir(&klasor)
        .args(["--flat-playlist", "--playlist-end", "5", "--write-pages", "--print", "id"])
        .arg(&url));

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
                        let mut song = MuzikAdayi { id, baslik, acik, ..Default::default() };
                        music_details(r, &mut song);
                        cikti.push(song);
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

pub fn yuzde_kodla(s: &str) -> String {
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
    let cikti = run(komut(&ayarlar.yt_dlp)
        .args(["--no-playlist", "--no-warnings", "--encoding", "utf-8"])
        .args(["--print", "%(id)s|%(filename)s", "-o"])
        .arg(cikti_sablonu(ayarlar, gorev))
        .arg(hedef_coz(ayarlar, gorev))
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1"))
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

/// Puts a video back on the list of downloaded songs.
pub fn arsive_ekle(ayarlar: &Ayarlar, format: Format, id: &str) {
    let yol = arsiv_yolu(ayarlar, format);
    let mut icerik = std::fs::read_to_string(&yol).unwrap_or_default();
    if icerik.lines().any(|l| l.split_whitespace().nth(1) == Some(id)) {
        return;
    }
    if !icerik.is_empty() && !icerik.ends_with('\n') {
        icerik.push('\n');
    }
    icerik.push_str(&format!("youtube {id}\n"));
    let _ = std::fs::write(&yol, icerik);
}

fn arsiv_yolu(ayarlar: &Ayarlar, format: Format) -> PathBuf {
    // Formata gore ayri arsiv: ayni sarki hem mp3 hem flac indirilebilsin
    // Keep previously downloaded IDs when opening an older library.
    let legacy = ayarlar.output.join(format!(".arsiv-{}.txt", format.ext()));
    if legacy.is_file() { return legacy; }
    ayarlar.output.join(format!(".archive-{}.txt", format.ext()))
}

/// Listeden ad verilen gorevler icin dosyanin olmasi gereken yer.
pub fn beklenen_yol(ayarlar: &Ayarlar, gorev: &Gorev) -> Option<PathBuf> {
    gorev
        .dosya_adi
        .as_ref()
        .map(|ad| ayarlar.output.join(format!("{ad}.{}", gorev.format.ext())))
}

// ---------------------------------------------------------------- dogrulama

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dogrulama {
    pub art_id: Option<String>,
    /// tamam | uyari | hata
    #[serde(skip_deserializing)]
    pub durum: &'static str,
    pub sanatci: Option<String>,
    pub baslik: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub track: Option<String>,
    pub disc: Option<String>,
    pub year: Option<u32>,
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
        Err(_) => return hata("File not found"),
    };
    if boyut < 10_000 {
        return hata("File is empty or incomplete");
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
                sorunlar: vec!["FFprobe not found, could not check the file".into()],
                ..Default::default()
            }
        }
    };
    if !cikti.status.success() {
        return hata("File is damaged and cannot be opened");
    }
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&cikti.stdout) else {
        return hata("Could not read the file details");
    };

    let akislar = v["streams"].as_array().cloned().unwrap_or_default();
    let kapak_akisi = |s: &serde_json::Value| s["disposition"]["attached_pic"] == 1;
    let ses_var = akislar.iter().any(|s| s["codec_type"] == "audio");
    let kapak = akislar.iter().any(kapak_akisi) || etiket(&v, "METADATA_BLOCK_PICTURE").is_some();
    let sure = v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let mut d = Dogrulama {
        sanatci: etiket(&v, "artist"),
        baslik: etiket(&v, "title"),
        album: etiket(&v, "album"),
        album_artist: etiket(&v, "album_artist").or_else(|| etiket(&v, "albumartist")),
        track: etiket(&v, "track").or_else(|| etiket(&v, "tracknumber")),
        disc: etiket(&v, "disc").or_else(|| etiket(&v, "discnumber")),
        kapak,
        sure,
        ..Default::default()
    };

    let mut agir = Vec::new();
    if !ses_var {
        agir.push("No audio".to_string());
    }
    if sure < 5.0 {
        agir.push(format!("Too short ({sure:.0} s)"));
    }

    let mut hafif = Vec::new();
    if format != Format::Wav {
        if d.sanatci.is_none() {
            hafif.push("No artist tag".to_string());
        }
        if !d.kapak {
            hafif.push("No album cover".to_string());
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

/// yt-dlp'ye verilecek argumanlari hazirlar. `thumbnail`: YouTube gorselini kapak yap.
fn arguman_olustur(ayarlar: &Ayarlar, gorev: &Gorev, hedef: &str, thumbnail: bool) -> Vec<String> {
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

    if ayarlar.arsiv && !needed_again(ayarlar, gorev) {
        ekle(&[
            "--download-archive",
            &arsiv_yolu(ayarlar, gorev.format).to_string_lossy(),
        ]);
    }

    {
        // YouTube's own AAC stream can be saved as M4A without encoding it again.
        // Its Opus stream is the best one and is also saved as it is.
        // Songs without an audio-only stream use the sound of the video.
        let stream = match gorev.format {
            Format::M4a => "bestaudio[acodec^=mp4a][abr>=?100]/bestaudio/best",
            Format::Opus => "bestaudio[acodec=opus]/bestaudio/best",
            _ => "bestaudio/best",
        };
        ekle(&[
            "-f",
            stream,
            "-x",
            "--audio-format",
            fmt,
            "--audio-quality",
            &ayarlar.ses_kalite,
        ]);
        if thumbnail && gorev.format != Format::Wav {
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
        ("--parse-metadata", "%(meta_artist|)s:^(?P<meta_album_artist>[^,;]+)", ""),
        ("--parse-metadata", "%(album_artist|)s:^(?P<meta_album_artist>.+)$", ""),
        // Uzun video aciklamasi yerine kaynak link
        ("--parse-metadata", "%(webpage_url)s:%(meta_comment)s", ""),
        ("--parse-metadata", "%(webpage_url)s:%(meta_description)s", ""),
        // YouTube's category ("Music") is not a genre. Empty lets players find the real one.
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
    fn album_tags_keep_guest_artist_separate() {
        use lofty::prelude::{Accessor, ItemKey, TaggedFileExt};
        let path = std::env::temp_dir().join(format!("vinyra-tags-{}.mp3", std::process::id()));
        let mut frame = vec![0u8; 417];
        frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x00]);
        std::fs::write(&path, frame.repeat(40)).unwrap();
        let track = AlbumTrack {
            album: "Disc".into(), album_artist: "Band".into(),
            artist: "Band, Guest".into(), title: "Song".into(), track: 3, disc: 2,
            cover: None, duration: 0,
        };
        let (old, new) = (include_bytes!("../assets/icon-preview.png"), include_bytes!("../assets/vinyra-128.png"));
        track.write(&path, Some(old)).unwrap();
        track.write(&path, Some(new)).unwrap();
        // Without a usable catalog cover the embedded one stays.
        track.write(&path, None).unwrap();
        track.write(&path, Some(b"<html>")).unwrap();
        let file = lofty::read_from_path(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let tag = file.primary_tag().unwrap();
        assert_eq!(tag.get_string(&ItemKey::AlbumArtist), Some("Band"));
        assert_eq!(tag.artist().as_deref(), Some("Band, Guest"));
        assert_eq!(tag.album().as_deref(), Some("Disc"));
        assert_eq!(tag.track(), Some(3));
        assert_eq!(tag.disk(), Some(2));
        assert_eq!(tag.picture_count(), 1);
        assert_eq!(tag.pictures()[0].data(), new);
        assert_eq!(tag.pictures()[0].pic_type(), lofty::picture::PictureType::CoverFront);
    }

    #[test]
    fn wav_album_tracks_get_a_cover() {
        use lofty::prelude::{Accessor, TaggedFileExt};
        let path = std::env::temp_dir().join(format!("vinyra-tags-{}.wav", std::process::id()));
        let samples = vec![0u8; 88_200];
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + samples.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend([1, 0, 1, 0]);
        wav.extend(44_100u32.to_le_bytes());
        wav.extend(88_200u32.to_le_bytes());
        wav.extend([2, 0, 16, 0]);
        wav.extend(b"data");
        wav.extend((samples.len() as u32).to_le_bytes());
        wav.extend(samples);
        std::fs::write(&path, wav).unwrap();
        let track = AlbumTrack {
            album: "Disc".into(), album_artist: "Band".into(), artist: "Band".into(),
            title: "Song".into(), track: 1, disc: 1, cover: None, duration: 0,
        };
        track.write(&path, Some(include_bytes!("../assets/vinyra-128.png"))).unwrap();
        let file = lofty::read_from_path(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let tag = file.primary_tag().unwrap();
        assert_eq!(tag.album().as_deref(), Some("Disc"));
        assert_eq!(tag.picture_count(), 1);
    }

    #[test]
    fn covers_come_only_from_catalog_hosts() {
        assert!(catalog_cover_url("https://cdn-images.dzcdn.net/images/cover/a/1000x1000-000000-80-0-0.jpg"));
        assert!(catalog_cover_url("https://is1-ssl.mzstatic.com/image/thumb/a/1000x1000bb.jpg"));
        for bad in [
            "http://cdn-images.dzcdn.net/a.jpg",
            "https://dzcdn.net.example.org/a.jpg",
            "https://example.org/.dzcdn.net/a.jpg",
            "https://example.org?.dzcdn.net/a.jpg",
            "https://user@x.dzcdn.net/a.jpg",
            "file:///C:/a.jpg",
        ] {
            assert!(!catalog_cover_url(bad), "{bad}");
        }
    }

    #[test]
    fn spotify_albums_use_their_largest_cover() {
        let page = serde_json::json!({"visualIdentity": {"image": [
            {"url": "https://image-cdn-fa.spotifycdn.com/image/300", "maxHeight": 300},
            {"url": "https://image-cdn-fa.spotifycdn.com/image/640", "maxHeight": 640},
            {"url": "https://image-cdn-fa.spotifycdn.com/image/64", "maxHeight": 64},
        ]}});
        let cover = spotify_cover(&page).expect("cover");
        assert_eq!(cover, "https://image-cdn-fa.spotifycdn.com/image/640");
        assert!(catalog_cover_url(&cover));
        assert_eq!(spotify_cover(&serde_json::json!({})), None);
    }

    #[test]
    fn m4a_prefers_native_aac() {
        let settings = Ayarlar {
            yt_dlp: "yt-dlp".into(), ffmpeg: None, output: PathBuf::new(), ses_kalite: "0".into(),
            dry_run: false, arsiv: false, sansursuz: false, sources: Vec::new()
        };
        let selector = |line: &str| {
            let task = satiri_coz(line, Format::Mp3, Isim::Liste).unwrap();
            let args = arguman_olustur(&settings, &task, "x", true);
            assert!(args.iter().any(|a| a == "--embed-thumbnail"));
            let covered = arguman_olustur(&settings, &task, "x", false);
            assert!(!covered.iter().any(|a| a.contains("thumbnail")));
            args[args.iter().position(|a| a == "-f").unwrap() + 1].clone()
        };
        assert_eq!(selector("a b m4a"), "bestaudio[acodec^=mp4a][abr>=?100]/bestaudio/best");
        assert_eq!(selector("a b mp3"), "bestaudio/best");
    }

    #[test]
    fn reads_music_details() {
        let page = serde_json::json!({"x": [{"musicResponsiveListItemRenderer": {
            "playlistItemData": {"videoId": "BVR3k32x9h0"},
            "thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
                {"url": "https://yt3.googleusercontent.com/abc=w120-h120-l90-rj"}]}}},
            "flexColumns": [
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Song"}]}}},
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [
                    {"text": "A"}, {"text": " & "}, {"text": "B"}, {"text": " • "},
                    {"text": "Disc", "navigationEndpoint": {"browseEndpoint": {"browseEndpointContextSupportedConfigs":
                        {"browseEndpointContextMusicConfig": {"pageType": "MUSIC_PAGE_TYPE_ALBUM"}}}}},
                    {"text": " • "}, {"text": "3:20"}]}}},
            ],
        }}]});
        let mut found = Vec::new();
        muzik_adaylari(&page, &mut found);
        let song = &found[0];
        assert_eq!((song.sanatci.as_str(), song.album.as_str(), song.sure), ("A, B", "Disc", 200));
        assert_eq!(song.kapak.as_deref(), Some("https://yt3.googleusercontent.com/abc=w1000-h1000-l90-rj"));
    }

    #[test]
    fn reads_spotify_description() {
        let page = |text: &str| format!(r#"<meta property="og:description" content="{text}"/>"#);
        assert_eq!(sayfa_aciklamasi(&page("Rock &amp; roll&#x27;s best")).as_deref(), Some("Rock & roll's best"));
        assert_eq!(sayfa_aciklamasi(&page("man doesn&amp;#x27;t")).as_deref(), Some("man doesn't"));
        assert_eq!(sayfa_aciklamasi(&page("Playlist · Someone · 20 items")), None);
        assert_eq!(sayfa_aciklamasi("<html>"), None);
    }

    #[test]
    fn results_follow_the_searched_words() {
        let row = |title: &str, channel: &str| serde_json::json!({"id": title, "title": title, "channel": channel});
        let mut rows = vec![
            row("Gratitude (Live in London)", "Asake"),
            row("WinterTour 2020 [Happy Bandana - Life]", "CDj Records"),
            row("Happy Bandana - Just", "CDj Records"),
            row("Life (Original Mix)", "Happy Bandana - Topic"),
        ];
        let misspelled = rows.clone();
        sort_by_fit("happy bandana life song", &mut rows);
        let titles: Vec<_> = rows.iter().map(|r| r["title"].as_str().unwrap()).collect();
        assert_eq!(titles, ["Life (Original Mix)", "WinterTour 2020 [Happy Bandana - Life]", "Happy Bandana - Just"]);
        let mut same = misspelled.clone();
        sort_by_fit("hapi bandna lif", &mut same);
        assert_eq!(same, misspelled);
    }

    #[test]
    fn reads_direct_search_results() {
        let page = serde_json::json!({"contents": [{"videoRenderer": {
            "videoId": "IfMRGeBCpFU", "title": {"runs": [{"text": "Sorun "}, {"text": "Var"}]},
            "ownerText": {"runs": [{"text": "Sagopa Kajmer"}]}, "lengthText": {"simpleText": "1:03:58"},
        }}, {"videoRenderer": {"videoId": "bad"}}]});
        let mut rows = Vec::new();
        video_rows(&page, &mut rows);
        assert_eq!(rows, [serde_json::json!({
            "id": "IfMRGeBCpFU", "title": "Sorun Var", "channel": "Sagopa Kajmer", "duration": 3838,
        })]);
        assert_eq!(ascii_json(&serde_json::json!({"q": "ş😀"})), r#"{"q":"\u015f\ud83d\ude00"}"#);
    }

    #[test]
    fn files_are_named_after_the_song() {
        let output = std::env::temp_dir().join(format!("vinyra-names-{}", std::process::id()));
        std::fs::create_dir_all(&output).unwrap();
        let settings = Ayarlar {
            yt_dlp: String::new(), ffmpeg: None, output: output.clone(), ses_kalite: "0".into(),
            dry_run: false, arsiv: true, sansursuz: true, sources: Vec::new()
        };
        let song = |typed: &str| {
            let mut g = satiri_coz(typed, Format::Opus, Isim::Liste).unwrap();
            g.video = Some("vrw5Je0f5qs".into());
            g.info = Some(SongInfo { title: "Sorun Var".into(), artist: "Sagopa Kajmer".into(), ..Default::default() });
            g
        };
        let name = |mut g: Gorev, busy: bool| {
            name_after_song(&settings, &mut g, |_| busy);
            g.dosya_adi
        };
        let real = Some("Sagopa Kajmer - Sorun Var".to_string());
        assert_eq!(name(song("sorun var sagopa"), false), real);
        assert_eq!(name(song("https://youtu.be/vrw5Je0f5qs"), false), real);

        // Without details the title of the video is used.
        let mut plain = song("sorun var sagopa");
        plain.info = None;
        assert_eq!(name(plain.clone(), false), None);
        plain.baslik = Some("Sorun Var?".into());
        assert_eq!(name(plain, false).as_deref(), Some("Sorun Var"));

        // Names from playlists stay.
        let mut listed = song("sorun var sagopa");
        listed.dosya_adi = Some("My Name".into());
        assert_eq!(name(listed, false).as_deref(), Some("My Name"));

        // A different recording with the same name is not overwritten.
        let other = Some("Sagopa Kajmer - Sorun Var [vrw5Je0f5qs]".to_string());
        assert_eq!(name(song("sorun var sagopa"), true), other);
        let file = output.join("Sagopa Kajmer - Sorun Var.opus");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(name(song("sorun var sagopa"), false), other);
        // Also when it comes from an album or a playlist.
        let mut listed = song("sorun var sagopa");
        listed.dosya_adi = real.clone();
        assert_eq!(name(listed, false), other);
        arsive_ekle(&settings, Format::Opus, "vrw5Je0f5qs");
        assert_eq!(name(song("sorun var sagopa"), false), real);

        // The same song of another album gets a file of its own, also from the same video.
        let on_album = |album: &str| {
            let mut g = song("sorun var sagopa");
            g.dosya_adi = real.clone();
            g.album_track = Some(AlbumTrack {
                album: album.into(), album_artist: "Sagopa Kajmer".into(), title: "Sorun Var".into(),
                artist: "Sagopa Kajmer".into(), track: 1, disc: 1, cover: None, duration: 0,
            });
            g
        };
        let mut wav = b"RIFF\x2c\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x44\xac\0\0\x88\x58\x01\0\x02\0\x10\0data\x08\0\0\0".to_vec();
        wav.extend([0; 8]);
        let single = output.join("Sagopa Kajmer - Sorun Var.wav");
        std::fs::write(&single, wav).unwrap();
        on_album("Sorun Var").tags().unwrap().write(&single, None).unwrap();
        arsive_ekle(&settings, Format::Wav, "vrw5Je0f5qs");
        let as_wav = |album: &str| Gorev { format: Format::Wav, ..on_album(album) };
        assert_eq!(name(as_wav("Sorun Var"), false), real);
        let second = name(as_wav("Kalp Hastası"), false);
        assert_eq!(second.as_deref(), Some("Sagopa Kajmer - Sorun Var (Kalp Hastası)"));
        assert!(needed_again(&settings, &Gorev { dosya_adi: second, ..as_wav("Kalp Hastası") }));
        assert!(!needed_again(&settings, &as_wav("Sorun Var")));

        // A file from an older version is found under its old name.
        std::fs::rename(&file, output.join("Sorun Var Sagopa.opus")).unwrap();
        assert_eq!(name(song("sorun var sagopa"), false).as_deref(), Some("Sorun Var Sagopa"));
        std::fs::remove_dir_all(output).unwrap();
    }

    #[test]
    fn satir_bicimleri() {
        let g = satiri_coz("tarkan kuzu kuzu mp3", Format::Flac, Isim::Liste).unwrap();
        assert_eq!(g.arama, "tarkan kuzu kuzu");
        assert_eq!(g.format, Format::Mp3);
        assert_eq!(g.dosya_adi.as_deref(), Some("Tarkan Kuzu Kuzu"));

        let g = satiri_coz("Tarkan - Kuzu Kuzu.MP4", Format::Flac, Isim::Liste).unwrap();
        assert_eq!(g.arama, "Tarkan - Kuzu Kuzu");
        assert_eq!(g.format, Format::Flac);

        let g = satiri_coz("sezen aksu gidiyorum", Format::Flac, Isim::Liste).unwrap();
        assert_eq!(g.format, Format::Flac);
        assert_eq!(g.arama, "sezen aksu gidiyorum");

        let g = satiri_coz("ibrahim tatlıses ayağında kundura .mp3", Format::Flac, Isim::Liste).unwrap();
        assert_eq!(g.dosya_adi.as_deref(), Some("İbrahim Tatlıses Ayağında Kundura"));

        let g = satiri_coz("https://www.youtube.com/watch?v=abc mp4", Format::Mp3, Isim::Liste).unwrap();
        assert_eq!(g.arama, "https://www.youtube.com/watch?v=abc");
        assert_eq!(g.format, Format::Mp3);
        assert!(g.dosya_adi.is_none());

        assert!(satiri_coz("mp3", Format::Mp3, Isim::Liste).unwrap().arama == "mp3");
        assert_eq!(dosya_adi_yap("ac/dc: back to black?"), "Ac Dc Back To Black");
        assert_eq!(dosya_adi_yap("MFÖ ele güne karşı"), "MFÖ Ele Güne Karşı");
    }

    #[test]
    fn sansursuz_secim() {
        let a = |id: &str, b: &str, acik: bool| MuzikAdayi { id: id.into(), baslik: b.into(), acik, ..Default::default() };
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
        assert_eq!(youtube_sec(&l).as_deref(), Some("asil"));
        let l = [y("1", "Eminem - Without Me (Official Music Video)"), y("2", "Eminem - Without Me (Dirty Version)")];
        assert_eq!(youtube_sec(&l).as_deref(), Some("2"));
        // "Clean Bandit" sanatci adi elenmemeli
        let l = [y("cb", "Clean Bandit - Rather Be"), y("lyr", "Clean Bandit - Rather Be (Lyrics)")];
        assert_eq!(youtube_sec(&l).as_deref(), Some("cb"));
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
        assert_eq!(kalite_coz("0").unwrap(), "0");
        assert_eq!(kalite_coz("192k").unwrap(), "192K");
        assert!(kalite_coz("720p").is_err());
        assert!(kalite_coz("abc").is_err());
    }
}
