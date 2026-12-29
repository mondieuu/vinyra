use super::*;
use lofty::picture::PictureType;
use lofty::prelude::{Accessor, AudioFile, ItemKey, TaggedFileExt};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::{Seek, SeekFrom};
use std::path::Path;

// Only serve files discovered by the same-origin folder scan.
pub(super) type Medya = Arc<Mutex<HashMap<String, Kayit>>>;

pub(super) struct Kayit {
    pub(super) path: PathBuf,
    pub(super) format: Format,
    pub(super) modified: Option<std::time::SystemTime>,
    pub(super) size: u64,
    pub(super) tags: downloader::Dogrulama,
}

/// The library identifies a song by its full, resolved path.
pub(super) fn song_id(path: &Path) -> String {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hash);
    format!("{:016x}", hash.finish())
}

/// Lets the page play a file that no scan has seen yet, and answers with its id.
pub(super) fn add(index: &Medya, path: &Path, format: Format) -> Option<String> {
    let path = std::fs::canonicalize(path).ok()?;
    let id = song_id(&path);
    // The file is new even when an older one was here, so the next scan reads it.
    index.lock().unwrap().insert(id.clone(), Kayit { path, format, modified: None, size: 0, tags: Default::default() });
    Some(id)
}

fn covers_dir() -> Option<PathBuf> {
    Some(crate::tools::data_dir()?.join("covers"))
}

pub(super) fn image_type(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else {
        None
    }
}

fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut count) = (0u32, 0);
    for b in text.trim_end_matches('=').bytes() {
        let value = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | value as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    Some(out)
}

#[derive(Deserialize)]
struct CoverRequest {
    /// A chosen picture as base64
    data: Option<String>,
    /// Or the address of a playlist cover
    url: Option<String>,
}

/// Keeps a playlist cover on this device and answers with its id.
pub(super) fn save_cover(mut req: Request) {
    let Ok(body) = govde_oku::<CoverRequest>(&mut req) else {
        return hata(req, 400, "Could not read the picture");
    };
    thread::spawn(move || {
        let data = match (&body.data, &body.url) {
            (Some(text), _) => decode_base64(text),
            (_, Some(url)) => downloader::catalog_cover(url),
            _ => None,
        };
        let Some(data) = data.filter(|d| image_type(d).is_some()) else {
            return hata(req, 400, "This picture cannot be used");
        };
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        data.hash(&mut hash);
        let id = format!("{:016x}", hash.finish());
        let saved = covers_dir().is_some_and(|dir| {
            std::fs::create_dir_all(&dir).is_ok() && std::fs::write(dir.join(&id), &data).is_ok()
        });
        if saved {
            json(req, &json!({ "id": id }))
        } else {
            hata(req, 500, "Could not save the picture")
        }
    });
}

/// Removes chosen covers that no playlist and no backup of the library uses any more, a month
/// after they were made. Answers with the ones that stay.
fn tidy_covers() -> Vec<String> {
    let Some((dir, texts)) = covers_dir().zip(store::texts()) else { return Vec::new() };
    let mut kept = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let id = entry.file_name().to_string_lossy().into_owned();
        let old = entry.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(30 * 24 * 60 * 60));
        if old && !texts.iter().any(|text| text.contains(&id)) {
            let _ = std::fs::remove_file(entry.path());
        } else {
            kept.push(id);
        }
    }
    kept
}

/// "id" is the picture as it was saved, "id/192" a small one.
pub(super) fn send_cover(req: Request, url: &str) {
    let (id, size) = url.split_once('/').unwrap_or((url, ""));
    let valid = id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit());
    let whole = || covers_dir().filter(|_| valid).and_then(|dir| std::fs::read(dir.join(id)).ok());
    let data = match size.parse().ok().filter(|size| valid && thumbs::SIZES.contains(size)) {
        Some(size) => thumbs::kept(id, size).or_else(|| whole().map(|data| thumbs::make(&data, size, Some(id)).unwrap_or(data))),
        None => whole(),
    };
    match data.as_deref().and_then(image_type) {
        Some(kind) => {
            let _ = req.respond(
                Response::from_data(data.unwrap_or_default())
                    .with_header(header("Content-Type", kind))
                    .with_header(header("Cache-Control", "private, max-age=31536000, immutable")),
            );
        }
        None => hata(req, 404, "No cover"),
    }
}

