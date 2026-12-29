//! Keeps the music folder and a Jellyfin server in step. Songs come from Jellyfin over its web
//! API. It has none for adding songs, so those are copied into its music folder, which has to be
//! reachable from this computer (a shared folder, for example), and Jellyfin is asked to scan it.
//! Nothing is ever deleted: a song that was on both sides and is gone from one is left alone.

use super::*;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::LazyLock;

const FILE: &str = "jellyfin.json";
const PART: &str = "vinyra-jellyfin.part";

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Config {
    url: String,
    server: String,
    server_id: String,
    user: String,
    user_id: String,
    /// The access token, encrypted for this Windows user. The password is never kept.
    key: String,
    device: String,
    /// Jellyfin's music folder as this computer sees it
    folder: String,
    /// The same folder as the server names it, to help finding it
    places: Vec<String>,
    send: bool,
    get: bool,
    auto: bool,
    /// Synced by hand once. Only then it may start by itself.
    started: bool,
    songs: Vec<Known>,
}

/// A song that was on both sides.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Known {
    path: String,
    /// Unknown until Jellyfin has scanned a song that was sent
    id: Option<String>,
    /// "artist/album/file" in Jellyfin's folder
    sent: Option<String>,
    /// Milliseconds since 1970
    at: u64,
}

#[derive(Default, Clone, Serialize)]
struct Progress {
    running: bool,
    stage: &'static str,
    song: String,
    done: usize,
    total: usize,
    sent: usize,
    got: usize,
    failed: usize,
    error: Option<String>,
}

static CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(|| {
    let saved = file().and_then(|f| std::fs::read(f).ok());
    Mutex::new(saved.and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default())
});
static PROGRESS: LazyLock<Mutex<Progress>> = LazyLock::new(Default::default);
static STOP: AtomicBool = AtomicBool::new(false);

fn file() -> Option<PathBuf> {
    Some(crate::tools::data_dir()?.join(FILE))
}

fn config() -> Config {
    CONFIG.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn change(edit: impl FnOnce(&mut Config)) -> Result<(), String> {
    let mut config = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    edit(&mut config);
    let data = serde_json::to_vec(&*config).map_err(|e| e.to_string())?;
    let file = file().ok_or("There is no folder for the settings.")?;
    store::replace(&file, &data).map_err(|e| format!("Could not save the Jellyfin settings: {e}"))
}

fn progress(edit: impl FnOnce(&mut Progress)) {
    edit(&mut PROGRESS.lock().unwrap_or_else(|e| e.into_inner()));
}

fn now() -> u64 {
    millis(Some(std::time::SystemTime::now()))
}

fn millis(time: Option<std::time::SystemTime>) -> u64 {
    time.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |t| t.as_millis() as u64)
}

// ------------------------------------------------------------- Access token

/// Encrypts or decrypts with the key of this Windows user.
#[cfg(windows)]
fn crypt(data: &[u8], lock: bool) -> Option<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr().cast_mut() };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if lock {
            CryptProtectData(&input, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        } else {
            CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        }
        .ok()?;
        let result = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(HLOCAL(out.pbData.cast()));
        Some(result)
    }
}

#[cfg(not(windows))]
fn crypt(data: &[u8], _lock: bool) -> Option<Vec<u8>> {
    Some(data.to_vec())
}

fn lock_key(key: &str) -> Option<String> {
    Some(crypt(key.as_bytes(), true)?.iter().map(|b| format!("{b:02x}")).collect())
}

fn unlock_key(text: &str) -> Option<String> {
    let data: Option<Vec<u8>> =
        (0..text.len()).step_by(2).map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok()).collect();
    String::from_utf8(crypt(&data.filter(|d| !d.is_empty())?, false)?).ok()
}

// ------------------------------------------------------------- Server

