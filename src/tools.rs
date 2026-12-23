//! Downloads yt-dlp and FFmpeg, which Vinyra does not contain, into the "tools" folder
//! of the music folder, and keeps them up to date.

use crate::downloader::komut;
use crate::updater::sha256;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

const YTDLP: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";
/// Names the current version and has the checksums. Its downloads are often very slow, so
/// the same files are taken from its GitHub releases first.
const FFMPEG: &str = "https://www.gyan.dev/ffmpeg/builds";
const FFMPEG_FAST: &str = "https://github.com/GyanD/codexffmpeg/releases/download";
const VERSION_FILE: &str = "ffmpeg-version.txt";

/// Where Vinyra keeps its own files, such as the library and covers.
pub fn data_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Vinyra"))
}

/// Remembers where the tools are, so they still work after the music folder changes.
fn place_file() -> Option<PathBuf> {
    Some(data_dir()?.join("tools-folder.txt"))
}

/// Folders with Vinyra's own tools: the chosen one, then the one used by older versions.
pub fn dirs() -> Vec<PathBuf> {
    let chosen = place_file()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .map(|text| PathBuf::from(text.trim()))
        .filter(|dir| dir.is_absolute());
    chosen.into_iter().chain(data_dir().map(|dir| dir.join("tools"))).collect()
}

/// New tools go into the "tools" folder of this music folder.
pub fn choose_dir(music: &Path) -> Result<(), String> {
    let dir = music.join("tools");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the tools folder: {e}"))?;
    let file = place_file().ok_or("App folder not found.")?;
    file.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|_| std::fs::write(file, dir.to_string_lossy().as_bytes()))
        .map_err(|e| format!("Could not save the tools folder: {e}"))
}

fn tools_dir() -> Result<PathBuf, String> {
    let dir = dirs().into_iter().next().ok_or("App folder not found.")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the tools folder: {e}"))?;
    Ok(dir)
}

/// What setup is doing, and how much of it is done, from 0 to 1.
pub type Report<'a> = &'a (dyn Fn(String, f32) + Sync);

/// Size of a file on the web, or 0 when the server does not say.
fn web_size(url: &str) -> u64 {
    let Ok(out) = curl().args(["--max-time", "20", "-I"]).arg(url).output() else { return 0 };
    // Every redirect has its own headers. The last ones are about the file.
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .filter_map(|(_, value)| value.trim().parse().ok())
        .last()
        .unwrap_or(0)
}

fn curl() -> std::process::Command {
    let mut cmd = komut("curl.exe");
    cmd.args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15"])
        .stdin(Stdio::null());
    cmd
}

fn fetch_text(url: &str) -> Option<String> {
    let out = curl().args(["--max-time", "20"]).arg(url).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Finds the checksum in a SHA256SUMS list, or in a file that holds only the checksum.
fn checksum(text: &str, name: &str) -> Option<String> {
    text.lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            let hash = parts.next()?;
            parts.next().map_or(true, |file| file.trim_start_matches('*') == name).then_some(hash)
        })
        .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
}

/// Downloads a file, reporting its size as it grows, and checks its SHA-256.
fn download(url: &str, sums: &str, name: &str, target: &Path, label: &str, report: Report) -> Result<(), String> {
    report(format!("Downloading {label}…"), 0.0);
    let total = web_size(url);
    let expected = fetch_text(sums)
        .and_then(|text| checksum(&text, name))
        .ok_or_else(|| format!("Could not download {label}. Check your internet connection."))?;
    let mut child = curl()
        // Gives up on a source that almost stands still.
        .args(["--max-time", "3600", "--retry", "2", "--speed-limit", "20000", "--speed-time", "20", "-o"])
        .arg(target)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not download {label}: {e}"))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(400)),
            Err(e) => return Err(format!("Could not download {label}: {e}")),
        }
        let size = std::fs::metadata(target).map_or(0, |m| m.len());
        if size >= 1_000_000 {
            let of = if total > 0 { format!(" of {}", total / 1_000_000) } else { String::new() };
            let part = if total > 0 { (size as f32 / total as f32).min(1.0) } else { 0.0 };
            report(format!("Downloading {label}… {}{of} MB", size / 1_000_000), part);
        }
    };
    if !status.success() {
        return Err(format!("Could not download {label}. Check your internet connection."));
    }
    if sha256(target).as_deref() != Some(expected.as_str()) {
        return Err(format!("{label} could not be verified and was not installed. Try again."));
    }
    Ok(())
}

