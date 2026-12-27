//! Finds the right recording for a song before it is downloaded and collects its
//! details: artist, title, album, duration and square cover.
//!
//! Details from the link itself (Spotify) win. YouTube Music fills in the rest.

use crate::downloader::{self, Ayarlar, Gorev, MuzikAdayi, SongInfo};
use std::collections::HashSet;

/// Lowercase words without accents, so "Şımarık" and "simarik" are the same.
fn words(text: &str) -> Vec<String> {
    let mut plain = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'ı' => plain.push('i'),
            'ş' => plain.push('s'),
            'ç' => plain.push('c'),
            'ğ' => plain.push('g'),
            'ö' | 'ó' | 'ô' | 'ò' | 'õ' | 'ø' => plain.push('o'),
            'ü' | 'ú' | 'û' | 'ù' => plain.push('u'),
            'é' | 'è' | 'ê' | 'ë' => plain.push('e'),
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => plain.push('a'),
            'í' | 'î' | 'ï' | 'ì' => plain.push('i'),
            'ñ' => plain.push('n'),
            // The dot left behind when "İ" is lowercased, and apostrophes.
            '\u{307}' | '\'' | '’' | '`' | '.' => {}
            c if c.is_alphanumeric() => plain.push(c),
            _ => plain.push(' '),
        }
    }
    plain.split_whitespace().map(String::from).collect()
}

/// Words people add to a search that are not part of the song.
const EXTRA_WORDS: &[&str] = &[
    "feat", "ft", "official", "video", "audio", "lyrics", "ve", "and", "the", "song", "sarki", "sarkisi", "mp3",
];

/// The words of a search that say which song is wanted.
pub fn search_words(query: &str) -> Vec<String> {
    let all = words(query);
    let mut useful: Vec<String> = Vec::new();
    for word in all.iter().filter(|w| !EXTRA_WORDS.contains(&w.as_str())) {
        if !useful.contains(word) {
            useful.push(word.clone());
        }
    }
    if useful.is_empty() { all } else { useful }
}

/// How many of the searched words are in a text.
pub fn words_found(asked: &[String], text: &str) -> usize {
    let found = words(text);
    // Names can be written together, such as "kuzukuzu".
    let joined = found.concat();
    asked.iter().filter(|w| found.contains(w) || (w.len() > 3 && joined.contains(w.as_str()))).count()
}

/// Every artist named in a credit such as "Z4 & Milsky" or "Z4 feat. Milsky".
fn people(text: &str) -> Vec<String> {
    const LINKS: &[&str] = &[
        " featuring ", " feat. ", " feat ", " ft. ", " ft ", " with ", " vs. ", " vs ", " & ", " + ", " x ", " × ",
        " and ", " ve ",
    ];
    LINKS.iter().fold(text.to_lowercase(), |text, link| text.replace(link, ","))
        .split([',', ';'])
        .map(|name| words(name).concat())
        .filter(|name| !name.is_empty())
        .collect()
}

/// The parts of a title in round or square brackets.
fn brackets(title: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(open) = title[from..].find(['(', '[']).map(|i| i + from) {
        let Some(close) = title[open..].find([')', ']']).map(|i| i + open) else { break };
        found.push(&title[open + 1..close]);
        from = close + 1;
    }
    found
}

/// Takes guest artists out of a title: "Holding On (feat. Milsky)" and
/// "Holding On ft. Milsky" both give "Holding On" and "Milsky".
fn split_guests(title: &str) -> (String, String) {
    let marker = |word: &str| ["feat", "ft", "featuring"].contains(&word.to_lowercase().trim_end_matches('.'));
    let mut plain = title.to_string();
    let mut guests = Vec::new();
    for part in brackets(title) {
        let (first, rest) = part.trim().split_once(char::is_whitespace).unwrap_or((part, ""));
        if marker(first) {
            guests.push(rest.trim().to_string());
            plain = plain.replacen(&format!("({part})"), " ", 1).replacen(&format!("[{part}]"), " ", 1);
        }
    }
    let list: Vec<&str> = plain.split_whitespace().collect();
    let mut kept = list.join(" ");
    if let Some(at) = list.iter().skip(1).position(|w| marker(w)).map(|i| i + 1) {
        let end = list[at..].iter().position(|w| *w == "-" || w.starts_with(['(', '['])).map_or(list.len(), |i| i + at);
        guests.push(list[at + 1..end].join(" "));
        kept = [&list[..at], &list[end..]].concat().join(" ");
    }
    (kept, guests.join(", "))
}

