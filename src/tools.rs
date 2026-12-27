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

/// Set once the data is where it belongs, because the window keeps files open in it.
static DATA: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Where Vinyra keeps its own files, such as the library and covers: in the tools folder.
pub fn data_dir() -> Option<PathBuf> {
    Some(DATA.get().cloned().unwrap_or_else(|| home().join("data")))
}

/// Folder in AppData that versions up to 1.3.3 used.
fn old_data() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Vinyra"))
}

/// The tools folder. The registry has its place, so the exe can be anywhere. For tries
/// that must not touch the real library, VINYRA_TOOLS names another one.
fn home() -> PathBuf {
    let old = || std::fs::read_to_string(old_data()?.join("tools-folder.txt")).ok();
    std::env::var("VINYRA_TOOLS").ok()
        .or_else(|| remembered("Tools"))
        .or_else(old)
        .map(|text| PathBuf::from(text.trim()))
        .filter(|dir| dir.is_absolute())
        .unwrap_or_else(|| PathBuf::from(crate::server::varsayilan_klasor()).join("tools"))
}

#[cfg(windows)]
fn remembered(name: &str) -> Option<String> {
    use windows::core::{w, HSTRING};
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let mut text = vec![0u16; 4096];
    let mut size = (text.len() * 2) as u32;
    let found = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Vinyra"), &HSTRING::from(name), RRF_RT_REG_SZ, None,
            Some(text.as_mut_ptr().cast()), Some(&mut size))
    };
    found.ok().ok()?;
    text.truncate((size as usize / 2).saturating_sub(1));
    String::from_utf16(&text).ok().filter(|text| !text.is_empty())
}

#[cfg(windows)]
fn remember(name: &str, dir: &Path) -> Result<(), String> {
    use windows::core::{w, HSTRING};
    use windows::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
    if std::env::var_os("VINYRA_TOOLS").is_some() {
        return Ok(());
    }
    let text: Vec<u16> = dir.to_string_lossy().encode_utf16().chain([0]).collect();
    unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, w!("Software\\Vinyra"), &HSTRING::from(name), REG_SZ.0,
            Some(text.as_ptr().cast()), (text.len() * 2) as u32)
    }
    .ok()
    .map_err(|e| format!("Could not save the tools folder: {e}"))
}

#[cfg(not(windows))]
fn remembered(_name: &str) -> Option<String> { None }
#[cfg(not(windows))]
fn remember(_name: &str, _dir: &Path) -> Result<(), String> { Ok(()) }

/// Puts the data into the tools folder. Called at every start, before anything is read.
pub fn prepare() {
    let tools = home();
    let own = std::env::var_os("VINYRA_TOOLS").is_none();
    let before = remembered("Data").map(PathBuf::from).into_iter().chain(old_data()).filter(|_| own);
    let used = settle(&tools, before);
    if used.starts_with(&tools) {
        let _ = remember("Tools", &tools).and_then(|_| remember("Data", &used));
    }
    let _ = DATA.set(used);
    std::thread::spawn(remove_unpacked);
}

/// Moves the data from the first folder of `before` that is there: the tools folder used
/// before another one was chosen, or AppData. Answers where the data is now.
fn settle(tools: &Path, before: impl Iterator<Item = PathBuf>) -> PathBuf {
    let data = tools.join("data");
    let from = before.into_iter().find(|dir| *dir != data && dir.is_dir());
    let used = match from {
        // Data that is already there is never written over.
        Some(from) if !data.join("library.json").is_file() => match move_data(&from, &data) {
            Ok(()) => {
                // The tools folder used before goes too, when nothing else is in it.
                if let Some(old) = from.parent().filter(|dir| dir.ends_with("tools")) {
                    let _ = std::fs::remove_dir(old);
                }
                data
            }
            Err(e) => {
                eprintln!("Could not move the library: {e}");
                from
            }
        },
        _ => data,
    };
    let _ = std::fs::create_dir_all(&used);
    used
}