/// The address as people copy it from the browser, without the page that was open.
fn clean_url(text: &str) -> Option<String> {
    let text = text.trim();
    let text = if text.contains("://") { text.to_string() } else { format!("http://{text}") };
    let text = text.split(['?', '#']).next()?;
    let text = text.split("/web/").next()?;
    let text = text.trim_end_matches('/');
    let text = text.strip_suffix("/web").unwrap_or(text);
    let host = text.strip_prefix("http://").or_else(|| text.strip_prefix("https://"))?;
    let valid = !host.is_empty()
        && !host.starts_with('/')
        && !text.contains('@')
        && text.chars().all(|c| !c.is_whitespace() && !c.is_control() && !r#""\<>"#.contains(c));
    valid.then(|| text.to_string())
}

struct Client {
    url: String,
    device: String,
    key: String,
}

impl Client {
    fn new(config: &Config) -> Result<Client, String> {
        if config.key.is_empty() {
            return Err("Sign in to Jellyfin first.".into());
        }
        let key = unlock_key(&config.key).ok_or("The sign-in to Jellyfin cannot be read on this computer. Sign in again.")?;
        Ok(Client { url: config.url.clone(), device: config.device.clone(), key })
    }

    /// Answers with the status and the body. With `target` the body goes into that folder as
    /// `PART`. A `body` makes it a POST, and `Null` an empty one.
    fn call(&self, path: &str, body: Option<&Value>, target: Option<&Path>) -> Result<(u16, Vec<u8>), String> {
        let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"");
        let mut auth = format!(
            r#"MediaBrowser Client="Vinyra", Device="Windows", DeviceId="{}", Version="{}""#,
            self.device,
            crate::updater::SURUM
        );
        if !self.key.is_empty() {
            auth += &format!(r#", Token="{}""#, self.key);
        }
        // Read from the input, because other programs can see the command line.
        let mut input = format!(
            "url = \"{}\"\nheader = \"Authorization: {}\"\n",
            quoted(&format!("{}{path}", self.url)),
            quoted(&auth)
        );
        if let Some(body) = body {
            let data = if body.is_null() { String::new() } else { downloader::ascii_json(body) };
            input += &format!("header = \"Content-Type: application/json\"\ndata-raw = \"{}\"\n", quoted(&data));
        }
        let mut cmd = downloader::komut("curl.exe");
        cmd.args(["-q", "-sS", "-g", "--proto", "=http,https", "--connect-timeout", "10", "-w", "\n%{http_code}", "-K", "-"]);
        match target {
            // Named without its folder, because curl does not take every letter there.
            Some(dir) => cmd.args(["--speed-limit", "1000", "--speed-time", "60", "-o", PART]).current_dir(dir),
            None => cmd.args(["--max-time", "120"]),
        };
        use std::process::Stdio;
        let failed = |e: std::io::Error| format!("Could not start curl: {e}");
        let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(failed)?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.as_bytes());
        }
        let out = child.wait_with_output().map_err(failed)?;
        if !out.status.success() {
            let reason = String::from_utf8_lossy(&out.stderr);
            return Err(format!("Could not reach Jellyfin. {}", reason.trim()));
        }
        let cut = out.stdout.iter().rposition(|&b| b == b'\n').unwrap_or(0);
        let status = std::str::from_utf8(&out.stdout[cut..]).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        Ok((status, out.stdout[..cut].to_vec()))
    }

    fn json(&self, path: &str, body: Option<&Value>) -> Result<Value, String> {
        let (status, data) = self.call(path, body, None)?;
        match status {
            200 => serde_json::from_slice(&data).map_err(|_| "There is no Jellyfin server at this address.".into()),
            204 => Ok(Value::Null),
            _ => Err(problem(status)),
        }
    }

    /// All songs this user can see.
    fn songs(&self, user: &str) -> Result<Vec<Remote>, String> {
        const PAGE: usize = 500;
        let (mut songs, mut seen, mut start) = (vec![], HashSet::new(), 0);
        loop {
            let page = self.json(
                &format!("/Items?userId={user}&includeItemTypes=Audio&recursive=true&fields=Path,MediaSources&enableImages=false&enableUserData=false&sortBy=SortName&startIndex={start}&limit={PAGE}"),
                None,
            )?;
            let items = page["Items"].as_array().ok_or("Jellyfin gave an answer that Vinyra cannot read.")?;
            songs.extend(items.iter().filter_map(read_remote).filter(|song| seen.insert(song.id.clone())));
            start += items.len();
            if items.is_empty() || start as u64 >= page["TotalRecordCount"].as_u64().unwrap_or(0) {
                return Ok(songs);
            }
        }
    }
}

fn problem(status: u16) -> String {
    match status {
        301..=308 => "The server sends this address on to another one. Enter that one, often with https://.".into(),
        401 => "Jellyfin does not accept the sign-in any more. Sign in again.".into(),
        403 => "This Jellyfin user is not allowed to do that.".into(),
        _ => format!("Jellyfin answered with error {status}."),
    }
}

// ------------------------------------------------------------- Comparing both sides

struct Local {
    path: PathBuf,
    title: String,
    artist: String,
    album: String,
    album_artist: String,
    secs: f64,
    size: u64,
    created: u64,
}

#[derive(Default)]
struct Remote {
    id: String,
    path: String,
    title: String,
    artists: Vec<String>,
    album: String,
    secs: f64,
    size: u64,
    /// `None` when Vinyra does not play this kind of file
    format: Option<Format>,
}

