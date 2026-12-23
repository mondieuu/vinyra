//! Remembers the song that is playing, the list it came from and its position, so
//! Vinyra opens with them again. The page sends the position every second. It stays in
//! memory and is written when the player pauses, from time to time and on closing.

use super::*;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Playing {
    /// The queue. Only sent when it changes, because it can be long.
    #[serde(default)]
    list: Option<Value>,
    at: Value,
    /// Write it now instead of within the next seconds.
    #[serde(default)]
    now: bool,
}

struct Latest {
    at: Option<Value>,
    written: Option<Instant>,
}

static LATEST: Mutex<Latest> = Mutex::new(Latest { at: None, written: None });
const LIST: &str = "playing-list.json";
const AT: &str = "playing.json";

fn dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Vinyra"))
}

/// Replaces the file in one step, so closing in the middle never leaves half of it.
fn write(name: &str, value: &Value) {
    let Some(dir) = dir() else { return };
    let part = dir.join(format!("{name}.part"));
    let _ = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(&part, value.to_string()))
        .and_then(|_| std::fs::rename(&part, dir.join(name)));
}

fn read(name: &str) -> Value {
    dir()
        .and_then(|dir| std::fs::read(dir.join(name)).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub(super) fn send(req: Request) {
    super::json(req, &json!({ "list": read(LIST), "at": read(AT) }));
}

pub(super) fn keep(mut req: Request) {
    let playing = match govde_oku::<Playing>(&mut req) {
        Ok(playing) => playing,
        Err(e) => return hata(req, 400, &e),
    };
    let due = {
        let mut latest = LATEST.lock().unwrap_or_else(|e| e.into_inner());
        latest.at = Some(playing.at);
        playing.now || latest.written.is_none_or(|t| t.elapsed() > Duration::from_secs(10))
    };
    if let Some(list) = playing.list {
        write(LIST, &list);
    }
    if due {
        save();
    }
    super::json(req, &json!({ "tamam": true }));
}

/// Writes the latest position. Also called right before the program closes.
pub(super) fn save() {
    let mut latest = LATEST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(at) = latest.at.take() {
        write(AT, &at);
        latest.written = Some(Instant::now());
    }
}
