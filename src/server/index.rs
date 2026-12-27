//! What Vinyra knows about every song file, kept for the next start. Only new and changed
//! files are read again, and a file that was renamed or moved is recognized.

use super::library::{song_id, Kayit};
use super::*;
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

/// Raise this when more is read from the tags, so all files are read once more.
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    songs: Vec<Song>,
    moved: HashMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct Song {
    id: String,
    path: String,
    format: Format,
    /// Nanoseconds since 1970
    modified: u64,
    size: u64,
    tags: downloader::Dogrulama,
}

/// The id a song had before its file was renamed or moved, and the one it has now.
static MOVED: std::sync::LazyLock<Mutex<HashMap<String, String>>> = std::sync::LazyLock::new(Default::default);
static LOADED: std::sync::Once = std::sync::Once::new();

fn file() -> Option<PathBuf> {
    Some(crate::tools::data_dir()?.join("songs.json"))
}

fn moved() -> std::sync::MutexGuard<'static, HashMap<String, String>> {
    MOVED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Writes down that a song has a new id. Older ids lead to the newest one directly.
fn add_move(moved: &mut HashMap<String, String>, old: String, new: String) {
    moved.remove(&new);
    for target in moved.values_mut().filter(|t| **t == old) {
        *target = new.clone();
    }
    moved.insert(old, new);
}

/// Reads what the last start knew, once.
pub(super) fn load(index: &library::Medya) {
    LOADED.call_once(|| {
        let Some(saved) = file()
            .and_then(|f| std::fs::read(f).ok())
            .and_then(|data| serde_json::from_slice::<Saved>(&data).ok())
        else {
            return;
        };
        let mut index = index.lock().unwrap();
        let mut moved = moved();
        *moved = saved.moved;
        for song in saved.songs {
            let path = PathBuf::from(&song.path);
            let id = song_id(&path);
            // Another build can give the same file another id.
            if id != song.id {
                add_move(&mut moved, song.id, id.clone());
            }
            let mut tags = song.tags;
            tags.durum = "tamam";
            if saved.version != VERSION {
                tags.sure = 0.0;
            }
            index.entry(id).or_insert(Kayit {
                path,
                format: song.format,
                modified: Some(UNIX_EPOCH + Duration::from_nanos(song.modified)),
                size: song.size,
                tags,
            });
        }
    });
}

pub(super) fn save(index: &library::Medya) {
    let songs = index
        .lock()
        .unwrap()
        .iter()
        // Files with a problem are looked at again the next time.
        .filter(|(_, r)| r.tags.durum == "tamam" && r.tags.sure > 0.0)
        .filter_map(|(id, r)| {
            Some(Song {
                id: id.clone(),
                path: r.path.to_str()?.to_string(),
                format: r.format,
                modified: r.modified?.duration_since(UNIX_EPOCH).ok()?.as_nanos().try_into().ok()?,
                size: r.size,
                tags: r.tags.clone(),
            })
        })
        .collect();
    let saved = Saved { version: VERSION, songs, moved: moved().clone() };
    if let (Some(file), Ok(data)) = (file(), serde_json::to_vec(&saved)) {
        if let Err(e) = store::replace(&file, &data) {
            eprintln!("Could not save the song index: {e}");
        }
    }
}

/// Files that are gone are remembered, so they are recognized when they come back under another
/// name. Only the newest ones, or the list would grow for ever.
const GONE: usize = 500;

/// `root` is the folder that was just read. Songs of other folders are left alone, because
/// their drive may only be unplugged.
pub(super) fn forget(index: &library::Medya, root: &std::path::Path, here: &HashSet<String>) {
    let mut index = index.lock().unwrap();
    let mut gone: Vec<_> = index
        .iter()
        .filter(|(id, r)| !here.contains(*id) && r.path.starts_with(root) && matches!(r.path.try_exists(), Ok(false)))
        .map(|(id, r)| (r.modified, id.clone()))
        .collect();
    if gone.len() > GONE {
        gone.sort_by(|a, b| b.cmp(a));
        for (_, id) in &gone[GONE..] {
            index.remove(id);
        }
    }
}

type Mark = (u64, SystemTime);

