//! Asks GitHub for a newer Vinyra each time the app opens. The app is a single portable
//! file, so it only says that there is one. The user downloads it from the release page.

use crate::downloader::komut;
use serde::Serialize;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::thread;

pub const PAGE: &str = "https://github.com/mondieuu/vinyra/releases/latest";
const LATEST: &str = "https://api.github.com/repos/mondieuu/vinyra/releases/latest";
pub const SURUM: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default, Serialize)]
pub struct Guncelleme {
    /// "" while asking, then "guncel" or "yeni"
    pub durum: &'static str,
    pub yeni_surum: Option<String>,
}

pub type Paylasilan = Arc<Mutex<Guncelleme>>;

pub fn baslat(durum: Paylasilan) {
    thread::spawn(move || {
        let yeni_surum = son_surum().filter(|s| daha_yeni(s, SURUM));
        let answer = if yeni_surum.is_some() { "yeni" } else { "guncel" };
        *durum.lock().unwrap() = Guncelleme { durum: answer, yeni_surum };
    });
}

/// Version of the last release, or None without an answer.
fn son_surum() -> Option<String> {
    let cikti = komut("curl.exe")
        .args(["-fsSL", "--proto", "=https", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-A", "Vinyra"])
        .arg(LATEST)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let v: serde_json::Value = serde_json::from_slice(&cikti.stdout).ok()?;
    Some(v["tag_name"].as_str()?.trim_start_matches(['v', 'V']).to_string())
}

/// "1.10.0" > "1.9.3" gibi surum karsilastirmasi
pub fn daha_yeni(aday: &str, mevcut: &str) -> bool {
    let parcala = |s: &str| -> Vec<u64> {
        s.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
    };
    parcala(aday) > parcala(mevcut)
}

/// Windows'un certutil araciyla SHA-256
pub fn sha256(dosya: &Path) -> Option<String> {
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