fn read_remote(v: &Value) -> Option<Remote> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let id = text(&v["Id"]);
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return None;
    }
    let source = &v["MediaSources"][0];
    let path = [&v["Path"], &source["Path"]].into_iter().map(text).find(|p| !p.is_empty()).unwrap_or_default();
    // The kind of container is less exact than the name: Opus files are "ogg".
    let kind = match path.rsplit(['/', '\\']).next().and_then(|name| name.rsplit_once('.')) {
        Some((_, ext)) => ext.to_lowercase(),
        None => text(&source["Container"]).split(',').find(|c| ["mp3", "m4a", "flac", "wav", "opus"].contains(c))?.to_string(),
    };
    let mut artists: Vec<String> = v["Artists"].as_array().into_iter().flatten().map(text).collect();
    artists.push(text(&v["AlbumArtist"]));
    artists.retain(|a| !a.is_empty());
    Some(Remote {
        id,
        title: text(&v["Name"]),
        artists,
        album: text(&v["Album"]),
        secs: v["RunTimeTicks"].as_f64().unwrap_or(0.0) / 1e7,
        size: source["Size"].as_u64().unwrap_or(0),
        format: Format::HEPSI.into_iter().find(|f| f.ext() == kind),
        path,
    })
}

/// Only letters and digits, so dots and apostrophes make no difference.
fn plain(text: &str) -> String {
    let key: String = text.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    if key.is_empty() { text.trim().to_lowercase() } else { key }
}

/// Is it the same recording on the same album? The titles are compared by the caller.
fn same(l: &Local, r: &Remote) -> bool {
    let (artist, album) = (plain(&l.artist), plain(&l.album));
    let theirs = plain(&r.album);
    (l.secs <= 0.0 || r.secs <= 0.0 || (l.secs - r.secs).abs() <= 3.0)
        && (album.is_empty() || theirs.is_empty() || album == theirs)
        && (artist.is_empty()
            || r.artists.is_empty()
            || r.artists.iter().map(|a| plain(a)).any(|a| artist.contains(&a) || a.contains(&artist)))
}

/// The last three parts of a path on the server.
fn tail(path: &str) -> String {
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    parts[parts.len().saturating_sub(3)..].join("/").to_lowercase()
}

#[derive(Default)]
struct Plan {
    send: Vec<usize>,
    get: Vec<usize>,
    /// What is known without the songs that are still to be sent or fetched
    known: Vec<Known>,
    /// Gone from one side on purpose
    skipped: usize,
    /// Sent, but Jellyfin has not scanned them yet
    waiting: usize,
    unplayable: usize,
}

/// `again` also brings back songs that were deleted on one side.
fn plan(locals: &[Local], remotes: &[Remote], known: &[Known], again: bool, now: u64) -> Plan {
    let by_path: HashMap<_, _> = locals.iter().enumerate().map(|(i, l)| (l.path.to_string_lossy(), i)).collect();
    let by_id: HashMap<_, _> = remotes.iter().enumerate().map(|(i, r)| (r.id.as_str(), i)).collect();
    let by_tail: HashMap<_, _> = remotes.iter().enumerate().map(|(i, r)| (tail(&r.path), i)).collect();
    let (mut here, mut there) = (vec![false; locals.len()], vec![false; remotes.len()]);
    let (mut lone_locals, mut lone_remotes) = (HashMap::new(), HashMap::new());
    let mut plan = Plan::default();
    for k in known {
        let l = by_path.get(k.path.as_str()).copied();
        let r = k.id.as_ref().and_then(|id| by_id.get(id.as_str()))
            .or_else(|| by_tail.get(&k.sent.as_ref()?.to_lowercase()))
            .copied();
        match (l, r) {
            (Some(l), Some(r)) => {
                (here[l], there[r]) = (true, true);
                plan.known.push(Known { id: Some(remotes[r].id.clone()), ..k.clone() });
            }
            (Some(l), None) => drop(lone_locals.insert(l, k)),
            (None, Some(r)) => drop(lone_remotes.insert(r, k)),
            (None, None) => {}
        }
    }
    // Songs that got to both sides another way, or were renamed since.
    let titles = |names: &mut dyn Iterator<Item = &str>| {
        let mut map = HashMap::<String, Vec<usize>>::new();
        for (i, name) in names.enumerate() {
            map.entry(plain(name)).or_default().push(i);
        }
        map
    };
    let local_titles = titles(&mut locals.iter().map(|l| l.title.as_str()));
    let remote_titles = titles(&mut remotes.iter().map(|r| r.title.as_str()));
    let pair = |l: usize, r: usize| Known {
        path: locals[l].path.to_string_lossy().into_owned(), id: Some(remotes[r].id.clone()), sent: None, at: now,
    };
    for l in 0..locals.len() {
        let found = remote_titles.get(&plain(&locals[l].title)).into_iter().flatten().find(|&&r| same(&locals[l], &remotes[r]));
        if let Some(&r) = found.filter(|_| !here[l]) {
            (here[l], there[r]) = (true, true);
            plan.known.push(pair(l, r));
        }
    }
    for r in 0..remotes.len() {
        let found = local_titles.get(&plain(&remotes[r].title)).into_iter().flatten().find(|&&l| same(&locals[l], &remotes[r]));
        if let Some(&l) = found.filter(|_| !there[r]) {
            there[r] = true;
            plan.known.push(pair(l, r));
        }
    }
    for l in (0..locals.len()).filter(|&l| !here[l]) {
        match lone_locals.get(&l) {
            // A newer file was downloaded once more, so it is wanted.
            Some(k) if locals[l].created <= k.at && (!again || k.id.is_none()) => {
                *(if k.id.is_none() { &mut plan.waiting } else { &mut plan.skipped }) += 1;
                plan.known.push((*k).clone());
            }
            _ => plan.send.push(l),
        }
    }
    for r in (0..remotes.len()).filter(|&r| !there[r]) {
        match lone_remotes.get(&r) {
            Some(k) if !again => {
                plan.skipped += 1;
                plan.known.push(Known { id: Some(remotes[r].id.clone()), ..(*k).clone() });
            }
            _ if remotes[r].format.is_none() => plan.unplayable += 1,
            _ => plan.get.push(r),
        }
    }
    plan
}

