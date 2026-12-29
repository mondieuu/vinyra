// New music in the search bar: songs, albums and artists that are not in the library yet.
// Each service is asked by itself, so your own songs are there at once and a slow service
// holds up nothing.
const SERVICES = { deezer: "Deezer", apple: "Apple Music", spotify: "Spotify", youtube: "YouTube Music" };
// Spotify has no open search.
const searchable = () => sourceOrder().filter((source) => source !== "spotify");
const MIN_LOCAL = 8;
let online = { text: "", answers: new Map() };
let showAllLocal = false;
// What the cards on the page stand for.
let foundCards = [];
// The row on the search page with which the live search begins.
let liveFrom = 0;
let onlineTimer;

const andList = (names) => (names.length > 1 ? names.slice(0, -1).join(", ") + " and " + names.at(-1) : names[0] || "");
const songKeyOf = (t) => nameKey(primary(t.artist)) + "|" + (titleKey(t.title) || normalize(t.title));

// Waits until the typing stops, because the services limit how often they are asked.
function searchOnline() {
  clearTimeout(onlineTimer);
  const text = $("#search").value.trim();
  if (text === online.text) return;
  // `had` are the songs you had when the search began.
  online = { text, answers: new Map(), had: new Set(songs.keys()) };
  showAllLocal = false;
  const mine = online;
  if (text.length > 1 && !isLink(text)) for (const source of searchable()) mine.answers.set(source, null);
  showSearching();
  if (!mine.answers.size) return;
  onlineTimer = setTimeout(() => {
    for (const source of mine.answers.keys())
      api("/api/find", { source, term: text })
        .catch(() => ({ failed: true }))
        .then((data) => {
          if (online !== mine) return;
          mine.answers.set(source, data);
          mine.merged = null;
          showSearching();
          if (page === "search") redrawFound();
        });
  }, 380);
}
const isSearching = () => [...online.answers.values()].includes(null);
// A small record turns in the search bar for as long as an answer is missing.
const showSearching = () => $("#searchBox").classList.toggle("searching", isSearching());
// Draws the page again in its place. Pictures that are loaded stay.
function redrawFound() {
  const { scrollTop } = document.body;
  const arts = new Map([...document.querySelectorAll("#detail .art")].map((el) => [el.outerHTML, el]));
  renderLibrary(false);
  for (const art of document.querySelectorAll("#detail .art")) {
    const old = arts.get(art.outerHTML);
    if (!old) continue;
    arts.delete(art.outerHTML);
    art.replaceWith(old);
  }
  document.body.scrollTop = scrollTop;
}

function foundSong(r) {
  return {
    id: r.id,
    title: r.title,
    artist: spell(r.artist),
    remote: true,
    art: coverUrl(r.cover),
    d: { album: r.album, album_artist: primary(r.artist), sure: r.duration },
    found: r,
  };
}
// The same song or album from several services is shown once, with the details of the one
// that comes first in Settings. The best results of every service come first.
function mergeFound() {
  if (online.merged) return online.merged;
  const order = sourceOrder();
  const words = searchWords(online.text);
  // Services also answer with songs that only have the artist in common. Those come after the
  // ones that have the typed words in them.
  const fits = (item) => +!nearText(words, plainWords([item.title || item.name, item.artist].join(" ")));
  const merge = (kind, key) => {
    const known = new Map();
    for (const source of order) {
      const seen = new Set();
      (online.answers.get(source)?.[kind] || []).forEach((item) => {
        const k = key(item);
        if (seen.has(k)) return;
        const at = seen.size;
        seen.add(k);
        const old = known.get(k);
        if (old) old.at = Math.min(old.at, at);
        else known.set(k, { item, at, rank: order.indexOf(source), fit: fits(item) });
      });
    }
    return [...known.values()].sort((a, b) => a.fit - b.fit || a.at - b.at || a.rank - b.rank).map(({ item }) => item);
  };
  return (online.merged = {
    songs: merge("songs", songKeyOf).slice(0, 60),
    albums: merge("albums", (a) => nameKey(primary(a.artist)) + "|" + (looseKey(a.name) || normalize(a.name))).slice(0, 20),
    // Deezer also answers with artists that only fit loosely.
    artists: merge("artists", (a) => nameKey(a.name))
      .filter((a) => words.some((w) => nearText([w], plainWords(a.name))))
      .slice(0, 8),
  });
}
// Your own song, when you have the found one.
function ownSong(t, known) {
  const arrivedAs = songs.get(arrived.get(t.id));
  return arrivedAs || known.get(songKeyOf(t));
}
// Your own song as a row of the live search: it plays there and has a tick. When the page
// shows the song already, the row is a further copy of it.
function ownRow(song, shown) {
  const row = copyOf(song, shown.filter((t) => t.id === song.id).length);
  liveTicks.add(keyOf(row));
  return row;
}
const ownSongKeys = () => new Map([...songs.values()].map((t) => [songKeyOf(t), t]));
const ownAlbum = (item) =>
  [...albums.values()].find((a) => looseKey(a.name) === looseKey(item.name) && sameArtist(a.lead, item.artist));