#[test]
fn reads_base64() {
    assert_eq!(decode_base64("AAEC/w==").as_deref(), Some(&[0, 1, 2, 255][..]));
    assert_eq!(decode_base64("a-b"), None);
}

fn folder_art(path: &Path) -> Option<PathBuf> {
    let dir = path.parent()?;
    [
        "cover.jpg",
        "folder.jpg",
        "cover.png",
        "folder.png",
        "cover.jpeg",
        "folder.jpeg",
    ]
    .iter()
    .map(|name| dir.join(name))
    .find(|p| {
        p.symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() < 16_000_000)
    })
}

pub(super) fn metadata(path: &Path) -> Option<downloader::Dogrulama> {
    let file = lofty::read_from_path(path).ok()?;
    let sure = file.properties().duration().as_secs_f64();
    if sure <= 0.0 {
        return None;
    }
    let art_id = file
        .tags()
        .iter()
        .flat_map(|t| t.pictures())
        .min_by_key(|pic| pic.pic_type() != PictureType::CoverFront)
        .map(|pic| {
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            pic.data().hash(&mut hash);
            format!("{:016x}", hash.finish())
        });
    let mut d = downloader::Dogrulama {
        art_id,
        sure,
        durum: "tamam",
        kapak: file.tags().iter().any(|t| !t.pictures().is_empty()),
        ..Default::default()
    };
    if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
        d.baslik = tag.title().map(|s| s.into_owned());
        d.sanatci = tag.artist().map(|s| s.into_owned());
        d.album = tag.album().map(|s| s.into_owned());
        d.album_artist = tag.get_string(&ItemKey::AlbumArtist).map(str::to_owned);
        d.track = tag.track().map(|n| n.to_string());
        d.disc = tag.disk().map(|n| n.to_string());
        d.year = [ItemKey::OriginalReleaseDate, ItemKey::RecordingDate, ItemKey::ReleaseDate, ItemKey::Year]
            .iter()
            .find_map(|key| tag.get_string(key)?.get(..4)?.parse().ok())
            .filter(|year| (1000..3000).contains(year));
    }
    Some(d)
}

#[derive(Deserialize)]
struct Delete {
    ids: Vec<String>,
    /// The download folder, which also holds the list of downloaded songs.
    klasor: PathBuf,
}

/// Moves songs to the Recycle Bin and answers with the ids that are really gone.
/// Opens File Explorer with the song's file selected. Only songs of the library can be shown.
pub(super) fn show_file(app: &Uygulama, req: Request, id: &str) {
    let path = app.medya.lock().unwrap().get(id).map(|r| r.path.clone());
    let Some(path) = path.filter(|p| p.is_file()) else {
        return hata(req, 404, "The file of this song was not found.");
    };
    // Explorer does not accept the "\\?\" form of a full path.
    let text = path.to_string_lossy();
    let plain = match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
    };
    // Off this thread, because the window can take a moment and the page must not wait.
    thread::spawn(move || match select_file(&plain) {
        Ok(()) => json(req, &json!({ "tamam": true })),
        Err(e) => hata(req, 500, &format!("Could not open File Explorer: {e}")),
    });
}

/// Asks the File Explorer that is already running, which is quicker than starting another one.
#[cfg(windows)]
fn select_file(path: &str) -> std::io::Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{SHOpenFolderAndSelectItems, SHParseDisplayName};
    let shown = unsafe {
        let ready = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let mut item = std::ptr::null_mut();
        let shown = SHParseDisplayName(&HSTRING::from(path), None, &mut item, 0, None)
            .and_then(|_| SHOpenFolderAndSelectItems(item, None, 0));
        CoTaskMemFree(Some(item as *const _));
        if ready {
            CoUninitialize();
        }
        shown
    };
    if shown.is_ok() {
        return Ok(());
    }
    // Explorer reads its own command line, so the quotes have to be exactly here.
    use std::os::windows::process::CommandExt;
    downloader::komut("explorer").raw_arg(format!("/select,\"{path}\"")).spawn().map(drop)
}

#[cfg(not(windows))]
fn select_file(path: &str) -> std::io::Result<()> {
    downloader::komut("explorer").arg(path).spawn().map(drop)
}