/// Moves a new tool into place. Windows lets a running program be renamed, not overwritten.
fn place(new: &Path, target: &Path) -> Result<(), String> {
    let old = target.with_extension("old");
    let _ = std::fs::remove_file(&old);
    let replaced = target.is_file();
    if replaced {
        std::fs::rename(target, &old).map_err(|e| format!("Could not update the tool: {e}"))?;
    }
    if let Err(e) = std::fs::rename(new, target) {
        if replaced {
            let _ = std::fs::rename(&old, target);
        }
        return Err(format!("Could not install the tool: {e}"));
    }
    let _ = std::fs::remove_file(&old);
    Ok(())
}

fn install_ytdlp(report: Report) -> Result<(), String> {
    let dir = tools_dir()?;
    let temp = dir.join("yt-dlp.download");
    let result = download(
        &format!("{YTDLP}/yt-dlp.exe"),
        &format!("{YTDLP}/SHA2-256SUMS"),
        "yt-dlp.exe", &temp, "yt-dlp", report,
    )
    .and_then(|_| place(&temp, &dir.join("yt-dlp.exe")));
    let _ = std::fs::remove_file(temp);
    result
}

/// `swap` runs the final file replacement, so an update can wait for downloads to finish.
fn install_ffmpeg(
    dir: &Path,
    version: &str,
    report: Report,
    swap: &dyn Fn(&dyn Fn() -> Result<(), String>) -> Result<(), String>,
) -> Result<(), String> {
    let temp = dir.join("ffmpeg-download");
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(&temp).map_err(|e| format!("Could not create a temporary folder: {e}"))?;
    let result = (|| {
        // Windows ships bsdtar, which reads ZIP files. On Windows 11 it also reads 7z files,
        // which are three times smaller.
        let tar = std::env::var_os("SystemRoot")
            .map(|root| PathBuf::from(root).join("System32").join("tar.exe"))
            .ok_or("Windows folder not found.")?;
        let small = komut(&tar)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("liblzma"));
        let (ffmpeg, ffprobe) = (temp.join("ffmpeg.exe"), temp.join("ffprobe.exe"));
        let mut last = "Could not download FFmpeg. Check your internet connection.".to_string();
        for (url, sums, name) in ffmpeg_sources(version, small) {
            let archive = temp.join(&name);
            if let Err(e) = download(&url, &sums, &name, &archive, "FFmpeg", report) {
                last = e;
                continue;
            }
            report("Unpacking FFmpeg…".into(), 1.0);
            let unpacked = komut(&tar)
                .arg("-xf")
                .arg(&archive)
                .arg("-C")
                .arg(&temp)
                .args(["--strip-components", "2", "*/bin/ffmpeg.exe", "*/bin/ffprobe.exe"])
                .stdin(Stdio::null())
                .status()
                .is_ok_and(|status| status.success());
            if unpacked && ffmpeg.is_file() && ffprobe.is_file() {
                break;
            }
            last = "Could not unpack FFmpeg.".into();
        }
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            return Err(last);
        }
        swap(&|| {
            // FFmpeg goes last: finding it means FFprobe is already there.
            place(&ffprobe, &dir.join("ffprobe.exe"))?;
            place(&ffmpeg, &dir.join("ffmpeg.exe"))?;
            let _ = std::fs::write(dir.join(VERSION_FILE), version);
            Ok(())
        })
    })();
    let _ = std::fs::remove_dir_all(temp);
    result
}

