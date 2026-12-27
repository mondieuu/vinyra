//! Asks GitHub for a newer Vinyra each time the app opens. When the user agrees, it is
//! downloaded beside the running one, checked, put in its place and started.

use crate::downloader::komut;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::thread;

pub const PAGE: &str = "https://github.com/mondieuu/vinyra/releases/latest";
const LATEST: &str = "https://api.github.com/repos/mondieuu/vinyra/releases/latest";
/// Only files from here are ever installed.
const FILES: &str = "https://github.com/mondieuu/vinyra/releases/download/";
pub const SURUM: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default, Serialize)]
pub struct Guncelleme {
    /// "" while asking, then "guncel" or "yeni", and for an update "iniyor", "hazir" or "hata"
    pub durum: &'static str,
    pub yeni_surum: Option<String>,
    /// From 0 to 1 while it downloads
    pub oran: f32,
    pub mesaj: String,
    #[serde(skip)]
    file: Option<File>,
}

/// The new Vinyra.exe on GitHub and its SHA-256.
#[derive(Clone)]
struct File {
    url: String,
    hash: String,
}

pub type Paylasilan = Arc<Mutex<Guncelleme>>;

pub fn baslat(durum: Paylasilan) {
    thread::spawn(move || {
        let found = son_surum().filter(|(version, _)| daha_yeni(version, SURUM));
        let answer = if found.is_some() { "yeni" } else { "guncel" };
        let (yeni_surum, file) = found.map_or((None, None), |(version, file)| (Some(version), file));
        *durum.lock().unwrap() = Guncelleme { durum: answer, yeni_surum, file, ..Default::default() };
    });
}

/// Version of the last release and its file, or None without an answer.
fn son_surum() -> Option<(String, Option<File>)> {
    let cikti = komut("curl.exe")
        .args(["-fsSL", "--proto", "=https", "--max-time", "20", "-H", "Accept: application/vnd.github+json", "-A", "Vinyra"])
        .arg(LATEST)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    read_release(&serde_json::from_slice(&cikti.stdout).ok()?)
}

fn read_release(v: &serde_json::Value) -> Option<(String, Option<File>)> {
    let version = v["tag_name"].as_str()?.trim_start_matches(['v', 'V']).to_string();
    let file = v["assets"].as_array().into_iter().flatten().find(|a| a["name"] == "Vinyra.exe").and_then(|a| {
        let url = a["browser_download_url"].as_str().filter(|url| url.starts_with(FILES))?;
        let hash = a["digest"].as_str()?.strip_prefix("sha256:")?.to_ascii_lowercase();
        let valid = hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit());
        valid.then(|| File { url: url.to_string(), hash })
    });
    Some((version, file))
}

fn own_file() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("Vinyra could not find its own file: {e}"))
}

/// Downloads the new version and puts it in the place of this one. The running program keeps
/// working from its renamed file until it is started again.
pub fn install(state: Paylasilan) {
    let file = {
        let mut state = state.lock().unwrap();
        if !matches!(state.durum, "yeni" | "hata") {
            return;
        }
        let Some(file) = state.file.clone() else {
            state.durum = "hata";
            state.mesaj = "This version cannot be installed from here. Get it from the release page.".into();
            return;
        };
        state.durum = "iniyor";
        state.oran = 0.0;
        state.mesaj = "Downloading the new version…".into();
        file
    };
    thread::spawn(move || {
        let report = |message: String, part: f32| {
            let mut state = state.lock().unwrap();
            state.mesaj = message;
            state.oran = part;
        };
        let done = own_file().and_then(|own| {
            let new = own.with_extension("download");
            let done = crate::tools::fetch_file(&file.url, &file.hash, &new, "the new version", &report)
                .and_then(|_| crate::tools::place(&new, &own).map_err(|_| {
                    "Vinyra could not be replaced. Its folder may not allow changes.".to_string()
                }));
            let _ = std::fs::remove_file(&new);
            done
        });
        let mut state = state.lock().unwrap();
        (state.durum, state.mesaj) = match done {
            Ok(()) => ("hazir", String::new()),
            Err(e) => ("hata", e),
        };
    });
}

/// Starts the file that is now in this one's place. It waits until this program has closed.
pub fn start_new() -> Result<(), String> {
    std::process::Command::new(own_file()?)
        .args(["--after", &std::process::id().to_string()])
        .spawn()
        .map(drop)
        .map_err(|e| format!("The new version could not be started: {e}"))
}

/// Removes the file of the version before, which can be in use for a moment longer.
pub fn tidy() {
    let Ok(own) = own_file() else { return };
    let old = own.with_extension("old");
    if own.extension().is_none() || !old.is_file() {
        return;
    }
    thread::spawn(move || {
        for _ in 0..10 {
            if std::fs::remove_file(&old).is_ok() {
                return;
            }
            thread::sleep(std::time::Duration::from_secs(2));
        }
    });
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
    use super::*;

    #[test]
    fn reads_the_file_of_a_release() {
        let release = |url: &str, digest: &str| read_release(&serde_json::json!({
            "tag_name": "v9.1.0",
            "assets": [{"name": "Vinyra.exe", "browser_download_url": url, "digest": digest}],
        })).unwrap();
        let good = format!("{FILES}v9.1.0/Vinyra.exe");
        let hash = format!("sha256:{}", "a".repeat(64));
        let (version, file) = release(&good, &hash);
        assert_eq!(version, "9.1.0");
        assert_eq!(file.unwrap().url, good);
        assert!(release("https://example.com/Vinyra.exe", &hash).1.is_none());
        assert!(release(&good, "sha256:abc").1.is_none());
    }

    #[test]
    fn surum_karsilastirma() {
        assert!(daha_yeni("1.2.1", "1.2.0"));
        assert!(daha_yeni("1.10.0", "1.9.9"));
        assert!(daha_yeni("2.0", "1.9.9"));
        assert!(!daha_yeni("1.2.0", "1.2.0"));
        assert!(!daha_yeni("1.1.9", "1.2.0"));
    }
}