pub(super) fn delete(app: &Uygulama, mut req: Request) {
    let Ok(body) = govde_oku::<Delete>(&mut req) else {
        return hata(req, 400, "Songs are required");
    };
    let settings = Ayarlar { output: body.klasor, ..ayarlar_taslagi(app) };
    let index = app.medya.clone();
    thread::spawn(move || {
        let songs: Vec<(String, PathBuf, Format)> = {
            let index = index.lock().unwrap();
            body.ids.iter().filter_map(|id| index.get(id).map(|r| (id.clone(), r.path.clone(), r.format))).collect()
        };
        // Read before the files are gone.
        let videos: Vec<Option<String>> = songs.iter().map(|(_, path, _)| source_video(path)).collect();
        let paths: Vec<&Path> = songs.iter().map(|(_, path, _)| path.as_path()).filter(|p| p.exists()).collect();
        recycle(&paths);
        let mut gone = Vec::new();
        for ((id, path, format), video) in songs.into_iter().zip(videos) {
            // Only a file that is certainly not there counts as deleted.
            if !matches!(path.try_exists(), Ok(false)) {
                continue;
            }
            // Otherwise a later download would be skipped as "already there".
            if let Some(video) = &video {
                downloader::arsivden_sil(&settings, format, video);
            }
            index.lock().unwrap().remove(&id);
            DELETED.lock().unwrap().insert(id.clone(), Deleted { path, format, video });
            gone.push(id);
        }
        json(req, &json!({ "deleted": gone }));
    });
}

/// Songs deleted since Vinyra opened, so undoing can find them in the Recycle Bin.
struct Deleted {
    path: PathBuf,
    format: Format,
    video: Option<String>,
}
static DELETED: std::sync::LazyLock<Mutex<HashMap<String, Deleted>>> = std::sync::LazyLock::new(Default::default);

/// Brings deleted songs back from the Recycle Bin and answers with the ids that are
/// in their folder again.
pub(super) fn restore(app: &Uygulama, mut req: Request) {
    let Ok(body) = govde_oku::<Delete>(&mut req) else {
        return hata(req, 400, "Songs are required");
    };
    let settings = Ayarlar { output: body.klasor, ..ayarlar_taslagi(app) };
    let index = app.medya.clone();
    thread::spawn(move || {
        let mut back = Vec::new();
        let mut deleted = DELETED.lock().unwrap();
        let wanted: Vec<&Path> = body.ids.iter().filter_map(|id| deleted.get(id)).map(|d| d.path.as_path()).collect();
        let bin = in_recycle_bin(&wanted);
        for id in body.ids {
            let Some(song) = deleted.get(&id) else { continue };
            // A file that is there again, such as a new download, is never replaced.
            if !song.path.exists() {
                let Some((info, data)) = bin.get(&plain_path(&song.path)) else { continue };
                if let Some(folder) = song.path.parent() {
                    let _ = std::fs::create_dir_all(folder);
                }
                if std::fs::rename(data, &song.path).is_err() {
                    continue;
                }
                let _ = std::fs::remove_file(info);
            }
            if let Some(video) = &song.video {
                downloader::arsive_ekle(&settings, song.format, video);
            }
            add(&index, &song.path, song.format);
            deleted.remove(&id);
            back.push(id);
        }
        json(req, &json!({ "restored": back }));
    });
}

/// The path as the Recycle Bin writes it, in lower case because Windows ignores case.
fn plain_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_lowercase()
}

/// Finds files in the Recycle Bin of their drive: the note about each one ("$I…") and
/// the file itself ("$R…"). The one deleted last wins.
fn in_recycle_bin(paths: &[&Path]) -> HashMap<String, (PathBuf, PathBuf)> {
    let wanted: std::collections::HashSet<String> = paths.iter().map(|p| plain_path(p)).collect();
    let drives: std::collections::HashSet<&str> =
        wanted.iter().filter_map(|p| p.get(..2)).filter(|d| d.ends_with(':')).collect();
    let mut found = HashMap::<String, (u64, PathBuf, PathBuf)>::new();
    for drive in drives {
        // One folder for each user of the computer. The others cannot be read.
        for user in std::fs::read_dir(format!(r"{drive}\$Recycle.Bin")).into_iter().flatten().flatten() {
            for entry in std::fs::read_dir(user.path()).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let Some(rest) = name.strip_prefix("$I") else { continue };
                let Some((time, path)) = std::fs::read(entry.path()).ok().and_then(|note| recycled(&note)) else {
                    continue;
                };
                let path = path.to_lowercase();
                let data = entry.path().with_file_name(format!("$R{rest}"));
                if wanted.contains(&path) && data.is_file() && found.get(&path).is_none_or(|f| f.0 < time) {
                    found.insert(path, (time, entry.path(), data));
                }
            }
        }
    }
    found.into_iter().map(|(path, (_, info, data))| (path, (info, data))).collect()
}

