//! Otomatik guncelleme: program her acilista GitHub'daki son surumu sorar.
//! Daha yeni bir surum varsa kurulum dosyasini indirir, dogrular ve
//! (suren bir indirme yoksa) sessizce kurar; kurulum bitince Vinyra yeniden acilir.

use crate::indirici::komut;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Surumlerin yayinlandigi GitHub deposu
pub const DEPO: &str = "mondieuu/vinyra";
/// Her surumde yuklenen kurulum dosyasinin adi
pub const KURULUM_ADI: &str = "Vinyra-Kurulum.exe";
pub const SURUM: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default, Serialize)]
pub struct Guncelleme {
    /// "bakiliyor" | "guncel" | "indiriliyor" | "bekliyor" | "kuruluyor" | "hata" | "kapali"
    pub durum: String,
    pub yeni_surum: Option<String>,
    pub mesaj: Option<String>,
}

pub type Paylasilan = Arc<Mutex<Guncelleme>>;

/// Program kurulumla mi geldi? (Gelistirme sirasinda calistirilan exe kendini guncellemesin.)
pub fn kurulu_mu() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|k| k.join("unins000.exe").is_file()))
        .unwrap_or(false)
}

/// Arka planda kontrol eder. `mesgul` true dondugu surece kurulumu bekletir
/// (suren sarki indirmesi yarida kalmasin diye).
pub fn baslat(durum: Paylasilan, mesgul: impl Fn() -> bool + Send + 'static) {
    if !kurulu_mu() {
        ayarla(&durum, "kapali", None, None);
        return;
    }
    thread::spawn(move || {
        ayarla(&durum, "bakiliyor", None, None);
        let surum = match son_surum() {
            Ok(Some(s)) => s,
            Ok(None) => return ayarla(&durum, "guncel", None, None),
            Err(e) => return ayarla(&durum, "hata", None, Some(e)),
        };
        let yeni = Some(surum.surum.clone());
        ayarla(&durum, "indiriliyor", yeni.clone(), None);
        let dosya = match indir(&surum) {
            Ok(d) => d,
            Err(e) => return ayarla(&durum, "hata", yeni, Some(e)),
        };
        if mesgul() {
            ayarla(&durum, "bekliyor", yeni.clone(), None);
            while mesgul() {
                thread::sleep(Duration::from_secs(2));
            }
        }
        ayarla(&durum, "kuruluyor", yeni.clone(), None);
        // Arayuz "yeniden aciliyor" yazisini gosterebilsin
        thread::sleep(Duration::from_millis(1800));
        let baslatildi = komut(&dosya)
            .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/GUNCELLEME=1"])
            .stdin(Stdio::null())
            .spawn();
        match baslatildi {
            Ok(_) => std::process::exit(0),
            Err(e) => ayarla(&durum, "hata", yeni, Some(format!("Kurulum başlatılamadı: {e}"))),
        }
    });
}

fn ayarla(d: &Paylasilan, durum: &str, yeni: Option<String>, mesaj: Option<String>) {
    *d.lock().unwrap() = Guncelleme { durum: durum.into(), yeni_surum: yeni, mesaj };
}

struct Surum {
    surum: String,
    adres: String,
    boyut: u64,
    /// GitHub'in verdigi SHA-256 (varsa)
    ozet: Option<String>,
}