// ------------------------------------------------------------- Copying

/// The songs in the music folder. Their tags are mostly known from the last scan.
fn read_locals(medya: &library::Medya, root: &Path) -> Vec<Local> {
    index::load(medya);
    let mut locals = vec![];
    for (path, _, info) in library::music_files(root) {
        let modified = info.as_ref().and_then(|m| m.modified().ok());
        let size = info.as_ref().map_or(0, |m| m.len());
        let known = medya.lock().unwrap().get(&library::song_id(&path))
            .filter(|r| modified.is_some() && r.modified == modified && r.size == size && r.tags.sure > 0.0)
            .map(|r| r.tags.clone());
        let tags = known.or_else(|| library::metadata(&path)).unwrap_or_default();
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        locals.push(Local {
            title: tags.baslik.filter(|t| !t.trim().is_empty()).unwrap_or(name),
            artist: tags.sanatci.unwrap_or_default(),
            album: tags.album.unwrap_or_default(),
            album_artist: tags.album_artist.unwrap_or_default(),
            secs: tags.sure,
            size,
            created: millis(info.and_then(|m| m.created().ok()).or(modified)),
            path,
        });
    }
    locals
}

/// A name every Windows and Linux server can have.
fn clean_name(text: &str, otherwise: &str) -> String {
    let name = downloader::dosya_adi_temizle(text);
    let name = name.trim_matches(['.', ' ']);
    let device = name.split('.').next().unwrap_or("").to_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&device.as_str())
        || (device.len() == 4 && (device.starts_with("COM") || device.starts_with("LPT")) && device.ends_with(|c: char| c.is_ascii_digit()));
    match name {
        "" => otherwise.into(),
        _ if reserved => format!("_{name}"),
        _ => name.into(),
    }
}

/// A place for this file that no other one has. `true` when the same file is there already.
fn free_place(dir: &Path, name: &str, ext: &str, size: u64) -> (PathBuf, bool) {
    let mut n = 1;
    loop {
        let path = dir.join(if n == 1 { format!("{name}.{ext}") } else { format!("{name} ({n}).{ext}") });
        match std::fs::metadata(&path) {
            Ok(m) if m.is_file() && m.len() == size => return (path, true),
            Ok(_) => n += 1,
            Err(_) => return (path, false),
        }
    }
}

/// Copies a song into Jellyfin's folder and answers with its place there.
fn send_song(song: &Local, folder: &Path) -> Result<String, String> {
    let artist = if song.album_artist.is_empty() { &song.artist } else { &song.album_artist };
    let (artist, album) = (clean_name(artist, "Unknown artist"), clean_name(&song.album, "Singles"));
    let dir = folder.join(&artist).join(&album);
    let name = song.path.file_stem().unwrap_or_default().to_string_lossy();
    let ext = song.path.extension().unwrap_or_default().to_string_lossy();
    let failed = |e: std::io::Error| format!("Could not copy to the Jellyfin folder: {e}");
    std::fs::create_dir_all(&dir).map_err(failed)?;
    let (target, there) = free_place(&dir, &name, &ext, song.size);
    if !there {
        // Jellyfin never sees half a song.
        let part = dir.join(PART);
        let copied = std::fs::copy(&song.path, &part).and_then(|_| std::fs::rename(&part, &target));
        if let Err(e) = copied {
            let _ = std::fs::remove_file(&part);
            return Err(failed(e));
        }
    }
    let file = target.file_name().unwrap_or_default().to_string_lossy();
    Ok(format!("{artist}/{album}/{file}"))
}