/// Reads a note of the Recycle Bin: when the file was deleted and where it was.
fn recycled(note: &[u8]) -> Option<(u64, String)> {
    let number = |at: usize| Some(u64::from_le_bytes(note.get(at..at + 8)?.try_into().ok()?));
    // Since Windows 10 the length of the path comes before it.
    let start = if number(0)? == 2 { 28 } else { 24 };
    let path: Vec<u16> = note
        .get(start..)?
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .take_while(|&c| c != 0)
        .collect();
    Some((number(16)?, String::from_utf16(&path).ok()?))
}

#[test]
fn reads_recycle_bin_notes() {
    let mut note = [2u64, 5, 77].map(u64::to_le_bytes).concat();
    note.extend(9u32.to_le_bytes());
    note.extend(r"C:\a.opus".encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    assert_eq!(recycled(&note), Some((77, r"C:\a.opus".into())));
    assert_eq!(recycled(&[2, 0]), None);
}

fn source_video(path: &Path) -> Option<String> {
    downloader::source_of(path).0
}

#[cfg(windows)]
fn recycle(paths: &[&Path]) {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{
        SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING,
        FO_DELETE, SHFILEOPSTRUCTW,
    };
    if paths.is_empty() {
        return;
    }
    // A list of paths, each ending with a zero, and one more zero at the end.
    let mut list: Vec<u16> = Vec::new();
    for path in paths {
        // The shell does not accept the "\\?\" form of a full path.
        let text: Vec<u16> = path.as_os_str().encode_wide().collect();
        let long: Vec<u16> = r"\\?\".encode_utf16().collect();
        let share: Vec<u16> = r"\\?\UNC\".encode_utf16().collect();
        if let Some(rest) = text.strip_prefix(share.as_slice()) {
            list.extend(r"\\".encode_utf16());
            list.extend(rest);
        } else {
            list.extend(text.strip_prefix(long.as_slice()).unwrap_or(&text));
        }
        list.push(0);
    }
    list.push(0);
    let mut job = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(list.as_ptr()),
        // Windows asks first when a file is too big for the Recycle Bin or has none.
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT | FOF_WANTNUKEWARNING).0 as u16,
        ..Default::default()
    };
    // The caller checks which files are gone, which also covers a partial failure.
    unsafe { SHFileOperationW(&mut job) };
}

/// Without a Recycle Bin nothing is deleted.
#[cfg(not(windows))]
fn recycle(_paths: &[&Path]) {}

fn cover_bytes(path: &Path) -> Option<(&'static str, Vec<u8>)> {
    let image = lofty::read_from_path(path)
        .ok()
        .and_then(|file| {
            file.tags()
                .iter()
                .flat_map(|t| t.pictures())
                .min_by_key(|p| p.pic_type() != PictureType::CoverFront)
                .map(|p| p.data().to_vec())
        })
        .or_else(|| std::fs::read(folder_art(path)?).ok())?;
    let mime = if image.starts_with(&[0xff, 0xd8, 0xff]) {
        "image/jpeg"
    } else if image.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if image.starts_with(b"RIFF") && image.get(8..12) == Some(b"WEBP") {
        "image/webp"
    } else if image.starts_with(b"GIF8") {
        "image/gif"
    } else {
        return None;
    };
    Some((mime, image))
}

/// Files read so far and files found by the scan that is running, for its progress bar.
static SCAN: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

pub(super) fn scan_progress(req: Request) {
    let [done, total] = [0, 1].map(|i| SCAN[i].load(Ordering::Relaxed));
    super::json(req, &json!({ "done": done, "total": total }));
}

/// Every song file in a folder and the folders in it. Links to other places are not followed.
pub(super) fn music_files(root: &Path) -> Vec<(PathBuf, Format, Option<std::fs::Metadata>)> {
    // Vinyra's own files, with no songs in them.
    let own = crate::tools::data_dir().and_then(|dir| std::fs::canonicalize(dir).ok());
    let mut dirs = vec![root.to_path_buf()];
    let mut files = vec![];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if entry
                        .metadata()
                        .map_or(true, |m| m.file_attributes() & 0x400 != 0)
                    {
                        continue;
                    }
                }
                if own.as_ref() != Some(&path) {
                    dirs.push(path);
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let Some(fmt) = Format::HEPSI.into_iter().find(|f| {
                path.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case(f.ext()))
            }) else {
                continue;
            };
            let info = entry.metadata().ok();
            files.push((path, fmt, info));
        }
    }
    files
}