/// The song name without "(feat. …)", "[Remastered]" or " - 2011 Remaster".
fn core_title(title: &str) -> String {
    let plain = downloader::baslik_sadele(&split_guests(title).0);
    let first = plain.split(" - ").next().unwrap_or("").trim();
    words(if first.is_empty() { title } else { first }).concat()
}

/// Words that mean a different recording when only one side has them.
fn edition(text: &str) -> HashSet<String> {
    const EDITIONS: &[&str] = &[
        "remix", "live", "canli", "acoustic", "akustik", "instrumental", "karaoke", "cover",
        "sped", "slowed", "nightcore", "reverb", "demo",
    ];
    words(text).into_iter().filter(|w| EDITIONS.contains(&w.as_str())).collect()
}

/// Who made a remix or edit: "Song (Tiësto Remix)" gives "tiesto". Empty for
/// "Original Mix" and "Radio Edit", which name nobody.
fn remixer(title: &str) -> Vec<String> {
    const KINDS: &[&str] = &["remix", "mix", "edit", "bootleg", "flip", "rework"];
    const PLAIN: &[&str] = &["original", "radio", "extended", "club", "version", "official", "the", "by"];
    brackets(title).into_iter().chain(title.split(" - ").skip(1))
        .map(words)
        .find(|part| part.iter().any(|w| KINDS.contains(&w.as_str())))
        .unwrap_or_default()
        .into_iter()
        .filter(|w| !KINDS.contains(&w.as_str()) && !PLAIN.contains(&w.as_str()))
        .collect()
}

/// The number in "(Part 2)" or "(Pt. II)".
fn part_number(title: &str) -> Option<String> {
    brackets(title).into_iter().find_map(|part| {
        let part = words(part);
        let at = part.iter().position(|w| ["part", "pt", "bolum"].contains(&w.as_str()))?;
        part.get(at + 1).cloned()
    })
}

fn same_version(a: &str, b: &str) -> bool {
    let (x, y) = (remixer(a), remixer(b));
    edition(a) == edition(b) && part_number(a) == part_number(b) && (x.is_empty() || y.is_empty() || x == y)
}

/// One or two different letters in a long enough name, but never another number.
fn nearly_same(a: &str, b: &str) -> bool {
    let digits = |s: &str| s.chars().filter(|c| c.is_numeric()).collect::<String>();
    let (a_chars, b_chars): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let short = a_chars.len().min(b_chars.len());
    let allowed = match short { 0..=5 => 0, 6..=11 => 1, _ => 2 };
    if allowed == 0 || a_chars.len().abs_diff(b_chars.len()) > allowed || digits(a) != digits(b) {
        return false;
    }
    let mut row: Vec<usize> = (0..=b_chars.len()).collect();
    for (i, x) in a_chars.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b_chars.iter().enumerate() {
            let change = corner + (x != y) as usize;
            corner = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(corner + 1);
        }
    }
    row[b_chars.len()] <= allowed
}

/// What to search for, best first. All artists come first, because a search with only
/// the first one can miss a song that is listed as "Song (feat. Other artist)".
fn searches(info: Option<&SongInfo>, typed: &str) -> Vec<String> {
    let mut list = Vec::new();
    match info {
        Some(info) => {
            let (title, guests) = split_guests(&info.title);
            let mut names: Vec<String> = Vec::new();
            for name in info.artist.split([',', ';']).chain(guests.split(',')).map(str::trim) {
                if !name.is_empty() && !names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                    names.push(name.to_string());
                }
            }
            let first = names.first().cloned().unwrap_or_default();
            list.push(format!("{} {title}", names.iter().take(3).cloned().collect::<Vec<_>>().join(" ")));
            list.push(format!("{first} {title}"));
            list.push(format!("{first} {}", downloader::baslik_sadele(&title)));
            if let Some(second) = names.get(1) {
                list.push(format!("{second} {title}"));
            }
        }
        None => list.extend([typed.to_string(), search_words(typed).join(" ")]),
    }
    let mut unique: Vec<String> = Vec::new();
    for query in list.iter().map(|q| q.trim().to_string()) {
        if !query.is_empty() && !unique.iter().any(|q| words(q) == words(&query)) {
            unique.push(query);
        }
    }
    unique
}

