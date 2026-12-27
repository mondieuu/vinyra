//! Keeps the playlists, liked songs and settings in a file. The page also has them in its
//! browser storage, but that belongs to one address and is empty when Vinyra has to use
//! another port. Older versions of the file are kept as backups.

use super::*;
use serde_json::{json, Value};
use std::path::Path;

const FILE: &str = "library.json";
const BACKUPS: usize = 7;
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
static WRITING: Mutex<()> = Mutex::new(());

fn dir() -> Option<PathBuf> {
    crate::tools::data_dir()
}

/// Replaces a file in one step, so closing in the middle never leaves half of it.
pub(super) fn replace(file: &Path, data: &[u8]) -> std::io::Result<()> {
    let part = file.with_extension("part");
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut out = std::fs::File::create(&part)?;
    out.write_all(data)?;
    out.sync_all()?;
    drop(out);
    std::fs::rename(&part, file)
}

fn usable(library: &Value) -> bool {
    library["lists"].is_array() && library["likes"].is_array()
}

fn backup(dir: &Path, n: usize) -> PathBuf {
    dir.join("backups").join(format!("library-{n}.json"))
}

/// The library, or the newest backup when its file is damaged. `Ok(None)` means nothing
/// was saved yet, and an error that there is something that cannot be read.
fn load(dir: &Path) -> Result<Option<Value>, ()> {
    let mut found = false;
    for file in std::iter::once(dir.join(FILE)).chain((1..=BACKUPS).map(|n| backup(dir, n))) {
        match std::fs::read(&file) {
            Ok(data) => {
                found = true;
                if let Some(library) = serde_json::from_slice(&data).ok().filter(usable) {
                    return Ok(Some(library));
                }
            }
            Err(e) => found |= e.kind() != std::io::ErrorKind::NotFound,
        }
    }
    if found { Err(()) } else { Ok(None) }
}

/// Once a day the last version becomes a backup, and the oldest one goes.
fn save(dir: &Path, library: &Value) -> std::io::Result<()> {
    let file = dir.join(FILE);
    let recent = std::fs::metadata(backup(dir, 1))
        .and_then(|m| m.modified())
        .is_ok_and(|time| time.elapsed().is_ok_and(|age| age < DAY));
    if !recent {
        // A damaged file never pushes out a good backup.
        let old = std::fs::read(&file).ok();
        if let Some(old) = old.filter(|data| serde_json::from_slice(data).is_ok_and(|v| usable(&v))) {
            for n in (1..BACKUPS).rev() {
                let _ = std::fs::rename(backup(dir, n), backup(dir, n + 1));
            }
            replace(&backup(dir, 1), &old)?;
        }
    }
    replace(&file, library.to_string().as_bytes())
}

/// The library and all its backups as they are on the disk. `None` when one cannot be read, so
/// nothing is thought to be unused by mistake.
pub(super) fn texts() -> Option<Vec<String>> {
    let _lock = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let dir = dir()?;
    let mut texts = vec![std::fs::read_to_string(dir.join(FILE)).ok()?];
    for n in 1..=BACKUPS {
        match std::fs::read_to_string(backup(&dir, n)) {
            Ok(text) => texts.push(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    Some(texts)
}

pub(super) fn send(req: Request) {
    let _lock = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    match dir().map_or(Ok(None), |dir| load(&dir)) {
        Ok(library) => super::json(req, &json!({ "library": library })),
        Err(()) => hata(req, 500, "Your playlists could not be read"),
    }
}

pub(super) fn keep(mut req: Request) {
    let library = match govde_oku::<Value>(&mut req) {
        Ok(library) if usable(&library) => library,
        _ => return hata(req, 400, "This is not a library"),
    };
    let _lock = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let saved = dir().ok_or_else(|| std::io::Error::other("no folder")).and_then(|dir| save(&dir, &library));
    match saved {
        Ok(()) => super::json(req, &json!({ "tamam": true })),
        Err(e) => hata(req, 500, &format!("Your playlists could not be saved: {e}")),
    }
}

#[test]
fn keeps_the_library_and_a_backup() {
    let dir = std::env::temp_dir().join(format!("vinyra-store-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(load(&dir), Ok(None));
    let [a, b] = ["a", "b"].map(|id| json!({ "lists": [], "likes": [id] }));
    save(&dir, &a).unwrap();
    save(&dir, &b).unwrap();
    assert_eq!(load(&dir), Ok(Some(b)));
    std::fs::write(dir.join(FILE), "{").unwrap();
    assert_eq!(load(&dir), Ok(Some(a)));
    std::fs::remove_dir_all(backup(&dir, 1).parent().unwrap()).unwrap();
    assert_eq!(load(&dir), Err(()));
    let _ = std::fs::remove_dir_all(&dir);
}