/// Downloads a song into the music folder. `folder` is the same place as `root`, written so that
/// other programs understand it.
fn get_song(client: &Client, song: &Remote, root: &Path, folder: &Path) -> Result<PathBuf, String> {
    let part = root.join(PART);
    let result = (|| {
        let (status, _) = client.call(&format!("/Items/{}/Download", song.id), None, Some(folder))?;
        if status != 200 {
            return Err(problem(status));
        }
        let size = std::fs::metadata(&part).map_or(0, |m| m.len());
        if size == 0 || (song.size > 0 && size != song.size) {
            return Err(format!("{} did not arrive completely.", song.title));
        }
        let artist = song.artists.first().map(|a| format!("{a} - ")).unwrap_or_default();
        let ext = song.format.map_or("", Format::ext);
        let (target, there) = free_place(root, &clean_name(&format!("{artist}{}", song.title), "Song"), ext, size);
        if !there {
            std::fs::rename(&part, &target).map_err(|e| format!("Could not save {}: {e}", song.title))?;
        }
        Ok(target)
    })();
    let _ = std::fs::remove_file(&part);
    result
}

struct Job {
    config: Config,
    client: Client,
    locals: Vec<Local>,
    remotes: Vec<Remote>,
    plan: Plan,
    root: PathBuf,
}

fn prepare(medya: &library::Medya, folder: &Path, again: bool) -> Result<Job, String> {
    let config = config();
    let client = Client::new(&config)?;
    let root = std::fs::canonicalize(folder).map_err(|_| "Music folder not found")?;
    let remotes = client.songs(&config.user_id)?;
    let locals = read_locals(medya, &root);
    let mut plan = plan(&locals, &remotes, &config.songs, again, now());
    if !config.send || config.folder.is_empty() {
        plan.send.clear();
    }
    if !config.get {
        plan.get.clear();
    }
    Ok(Job { config, client, locals, remotes, plan, root })
}

fn sync(medya: &library::Medya, folder: &Path, again: bool) -> Result<(), String> {
    let Job { config, client, locals, remotes, plan, root } = prepare(medya, folder, again)?;
    let (mut known, mut in_a_row) = (plan.known, 0);
    // Songs that are not moved this time keep what was known about them.
    let mut old: HashMap<String, Known> = config.songs.iter().map(|k| (k.path.clone(), k.clone())).collect();
    for k in &known {
        old.remove(&k.path);
    }
    let keep = |known: &[Known], old: &HashMap<String, Known>| {
        let songs = known.iter().chain(old.values()).cloned().collect();
        change(|c| {
            c.started = true;
            c.songs = songs;
        })
    };
    keep(&known, &old)?;
    progress(|p| p.total = plan.send.len() + plan.get.len());
    let mut problems: Vec<String> = vec![];
    let mut finished = |result: Result<Known, String>, sent: bool| -> bool {
        let good = result.is_ok();
        in_a_row = if good { 0 } else { in_a_row + 1 };
        match result {
            Ok(k) => {
                old.remove(&k.path);
                known.push(k);
            }
            Err(e) => problems.push(e),
        }
        progress(|p| {
            p.done += 1;
            *(if !good { &mut p.failed } else if sent { &mut p.sent } else { &mut p.got }) += 1;
        });
        if known.len() % 25 == 0 {
            let _ = keep(&known, &old);
        }
        // The other songs would most likely fail the same way.
        in_a_row < 5
    };
    let stopped = || STOP.load(Ordering::SeqCst);

    let target = PathBuf::from(&config.folder);
    if !plan.send.is_empty() && !target.is_dir() {
        progress(|p| p.done += plan.send.len() - 1);
        finished(Err(format!("The Jellyfin folder {} cannot be reached.", config.folder)), true);
    } else {
        progress(|p| p.stage = "sending");
        for &l in &plan.send {
            if stopped() {
                break;
            }
            progress(|p| p.song = locals[l].title.clone());
            let result = send_song(&locals[l], &target).map(|sent| Known {
                path: locals[l].path.to_string_lossy().into_owned(), id: None, sent: Some(sent), at: now(),
            });
            if !finished(result, true) {
                break;
            }
        }
    }
    progress(|p| p.stage = "getting");
    for &r in &plan.get {
        if stopped() {
            break;
        }
        progress(|p| p.song = remotes[r].title.clone());
        let result = get_song(&client, &remotes[r], &root, folder).map(|path| {
            if let Some(format) = remotes[r].format {
                library::add(medya, &path, format);
            }
            Known { path: path.to_string_lossy().into_owned(), id: Some(remotes[r].id.clone()), sent: None, at: now() }
        });
        if !finished(result, false) {
            break;
        }
    }
    keep(&known, &old)?;
    if PROGRESS.lock().unwrap_or_else(|e| e.into_inner()).sent > 0 {
        progress(|p| p.stage = "scanning");
        // Only an administrator may start a scan. Jellyfin also scans by itself.
        match client.call("/Library/Refresh", Some(&Value::Null), None) {
            Ok((200..=299, _)) => {}
            Ok((401 | 403, _)) => problems.push(
                "The songs are in the Jellyfin folder, but this user may not start a scan. They appear after the next scan of the server.".into(),
            ),
            Ok((status, _)) => problems.push(problem(status)),
            Err(e) => problems.push(e),
        }
    }
    match problems.into_iter().next() {
        Some(first) => Err(first),
        None => Ok(()),
    }
}