fn duration_points(wanted: u32, found: u32) -> i32 {
    if wanted == 0 || found == 0 {
        return 0;
    }
    match wanted.abs_diff(found) {
        0..=2 => 4,
        3..=6 => 3,
        7..=12 => 1,
        13..=30 => -1,
        _ => -4,
    }
}

/// What is known about the wanted song: exact details, or only the typed text.
struct Wanted<'a> {
    info: Option<&'a SongInfo>,
    text: &'a str,
    duration: u32,
}

impl Wanted<'_> {
    /// Score, and whether this is certainly the same song.
    fn judge(&self, c: &MuzikAdayi) -> (i32, bool) {
        let time = duration_points(self.duration, c.sure);
        if let Some(info) = self.info {
            let (want, have) = (core_title(&info.title), core_title(&c.baslik));
            let same_title = want == have;
            let close = !same_title && (want.starts_with(&have) || have.starts_with(&want));
            // Guests can be listed as artists on one side and in the title on the other.
            let guests = |title: &str| people(&split_guests(title).1);
            let (asked, asked_guests) = (people(&info.artist), guests(&info.title));
            let (artists, extra) = (people(&c.sanatci), guests(&c.baslik));
            let same_artist = asked.iter().any(|a| artists.contains(a) || extra.contains(a))
                || asked_guests.iter().any(|a| artists.contains(a));
            let shared = asked.iter().chain(&asked_guests)
                .filter(|a| artists.contains(a) || extra.contains(a))
                .count() as i32;
            // A small spelling difference is fine when artist and length are the same.
            let spelling = !same_title && same_artist && time >= 3 && nearly_same(&want, &have);
            let same_edition = same_version(&info.title, &c.baslik);
            let same_album = !info.album.is_empty() && core_title(&info.album) == core_title(&c.album);
            let score = same_title as i32 * 5 + spelling as i32 * 4 + close as i32 * 2 + same_artist as i32 * 4
                + (shared - 1).clamp(0, 2) + same_album as i32 + time - !same_edition as i32 * 5;
            return (score, (same_title || spelling) && same_artist && same_edition && time >= 0);
        }
        let asked = words(self.text);
        let mut title = words(&downloader::baslik_sadele(&split_guests(&c.baslik).0));
        if title.is_empty() {
            title = words(&c.baslik);
        }
        let artists = words(&c.sanatci);
        let has_title = title.iter().all(|w| asked.contains(w));
        let has_artist = artists.iter().any(|w| asked.contains(w));
        let full = words(&c.baslik);
        let extra = asked.iter()
            .filter(|w| !full.contains(w) && !artists.contains(w))
            .filter(|w| !EXTRA_WORDS.contains(&w.as_str()))
            .count() as i32;
        let same_edition = edition(self.text) == edition(&c.baslik);
        let score = has_title as i32 * 4 + has_artist as i32 * 3 - extra * 2 + time.max(0)
            - !same_edition as i32 * 5;
        (score, has_title && extra == 0 && same_edition)
    }

    /// For ordinary videos the artist can be in the title or the channel name.
    fn judge_video(&self, title: &str, channel: &str, duration: u32) -> bool {
        let found = words(&format!("{title} {channel}"));
        let joined = found.concat();
        let wanted = match self.info {
            Some(info) => {
                let artist = people(&info.artist);
                if !artist.is_empty() && !artist.iter().any(|a| joined.contains(a.as_str())) {
                    return false;
                }
                let plain = downloader::baslik_sadele(&split_guests(&info.title).0);
                words(plain.split(" - ").next().unwrap_or(&plain))
            }
            None => words(self.text),
        };
        let asked = self.info.map_or(self.text, |i| i.title.as_str());
        !wanted.is_empty()
            && wanted.iter().all(|w| found.contains(w))
            && same_version(asked, title)
            && (self.duration == 0 || duration == 0 || self.duration.abs_diff(duration) <= 20)
    }

    fn best<'c>(&self, found: &'c [MuzikAdayi], explicit: bool) -> Option<(&'c MuzikAdayi, bool)> {
        found.iter().enumerate()
            .map(|(i, c)| {
                let (score, sure) = self.judge(c);
                // Prefer the explicit version only among recordings of the same song.
                let bonus = (explicit && sure && c.acik) as i32 * 2;
                ((sure, score + bonus, -(i as i32)), c)
            })
            .max_by_key(|(rank, _)| *rank)
            .map(|((sure, ..), c)| (c, sure))
    }
}