/// Everything is copied before anything is removed, so nothing is lost halfway. The
/// browser's own files stay behind when they are in use, because they are made again.
fn move_data(from: &Path, to: &Path) -> std::io::Result<()> {
    fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                if entry.file_name() != "WebView2" {
                    copy(&entry.path(), &target)?;
                }
            } else {
                std::fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // An empty folder may be there from an earlier start.
    let _ = std::fs::remove_dir(to);
    // After a restart the browser of the closed Vinyra needs a moment to let go of its files.
    let patient = |work: &dyn Fn() -> std::io::Result<()>| {
        const OTHER_DRIVE: i32 = 17;
        for _ in 0..15 {
            match work() {
                Ok(()) => return true,
                Err(e) if e.raw_os_error() == Some(OTHER_DRIVE) => return false,
                Err(_) => std::thread::sleep(Duration::from_millis(200)),
            }
        }
        false
    };
    if !to.exists() && patient(&|| std::fs::rename(from, to)) {
        return Ok(());
    }
    copy(from, to)?;
    patient(&|| std::fs::remove_dir_all(from));
    Ok(())
}

/// Versions up to 1.3.3 unpacked themselves into AppData, once for every build.
fn remove_unpacked() {
    let Some(root) = std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("VinyraPortable")) else { return };
    for dir in std::fs::read_dir(&root).into_iter().flatten().flatten().map(|entry| entry.path()) {
        for name in ["vinyra.exe", "WebView2Loader.dll"] {
            let _ = std::fs::remove_file(dir.join(name));
        }
        // Only goes when nothing else is in it.
        let _ = std::fs::remove_dir(dir);
    }
    let _ = std::fs::remove_dir(root);
}

/// Folders with Vinyra's own tools: the chosen one, then the one used by older versions.
pub fn dirs() -> Vec<PathBuf> {
    std::iter::once(home()).chain(data_dir().map(|dir| dir.join("tools"))).collect()
}

/// New tools go into the "tools" folder of this music folder.
pub fn choose_dir(music: &Path) -> Result<(), String> {
    let dir = music.join("tools");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the tools folder: {e}"))?;
    remember("Tools", &dir)
}

fn same(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The tools folder in use, when it has something in it and is not in this music folder.
pub fn elsewhere(music: &Path) -> Option<PathBuf> {
    let dir = home();
    let used = std::fs::read_dir(&dir).is_ok_and(|mut files| files.next().is_some());
    (used && !same(&dir, &music.join("tools"))).then_some(dir)
}

/// Makes the tools folder of this music folder the one in use. With `bring` the tools come
/// along at once. The data is in use, so it always follows at the next start.
pub fn change_dir(music: &Path, bring: bool) -> Result<(), String> {
    let (from, to) = (home(), music.join("tools"));
    std::fs::create_dir_all(&to).map_err(|e| format!("Could not create the tools folder: {e}"))?;
    if same(&from, &to) {
        return Ok(());
    }
    if let (Ok(from), Ok(to)) = (std::fs::canonicalize(&from), std::fs::canonicalize(&to)) {
        if to.starts_with(from) {
            return Err("Choose a folder that is not inside the tools folder.".into());
        }
    }
    let files = if bring { bring_tools(&from, &to)? } else { vec![] };
    if !data_dir().is_some_and(|dir| same(&dir, &to.join("data"))) {
        set_aside(&to)?;
    }
    remember("Tools", &to)?;
    // Only now, so the tools are never missing when something fails.
    for file in files {
        let _ = std::fs::remove_file(file);
    }
    Ok(())
}

/// Copies the files of a tools folder into another one and answers which they were.
fn bring_tools(from: &Path, to: &Path) -> Result<Vec<PathBuf>, String> {
    let failed = |e: std::io::Error| format!("Could not move the tools: {e}");
    let mut files = vec![];
    for entry in std::fs::read_dir(from).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if !path.is_file() || path.extension().is_some_and(|e| e == "download" || e == "old") {
            continue;
        }
        let target = to.join(path.file_name().unwrap_or_default());
        let part = target.with_extension("download");
        let done = std::fs::copy(&path, &part).map_err(failed).and_then(|_| place(&part, &target));
        if let Err(e) = done {
            let _ = std::fs::remove_file(&part);
            return Err(e);
        }
        files.push(path);
    }
    Ok(files)
}

/// A library that is already in the new folder is kept under another name. Otherwise it
/// would take the place of the one that is open now.
fn set_aside(tools: &Path) -> Result<(), String> {
    let data = tools.join("data");
    if !data.join("library.json").is_file() {
        return Ok(());
    }
    let free = (1..).map(|n| tools.join(format!("data-old-{n}"))).find(|dir| !dir.exists()).unwrap();
    std::fs::rename(&data, free).map_err(|e| format!("Could not keep the library that is in this folder: {e}"))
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
    let expected = fetch_text(sums)
        .and_then(|text| checksum(&text, name))
        .ok_or_else(|| format!("Could not download {label}. Check your internet connection."))?;
    fetch_file(url, &expected, target, label, report)
}