pub(super) fn tara(app: &Uygulama, mut req: Request) {
    let Ok(body) = govde_oku::<KlasorIstek>(&mut req) else {
        return hata(req, 400, "A folder is required");
    };
    let settings = ayarlar_taslagi(app);
    let index = app.medya.clone();
    // Songs that are still being downloaded are left out until they are complete.
    let unfinished = {
        let d = app.durum.lock().unwrap();
        d.basladi.filter(|_| d.calisiyor)
    };
    thread::spawn(move || {
        // One at a time. A second scan then finds everything the first one read.
        static TURN: Mutex<()> = Mutex::new(());
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        index::load(&index);
        let Ok(root) = std::fs::canonicalize(body.klasor) else {
            return hata(req, 404, "Music folder not found");
        };
        SCAN[1].store(0, Ordering::Relaxed);
        let mut files = vec![];
        for (path, fmt, info) in music_files(&root) {
            let modified = info.as_ref().and_then(|m| m.modified().ok());
            let size = info.as_ref().map_or(0, |m| m.len());
            let added = info.and_then(|m| m.created().ok()).or(modified);
            let id = song_id(&path);
            if unfinished.is_some_and(|start| added.max(modified) >= Some(start))
                // Finished in this download, or not changed since it was read.
                && !index.lock().unwrap().get(&id).is_some_and(|r| r.modified.is_none() || r.modified == modified)
            {
                continue;
            }
            files.push((id, path, fmt, modified, added, size));
        }
        let places: Vec<_> = files.iter().map(|(id, path, _, modified, _, size)| (id.clone(), path.clone(), *modified, *size)).collect();
        index::follow(&index, &places);
        let here: std::collections::HashSet<String> = places.into_iter().map(|(id, ..)| id).collect();
        let mut former = index::former();
        SCAN[0].store(0, Ordering::Relaxed);
        SCAN[1].store(files.len(), Ordering::Relaxed);
        // Reading tags is the slow part, so several files are read at once.
        let read = |(id, path, fmt, modified, _, size): &(String, PathBuf, Format, Option<_>, Option<_>, u64)| {
            let cached = index
                .lock()
                .unwrap()
                .get(id)
                .filter(|r| modified.is_some() && *modified == r.modified && *size == r.size && r.tags.sure > 0.0)
                .map(|r| r.tags.clone());
            let tags = cached.unwrap_or_else(|| {
                metadata(path).unwrap_or_else(|| downloader::dogrula(&settings, path, *fmt))
            });
            SCAN[0].fetch_add(1, Ordering::Relaxed);
            tags
        };
        let workers = thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 8);
        let tags: Vec<_> = thread::scope(|scope| {
            let read = &read;
            let parts: Vec<_> = files
                .chunks(files.len().div_ceil(workers).max(1))
                .map(|part| scope.spawn(move || part.iter().map(read).collect::<Vec<_>>()))
                .collect();
            parts.into_iter().flat_map(|part| part.join().expect("tag reader")).collect()
        });
        let millis = |t: Option<std::time::SystemTime>| {
            t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|t| t.as_millis())
        };
        // All files in one directory share the same fallback artwork.
        let mut folder_covers = HashMap::new();
        let mut rows = vec![];
        let mut arts: std::collections::HashSet<String> = tags.iter().filter_map(|t| t.art_id.clone()).collect();
        for ((id, path, format, modified, added, size), tags) in files.into_iter().zip(tags) {
            // Cache only embedded art so a rescan can detect a removed folder cover.
            let mut row = json!({
                "id": id,
                "version": millis(modified),
                "added": millis(added),
                "format": format,
                "name": path.file_stem().unwrap_or_default().to_string_lossy(),
                "tags": tags
            });
            if !tags.kapak
                && *folder_covers
                    .entry(path.parent().map(Path::to_path_buf))
                    .or_insert_with(|| folder_art(&path).is_some())
            {
                row["tags"]["kapak"] = Value::Bool(true);
            }
            // Ids from before the file was renamed or moved, for the playlists.
            if let Some(was) = former.remove(&id) {
                row["was"] = json!(was);
            }
            rows.push(row);
            index.lock().unwrap().insert(id, Kayit { path, format, modified, size, tags });
        }
        json(req, &rows);
        index::forget(&index, &root, &here);
        index::save(&index);
        // Once per start is enough.
        static TIDY: std::sync::Once = std::sync::Once::new();
        TIDY.call_once(|| {
            arts.extend(tidy_covers());
            arts.extend(jellyfin::arts());
            thumbs::tidy(&arts);
        });
    });
}