// ------------------------------------------------------------- Requests of the page

#[derive(Deserialize)]
struct SignIn {
    url: String,
    user: String,
    password: String,
}

#[derive(Deserialize)]
struct Choices {
    klasor: PathBuf,
    folder: String,
    send: bool,
    get: bool,
    auto: bool,
}

#[derive(Deserialize)]
struct Start {
    klasor: PathBuf,
    /// Also bring back songs that were deleted on one side
    #[serde(default)]
    again: bool,
    /// Started by the page and not by the user
    #[serde(default)]
    auto: bool,
}

fn status() -> Value {
    let c = config();
    let p = PROGRESS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    json!({
        "connected": !c.key.is_empty(), "url": c.url, "server": c.server, "user": c.user, "folder": c.folder,
        "places": c.places, "send": c.send, "get": c.get, "auto": c.auto, "started": c.started, "progress": p,
    })
}

fn connect(body: SignIn) -> Result<(), String> {
    let url = clean_url(&body.url).ok_or("Enter the address of your Jellyfin server, such as http://192.168.1.10:8096.")?;
    let mut device = config().device;
    if device.is_empty() {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(&(std::time::SystemTime::now(), std::process::id()), &mut hash);
        device = format!("vinyra-{:016x}", std::hash::Hasher::finish(&hash));
    }
    let mut client = Client { url: url.clone(), device: device.clone(), key: String::new() };
    let info = client.json("/System/Info/Public", None)?;
    let server_id = info["Id"].as_str().filter(|id| !id.is_empty()).ok_or("There is no Jellyfin server at this address.")?;
    let login = json!({ "Username": body.user.trim(), "Pw": body.password });
    let (status, data) = client.call("/Users/AuthenticateByName", Some(&login), None)?;
    let answer: Value = match status {
        200 => serde_json::from_slice(&data).unwrap_or_default(),
        401 => return Err("The user name or password is wrong.".into()),
        _ => return Err(problem(status)),
    };
    let (Some(key), Some(user_id)) = (answer["AccessToken"].as_str(), answer["User"]["Id"].as_str()) else {
        return Err("Jellyfin gave an answer that Vinyra cannot read.".into());
    };
    client.key = key.into();
    // Only an administrator can see these.
    let places = client.json("/Library/VirtualFolders", None).ok().map_or(vec![], |rows| {
        rows.as_array().into_iter().flatten()
            .filter(|row| row["CollectionType"] == "music")
            .flat_map(|row| row["Locations"].as_array().into_iter().flatten())
            .filter_map(|place| Some(place.as_str()?.to_string()))
            .collect()
    });
    let locked = lock_key(key).ok_or("Windows could not protect the sign-in.")?;
    change(|c| {
        if c.server_id != server_id {
            // Nothing is known about another server.
            *c = Config { send: true, get: true, auto: true, ..Default::default() };
        }
        c.url = url;
        c.server = info["ServerName"].as_str().unwrap_or("Jellyfin").into();
        c.server_id = server_id.into();
        c.user = answer["User"]["Name"].as_str().unwrap_or(body.user.trim()).into();
        c.user_id = user_id.into();
        c.key = locked;
        c.device = device;
        c.places = places;
    })
}

fn disconnect() -> Result<(), String> {
    if let Ok(client) = Client::new(&config()) {
        let _ = client.call("/Sessions/Logout", Some(&Value::Null), None);
    }
    change(|c| c.key.clear())
}

/// Can Vinyra write there, and is it another folder than the music folder?
fn check_folder(folder: &str, music: &Path) -> Result<(), String> {
    let path = Path::new(folder);
    if !path.is_absolute() {
        return Err(r"Enter a full folder path, such as \\server\music or Z:\Music.".into());
    }
    let real = std::fs::canonicalize(path).ok().filter(|p| p.is_dir()).ok_or("This folder cannot be reached from this computer.")?;
    if let Ok(music) = std::fs::canonicalize(music) {
        if real.starts_with(&music) || music.starts_with(&real) {
            return Err("This is the same place as your music folder. Jellyfin already sees songs there, so nothing has to be sent.".into());
        }
    }
    let probe = real.join(PART);
    std::fs::write(&probe, b"").map_err(|e| format!("Vinyra cannot write into this folder: {e}"))?;
    let _ = std::fs::remove_file(probe);
    Ok(())
}