/// The same for a file whose checksum is known.
pub(crate) fn fetch_file(url: &str, expected: &str, target: &Path, label: &str, report: Report) -> Result<(), String> {
    let total = web_size(url);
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
    if sha256(target).as_deref() != Some(expected) {
        return Err(format!("{label} could not be verified and was not installed. Try again."));
    }
    Ok(())
}

/// Moves a new tool into place. Windows lets a running program be renamed, not overwritten.
pub(crate) fn place(new: &Path, target: &Path) -> Result<(), String> {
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
fn moves_the_data_and_keeps_every_file() {
    let root = std::env::temp_dir().join(format!("vinyra-move-{}", std::process::id()));
    let (from, to) = (root.join("old"), root.join("tools").join("data"));
    std::fs::create_dir_all(from.join("backups")).unwrap();
    std::fs::write(from.join("library.json"), "one").unwrap();
    std::fs::write(from.join("backups").join("library-1.json"), "two").unwrap();
    // Something in the way, so it has to be copied.
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join("window.json"), "three").unwrap();
    move_data(&from, &to).unwrap();
    assert_eq!(std::fs::read_to_string(to.join("library.json")).unwrap(), "one");
    assert_eq!(std::fs::read_to_string(to.join("backups").join("library-1.json")).unwrap(), "two");
    assert!(!from.exists());
    let next = root.join("other").join("data");
    move_data(&to, &next).unwrap();
    assert!(next.join("window.json").is_file() && !to.exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn tools_move_and_a_library_there_is_kept() {
    let root = std::env::temp_dir().join(format!("vinyra-tools-{}", std::process::id()));
    let (from, to) = (root.join("a").join("tools"), root.join("b").join("tools"));
    for dir in [from.join("data"), to.join("data")] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(from.join("yt-dlp.exe"), "new").unwrap();
    std::fs::write(from.join("ffmpeg.download"), "half").unwrap();
    std::fs::write(to.join("yt-dlp.exe"), "old").unwrap();
    std::fs::write(to.join("data").join("library.json"), "other").unwrap();
    assert_eq!(bring_tools(&from, &to).unwrap(), [from.join("yt-dlp.exe")]);
    assert_eq!(std::fs::read_to_string(to.join("yt-dlp.exe")).unwrap(), "new");
    assert!(!to.join("ffmpeg.download").exists());
    set_aside(&to).unwrap();
    assert!(!to.join("data").exists() && to.join("data-old-1").join("library.json").is_file());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn data_in_the_tools_folder_is_never_written_over() {
    let root = std::env::temp_dir().join(format!("vinyra-settle-{}", std::process::id()));
    let (old, tools) = (root.join("old"), root.join("tools"));
    let write = |dir: &Path, text: &str| {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("library.json"), text).unwrap();
    };
    let read = |dir: &Path| std::fs::read_to_string(dir.join("library.json")).unwrap();
    // The first start: folders that are not there are skipped.
    write(&old, "old");
    let data = settle(&tools, [root.join("gone"), old.clone()].into_iter());
    assert_eq!((data.clone(), read(&data)), (tools.join("data"), "old".into()));
    assert!(!old.exists());
    // An older version made its folder again. The library that is used stays.
    write(&old, "older");
    assert_eq!(read(&settle(&tools, [data, old.clone()].into_iter())), "old");
    assert_eq!(read(&old), "older");
    // Nothing to move at all.
    assert!(settle(&root.join("new"), std::iter::empty()).is_dir());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
#[test]
fn remembers_a_folder_in_the_registry() {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegDeleteKeyValueW, HKEY_CURRENT_USER};
    let dir = Path::new(r"D:\Müzik şarkı\tools");
    remember("Test", dir).unwrap();
    let found = remembered("Test");
    let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, w!("Software\\Vinyra"), w!("Test")) };
    assert_eq!(found.as_deref(), dir.to_str());
    assert_eq!(remembered("Test"), None);
}

#[test]
fn reads_checksums() {
    let hash = "4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6";
    let sums = format!("{}  yt-dlp\n{hash}  yt-dlp.exe\n", "0".repeat(64));
    assert_eq!(checksum(&sums, "yt-dlp.exe").as_deref(), Some(hash));
    assert_eq!(checksum(hash, "any.zip").as_deref(), Some(hash));
    assert_eq!(checksum("<html>", "yt-dlp.exe"), None);
}