fn range(value: &str, len: u64) -> Option<(u64, u64)> {
    let (a, b) = value.strip_prefix("bytes=")?.split_once('-')?;
    let last = len.checked_sub(1)?;
    let start = if a.is_empty() {
        len.saturating_sub(b.parse().ok()?)
    } else {
        a.parse().ok()?
    };
    let end = if a.is_empty() || b.is_empty() {
        last
    } else {
        last.min(b.parse().ok()?)
    };
    (start <= end).then_some((start, end))
}
pub(super) fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

pub(super) fn mime(format: Format) -> &'static str {
    match format {
        Format::Mp3 => "audio/mpeg",
        Format::M4a => "audio/mp4",
        Format::Opus => "audio/ogg",
        Format::Flac => "audio/flac",
        _ => "audio/wav",
    }
}

pub(super) fn sun(app: &Uygulama, req: Request, url: &str) {
    // "id", "id/kapak" for its cover, or "id/kapak/192" for a small one.
    let (id, rest) = url[7..].split_once('/').unwrap_or((&url[7..], ""));
    let cover = rest.starts_with("kapak");
    let small = rest.strip_prefix("kapak/").and_then(|s| s.parse().ok()).filter(|s| thumbs::SIZES.contains(s));
    let Some((path, fmt, art)) = app
        .medya
        .lock()
        .unwrap()
        .get(id)
        .map(|r| (r.path.clone(), r.format, r.tags.art_id.clone()))
    else {
        // Maybe a song on the Jellyfin server
        return jellyfin::play(req, id, rest).unwrap_or_else(|req| hata(req, 404, "Not found"));
    };
    let ffmpeg = app
        .araclar
        .lock()
        .unwrap()
        .1
        .clone()
        .unwrap_or_else(|| "ffmpeg".into());
    thread::spawn(move || {
        if cover {
            // A kept small cover does not even open the song.
            let kept = small.and_then(|size| thumbs::kept(art.as_deref()?, size)).map(|data| ("image/jpeg", data));
            let found = kept.or_else(|| {
                let (mime, data) = cover_bytes(&path)?;
                let made = small.and_then(|size| thumbs::make(&data, size, art.as_deref()));
                Some(made.map_or((mime, data), |small| ("image/jpeg", small)))
            });
            if let Some((mime, data)) = found {
                let _ = req.respond(
                    Response::from_data(data)
                        .with_header(header("Content-Type", mime))
                        .with_header(header("Cache-Control", "private, max-age=3600")),
                );
                return;
            }
            if let Ok(out) = downloader::komut(ffmpeg)
                .args(["-nostdin", "-v", "error", "-i"])
                .arg(path)
                .args([
                    "-map",
                    "0:v:0",
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale=480:-1",
                    "-f",
                    "image2pipe",
                    "-c:v",
                    "mjpeg",
                    "pipe:1",
                ])
                .output()
            {
                if out.status.success() && !out.stdout.is_empty() {
                    let _ = req.respond(
                        Response::from_data(out.stdout)
                            .with_header(header("Content-Type", "image/jpeg"))
                            .with_header(header("Cache-Control", "private, max-age=3600")),
                    );
                    return;
                }
            }
            return hata(req, 404, "No cover");
        }
        let Ok(mut file) = std::fs::File::open(path) else {
            return hata(req, 404, "File not found");
        };
        let len = file.metadata().map_or(0, |m| m.len());
        let mut headers = vec![
            header("Accept-Ranges", "bytes"),
            header(
                "Content-Type",
                mime(fmt),
            ),
        ];
        let (code, size) = if let Some(r) = baslik(&req, "Range") {
            let Some((a, b)) = range(&r, len) else {
                let _ = req.respond(
                    Response::empty(416)
                        .with_header(header("Content-Range", &format!("bytes */{len}"))),
                );
                return;
            };
            if file.seek(SeekFrom::Start(a)).is_err() {
                return hata(req, 500, "Could not read the file");
            }
            headers.push(header("Content-Range", &format!("bytes {a}-{b}/{len}")));
            (206, b - a + 1)
        } else {
            (200, len)
        };
        let _ = req.respond(Response::new(
            tiny_http::StatusCode(code),
            headers,
            file.take(size),
            Some(size as usize),
            None,
        ));
    });
}