fn choose(body: Choices) -> Result<(), String> {
    let folder = body.folder.trim().trim_matches('"').to_string();
    let changed = folder != config().folder;
    if changed && !folder.is_empty() {
        check_folder(&folder, &body.klasor)?;
    }
    change(|c| {
        if changed {
            // Songs that were sent into another folder and never seen by Jellyfin are sent again.
            c.songs.retain(|k| k.id.is_some());
        }
        c.folder = folder;
        c.send = body.send;
        c.get = body.get;
        c.auto = body.auto;
    })
}

fn running() -> bool {
    PROGRESS.lock().unwrap_or_else(|e| e.into_inner()).running
}

fn check(medya: &library::Medya, body: &Start) -> Result<Value, String> {
    let job = prepare(medya, &body.klasor, body.again)?;
    let bytes = |sizes: &mut dyn Iterator<Item = u64>| sizes.sum::<u64>();
    Ok(json!({
        "send": job.plan.send.len(), "get": job.plan.get.len(),
        "sendBytes": bytes(&mut job.plan.send.iter().map(|&l| job.locals[l].size)),
        "getBytes": bytes(&mut job.plan.get.iter().map(|&r| job.remotes[r].size)),
        "skipped": job.plan.skipped, "waiting": job.plan.waiting, "unplayable": job.plan.unplayable,
    }))
}

/// Answers whether it was started.
fn start(medya: library::Medya, body: Start) -> bool {
    let c = config();
    if body.auto && !(c.auto && c.started && !c.key.is_empty()) {
        return false;
    }
    {
        let mut p = PROGRESS.lock().unwrap_or_else(|e| e.into_inner());
        if p.running {
            return false;
        }
        *p = Progress { running: true, stage: "comparing", ..Default::default() };
    }
    STOP.store(false, Ordering::SeqCst);
    thread::spawn(move || {
        let work = std::panic::AssertUnwindSafe(|| sync(&medya, &body.klasor, body.again));
        let result = std::panic::catch_unwind(work).unwrap_or_else(|_| Err("The sync stopped because of an error.".into()));
        progress(|p| {
            p.running = false;
            p.stage = "";
            p.error = result.err();
        });
    });
    true
}