/// Address, checksum address and file name of every place to try, the fastest first.
fn ffmpeg_sources(version: &str, small: bool) -> Vec<(String, String, String)> {
    let mut sources = vec![];
    if !version.is_empty() {
        for kind in if small { &["7z", "zip"][..] } else { &["zip"][..] } {
            let name = format!("ffmpeg-{version}-essentials_build.{kind}");
            let sums = format!("{FFMPEG}/packages/{name}.sha256");
            sources.push((format!("{FFMPEG_FAST}/{version}/{name}"), sums, name));
        }
    }
    let name = "ffmpeg-release-essentials.zip".to_string();
    sources.push((format!("{FFMPEG}/{name}"), format!("{FFMPEG}/{name}.sha256"), name));
    sources
}

fn latest_ffmpeg() -> Option<String> {
    fetch_text(&format!("{FFMPEG}/release-version"))
        .filter(|v| !v.is_empty() && v.len() < 20 && v.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
}

/// Downloads whichever tools are missing, both at the same time.
pub fn install_missing(ytdlp: bool, ffmpeg: bool, report: Report) -> Result<(), String> {
    // Half of the whole for each of two tools. The last bit is for unpacking.
    let parts = std::sync::Mutex::new([if ytdlp { 0.0 } else { 1.0 }, if ffmpeg { 0.0 } else { 1.0 }]);
    let weight = if ytdlp && ffmpeg { [0.4, 0.6] } else if ytdlp { [1.0, 0.0] } else { [0.0, 1.0] };
    let follow = |tool: usize, part: f32| {
        let mut parts = parts.lock().unwrap();
        parts[tool] = part;
        let done = 0.97 * (parts[0] * weight[0] + parts[1] * weight[1]);
        report(format!("Getting the download tools… {}%", (done * 100.0) as u32), done);
    };
    std::thread::scope(|scope| {
        let first = scope.spawn(|| if ytdlp { install_ytdlp(&|_, part| follow(0, part)) } else { Ok(()) });
        let second = if ffmpeg {
            tools_dir().and_then(|dir| {
                let version = latest_ffmpeg().unwrap_or_default();
                install_ffmpeg(&dir, &version, &|_, part| follow(1, part), &|replace| replace())
            })
        } else {
            Ok(())
        };
        first.join().unwrap_or_else(|_| Err("Could not install yt-dlp.".into())).and(second)
    })
}

/// Replaces Vinyra's own FFmpeg copy when a newer release is out.
pub fn update_ffmpeg(swap: &dyn Fn(&dyn Fn() -> Result<(), String>) -> Result<(), String>) {
    let Some(dir) = dirs().into_iter().find(|d| d.join("ffmpeg.exe").is_file()) else { return };
    let current = std::fs::read_to_string(dir.join(VERSION_FILE)).unwrap_or_default();
    let Some(latest) = latest_ffmpeg().filter(|v| v != current.trim()) else { return };
    if let Err(e) = install_ffmpeg(&dir, &latest, &|_, _| {}, swap) {
        eprintln!("Could not update FFmpeg: {e}");
    }
}

#[test]
fn ffmpeg_comes_from_the_fastest_source_first() {
    let files = |version, small| ffmpeg_sources(version, small).into_iter().map(|s| s.0).collect::<Vec<_>>();
    let small = files("9.1", true);
    assert_eq!(small[0], format!("{FFMPEG_FAST}/9.1/ffmpeg-9.1-essentials_build.7z"));
    assert_eq!(small.len(), 3);
    assert!(files("9.1", false).iter().all(|url| url.ends_with(".zip")));
    assert_eq!(files("", true), [format!("{FFMPEG}/ffmpeg-release-essentials.zip")]);
}

#[test]
fn reads_checksums() {
    let hash = "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6";
    let sums = format!("{}  yt-dlp\n{hash}  yt-dlp.exe\n", "0".repeat(64));
    assert_eq!(checksum(&sums, "yt-dlp.exe").as_deref(), Some(hash));
    assert_eq!(checksum(hash, "any.zip").as_deref(), Some(hash));
    assert_eq!(checksum("<html>", "yt-dlp.exe"), None);
}