#[derive(Deserialize)]
struct Query {
    source: Option<String>,
    term: Option<String>,
    id: Option<u64>,
    /// Search for songs instead of albums
    #[serde(default)]
    songs: bool,
    /// The song to find on Spotify
    artist: Option<String>,
    title: Option<String>,
    album: Option<String>,
}

/// Covers of a song on Spotify. Spotify has no open search, so the ids of its tracks
/// come from ListenBrainz, an open music database.
fn spotify_covers(artist: &str, title: &str, album: &str) -> Option<Vec<Value>> {
    let get = |url: &str, fields: &[String]| -> Option<Value> {
        let mut cmd = downloader::komut("curl.exe");
        cmd.args(["-fsSG", "--max-time", "15", url]);
        for field in fields {
            cmd.args(["--data-urlencode", field]);
        }
        serde_json::from_slice(&cmd.output().ok()?.stdout).ok()
    };
    let found = get(
        "https://labs.api.listenbrainz.org/spotify-id-from-metadata/json",
        &[format!("artist_name={artist}"), format!("release_name={album}"), format!("track_name={title}")],
    )?;
    let ids: Vec<String> = found
        .as_array()?
        .iter()
        .flat_map(|row| row["spotify_track_ids"].as_array().into_iter().flatten())
        .filter_map(|id| id.as_str())
        .filter(|id| id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        .take(9)
        .map(String::from)
        .collect();
    Some(thread::scope(|scope| {
        let get = &get;
        let jobs: Vec<_> = ids
            .iter()
            .map(|id| {
                scope.spawn(move || {
                    get("https://open.spotify.com/oembed", &[format!("url=https://open.spotify.com/track/{id}")])
                })
            })
            .collect();
        jobs.into_iter().filter_map(|job| job.join().ok().flatten()).collect()
    }))
}
pub(super) fn katalog(mut req: Request) {
    let Ok(q) = govde_oku::<Query>(&mut req) else {
        return hata(req, 400, "Invalid search");
    };
    thread::spawn(move || {
        let service = q.source.as_deref().unwrap_or("apple");
        if service == "spotify" {
            let part = |text: &Option<String>| text.clone().unwrap_or_default();
            return match spotify_covers(&part(&q.artist), &part(&q.title), &part(&q.album)) {
                Some(rows) => json(req, &rows),
                None => hata(req, 502, "Could not reach Spotify. Try again."),
            };
        }
        match crate::catalog::lookup(service, q.id, q.songs, q.term.as_deref().unwrap_or("")) {
            Some(data) => json(req, &data),
            None => hata(req, 502, "Could not reach the music catalog"),
        }
    });
}

#[derive(Deserialize)]
pub(super) struct Find {
    source: String,
    term: String,
    /// The page of this artist instead of a search
    artist: Option<u64>,
}

/// New music on one service. The page asks each service by itself, so a slow one holds up
/// nothing.
pub(super) fn find(mut req: Request) {
    let Ok(q) = govde_oku::<Find>(&mut req) else {
        return hata(req, 400, "Invalid search");
    };
    if q.term.trim().is_empty() || q.term.len() > 1000 {
        return hata(req, 400, "Invalid search");
    }
    thread::spawn(move || {
        let found = match q.artist {
            Some(id) => crate::catalog::artist(id, &q.term),
            None => crate::catalog::find(&q.source, q.term.trim()),
        };
        match found {
            Some(data) => json(req, &data),
            None => hata(req, 502, "Could not reach this service"),
        }
    });
}

#[test]
fn byte_ranges() {
    assert_eq!(range("bytes=2-5", 10), Some((2, 5)));
    assert_eq!(range("bytes=5-", 10), Some((5, 9)));
    assert_eq!(range("bytes=-3", 10), Some((7, 9)));
    assert_eq!(range("bytes=10-", 10), None);
    assert_eq!(range("bytes=0-", 0), None);
}