pub(super) fn handle(app: &Uygulama, mut req: Request, action: &str) {
    if *req.method() == Method::Get {
        return super::json(req, &status());
    }
    let body = match govde_oku::<Value>(&mut req) {
        Ok(body) => body,
        Err(e) => return hata(req, 400, &e),
    };
    fn read<T: for<'de> Deserialize<'de>>(body: Value) -> Result<T, String> {
        serde_json::from_value(body).map_err(|e| format!("Invalid request: {e}"))
    }
    let busy = action != "stop" && running();
    let downloading = app.durum.lock().unwrap().calisiyor;
    let (action, medya) = (action.to_string(), Arc::clone(&app.medya));
    // The server may be slow or away.
    thread::spawn(move || {
        let result = match action.as_str() {
            "stop" => {
                STOP.store(true, Ordering::SeqCst);
                Ok(status())
            }
            // Asked again by the page when the running one is done.
            "sync" if busy => Ok(json!({ "started": false, "busy": true })),
            _ if busy => Err("Wait until the sync with Jellyfin is done, or stop it.".into()),
            // Songs that are still being downloaded are not complete.
            "sync" | "check" if downloading => Err("Songs are still downloading. Sync when they are done.".into()),
            "connect" => read(body).and_then(connect).map(|_| status()),
            "disconnect" => disconnect().map(|_| status()),
            "settings" => read(body).and_then(choose).map(|_| status()),
            "check" => read(body).and_then(|body| check(&medya, &body)),
            "sync" => read(body).map(|body| json!({ "started": start(medya, body) })),
            _ => Err("Not found".into()),
        };
        match result {
            Ok(answer) => super::json(req, &answer),
            Err(e) => hata(req, 400, &e),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(name: &str, created: u64) -> Local {
        Local {
            path: format!("C:/m/{name}.opus").into(), title: name.into(), artist: "Band, Guest".into(), album: "Disc".into(),
            album_artist: "Band".into(), secs: 200.0, size: 5, created,
        }
    }

    fn remote(id: &str, name: &str) -> Remote {
        Remote {
            id: id.into(), path: format!("/music/Band/Disc/{name}.opus"), title: name.into(), artists: vec!["Band".into()],
            album: "Disc".into(), secs: 201.0, size: 5, format: Some(Format::Opus),
        }
    }

    fn known(name: &str, id: Option<&str>, sent: Option<&str>) -> Known {
        Known { path: format!("C:/m/{name}.opus"), id: id.map(Into::into), sent: sent.map(Into::into), at: 100 }
    }

    #[test]
    fn songs_go_both_ways() {
        let p = plan(&[local("Both", 1), local("Here", 1)], &[remote("a", "both!"), remote("b", "There")], &[], false, 9);
        assert_eq!((p.send, p.get), (vec![1], vec![1]));
        assert_eq!(p.known, [Known { at: 9, ..known("Both", Some("a"), None) }]);
        // Another recording with the same name
        let long = Remote { secs: 300.0, ..remote("a", "Both") };
        let p = plan(&[local("Both", 1)], &[long], &[], false, 9);
        assert_eq!((p.send, p.get), (vec![0], vec![0]));
        let ogg = Remote { format: None, ..remote("a", "Ogg") };
        let p = plan(&[], &[ogg], &[], false, 9);
        assert_eq!((p.get.len(), p.unplayable), (0, 1));
    }

    #[test]
    fn deleted_songs_stay_deleted() {
        let songs = [known("Here", Some("x"), None), known("There", Some("b"), None), known("Gone", Some("z"), None)];
        let (l, r) = ([local("Here", 1)], [remote("b", "There")]);
        let p = plan(&l, &r, &songs, false, 9);
        assert_eq!((p.send.len(), p.get.len(), p.skipped), (0, 0, 2));
        assert_eq!(p.known, songs[..2]);
        let p = plan(&l, &r, &songs, true, 9);
        assert_eq!((p.send.len(), p.get.len(), p.skipped), (1, 1, 0));
        // Downloaded again after it was deleted there
        let p = plan(&[local("Here", 200)], &r, &songs, false, 9);
        assert_eq!(p.send, [0]);
    }

    #[test]
    fn sent_songs_are_recognized() {
        let songs = [known("Song", None, Some("Band/Disc/Song.opus"))];
        // Not scanned yet
        let p = plan(&[local("Song", 1)], &[], &songs, true, 9);
        assert_eq!((p.send.len(), p.waiting), (0, 1));
        // Jellyfin may give it another title.
        let renamed = Remote { title: "Other".into(), ..remote("a", "Song") };
        let p = plan(&[local("Song", 1)], &[renamed], &songs, false, 9);
        assert_eq!((p.send.len(), p.get.len()), (0, 0));
        assert_eq!(p.known[0].id.as_deref(), Some("a"));
    }

    #[test]
    fn reads_addresses() {
        for text in ["192.168.1.5:8096", " http://192.168.1.5:8096/web/#/home.html", "http://192.168.1.5:8096/web/index.html#!/home", "http://192.168.1.5:8096/web/"] {
            assert_eq!(clean_url(text).as_deref(), Some("http://192.168.1.5:8096"), "{text}");
        }
        assert_eq!(clean_url("https://a.example/jellyfin/").as_deref(), Some("https://a.example/jellyfin"));
        for text in ["", "ftp://a", "http://a\"b", "http://a b", "http://user:pass@a"] {
            assert_eq!(clean_url(text), None, "{text}");
        }
    }

    #[test]
    fn the_key_is_not_readable_in_the_file() {
        let locked = lock_key("secret-token").unwrap();
        assert_eq!(unlock_key(&locked).as_deref(), Some("secret-token"));
        assert!(!cfg!(windows) || !locked.contains(&"secret-token".bytes().map(|b| format!("{b:02x}")).collect::<String>()));
        assert_eq!(unlock_key("zz"), None);
        assert_eq!(unlock_key(""), None);
    }

    #[test]
    fn copies_into_artist_and_album_folders() {
        let dir = std::env::temp_dir().join(format!("vinyra-jellyfin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Şarkı.opus");
        std::fs::write(&file, b"12345").unwrap();
        let song = Local { path: file, album: "AC/DC: Live?".into(), album_artist: "Aux".into(), ..local("Şarkı", 1) };
        let folder = dir.join("server");
        assert_eq!(send_song(&song, &folder).unwrap(), "_Aux/AC DC Live/Şarkı.opus");
        // Once more changes nothing, and another file with that name is not replaced.
        assert_eq!(send_song(&song, &folder).unwrap(), "_Aux/AC DC Live/Şarkı.opus");
        std::fs::write(&song.path, b"123456").unwrap();
        let song = Local { size: 6, ..song };
        assert_eq!(send_song(&song, &folder).unwrap(), "_Aux/AC DC Live/Şarkı (2).opus");
        assert_eq!(std::fs::read_dir(folder.join("_Aux/AC DC Live")).unwrap().count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