function foundCard(kind, item) {
  const i = foundCards.push({ kind, item }) - 1;
  const url = coverUrl(item.cover);
  const art = `<span class="art">${url ? `<img draggable="false" loading="lazy" src="${esc(sized(url, 480))}" alt="" onerror="this.remove()">` : ""}</span>`;
  const about = kind === "artist" ? "Artist" : [item.year || "", item.artist && spell(item.artist)].filter(Boolean).join(" · ");
  return `<div class="shelfCard ${kind === "artist" ? "round" : "disc"}"><button class="shelfOpen" data-found="${i}" title="${esc(item.name)}">
 ${kind === "artist" ? art : `<span class="sleeve"><i></i>${art}</span>`}<span class="shelfName">${esc(item.name)}</span><small>${esc(about)}</small></button></div>`;
}
function onlineStatus() {
  const answers = [...online.answers];
  const names = (test) => andList(answers.filter(([, a]) => test(a)).map(([source]) => SERVICES[source]));
  const waiting = names((a) => !a),
    failed = names((a) => a?.failed);
  // Drawn again with every answer, so the record goes on from where it was.
  const record = `<i class="record" aria-hidden="true" style="animation-delay:-${Math.round(performance.now() % 1100)}ms"></i>`;
  return [waiting && `${record}Searching ${waiting}…`, failed && `No answer from ${failed}`].filter(Boolean).join(" · ");
}

function renderSearch() {
  const text = $("#search").value.trim();
  const words = searchWords(text);
  const exact = (s) => words.length > 0 && words.every((w) => s.includes(w)),
    near = (s) => nearText(words, s);
  const inLibrary = (hit) => {
    const named = (items) => items.filter((a) => hit(plainWords(a.name)));
    return {
      local: [...songs.values()].filter((t) => hit(songWords(t))),
      people: named([...artistIndex.values()]),
      discs: [...albums.values()].filter((a) => hit(plainWords(a.name + " " + a.artist))),
      lists: named(prefs.lists.filter((p) => !p.pin).map((p) => collection(p.key))),
    };
  };
  // Other endings and typing mistakes only count when nothing fits exactly.
  let mine = inLibrary(exact);
  if (Object.values(mine).every((items) => !items.length)) mine = inLibrary(near);
  const { people, discs, lists } = mine;
  let local = mine.local
    .map((t) => [plainWords(t.title).startsWith(words.join(" ")) ? 0 : 1, t])
    .sort((a, b) => a[0] - b[0] || a[1].title.localeCompare(b[1].title, "tr"))
    .map(([, t]) => t);
  foundCards = [];
  const asked = online.text === text && online.answers.size > 0;
  const found = asked ? mergeFound() : { songs: [], albums: [], artists: [] };
  // Every found song keeps its place in the live search. One that was downloaded from there
  // does not move up to your own songs while this search is open.
  const known = ownSongKeys();
  const results = found.songs.map(foundSong).map((t) => ownSong(t, known) || t);
  const stays = new Set(results.filter((t) => !t.remote && !online.had.has(t.id)));
  local = local.filter((t) => !stays.has(t));
  const total = local.length;
  if (asked && !showAllLocal && total > MIN_LOCAL + 2) local = local.slice(0, MIN_LOCAL);
  // Very long lists only keep the rows near the screen and have no room for anything else.
  const withNew = asked && !(showAllLocal && total > 50);
  const fresh = [];
  if (withNew) for (const t of results) fresh.push(t.remote ? t : ownRow(t, [...local, ...fresh]));
  liveFrom = local.length;
  visible = withNew ? [...local, ...fresh] : local;
  numbers = new Map([...local, ...fresh].map((t, i) => [keyOf(t), i < local.length ? i + 1 : i - local.length + 1]));
  const newAlbums = found.albums.filter((a) => {
    const own = ownAlbum(a);
    if (own && !discs.includes(own)) discs.push(own);
    return !own;
  });
  const status = asked ? onlineStatus() : "";
  const any = people.length || discs.length || lists.length || total;
  $("#detail").innerHTML = `${shelf("Artists", people.map(shelfCard))}${shelf("Albums", discs.map(shelfCard))}${shelf("Playlists", lists.map(shelfCard))}
 ${total ? `<div class="shelfHead"><h2>Songs</h2>${local.length < total ? `<button id="allLocal">Show all ${total}</button>` : ""}</div>${trackHeader()}` : ""}<div id="trackRows"></div>`;
  if (visible.length) renderTracks();
  if ($("#allLocal"))
    $("#allLocal").onclick = () => {
      showAllLocal = true;
      renderLibrary(false);
    };
  const host = $("#trackRows");
  if (!withNew) {
    if (!any) host.textContent = isLink(text) ? "Playlist and album links belong in the box on the Downloads page." : "No results in your library.";
    return;
  }
  const head = document.createElement("div");
  head.className = "newMusic";
  const nothing = !fresh.some((t) => t.remote) && !newAlbums.length && !found.artists.length;
  head.innerHTML = `<div class="newHead"><h2>Live search</h2><small role="status">${status || (nothing ? "Nothing new found." : "")}</small></div>
 ${shelf("Artists", found.artists.map((a) => foundCard("artist", a)))}${shelf("Albums", newAlbums.map((a) => foundCard("album", a)))}
 ${fresh.length ? `<div class="shelfHead"><h2>Songs</h2></div>${trackHeader()}` : ""}`;
  host.insertBefore(head, host.children[local.length] || null);
}