/// Pairs files that are gone with new ones. Renaming and moving keep the size and the
/// time of the last change. When several files share both, the name has to be the same too.
fn pairs(gone: &[(String, PathBuf, Mark)], fresh: &[(String, PathBuf, Mark)]) -> Vec<(String, String)> {
    let count = |rows: &[(String, PathBuf, Mark)]| {
        let mut count = HashMap::<Mark, usize>::new();
        for (_, _, mark) in rows {
            *count.entry(*mark).or_default() += 1;
        }
        count
    };
    let (old, new) = (count(gone), count(fresh));
    let mut taken = HashSet::new();
    fresh
        .iter()
        .filter_map(|(id, path, mark)| {
            let alone = old.get(mark) == Some(&1) && new.get(mark) == Some(&1);
            let mut fit = gone
                .iter()
                .filter(|(_, old, m)| m == mark && (alone || old.file_name() == path.file_name()));
            let (was, ..) = fit.next()?;
            (fit.next().is_none() && taken.insert(was.clone())).then(|| (was.clone(), id.clone()))
        })
        .collect()
}

/// Finds the songs that were renamed or moved since the last scan and gives their entry the
/// new place. `files` are all files of this scan.
pub(super) fn follow(index: &library::Medya, files: &[(String, PathBuf, Option<SystemTime>, u64)]) {
    let here: HashSet<&str> = files.iter().map(|(id, ..)| id.as_str()).collect();
    let mut index = index.lock().unwrap();
    let mut moved = moved();
    // A file is at this place again, so its id is in use.
    moved.retain(|old, _| !here.contains(old.as_str()));
    let fresh: Vec<_> = files
        .iter()
        .filter(|(id, ..)| !index.contains_key(id))
        .filter_map(|(id, path, modified, size)| Some((id.clone(), path.clone(), (*size, (*modified)?))))
        .collect();
    if fresh.is_empty() {
        return;
    }
    let gone: Vec<_> = index
        .iter()
        .filter(|(id, r)| r.size > 0 && !here.contains(id.as_str()))
        .filter_map(|(id, r)| Some((id.clone(), r.path.clone(), (r.size, r.modified?))))
        // Only a file that is certainly not there any more.
        .filter(|(_, path, _)| matches!(path.try_exists(), Ok(false)))
        .collect();
    for (old, new) in pairs(&gone, &fresh) {
        let Some(path) = fresh.iter().find(|(id, ..)| *id == new).map(|(_, path, _)| path.clone()) else { continue };
        if let Some(record) = index.remove(&old) {
            index.insert(new.clone(), Kayit { path, ..record });
            add_move(&mut moved, old, new);
        }
    }
}

/// All ids a song had before, by the one it has now.
pub(super) fn former() -> HashMap<String, Vec<String>> {
    let mut former = HashMap::<String, Vec<String>>::new();
    for (old, new) in moved().iter() {
        former.entry(new.clone()).or_default().push(old.clone());
    }
    former
}

#[test]
fn forgets_the_oldest_missing_files() {
    let root = std::env::temp_dir().join("vinyra-not-there");
    let index = library::Medya::default();
    let song = |path: PathBuf, n: u64| Kayit {
        path, format: Format::Mp3, modified: Some(UNIX_EPOCH + Duration::from_secs(n)), size: 1, tags: Default::default(),
    };
    for n in 0..GONE as u64 + 10 {
        index.lock().unwrap().insert(n.to_string(), song(root.join(n.to_string()), n));
    }
    index.lock().unwrap().insert("other".into(), song(std::env::temp_dir().join("vinyra-other/x"), 0));
    forget(&index, &root, &HashSet::from(["3".to_string()]));
    let index = index.lock().unwrap();
    assert_eq!(index.len(), GONE + 2);
    assert!(index.contains_key("3") && index.contains_key("other") && index.contains_key("509"));
    assert!(!index.contains_key("0"));
}

#[test]
fn recognizes_moved_files() {
    let at = |s| UNIX_EPOCH + Duration::from_secs(s);
    let row = |id: &str, path: &str, size, time| (id.to_string(), PathBuf::from(path), (size, at(time)));
    let gone = [row("a", "x/one.mp3", 5, 1), row("b", "x/two.mp3", 7, 2), row("c", "x/three.mp3", 7, 2)];
    let fresh = [row("d", "x/new name.mp3", 5, 1), row("e", "y/two.mp3", 7, 2), row("f", "y/other.mp3", 7, 2)];
    let found = pairs(&gone, &fresh);
    assert_eq!(found, [("a".to_string(), "d".to_string()), ("b".into(), "e".into())]);
}

#[test]
fn moves_lead_to_the_newest_place() {
    let mut moved = HashMap::new();
    for (old, new) in [("a", "b"), ("b", "c")] {
        add_move(&mut moved, old.into(), new.into());
    }
    assert_eq!(moved["a"], "c");
    // Back to the first place
    add_move(&mut moved, "c".into(), "a".into());
    assert!(!moved.contains_key("a"));
    assert_eq!((moved["b"].as_str(), moved["c"].as_str()), ("a", "a"));
}