/// GitHub'daki son surum bizimkinden yeniyse bilgilerini dondurur.
fn son_surum() -> Result<Option<Surum>, String> {
    let url = format!("https://api.github.com/repos/{DEPO}/releases/latest");
    let cikti = komut("curl.exe")
        .args(["-sSL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-A", "Vinyra-guncelleme"])
        .arg(&url)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Güncelleme denetlenemedi: {e}"))?;
    if !cikti.status.success() {
        return Err("Güncelleme denetlenemedi (internet bağlantısı yok olabilir).".into());
    }
    let v: serde_json::Value =
        serde_json::from_slice(&cikti.stdout).map_err(|_| "GitHub'dan anlaşılmayan yanıt geldi.".to_string())?;
    let Some(etiket) = v["tag_name"].as_str() else {
        // Henuz hic surum yayinlanmamis
        return Ok(None);
    };
    let surum = etiket.trim_start_matches(['v', 'V']).to_string();
    if !daha_yeni(&surum, SURUM) {
        return Ok(None);
    }
    let varlik = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str() == Some(KURULUM_ADI)))
        .ok_or_else(|| format!("{surum} sürümünde kurulum dosyası bulunamadı."))?;
    Ok(Some(Surum {
        surum,
        adres: varlik["browser_download_url"].as_str().unwrap_or_default().to_string(),
        boyut: varlik["size"].as_u64().unwrap_or(0),
        ozet: varlik["digest"]
            .as_str()
            .and_then(|d| d.strip_prefix("sha256:"))
            .map(|d| d.to_ascii_lowercase()),
    }))
}

/// "1.10.0" > "1.9.3" gibi surum karsilastirmasi
pub fn daha_yeni(aday: &str, mevcut: &str) -> bool {
    let parcala = |s: &str| -> Vec<u64> {
        s.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
    };
    parcala(aday) > parcala(mevcut)
}

fn indir(s: &Surum) -> Result<PathBuf, String> {
    if !s.adres.starts_with(&format!("https://github.com/{DEPO}/releases/download/")) {
        return Err("Beklenmeyen indirme adresi, güncelleme atlandı.".into());
    }
    let klasor = std::env::temp_dir().join("Vinyra-guncelleme");
    let _ = std::fs::remove_dir_all(&klasor);
    std::fs::create_dir_all(&klasor).map_err(|e| format!("Geçici klasör oluşturulamadı: {e}"))?;
    let dosya = klasor.join(format!("Vinyra-Kurulum-{}.exe", s.surum));
    let durum = komut("curl.exe")
        .args(["-sSL", "--fail", "--max-time", "1800", "-A", "Vinyra-guncelleme", "-o"])
        .arg(&dosya)
        .arg(&s.adres)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("Güncelleme indirilemedi: {e}"))?;
    if !durum.success() {
        return Err("Güncelleme indirilemedi.".into());
    }
    let boyut = std::fs::metadata(&dosya).map(|m| m.len()).unwrap_or(0);
    if s.boyut > 0 && boyut != s.boyut {
        return Err("İndirilen güncelleme eksik, sonraki açılışta tekrar denenecek.".into());
    }
    if let Some(beklenen) = &s.ozet {
        if sha256(&dosya).as_deref() != Some(beklenen.as_str()) {
            let _ = std::fs::remove_file(&dosya);
            return Err("İndirilen güncelleme doğrulanamadı, kurulmadı.".into());
        }
    }
    Ok(dosya)
}

/// Windows'un certutil araciyla SHA-256
fn sha256(dosya: &Path) -> Option<String> {
    let c = komut("certutil.exe").arg("-hashfile").arg(dosya).arg("SHA256").stdin(Stdio::null()).output().ok()?;
    let metin = String::from_utf8_lossy(&c.stdout);
    metin
        .lines()
        .map(|l| l.replace(' ', "").to_ascii_lowercase())
        .find(|l| l.len() == 64 && l.chars().all(|c| c.is_ascii_hexdigit()))
}

#[cfg(test)]
mod testler {
    use super::daha_yeni;

    #[test]
    fn surum_karsilastirma() {
        assert!(daha_yeni("1.2.1", "1.2.0"));
        assert!(daha_yeni("1.10.0", "1.9.9"));
        assert!(daha_yeni("2.0", "1.9.9"));
        assert!(!daha_yeni("1.2.0", "1.2.0"));
        assert!(!daha_yeni("1.1.9", "1.2.0"));
    }
}