// ---------- Downloading ----------
const oneLine = (s) => (s || "").replace(/[\r\n]+/g, " ").trim();
function downloadFound(rows) {
  const place = page;
  const name = place === "search" ? online.text : guests.get(place)?.name || "";
  const { format } = ayarlar();
  return startPageJob(place, name, rows, (rows) =>
    downloadSongs(
      rows.map((t) => {
        const r = t.found,
          search = oneLine(primary(t.artist) + " " + t.title);
        return {
          satir: search + " " + format,
          arama: search,
          format,
          playlist: false,
          platform: r.source,
          video: r.source === "youtube" ? r.id.slice(8) : null,
          duration: r.duration,
          info: { title: t.title, artist: t.artist, album: t.d.album || "", cover: fullCover(t.art), duration: r.duration },
        };
      }),
      { name: rows.length > 1 ? name : rows[0].title, cover: fullCover(rows[0].art) },
    ),
  );
}

// ---------- Pages of albums and artists you do not have ----------
let openTurn = 0;
$("#detail").addEventListener("click", (e) => {
  const card = e.target.closest("[data-found]");
  if (card) return openFound(foundCards[card.dataset.found], card);
  const link = e.target.closest("[data-found-album]");
  const r = link && visible[link.dataset.foundAlbum]?.found;
  if (r) openFound({ kind: "album", item: { source: r.source, id: +r.album_id, name: r.album, artist: primary(r.artist), cover: r.cover } }, link);
});
async function openFound({ kind, item }, button) {
  if (kind === "artist") return openFoundArtist(item);
  const own = ownAlbum(item);
  if (own) return openOwnAlbum(own, item);
  const turn = ++openTurn,
    from = page;
  button.classList.add("opening");
  const album = await readFoundAlbum(item).catch(() => null);
  button.classList.remove("opening");
  // Something else was opened in the meantime.
  if (turn !== openTurn || page !== from) return;
  if (!album) return tell("This album could not be opened.");
  navigate(album.key);
}
// Opens the page of an artist or album of which only the name is known.
async function openByName(link) {
  const { liveArtist, liveAlbum, artist } = link.dataset;
  const own = liveAlbum && ownAlbum({ name: liveAlbum, artist });
  if (own) return navigate(own.key);
  const turn = ++openTurn,
    from = page;
  link.classList.add("opening");
  const found = await (liveAlbum ? albumByName(liveAlbum, artist) : artistByName(liveArtist)).catch(() => null);
  link.classList.remove("opening");
  if (turn !== openTurn || page !== from) return;
  if (found) return liveAlbum ? navigate(found.key) : openFoundArtist(found);
  const mine = liveArtist && artistIndex.get(artistKey(liveArtist));
  if (mine) return navigate(mine.key);
  tell(`No page was found for “${liveAlbum || liveArtist}”.`);
}
// Only Deezer has pages of artists. Of several with the same name the best known one is taken.
async function artistByName(name) {
  const { artists } = await api("/api/find", { source: "deezer", term: name });
  return artists.filter((a) => nameKey(a.name) === nameKey(name)).sort((a, b) => (b.fans || 0) - (a.fans || 0))[0];
}
async function albumByName(name, artist) {
  const exact = (a) => normalize(a.name) === normalize(name);
  for (const source of searchable().filter((source) => source !== "youtube")) {
    const data = await api("/api/find", { source, term: artist + " " + name }).catch(() => null);
    if (!data) continue;
    // On an album of several artists only the song has the artist's name.
    const bySong = data.songs
      .filter((s) => s.album_id)
      .map((s) => ({ source, id: +s.album_id, name: s.album, artist: primary(s.artist), cover: s.cover }));
    const fits = [...data.albums, ...bySong]
      .filter((a) => looseKey(a.name) === looseKey(name) && sameArtist(a.artist, artist))
      .sort((a, b) => exact(b) - exact(a));
    const album = fits[0] && (await readFoundAlbum(fits[0]).catch(() => null));
    if (album) return album;
  }
}
// Your own page of a found album also shows the songs you do not have yet. When its own search
// does not find them, they come from the album that was clicked.
async function openOwnAlbum(own, item) {
  navigate(own.key);
  await own.loading;
  if (own.complete) return;
  const release = await readRelease(own, item.source, { id: item.id, count: item.count || 0, name: item.name, artist: item.artist }).catch(() => null);
  // The library may have been read again in the meantime.
  const now = albums.get(own.key);
  if (!now || now.complete || !combineRelease(now, release)) return;
  cacheRelease(now, release);
  if (page === now.key) renderLibrary();
}
// The page is an ordinary album page on which every song is missing.
async function readFoundAlbum(item) {
  const key = albumKey({ album: item.name, album_artist: item.artist });
  if (albumAt(key)) return albumAt(key);
  const lead = primary(item.artist);
  const a = { key, name: item.name, artist: spell(item.artist), lead, rows: [], kind: "Album" };
  const release = await readRelease(a, item.source, { id: item.id, count: item.count || 0, name: item.name, artist: item.artist });
  if (!release) return null;
  a.rows = release.rows.map((r) => ({ ...r, artist: spell(r.artist), d: { ...r.d, album_artist: item.artist, group: key } }));
  a.year = release.year;
  a.attempted = a.complete = true;
  keepGuest(a);
  // The album looks the same once the first song is in the library.
  loadReleases();
  cacheRelease(a, release);
  return a;
}
// The last pages are kept, so Back finds them.
function keepGuest(item) {
  guests.delete(item.key);
  guests.set(item.key, item);
  while (guests.size > 60) guests.delete(guests.keys().next().value);
}
function openFoundArtist(item) {
  const key = "new:" + item.source + ":" + item.id;
  if (!guests.has(key)) {
    const person = { key, name: spellName(item.name), cover: coverUrl(item.cover), rows: [], kind: "Artist", loading: true, songs: [], albums: [] };
    keepGuest(person);
    api("/api/find", { source: item.source, term: item.name, artist: +item.id })
      .then((data) => Object.assign(person, data))
      .catch(() => {
        person.failed = true;
        guests.delete(key);
      })
      .finally(() => {
        person.loading = false;
        if (page === key) redrawFound();
      });
  }
  navigate(key);
}
function renderFoundArtist(person) {
  const known = ownSongKeys();
  foundCards = [];
  visible = [];
  // Songs you have get a tick here and can be played.
  for (const t of person.songs.map(foundSong)) {
    const own = ownSong(t, known);
    visible.push(own ? ownRow(own, visible) : t);
  }
  numbers = new Map(visible.map((t, i) => [keyOf(t), i + 1]));
  const cards = person.albums
    .toSorted((a, b) => b.year - a.year)
    .map((a) => {
      const own = ownAlbum(a);
      return own ? shelfCard(own) : foundCard("album", a);
    });
  const local = artistIndex.get(artistKey(person.name));
  const art = person.cover ? `<img draggable="false" src="${esc(sized(person.cover, 480))}" alt="" onerror="this.remove()">` : "";
  $("#detail").innerHTML = `<div class="hero line"><span class="art">${art}</span><div>
 <small>Artist</small><h1 title="${esc(person.name)}">${esc(person.name)}</h1>
 <div class="meta">${person.loading ? "Looking for songs and albums…" : person.failed ? "Could not reach the service. Go back and try again." : [plural(cards.length, "album"), plural(visible.length, "popular song")].join(" · ")}</div>
 <div class="actions">${local ? `<button data-page="${esc(local.key)}">In your library: ${songCount(local.rows.length)}</button>` : ""}</div></div></div>
 ${shelf("Albums and singles", cards, { all: true })}
 ${visible.length ? `<div class="shelfHead"><h2>Popular songs</h2></div>${trackHeader()}` : ""}<div id="trackRows"></div>`;
  fitTitle();
  if (visible.length) renderTracks();
}
