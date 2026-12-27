//! The open music catalogs of Deezer and Apple: opens their links, searches for new music
//! and gives songs the cover and details of the service that comes first in Settings.

use crate::downloader::{self, Acilim, AlbumTrack, Gorev, ListeBilgisi, MuzikAdayi, SongInfo};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BROWSER: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";

/// Answers of the catalogs, because the same album is often looked up again a moment later.
struct Answer {
    url: String,
    time: Instant,
    size: usize,
    data: Arc<Value>,
}
static RECENT: Mutex<Vec<Answer>> = Mutex::new(Vec::new());
const KEPT: usize = 8_000_000;

fn curl() -> std::process::Command {
    let mut cmd = downloader::komut("curl.exe");
    cmd.args(["-fsSLg", "--compressed", "--proto", "=https", "--proto-redir", "=https", "--max-time", "15"])
        .stdin(std::process::Stdio::null());
    cmd
}

/// Reads an address of one of the catalogs.
pub fn fetch(url: &str) -> Option<Arc<Value>> {
    let recent = || RECENT.lock().unwrap_or_else(|e| e.into_inner());
    {
        let mut recent = recent();
        recent.retain(|a| a.time.elapsed() < Duration::from_secs(30 * 60));
        if let Some(answer) = recent.iter().find(|a| a.url == url) {
            return Some(answer.data.clone());
        }
    }
    for turn in 0..3 {
        let out = curl().arg(url).output().ok()?;
        let data: Value = serde_json::from_slice(&out.stdout).ok()?;
        // Deezer allows 50 questions in 5 seconds.
        if data["error"]["code"] == 4 && turn < 2 {
            std::thread::sleep(Duration::from_millis(1500));
            continue;
        }
        if data.get("error").is_some() {
            return None;
        }
        let data = Arc::new(data);
        let mut recent = recent();
        recent.insert(0, Answer { url: url.into(), time: Instant::now(), size: out.stdout.len(), data: data.clone() });
        // The newest answers that fit.
        let mut total = 0;
        recent.retain(|a| {
            total += a.size;
            total <= KEPT
        });
        return Some(data);
    }
    None
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_string()
}
fn number(v: &Value) -> u32 {
    v.as_f64().unwrap_or(0.0).round() as u32
}
fn filled(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}
fn encode(s: &str) -> String {
    downloader::yuzde_kodla(s)
}
fn rows(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
/// Apple puts the size of the picture in its address.
fn apple_cover(url: &Value) -> Option<String> {
    let url = url.as_str()?;
    let (start, name) = url.rsplit_once('/')?;
    Some(match name.strip_prefix("100x100") {
        Some(rest) => format!("{start}/1000x1000{rest}"),
        None => url.to_string(),
    })
}

/// A song as a catalog describes it.
#[derive(Clone, Default)]
struct Song {
    id: String,
    title: String,
    artist: String,
    album: String,
    album_id: String,
    album_artist: String,
    cover: Option<String>,
    duration: u32,
    track: u32,
    disc: u32,
    explicit: bool,
}

fn deezer_song(v: &Value) -> Song {
    let mut names: Vec<String> = Vec::new();
    for name in rows(&v["contributors"]).chain([&v["artist"]]).map(|a| text(&a["name"])) {
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    Song {
        id: v["id"].to_string(),
        title: text(&v["title"]),
        artist: names.join(", "),
        album: text(&v["album"]["title"]),
        album_id: v["album"]["id"].as_u64().map(|id| id.to_string()).unwrap_or_default(),
        album_artist: text(&v["artist"]["name"]),
        cover: filled(text(&v["album"]["cover_xl"])),
        duration: number(&v["duration"]),
        track: number(&v["track_position"]),
        disc: number(&v["disk_number"]),
        explicit: v["explicit_lyrics"] == true,
    }
}

fn apple_song(v: &Value) -> Song {
    let artist = text(&v["artistName"]);
    Song {
        id: v["trackId"].to_string(),
        title: text(&v["trackName"]),
        album: text(&v["collectionName"]),
        album_id: v["collectionId"].as_u64().map(|id| id.to_string()).unwrap_or_default(),
        album_artist: filled(text(&v["collectionArtistName"])).unwrap_or_else(|| artist.clone()),
        artist,
        cover: apple_cover(&v["artworkUrl100"]),
        duration: number(&v["trackTimeMillis"]) / 1000,
        track: number(&v["trackNumber"]),
        disc: number(&v["discNumber"]),
        explicit: v["trackExplicitness"] == "explicit",
    }
}
fn apple_songs(data: &Value) -> Vec<Song> {
    rows(&data["results"]).filter(|r| r["kind"] == "song").map(apple_song).collect()
}

/// An album on Deezer with all of its songs. Its own answer stops after a few of them.
pub fn deezer_album(id: u64) -> Option<Value> {
    let mut album = (*fetch(&format!("https://api.deezer.com/album/{id}"))?).clone();
    let have = album["tracks"]["data"].as_array().map_or(0, Vec::len) as u32;
    if have < number(&album["nb_tracks"]) || album["tracks"]["data"][0].get("track_position").is_none() {
        if let Some(all) = fetch(&format!("https://api.deezer.com/album/{id}/tracks?limit=500")) {
            album["tracks"] = (*all).clone();
        }
    }
    Some(album)
}

// ------------------------------------------------------------- Links

#[derive(Debug, PartialEq)]
struct Link {
    service: &'static str,
    /// "track", "album" or "playlist"
    kind: &'static str,
    id: String,
    /// Apple has a shop for each country.
    country: String,
}

fn host_and_path(url: &str) -> Option<(&str, &str)> {
    let rest = url.trim().strip_prefix("https://").or_else(|| url.trim().strip_prefix("http://"))?;
    Some(rest.split_once('/').unwrap_or((rest, "")))
}

/// Is this a link of Deezer or Apple Music?
pub fn is_link(url: &str) -> bool {
    host_and_path(url).is_some_and(|(host, _)| {
        let host = host.to_ascii_lowercase();
        ["deezer.com", "deezer.page.link", "dzr.page.link", "music.apple.com", "itunes.apple.com"]
            .iter()
            .any(|known| host == *known || host.ends_with(&format!(".{known}")))
    })
}

fn read_link(url: &str) -> Option<Link> {
    let (host, rest) = host_and_path(url)?;
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let parts: Vec<&str> = path.split(['/', '#']).filter(|p| !p.is_empty()).collect();
    let kind = |word: &str| Some(match word {
        "track" | "song" => "track",
        "album" => "album",
        "playlist" => "playlist",
        _ => return None,
    });
    let at = parts.iter().position(|p| kind(p).is_some())?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if host.to_ascii_lowercase().ends_with("deezer.com") {
        let id = parts.get(at + 1).filter(|id| digits(id))?.to_string();
        return Some(Link { service: "deezer", kind: kind(parts[at])?, id, country: String::new() });
    }
    let country = parts.first().filter(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_alphabetic())).unwrap_or(&"us").to_lowercase();
    let last = parts.last().filter(|_| parts.len() > at + 1)?;
    let id = last.strip_prefix("id").filter(|id| digits(id)).unwrap_or(last).to_string();
    // The link of a song is the link of its album with the song at the end.
    let song = query.split(['&', '#']).find_map(|q| q.strip_prefix("i=")).filter(|id| digits(id));
    if let Some(song) = song {
        return Some(Link { service: "apple", kind: "track", id: song.to_string(), country });
    }
    let kind = kind(parts[at])?;
    let valid = if kind == "playlist" {
        id.starts_with("pl.") && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    } else {
        digits(&id)
    };
    valid.then_some(Link { service: "apple", kind, id, country })
}

/// Where a short link such as link.deezer.com leads.
fn follow(url: &str) -> Option<String> {
    let out = curl()
        .args(["-A", BROWSER, "--max-redirs", "6", "-o", if cfg!(windows) { "NUL" } else { "/dev/null" }, "-w", "%{url_effective}"])
        .arg(url)
        .output()
        .ok()?;
    let end = String::from_utf8_lossy(&out.stdout).trim().to_string();
    is_link(&end).then_some(end)
}

/// The songs behind a link, and the list they are in.
struct Opened {
    songs: Vec<Song>,
    list: Option<ListeBilgisi>,
    note: Option<String>,
}

/// Opens a song, album or playlist of Deezer or Apple Music.
pub fn open(task: &Gorev) -> Result<Acilim, String> {
    let link = read_link(&task.arama)
        .or_else(|| read_link(&follow(&task.arama)?))
        .ok_or("This link is not a song, an album or a playlist.")?;
    let name = if link.service == "deezer" { "Deezer" } else { "Apple Music" };
    let opened = match (link.service, link.kind) {
        ("deezer", _) => open_deezer(&link),
        (_, "playlist") => open_apple_playlist(&link),
        _ => open_apple(&link),
    }
    .ok_or_else(|| format!("Could not open the {name} link. It may be private or wrong."))?;
    let album = opened.list.as_ref().filter(|l| l.album).map(|l| l.ad.clone());
    let mut songs: Vec<Gorev> = Vec::new();
    let mut lines = std::collections::HashSet::new();
    for s in opened.songs {
        if s.title.is_empty() {
            continue;
        }
        let first = s.artist.split(',').next().unwrap_or("").trim();
        let mut search = format!("{first} {}", s.title).trim().to_string();
        if !lines.insert(search.clone()) {
            // The same song on another album, or the same song twice.
            search = format!("{search} {}", s.album).trim().to_string();
            if !lines.insert(search.clone()) {
                continue;
            }
        }
        let shown = if s.artist.is_empty() { s.title.clone() } else { format!("{} - {}", s.artist, s.title) };
        songs.push(Gorev {
            album_track: album.as_ref().map(|album| AlbumTrack {
                album: album.clone(), album_artist: s.album_artist.clone(),
                title: s.title.clone(), artist: s.artist.clone(),
                track: s.track, disc: s.disc, cover: s.cover.clone(), duration: s.duration,
            }),
            info: Some(SongInfo {
                title: s.title, artist: s.artist, album: s.album, cover: s.cover, duration: s.duration,
            }),
            platform: Some(link.service.into()),
            satir: format!("{search} {}", task.format.ext()),
            arama: search,
            dosya_adi: filled(downloader::dosya_adi_temizle(&shown)),
            baslik: Some(shown),
            ..Gorev::new(task.format)
        });
    }
    if songs.is_empty() {
        return Err("No songs were found behind this link.".into());
    }
    Ok(Acilim { sarkilar: songs, uyari: opened.note, liste: opened.list })
}

fn open_deezer(link: &Link) -> Option<Opened> {
    let Link { id, kind, .. } = link;
    if *kind == "track" {
        let song = deezer_song(&*fetch(&format!("https://api.deezer.com/track/{id}"))?);
        return Some(Opened { songs: vec![song], list: None, note: None });
    }
    if *kind == "album" {
        let data = deezer_album(id.parse().ok()?)?;
        let main: Vec<String> = rows(&data["contributors"]).filter(|c| c["role"] == "Main").map(|c| text(&c["name"])).collect();
        let album_artist = if main.is_empty() { text(&data["artist"]["name"]) } else { main.join(", ") };
        let (name, cover) = (text(&data["title"]), filled(text(&data["cover_xl"])));
        let songs = rows(&data["tracks"]["data"]).enumerate().map(|(i, v)| {
            let song = deezer_song(v);
            Song {
                album: name.clone(),
                album_artist: album_artist.clone(),
                cover: cover.clone(),
                track: if song.track > 0 { song.track } else { i as u32 + 1 },
                disc: song.disc.max(1),
                ..song
            }
        }).collect();
        return Some(Opened {
            songs,
            list: Some(ListeBilgisi { ad: name, album: true, aciklama: String::new(), kapak: cover, kaynak: format!("deezer:{id}") }),
            note: None,
        });
    }
    let data = fetch(&format!("https://api.deezer.com/playlist/{id}"))?;
    let total = number(&data["nb_tracks"]) as usize;
    let mut songs: Vec<Song> = Vec::new();
    let mut at = 0;
    while at < total.min(5000) {
        let Some(part) = fetch(&format!("https://api.deezer.com/playlist/{id}/tracks?index={at}&limit=500")) else { break };
        let count = rows(&part["data"]).count();
        if count == 0 {
            break;
        }
        songs.extend(rows(&part["data"]).map(deezer_song));
        at += count;
    }
    let note = (at < total).then(|| format!("Deezer only gave {at} of the {total} songs of this playlist."));
    Some(Opened {
        songs,
        list: Some(ListeBilgisi {
            ad: text(&data["title"]), album: false, aciklama: text(&data["description"]),
            kapak: filled(text(&data["picture_xl"])), kaynak: format!("deezer:{id}"),
        }),
        note,
    })
}

fn open_apple(link: &Link) -> Option<Opened> {
    let Link { id, country, .. } = link;
    let data = fetch(&format!("https://itunes.apple.com/lookup?id={id}&entity=song&limit=200&country={country}"))?;
    let mut songs = apple_songs(&data);
    if link.kind == "track" {
        songs.truncate(1);
        return (!songs.is_empty()).then_some(Opened { songs, list: None, note: None });
    }
    let album = rows(&data["results"]).find(|r| r["wrapperType"] == "collection")?;
    let (name, artist, cover) = (text(&album["collectionName"]), text(&album["artistName"]), apple_cover(&album["artworkUrl100"]));
    for song in &mut songs {
        song.album = name.clone();
        song.album_artist = artist.clone();
        song.cover = cover.clone();
    }
    Some(Opened {
        songs,
        list: Some(ListeBilgisi { ad: name, album: true, aciklama: String::new(), kapak: cover, kaynak: format!("apple:{id}") }),
        note: None,
    })
}

/// Playlists are only on the public web page, which has its data in one block.
fn open_apple_playlist(link: &Link) -> Option<Opened> {
    let Link { id, country, .. } = link;
    let out = curl().args(["-A", BROWSER]).arg(format!("https://music.apple.com/{country}/playlist/{id}")).output().ok()?;
    read_apple_playlist(&String::from_utf8_lossy(&out.stdout), id)
}

fn read_apple_playlist(page: &str, id: &str) -> Option<Opened> {
    let (_, rest) = page.split_once("id=\"serialized-server-data\"")?;
    let block = rest.split_once('>')?.1.split_once("</script>")?.0;
    let data: Value = serde_json::from_str(block).ok()?;
    let data = data.get(0).unwrap_or(&data);
    let sections = data["data"][0]["data"]["sections"].as_array()?;
    let items = |kind: &str| -> Vec<&Value> {
        sections.iter().filter(|s| s["itemKind"] == kind).flat_map(|s| rows(&s["items"])).collect()
    };
    let picture = |v: &Value| {
        Some(v["artwork"]["dictionary"]["url"].as_str()?.replace("{w}", "1000").replace("{h}", "1000").replace("{f}", "jpg"))
    };
    let songs: Vec<Song> = items("trackLockup").into_iter().map(|v| {
        let names: Vec<String> = rows(&v["subtitleLinks"]).map(|l| text(&l["title"])).filter(|n| !n.is_empty()).collect();
        Song {
            title: text(&v["title"]),
            artist: if names.is_empty() { text(&v["artistName"]) } else { names.join(", ") },
            album: text(&v["tertiaryLinks"][0]["title"]),
            cover: picture(v),
            duration: number(&v["duration"]) / 1000,
            ..Default::default()
        }
    }).collect();
    let head = items("containerDetailHeaderLockup").into_iter().next()?;
    let total = number(&head["trackCount"]) as usize;
    let note = (total > songs.len()).then(|| format!("Apple Music's public page only shows {} of the {total} songs of this playlist.", songs.len()));
    Some(Opened {
        songs,
        list: Some(ListeBilgisi {
            ad: text(&head["title"]), album: false,
            aciklama: text(&head["modalPresentationDescriptor"]["paragraphText"]),
            kapak: picture(head), kaynak: format!("apple:{id}"),
        }),
        note,
    })
}

// ------------------------------------------------------------- Search

/// Songs of one catalog for a search, as candidates for the matcher.
pub fn songs(service: &str, query: &str) -> Vec<MuzikAdayi> {
    let q = encode(query);
    let found = if service == "deezer" {
        fetch(&format!("https://api.deezer.com/search/track?limit=15&q={q}"))
            .map(|d| rows(&d["data"]).map(deezer_song).collect::<Vec<_>>())
    } else {
        fetch(&format!("https://itunes.apple.com/search?entity=song&limit=15&term={q}")).map(|d| apple_songs(&d))
    };
    found.unwrap_or_default().into_iter().map(|s| MuzikAdayi {
        id: s.id, baslik: s.title, acik: s.explicit, sanatci: s.artist, album: s.album, kapak: s.cover, sure: s.duration,
    }).collect()
}

fn song_json(service: &str, s: Song) -> Value {
    json!({
        "id": format!("{service}:{}", s.id), "source": service, "title": s.title, "artist": s.artist,
        "album": s.album, "album_id": s.album_id, "cover": s.cover, "duration": s.duration, "explicit": s.explicit,
    })
}
fn album_json(service: &str, id: &Value, name: String, artist: String, cover: Option<String>, count: &Value, date: &Value) -> Value {
    json!({
        "id": id, "source": service, "name": name, "artist": artist, "cover": cover, "count": number(count),
        "year": text(date).get(..4).and_then(|y| y.parse::<u32>().ok()).unwrap_or(0),
    })
}
fn deezer_albums(data: &Value, artist: &str) -> Vec<Value> {
    rows(&data["data"]).map(|a| album_json(
        "deezer", &a["id"], text(&a["title"]),
        filled(text(&a["artist"]["name"])).unwrap_or_else(|| artist.to_string()),
        filled(text(&a["cover_xl"])), &a["nb_tracks"], &a["release_date"],
    )).collect()
}

/// What one service knows about the typed text: songs, albums and artists.
pub fn find(service: &str, query: &str) -> Option<Value> {
    let q = encode(query);
    match service {
        "deezer" => {
            let ask = |kind: &str, limit: u32| fetch(&format!("https://api.deezer.com/search/{kind}?limit={limit}&q={q}"));
            let (songs, albums, artists) = std::thread::scope(|s| {
                let albums = s.spawn(|| ask("album", 20));
                let artists = s.spawn(|| ask("artist", 8));
                (ask("track", 40), albums.join().ok().flatten(), artists.join().ok().flatten())
            });
            if songs.is_none() && albums.is_none() && artists.is_none() {
                return None;
            }
            let list = |d: &Option<Arc<Value>>| d.as_ref().map(|d| (**d).clone()).unwrap_or_default();
            Some(json!({
                "songs": rows(&list(&songs)["data"]).map(|v| song_json(service, deezer_song(v))).collect::<Vec<_>>(),
                "albums": deezer_albums(&list(&albums), ""),
                "artists": rows(&list(&artists)["data"]).map(|a| json!({
                    "id": a["id"], "source": service, "name": a["name"], "cover": a["picture_xl"], "fans": a["nb_fan"],
                })).collect::<Vec<_>>(),
            }))
        }
        // One question for each search, because Apple allows about 20 in a minute.
        "apple" => {
            let data = fetch(&format!("https://itunes.apple.com/search?entity=song&limit=50&term={q}"))?;
            let mut albums: Vec<Value> = Vec::new();
            for r in rows(&data["results"]).filter(|r| r["kind"] == "song") {
                if !albums.iter().any(|a| a["id"] == r["collectionId"]) {
                    let song = apple_song(r);
                    albums.push(album_json(service, &r["collectionId"], song.album, song.album_artist, song.cover, &r["trackCount"], &r["releaseDate"]));
                }
            }
            Some(json!({
                "songs": apple_songs(&data).into_iter().map(|s| song_json(service, s)).collect::<Vec<_>>(),
                "albums": albums, "artists": [],
            }))
        }
        "youtube" => {
            let found = downloader::music_search(query);
            Some(json!({
                "songs": found.into_iter().map(|c| song_json(service, Song {
                    id: c.id, title: c.baslik, artist: c.sanatci, album: c.album, cover: c.kapak,
                    duration: c.sure, explicit: c.acik, ..Default::default()
                })).collect::<Vec<_>>(),
                "albums": [], "artists": [],
            }))
        }
        _ => None,
    }
}

/// The albums and best known songs of an artist on Deezer.
pub fn artist(id: u64, name: &str) -> Option<Value> {
    let ask = |what: &str| fetch(&format!("https://api.deezer.com/artist/{id}/{what}"));
    let (songs, albums) = std::thread::scope(|s| {
        let albums = s.spawn(|| ask("albums?limit=200"));
        (ask("top?limit=50"), albums.join().ok().flatten())
    });
    if songs.is_none() && albums.is_none() {
        return None;
    }
    Some(json!({
        "songs": songs.iter().flat_map(|d| rows(&d["data"])).map(|v| song_json("deezer", deezer_song(v))).collect::<Vec<_>>(),
        "albums": albums.map(|d| deezer_albums(&d, name)).unwrap_or_default(),
    }))
}

/// Albums or songs in the form the album pages read. `None` without an answer.
pub fn lookup(service: &str, id: Option<u64>, songs: bool, term: &str) -> Option<Value> {
    if service == "deezer" {
        return match id {
            Some(id) => deezer_album(id),
            None => fetch(&format!("https://api.deezer.com/search/{}?q={}", if songs { "track" } else { "album" }, encode(term)))
                .map(|d| (*d).clone()),
        };
    }
    let data = match id {
        Some(id) => fetch(&format!("https://itunes.apple.com/lookup?id={id}&entity=song&limit=200")),
        None => fetch(&format!(
            "https://itunes.apple.com/search?entity={}&limit=20&term={}",
            if songs { "song" } else { "album" }, encode(term)
        )),
    }?;
    Some(data["results"].clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_links() {
        let link = |service, kind, id: &str, country: &str| Some(Link { service, kind, id: id.into(), country: country.into() });
        for (url, want) in [
            ("https://www.deezer.com/en/track/3135556?utm=x", link("deezer", "track", "3135556", "")),
            ("https://www.deezer.com/album/302127", link("deezer", "album", "302127", "")),
            ("https://deezer.com/tr/playlist/3155776842", link("deezer", "playlist", "3155776842", "")),
            ("https://www.deezer.com/artist/27", None),
            ("https://link.deezer.com/s/30abc", None),
            ("https://music.apple.com/tr/album/get-lucky/617154241?i=617154366&uo=4", link("apple", "track", "617154366", "tr")),
            ("https://music.apple.com/us/album/random-access-memories/617154241", link("apple", "album", "617154241", "us")),
            ("https://music.apple.com/us/song/get-lucky/617154366", link("apple", "track", "617154366", "us")),
            ("https://itunes.apple.com/us/album/id617154241", link("apple", "album", "617154241", "us")),
            ("https://music.apple.com/us/playlist/top-100-global/pl.d25f5d11", link("apple", "playlist", "pl.d25f5d11", "us")),
            ("https://music.apple.com/us/artist/daft-punk/5468295", None),
        ] {
            assert_eq!(read_link(url), want, "{url}");
        }
        assert!(is_link("https://link.deezer.com/s/30abc") && is_link("https://deezer.page.link/x"));
        assert!(!is_link("https://notdeezer.com/track/1") && !is_link("deezer"));
    }

    #[test]
    fn reads_an_apple_playlist() {
        let song = json!({
            "title": "Song", "artistName": "A & B", "subtitleLinks": [{"title": "A"}, {"title": "B"}],
            "tertiaryLinks": [{"title": "Disc"}], "duration": 241562,
            "artwork": {"dictionary": {"url": "https://is1-ssl.mzstatic.com/image/thumb/a.jpg/{w}x{h}bb.{f}"}},
        });
        let data = json!({"data": [{"data": {"sections": [
            {"itemKind": "containerDetailHeaderLockup", "items": [{"title": "Hits", "trackCount": 3}]},
            {"itemKind": "trackLockup", "items": [song]},
        ]}}]});
        let page = format!("<script type=\"application/json\" id=\"serialized-server-data\">{data}</script>");
        let list = read_apple_playlist(&page, "pl.x").unwrap();
        assert_eq!((list.songs[0].artist.as_str(), list.songs[0].album.as_str(), list.songs[0].duration), ("A, B", "Disc", 241));
        assert_eq!(list.songs[0].cover.as_deref(), Some("https://is1-ssl.mzstatic.com/image/thumb/a.jpg/1000x1000bb.jpg"));
        assert!(list.note.is_some() && list.list.is_some_and(|l| l.ad == "Hits" && !l.album));
    }
}