fn details(c: &MuzikAdayi) -> SongInfo {
    SongInfo {
        title: c.baslik.clone(),
        artist: c.sanatci.clone(),
        album: c.album.clone(),
        cover: c.kapak.clone(),
        duration: c.sure,
    }
}

/// The video id in a youtube.com or youtu.be link.
fn link_id(link: &str) -> Option<String> {
    let rest = link.split_once("youtu.be/")
        .or_else(|| link.split_once("/shorts/"))
        .or_else(|| link.split_once("?v="))
        .or_else(|| link.split_once("&v="))?.1;
    link.contains("youtu").then(|| rest.get(..11)).flatten()
        .filter(|id| downloader::video_id(id)).map(String::from)
}

/// A video title without "(Official Video)" and similar notes.
fn plain_title(title: &str) -> String {
    const NOTES: &[&str] = &[
        "official", "video", "audio", "lyric", "lyrics", "klip", "clip", "hd", "4k", "visualizer", "music", "resmi",
    ];
    let mut text = title.to_string();
    let mut from = 0;
    while let Some(open) = text[from..].find(['(', '[']).map(|i| i + from) {
        let Some(close) = text[open..].find([')', ']']).map(|i| i + open) else { break };
        if words(&text[open..close]).iter().any(|w| NOTES.contains(&w.as_str())) {
            text.replace_range(open..=close, " ");
            from = open;
        } else {
            from = close;
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Artist and title of an ordinary video. Uploaders write both "Artist - Song" and
/// "Song - Game or album", so the first part is only the artist when nothing says
/// otherwise. Returns None when the usual reading of the title is fine.
fn video_names(title: &str, channel: &str, asked: &str, found: &[MuzikAdayi], duration: u32) -> Option<SongInfo> {
    let title = plain_title(title);
    let (left, right) = [" - ", " – ", " — ", " | "].iter()
        .filter_map(|mark| title.split_once(mark))
        .min_by_key(|(left, _)| left.len())
        .map_or((title.as_str(), None), |(left, right)| (left.trim(), Some(right.trim())));
    let key = |text: &str| {
        let short = words(&downloader::baslik_sadele(text)).concat();
        if short.is_empty() { words(text).concat() } else { short }
    };
    let names = |artist: &str, song: &str| Some(SongInfo {
        artist: artist.trim().to_string(),
        title: song.trim().to_string(),
        duration,
        ..Default::default()
    });
    let (first, second) = (key(left), right.map(key).unwrap_or_default());

    // The song was asked for as "Artist - Song".
    if let Some((artist, song)) = asked.split_once(" - ").filter(|_| edition(asked) == edition(&title)) {
        let (artist_key, song) = (key(artist), key(song));
        if !song.is_empty() && !artist_key.is_empty() {
            if artist_key == first && song == second {
                return None;
            }
            let side = if song == first { Some(left) } else if song == second { right } else { None };
            if let Some(side) = side {
                let known = found.iter().find(|c| key(&c.sanatci) == artist_key).map(|c| c.sanatci.clone());
                let typed = if artist.chars().any(char::is_uppercase) { artist.to_string() } else { downloader::dosya_adi_yap(artist) };
                return names(&known.unwrap_or(typed), side);
            }
        }
    }
    // YouTube Music knows one side as the artist of the other.
    if let Some(right) = right {
        for c in found {
            let (artists, song) = (people(&c.sanatci), core_title(&c.baslik));
            let is_artist = |side: &str| people(side).iter().any(|name| artists.contains(name));
            if song == second && is_artist(left) {
                return None;
            }
            if song == first && is_artist(right) {
                return names(right, left);
            }
        }
        let owner = key(channel.trim_end_matches(" - Topic").trim_end_matches("VEVO").trim_end_matches("Official"));
        if !owner.is_empty() && owner == first {
            return None;
        }
        if !owner.is_empty() && owner == second {
            return names(right, left);
        }
    }
    // It knows a song with this name by someone the title does not mention.
    let asked = words(asked);
    found.iter().filter(|c| edition(&c.baslik) == edition(&title)).find_map(|c| {
        let song = core_title(&c.baslik);
        let artist = words(&c.sanatci);
        let was_asked = !artist.is_empty() && artist.iter().all(|w| asked.contains(w));
        let same_length = c.sure > 0 && duration > 0 && c.sure.abs_diff(duration) <= 3;
        if song == first && (was_asked || same_length) {
            names(&c.sanatci, left)
        } else if song == second && was_asked {
            names(&c.sanatci, right?)
        } else {
            None
        }
    })
}

/// Where the details of a song came from.
fn own_service(song: &Gorev) -> &str {
    song.platform.as_deref().filter(|p| ["spotify", "deezer", "apple"].contains(p)).unwrap_or("youtube")
}

/// Uses a certain match. Details from the link stay, the match fills in the rest, unless
/// YouTube Music comes before the service of the link in Settings.
fn accept(settings: &Ayarlar, song: &mut Gorev, c: &MuzikAdayi, known: Option<SongInfo>) {
    let place = |name: &str| settings.sources.iter().position(|s| s == name);
    let own = own_service(song);
    let youtube_first = song.album_track.is_none() && own != "youtube" && !c.album.is_empty()
        && place("youtube").is_some_and(|at| place(own).is_none_or(|own| at < own));
    let known = known.filter(|_| !youtube_first);
    song.video = Some(c.id.clone());
    song.unsure = false;
    song.found = None;
    song.info = Some(match known {
        None => details(c),
        Some(k) => SongInfo {
            album: if k.album.is_empty() { c.album.clone() } else { k.album },
            cover: k.cover.or_else(|| c.kapak.clone()),
            duration: c.sure,
            ..k
        },
    });
}

/// The artists in the spelling of a catalog. Guests it does not name stay.
fn better_artists(old: &str, new: &str) -> String {
    let (had, has) = (people(old), people(new));
    if had.iter().all(|name| has.contains(name)) {
        return new.to_string();
    }
    let spelled: Vec<&str> = new.split(',').map(str::trim).collect();
    old.split(',').map(str::trim)
        .map(|name| spelled.iter().find(|s| words(s) == words(name)).copied().unwrap_or(name))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Takes the cover and details from the first service in Settings that knows the song.
fn prefer(settings: &Ayarlar, song: &mut Gorev) {
    // The songs of an album page already have the details of the service that found it.
    if song.unsure || (song.album_track.is_some() && song.platform.is_none()) {
        return;
    }
    let own = own_service(song).to_string();
    for service in &settings.sources {
        if *service == own || service == "youtube" {
            return;
        }
        // Spotify has no open search.
        if service == "spotify" {
            continue;
        }
        let Some(info) = song.info.clone().filter(|i| !i.title.is_empty() && !i.artist.is_empty()) else { return };
        let first = info.artist.split(',').next().unwrap_or("").trim();
        let query = format!("{first} {}", downloader::baslik_sadele(&split_guests(&info.title).0));
        let found = crate::catalog::songs(service, &query);
        let wanted = Wanted { info: Some(&info), text: &query, duration: info.duration };
        let Some((c, true)) = wanted.best(&found, true) else { continue };
        if let Some(track) = &mut song.album_track {
            // Another edition has another cover, and an album keeps one name.
            if core_title(&track.album) != core_title(&c.album) {
                continue;
            }
            track.title = c.baslik.clone();
            track.artist = better_artists(&track.artist, &c.sanatci);
            track.album_artist = better_artists(&track.album_artist, c.sanatci.split(',').next().unwrap_or(""));
            track.cover = c.kapak.clone().or(track.cover.take());
        }
        song.info = Some(SongInfo {
            title: c.baslik.clone(),
            artist: better_artists(&info.artist, &c.sanatci),
            album: if song.album_track.is_some() || c.album.is_empty() { info.album } else { c.album.clone() },
            cover: c.kapak.clone().or(info.cover),
            duration: info.duration,
        });
        return;
    }
}

/// Finds the recording of a song and its details, in the order of services from Settings.
pub fn match_song(settings: &Ayarlar, song: &mut Gorev) {
    if song.playlist || (song.matched && song.video.is_some()) {
        return;
    }
    find_recording(settings, song);
    prefer(settings, song);
}

/// Chooses the recording for `song` and fills in its details. Without a result the
/// song is left as it was, and the download falls back to searching with yt-dlp.
fn find_recording(settings: &Ayarlar, song: &mut Gorev) {
    song.matched = true;
    // A chosen version or a direct link is never replaced, only described.
    if song.video.is_none() && song.kaynak.is_none() {
        song.video = link_id(&song.arama);
    }
    if let Some(id) = song.video.clone() {
        if song.info.is_none() {
            let mut query = song.arama.clone();
            let mut channel = None;
            if query.contains("://") {
                let Some((title, from)) = downloader::video_title(&id) else { return };
                query = downloader::youtube_sorgusu(&from, &title);
                song.baslik = Some(title);
                channel = Some(from);
            }
            let found = downloader::music_search(&query);
            song.info = found.iter().find(|c| c.id == id).map(details);
            if song.info.is_none() {
                let (title, channel) = match (channel, song.baslik.clone()) {
                    (Some(channel), Some(title)) => (title, channel),
                    _ => downloader::video_title(&id).unwrap_or_default(),
                };
                if !title.is_empty() {
                    song.info = video_names(&title, &channel, &song.arama, &found, song.duration);
                    song.baslik.get_or_insert(title);
                }
            }
        }
        song.unsure = false;
        return;
    }
    if song.arama.contains("://") && song.kaynak.is_none() {
        return;
    }

    if song.info.is_none() {
        song.info = song.album_track.as_ref().map(|t| SongInfo {
            title: t.title.clone(),
            artist: t.artist.clone(),
            album: t.album.clone(),
            cover: t.cover.clone(),
            duration: t.duration,
        });
    }
    let mut queries = searches(song.info.as_ref(), &song.arama);
    if queries.is_empty() {
        return;
    }
    let query = queries.remove(0);
    let missing_cover = song.info.as_ref().is_some_and(|i| i.cover.is_none());
    let track = song.spotify.clone().filter(|_| missing_cover);
    let (mut found, cover) = std::thread::scope(|s| {
        let cover = s.spawn(|| track.and_then(|id| downloader::spotify_track_cover(&id)));
        let found = downloader::music_search(&query);
        (found, cover.join().ok().flatten())
    });
    if let Some(info) = song.info.as_mut().filter(|i| i.cover.is_none()) {
        info.cover = cover;
    }

    let known = song.info.clone();
    let wanted = Wanted {
        info: known.as_ref(),
        text: if known.is_some() { &query } else { &song.arama.clone() },
        duration: known.as_ref().map_or(0, |i| i.duration).max(song.duration),
    };

    // A song from a YouTube playlist already has its own video.
    if let Some(own) = song.kaynak.as_deref().and_then(link_id) {
        let same = found.iter().find(|c| c.id == own);
        let better = || wanted.best(&found, true).filter(|(_, sure)| *sure && settings.sansursuz).map(|(c, _)| c);
        match same.filter(|c| c.acik || !settings.sansursuz).or_else(better).or(same) {
            Some(c) => {
                song.video = Some(c.id.clone());
                song.info = Some(details(c));
            }
            None => {
                song.video = Some(own);
                if song.info.is_none() {
                    let title = song.baslik.clone().unwrap_or_default();
                    song.info = video_names(&title, "", "", &found, song.duration);
                }
            }
        }
        song.unsure = false;
        return;
    }

    if let Some((c, true)) = wanted.best(&found, settings.sansursuz) {
        return accept(settings, song, c, known.clone());
    }

    // Not found yet: search in other words, and look at ordinary videos too, because
    // not every song is on YouTube Music.
    let videos = std::thread::scope(|s| {
        let more: Vec<_> = queries.iter().map(|q| s.spawn(move || downloader::music_search(q))).collect();
        let videos = downloader::direct_videos(&query);
        for c in more.into_iter().flat_map(|m| m.join().unwrap_or_default()) {
            if !found.iter().any(|f| f.id == c.id) {
                found.push(c);
            }
        }
        videos
    });
    let best = wanted.best(&found, settings.sansursuz);
    if let Some((c, true)) = best {
        return accept(settings, song, c, known.clone());
    }
    // Official recordings that YouTube Music's search left out.
    let official: Vec<MuzikAdayi> = videos.iter().filter_map(downloader::topic_song).collect();
    if let Some((c, true)) = wanted.best(&official, false) {
        return accept(settings, song, c, known.clone());
    }
    let field = |v: &serde_json::Value, name: &str| v[name].as_str().unwrap_or("").to_string();
    let fitting: Vec<(String, String)> = videos.iter().take(10)
        .filter(|v| wanted.judge_video(&field(v, "title"), &field(v, "channel"), v["duration"].as_u64().unwrap_or(0) as u32))
        .map(|v| (field(v, "id"), field(v, "title")))
        .collect();
    let sure = !fitting.is_empty();
    if let (false, Some((c, _))) = (sure, best) {
        song.video = Some(c.id.clone());
        song.unsure = true;
        song.found = Some(format!("{} - {}", c.sanatci, c.baslik));
        if song.info.is_none() {
            song.info = Some(details(c));
        }
        return;
    }
    let any: Vec<(String, String)> = videos.iter().take(6).map(|v| (field(v, "id"), field(v, "title"))).collect();
    if let Some(id) = downloader::youtube_sec(if sure { &fitting } else { &any }) {
        let chosen = videos.iter().find(|v| v["id"] == id.as_str());
        let title = chosen.map(|v| field(v, "title"));
        song.unsure = !sure;
        song.found = title.clone().filter(|_| !sure);
        if song.info.is_none() {
            song.info = chosen.and_then(|v| {
                let duration = v["duration"].as_u64().unwrap_or(0) as u32;
                video_names(&field(v, "title"), &field(v, "channel"), &song.arama, &found, duration)
            });
            song.baslik = title;
        }
        song.video = Some(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(title: &str, artist: &str, duration: u32, explicit: bool) -> MuzikAdayi {
        MuzikAdayi {
            id: format!("{title}{duration}"),
            baslik: title.into(),
            sanatci: artist.into(),
            sure: duration,
            acik: explicit,
            ..Default::default()
        }
    }
    fn pick(info: Option<&SongInfo>, text: &str, found: &[MuzikAdayi]) -> (String, bool) {
        let duration = info.map_or(0, |i| i.duration);
        let (c, sure) = Wanted { info, text, duration }.best(found, true).unwrap();
        (c.id.clone(), sure)
    }

    #[test]
    fn exact_details_choose_the_right_recording() {
        let info = SongInfo { title: "Without Me - 2020 Remaster".into(), artist: "Eminem".into(), duration: 290, ..Default::default() };
        let found = [
            candidate("Without Me", "Halsey", 201, false),
            candidate("Without Me (Live)", "Eminem", 292, true),
            candidate("Without Me", "Eminem", 290, false),
            candidate("Without Me", "Eminem", 291, true),
        ];
        assert_eq!(pick(Some(&info), "", &found), ("Without Me291".into(), true));
        assert!(!pick(Some(&info), "", &found[..1]).1);
    }

    #[test]
    fn guests_can_be_in_the_title_or_the_artists() {
        let song = |title: &str, artist: &str, duration| SongInfo {
            title: title.into(), artist: artist.into(), duration, ..Default::default()
        };
        let found = [
            candidate("HOLD ON", "From Zero to Zed", 239, false),
            candidate("Tear You Down (feat. Milsky)", "Z4", 357, false),
            candidate("Holding On (feat. Milsky)", "Z4", 335, false),
            candidate("Holding On", "MRJay", 276, false),
        ];
        let right = ("Holding On (feat. Milsky)335".to_string(), true);
        for info in [
            song("Holding On", "Z4, Milsky", 334),
            song("Holding On ft. Milsky", "Z4", 334),
            song("Holding On [Feat. Milsky]", "Z4 & Milsky", 0),
            song("Holdin On", "Milsky", 334),
        ] {
            assert_eq!(pick(Some(&info), "", &found), right, "{}", info.title);
        }
        assert_eq!(split_guests("Song feat. A & B (Live)"), ("Song (Live)".into(), "A & B".into()));
        assert_eq!(searches(Some(&song("Holding On", "Z4, Milsky", 0)), "")[0], "Z4 Milsky Holding On");
    }

    #[test]
    fn remixes_and_parts_stay_apart() {
        assert!(same_version("Song", "Song (Original Mix)"));
        assert!(!same_version("Song", "Song (Tiësto Remix)"));
        assert!(!same_version("Song (A Remix)", "Song - B Remix"));
        assert!(!same_version("Song (Part 1)", "Song (Part 2)"));
        assert!(nearly_same("kuzukuzu", "kuzukusu") && !nearly_same("symphony5", "symphony6"));
    }

    #[test]
    fn typed_text_must_cover_the_song() {
        let found = [candidate("Kuzu-Kuzu", "Tarkan", 230, false), candidate("Şımarık", "Tarkan", 236, false)];
        assert_eq!(pick(None, "tarkan simarik", &found), ("Şımarık236".into(), true));
        assert!(pick(None, "tarkan kuzu kuzu", &found).1);
        assert!(!pick(None, "tarkan yolla", &found).1);
        let life = [candidate("Life (Original Mix)", "Happy Bandana", 282, false)];
        assert!(pick(None, "happy bandana life song", &life).1);
        assert!(!pick(None, "tarkan simarik remix", &found).1);
    }

    #[test]
    fn video_titles_can_start_with_the_song() {
        let names = |title: &str, channel: &str, asked: &str, found: &[MuzikAdayi]| {
            video_names(title, channel, asked, found, 251).map(|i| (i.artist, i.title))
        };
        let pair = |artist: &str, title: &str| Some((artist.to_string(), title.to_string()));
        let video = "Foregone Destruction (Facing Worlds) - Unreal Tournament";
        let song = [candidate("Foregone Destruction", "Michiel van den Bos", 373, false)];
        let right = pair("Michiel van den Bos", "Foregone Destruction (Facing Worlds)");
        assert_eq!(names(video, "someone", "Michiel van den Bos - Foregone Destruction", &[]), right);
        assert_eq!(names(video, "someone", "michiel van den bos foregone destruction", &song), right);
        // Without evidence the usual reading stays.
        assert_eq!(names(video, "someone", "", &song), None);
        assert_eq!(names("Tarkan - Yolla (Official Video)", "Netd", "tarkan yolla", &[]), None);
        assert_eq!(names("Yolla - Tarkan", "Tarkan", "", &[]), pair("Tarkan", "Yolla"));
    }

    #[test]
    fn a_catalog_only_changes_the_spelling_of_its_artists() {
        assert_eq!(better_artists("tomppabeats", "Tomppabeats"), "Tomppabeats");
        assert_eq!(better_artists("mf doom, Madlib", "MF DOOM"), "MF DOOM, Madlib");
        assert_eq!(better_artists("Z4", "Z4, Milsky"), "Z4, Milsky");
    }

    #[test]
    fn reads_video_links() {
        for link in ["https://youtu.be/ISAXe1CLpYI?si=x", "https://www.youtube.com/watch?v=ISAXe1CLpYI&t=3"] {
            assert_eq!(link_id(link).as_deref(), Some("ISAXe1CLpYI"));
        }
        assert_eq!(link_id("https://example.com/watch?v=ISAXe1CLpYI"), None);
    }
}
