// From the repository root, install jsdom with npm install --no-save --no-package-lock jsdom
// Run node tests/library.cjs. Media playback, dialog methods and HTTP responses are mocked.
const { JSDOM } = require("jsdom"),
  fs = require("fs"),
  assert = require("node:assert/strict");
const html = fs
  .readFileSync("src/index.html", "utf8")
  .replace(
    '<script src="/library.js"></script>',
    () => "<script>" + fs.readFileSync("src/library.js", "utf8") + "</script>",
  )
  .replace(
    '<script src="/search.js"></script>',
    () => "<script>" + fs.readFileSync("src/search.js", "utf8") + "</script>",
  );
let batch, sentSongs, albumTracks, stored;
const animation = () => ({ cancel() {}, finished: Promise.resolve() });
const rows = [2, 1, 3].map((i) => ({
  id: String(i),
  tags: {
    album: "Disc",
    album_artist: i === 3 ? "Other" : i === 2 ? "Band, Guest" : "Band",
    sanatci: "Artist",
    baslik: "Song " + i,
    track: i + "/3",
    sure: 120,
    kapak: true,
  },
}));
const { window: w } = new JSDOM(html, {
  runScripts: "dangerously",
  url: "http://127.0.0.1:7878",
  beforeParse(w) {
    w.HTMLDialogElement.prototype.showModal = function () {
      this.open = true;
    };
    w.HTMLDialogElement.prototype.close = function (value) {
      if (!this.open) return;
      this.open = false;
      if (value !== undefined) this.returnValue = value;
      this.dispatchEvent(new w.Event("close"));
    };
    w.scrollTo = () => {};
    w.CSS = { escape: (text) => String(text).replace(/[^\w-]/g, "\\$&") };
    w.requestAnimationFrame = () => 0;
    // Not the first launch, which opens the setup window.
    w.localStorage.setItem("vinyra.v2", "{}");
    w.Element.prototype.animate = animation;
    // The library file. Never a real request, which could reach an open Vinyra.
    w.XMLHttpRequest = class {
      open() {}
      send() {
        this.status = 200;
        this.responseText = JSON.stringify({ library: stored || null });
      }
    };
    // jsdom has no layout, so list items are placed 58 pixels apart.
    Object.defineProperty(w.HTMLElement.prototype, "offsetTop", {
      get() {
        return this.matches(".song, .card")
          ? [...this.parentElement.children].indexOf(this) * 58
          : 0;
      },
    });
    w.HTMLElement.prototype.getBoundingClientRect = function () {
      const item = this.matches(".song, .card"),
        list = this.matches("#trackRows, #playlists");
      const top = item ? this.offsetTop : 0,
        height = item ? 58 : list ? this.children.length * 58 : 0;
      return { left: 0, top, right: 0, bottom: top + height, width: 0, height };
    };
    let paused = true;
    Object.defineProperty(w.HTMLMediaElement.prototype, "paused", {
      get: () => paused,
    });
    w.HTMLMediaElement.prototype.play = async function () {
      paused = false;
      this.dispatchEvent(new w.Event("play"));
    };
    w.HTMLMediaElement.prototype.pause = function () {
      paused = true;
      this.dispatchEvent(new w.Event("pause"));
    };
    w.fetch = async (url, opt) => {
      const body = JSON.parse(opt?.body || "{}");
      if (url === "/api/library" && opt) stored = body;
      if (url.endsWith("baslat")) {
        sentSongs = body.songs;
        batch = body.metin;
        albumTracks = body.album_tracks;
      }
      return {
        ok: true,
        json: async () =>
          ({
            "/api/bilgi": { klasor: "Music", ytdlp: "1", ffmpeg: true },
            "/api/durum": { ogeler: [] },
            "/api/baslat": { no: 1, places: [0] },
            "/api/kitaplik": rows,
            "/api/guncelleme": { guncelleme: { durum: "guncel" } },
            "/api/onizle": [],
            // Song 1 is in the library. The new song is on two services.
            "/api/find": {
              songs: ["Song 1", "New Song"].map((title, i) => ({
                id: body.source + ":" + i, source: body.source, title, artist: "Artist", album: "Disc", duration: 120,
              })),
              albums: [],
              artists: [],
            },
            "/api/katalog": body.id
              ? [1, 2, 3].map((i) => ({
                  kind: "song",
                  collectionId: 42,
                  artistName: "Artist",
                  trackName: "Song " + i,
                  artworkUrl100:
                    "https://is1-ssl.mzstatic.com/image/thumb/a.jpg/100x100bb.jpg",
                }))
              : [
                  {
                    artistName: "Band",
                    collectionName: "Disc",
                    collectionId: 42,
                    trackCount: 3,
                  },
                ],
          })[url] || {},
      };
    };
  },
});
const $ = (q) => w.document.querySelector(q),
  click = (q) => $(q).click();
// Saving to the file happens right after a change.
const saved = () => new Promise((r) => setTimeout(r, 20));
function openFirstAlbum() {
  click("#library [data-page='albums']");
  click(".shelfOpen");
}
function ctrlClick(selector) {
  $(selector).dispatchEvent(
    new w.MouseEvent("click", { bubbles: true, ctrlKey: true }),
  );
}
function context(selector, label) {
  $(selector).dispatchEvent(
    new w.MouseEvent("contextmenu", { bubbles: true, cancelable: true }),
  );
  [...w.document.querySelectorAll("#contextMenu button")]
    .find((b) => b.textContent === label)
    .click();
}
async function drag(a, b) {
  w.document.elementFromPoint = () => b;
  for (const [el, type, clientY] of [
    [a, "pointerdown", 0],
    [b, "pointermove", b.offsetTop + 10],
    [b, "pointerup", b.offsetTop + 10],
  ])
    el.dispatchEvent(new w.MouseEvent(type, { bubbles: true, buttons: 1, clientY }));
  await new Promise((r) => setTimeout(r, 60));
}
setTimeout(async () => {
  try {
    click("#library [data-page='albums']");
    assert.equal(w.document.querySelectorAll(".shelfOpen").length, 2);
    assert.equal($("#queue"), null);
    $("#volume").dispatchEvent(
      new w.WheelEvent("wheel", { deltaY: -100, bubbles: true }),
    );
    assert.equal($("#audio").volume, 0.82);
    $("#volume").dispatchEvent(
      new w.WheelEvent("wheel", { deltaY: 100, bubbles: true }),
    );
    assert.equal($("#audio").volume, 0.8);
    const spotifyArt = "https://image-cdn-fa.spotifycdn.com/image/abc";
    assert.equal(w.coverUrl(spotifyArt), spotifyArt);
    assert.equal(
      w.coverUrl("https://image-cdn-fa.spotifycdn.com.example.org/image/abc"),
      null,
    );
    assert.equal(
      w.coverUrl("abcdefghijk"),
      "https://i.ytimg.com/vi/abcdefghijk/hqdefault.jpg",
    );
    click("#grid");
    openFirstAlbum();
    assert.equal($(".title").firstChild.textContent, "Song 1");
    click(".title");
    assert.equal($(".title").getAttribute("aria-pressed"), "false");
    assert.equal($("#selection"), null);
    ctrlClick(".title");
    assert.equal($(".title").getAttribute("aria-pressed"), "true");
    click(".trackNumber button");
    assert.ok($("#audio").src.includes("/medya/1?"));
    assert.equal($("#collectionPlay").textContent, "Pause");
    assert.equal($("#now .albumLink"), null);
    assert.equal(
      $(".current [data-play] path").getAttribute("d"),
      $("#play path").getAttribute("d"),
    );
    $("#audio").currentTime = 45;
    click(".current [data-play]");
    assert.ok(w.eval("isPaused()"));
    click("#collectionPlay");
    assert.equal($("#audio").currentTime, 45);
    assert.ok(!w.eval("isPaused()"));

    const space = () =>
      w.document.body.dispatchEvent(
        new w.KeyboardEvent("keydown", {
          key: " ",
          code: "Space",
          bubbles: true,
          cancelable: true,
        }),
      );
    space();
    assert.ok(w.eval("isPaused()"));
    space();
    assert.ok(!w.eval("isPaused()"));
    w.taskbarAction("like");
    assert.equal($("#like").getAttribute("aria-pressed"), "true");
    assert.equal($("dialog[open]"), null);
    const side = (button) =>
      w.dispatchEvent(
        new w.MouseEvent("mouseup", { button, cancelable: true }),
      );
    click('[data-page="likes"]');
    side(3);
    // The button waits until the album was looked up.
    await new Promise((r) => setTimeout(r, 60));
    assert.ok($("#download"));
    side(4);
    assert.ok(!$("#download"));
    side(3);
    ctrlClick(".title");
    click("#next");
    assert.ok($("#audio").src.includes("/medya/2?"));
    assert.equal($(".current").dataset.song, "1");
    click("#create");
    $("#newName").value = "First";
    click("#editForm .ana");
    openFirstAlbum();
    assert.equal($(".length").textContent, "2:00");
    context("[data-song='1']", "Add to playlist");
    click("[data-choice]");
    assert.deepEqual(
      JSON.parse(w.localStorage.getItem("vinyra.library.1")).lists[0].ids,
      ["1", "2"],
    );
    // The same song again is a copy.
    context("[data-song='1']", "Add to playlist");
    click("[data-choice]");
    await saved();
    assert.deepEqual(stored.lists[0].ids, ["1", "2", "2"]);
    click("#playlists button");
    assert.equal(w.document.querySelectorAll("#trackRows .song").length, 3);
    assert.equal($(".albumHeading").textContent, "Album");
    assert.equal($("[data-add]"), null);
    await drag($("[data-tracks='0']"), $("[data-tracks='1']"));
    click("#create");
    $("#newName").value = "Second";
    click("#editForm .ana");
    await drag($("[data-lists='0']"), $("[data-lists='1']"));
    const prefs = JSON.parse(w.localStorage.getItem("vinyra.library.1"));
    assert.deepEqual(prefs.lists[1].ids, ["2", "1", "2"]);
    assert.deepEqual(prefs.likes, ["1"]);

    // The music follows its playlist, and a missing file is skipped.
    click('#playlists [data-lists="1"]');
    ctrlClick('[data-row="0"] .title');
    ctrlClick('[data-row="1"] .title');
    assert.equal($("#collectionPlay").textContent, "Play 2 songs");
    click("#collectionPlay");
    assert.equal(w.eval("[queue.map((t) => t.id).join(''), playingOnly].join()"), "21,true");
    assert.equal($("#collectionPlay").textContent, "Pause");
    w.eval("clearSelection()");
    const playing = () => w.eval("[queue.map((t) => t.id).join(''), position, isPaused()].join()");
    click('#playlists [data-lists="1"]');
    click('[data-play="1"]');
    assert.equal(playing(), "212,1,false");
    context('[data-row="0"]', "Remove from playlist");
    assert.equal(playing(), "12,0,false");
    w.eval("skipBroken(audioEl.src)");
    assert.equal(playing(), "12,1,false");
    w.eval("skipBroken(audioEl.src)");
    assert.equal(playing(), "12,1,true");
    w.eval("stepBack()");
    assert.equal(playing().slice(0, 3), "212");

    // A renamed file keeps its playlists and likes.
    const [old, now] = ["0123456789abcdef", "fedcba9876543210"];
    w.eval(`prefs.lists[1].ids.push("${old}"); prefs.likes.push("${old}"); save()`);
    rows.push({ ...rows[0], id: now, was: [old] });
    await w.libraryScan();
    await saved();
    assert.deepEqual(stored.lists[1].ids, ["2", "1", "2", now]);
    assert.deepEqual(stored.likes, ["1", now]);
    rows.pop();
    w.eval("prefs.lists[1].ids.pop(); prefs.likes.pop(); save()");
    await w.libraryScan();
    await saved();

    // Nothing is lost when the browser storage and the file differ.
    const load = (local, file) => {
      const key = "vinyra.library.1",
        kept = [w.localStorage.getItem(key), stored];
      if (local) w.localStorage.setItem(key, JSON.stringify(local));
      else w.localStorage.removeItem(key);
      stored = file;
      const names = w.loadLibrary().lists.map((list) => list.key).join();
      w.localStorage.setItem(key, kept[0]);
      stored = kept[1];
      return names;
    };
    const library = (key, saved) => ({ lists: [{ key, ids: [] }], likes: [], saved });
    assert.equal(load(null, library("file", 5)), "file");
    assert.equal(load(library("local"), null), "local");
    assert.equal(load(library("local"), library("file", 5)), "local,file");
    assert.equal(load(library("local", 9), library("file", 5)), "local");
    assert.equal(load(library("local", 4), library("file", 5)), "file");
    openFirstAlbum();
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(w.document.querySelectorAll(".song.missing").length, 1);
    const cached = w.localStorage.getItem(w.eval("cacheKey"));
    assert.ok(cached);
    await w.libraryScan();
    assert.equal(w.document.querySelectorAll(".song.missing").length, 1);
    ctrlClick(".missing .title");
    assert.ok($(".missing.selected"));
    assert.equal($("#getSelected"), null);
    $(".title").dispatchEvent(
      new w.MouseEvent("click", { bubbles: true, shiftKey: true }),
    );
    assert.equal(w.document.querySelectorAll(".selected").length, 3);
    context(".missing .title", "Download");
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(batch, "Artist - Song 3 opus");
    assert.equal(
      albumTracks[0].cover,
      "https://is1-ssl.mzstatic.com/image/thumb/a.jpg/1000x1000bb.jpg",
    );
    assert.equal(
      w.fullCover(
        "https://cdn-images.dzcdn.net/images/cover/a/250x250-000000-80-0-0.jpg",
      ),
      "https://cdn-images.dzcdn.net/images/cover/a/1000x1000-000000-80-0-0.jpg",
    );
    // jsdom has no layout engine. Simulate a viewport jumping between the
    // two ends of a library and check that selection follows the track ID.
    rows.splice(
      0,
      rows.length,
      ...Array.from({ length: 5000 }, (_, i) => ({
        id: String(i),
        tags: {
          baslik: String(i).padStart(5, "0"),
          sure: 120,
          kapak: true,
          art_id: "shared",
        },
      })),
    );
    click('[data-page="downloads"]');
    await w.libraryScan();
    const style = w.document.createElement("style");
    style.textContent = "#trackRows { --row-step: 58px }";
    w.document.head.append(style);
    Object.defineProperty(w.document.body, "clientHeight", { value: 600 });
    click('[data-page="all"]');
    assert.ok(w.document.querySelectorAll(".song").length < 50);
    assert.equal($('[data-row="0"] img').src, $('[data-row="1"] img').src);
    ctrlClick('[data-row="0"] .title');
    const jump = (index) => {
      $("#trackRows").getBoundingClientRect = () => ({ top: -index * 58 });
      w.document.body.dispatchEvent(new w.Event("scroll"));
    };
    jump(4990);
    assert.equal($('[data-row="0"]'), null);
    ctrlClick('[data-row="4999"] .title');
    jump(0);
    assert.ok($('[data-row="0"].selected'));
    click("#create");
    $("#newName").value = "Across windows";
    click("#editForm .ana");
    // Songs can be deleted from every list, and Ctrl+D clears the selection.
    ctrlClick('[data-row="0"] .title');
    assert.ok($(".song.selected"));
    w.document.body.dispatchEvent(
      new w.KeyboardEvent("keydown", { key: "d", ctrlKey: true, bubbles: true, cancelable: true }),
    );
    assert.equal($(".song.selected"), null);
    const menuLabels = () => {
      $('[data-row="0"]').dispatchEvent(new w.MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
      return [...w.document.querySelectorAll("#contextMenu button")].map((b) => b.textContent);
    };
    assert.ok(menuLabels().includes("Delete song"));
    assert.deepEqual(
      Array.from(
        w.document.querySelectorAll(".song .title"),
        (t) => t.textContent,
      ),
      ["00000", "04999"],
    );

    // First launch: the folder and tools are chosen, the download is followed to its end.
    const calls = [],
      fetched = w.fetch;
    let setup = { calisiyor: true, mesaj: "Downloading FFmpeg…", oran: 0.5 };
    w.fetch = async (url, opt) => {
      const reply = (data) => ({ ok: true, json: async () => data });
      if (url === "/api/kur") calls.push(JSON.parse(opt.body));
      if (url === "/api/kur") return reply({ tamam: true });
      if (url === "/api/kurulum") return reply(setup);
      return fetched(url, opt);
    };
    w.eval("toolInfo = {}; openSetup(true)");
    assert.ok($("#setup").open);
    assert.ok(!$("#setupTools").hidden);
    w.setMusicFolder("D:\\Songs\\");
    assert.equal($("#setupToolsPath").textContent, "D:\\Songs\\tools");
    click("#setupGo");
    await new Promise((r) => setTimeout(r, 60));
    assert.deepEqual(calls, [{ klasor: "D:\\Songs\\", araclar: true }]);
    assert.equal($("#setupState").textContent, "Downloading FFmpeg…");
    assert.equal($("#setupBar").style.getPropertyValue("--done"), "50%");
    assert.ok($("#setupGo").disabled);
    setup = { calisiyor: false, basarili: true };
    await new Promise((r) => setTimeout(r, 700));
    assert.ok(!$("#setup").open);
    // A small library again: one song of an album with three, and a single.
    rows.splice(0, rows.length, ...[["Song 1", "Disc", "Band"], ["Alone", "Alone", "Artist"]].map(([baslik, album, album_artist], i) => ({
      id: "s" + i,
      tags: { album, album_artist, sanatci: "Artist", baslik, track: "1", sure: 120, kapak: true },
    })));
    w.eval("releases.clear(); singles.clear()");
    await w.libraryScan();
    // The albums of single songs can be hidden, and live pages are never played from.
    w.eval("navigate('albums')");
    assert.equal(w.document.querySelectorAll("#detail .shelfCard").length, 2);
    click(".hideSingles input");
    assert.equal(w.document.querySelectorAll("#detail .shelfCard").length, 2);
    await new Promise((r) => setTimeout(r, 700));
    assert.deepEqual([...w.eval("singles.values()")], [false, true]);
    assert.ok(!$(".hideSingles").classList.contains("checking"));
    assert.deepEqual([...w.document.querySelectorAll("#detail .shelfName")].map((el) => el.textContent), ["Disc"]);
    click(".hideSingles input");
    assert.equal(w.document.querySelectorAll("#detail .shelfCard").length, 2);
    assert.ok(!w.eval("guests.set('new:deezer:1', { key: 'new:deezer:1', name: 'A', kind: 'Artist', rows: [] }), collection('new:deezer:1')"));
    // Home opens although something that was played lately is not in the library any more.
    w.eval("prefs.recent = ['album:gone', 'artist:gone', ...(prefs.recent || [])]; homeFilter = 'all'; navigate('home'); renderLibrary()");
    assert.ok($("#detail .quickItem"));
    w.eval("prefs.recent = prefs.recent.slice(2); navigate('albums')");
    // New music: a song of two services is there once, and one you have is not new.
    w.eval("toolInfo = { ytdlp: '1', ffmpeg: true }; navigate('home')");
    $("#search").value = "song";
    $("#search").dispatchEvent(new w.Event("input", { bubbles: true }));
    await new Promise((r) => setTimeout(r, 900));
    const fresh = [...w.document.querySelectorAll("#trackRows > .song.missing")];
    assert.deepEqual(fresh.map((row) => row.querySelector(".title").textContent), ["New Song"]);
    assert.equal($(".newHead h2").textContent, "Live search");
    assert.ok(!$("#searchBox").classList.contains("searching"));
    // Turkish letters in any form, other endings and one wrong letter.
    assert.ok(w.eval("nearText(searchWords('BIR PESIMISTIN gözyaşlarını'), plainWords('Bir Pesimistin Gözyaşları'))"));
    assert.ok(w.eval("nearText(searchWords('guneş sogut'), plainWords('GÜNEŞ Söğüt'))"));
    assert.ok(w.eval("nearText(searchWords('pesimistn'), plainWords('Pesimistin'))"));
    assert.ok(!w.eval("nearText(searchWords('house'), plainWords('Mouse'))"));
    assert.ok(!w.eval("nearText(searchWords('pesimistin yarın'), plainWords('Bir Pesimistin Gözyaşları'))"));
    assert.equal(w.eval("titleKey('KIŞ') === titleKey('Kış')"), true);
    assert.equal(w.eval("totalTime([{ d: { sure: 2700 } }, { d: { sure: 3 } }])"), "45 min 3 sec");
    fresh[0].querySelector(".getTrack").click();
    await new Promise((r) => setTimeout(r, 60));
    assert.deepEqual(sentSongs.map((song) => [song.arama, song.platform]), [["Artist New Song", "deezer"]]);
    // A downloaded song stays in the live search, where it plays and has a tick.
    // The pretended download has ended already, so it gets a job of its own.
    w.eval("{ const t = visible.find((t) => t.title === 'New Song'); landSong({ key: 'search', found: new Map([[t.id, t]]) }, t.id, '99'); }");
    const landed = $('#trackRows > [data-id="99"]');
    assert.ok(landed.dataset.song && !landed.classList.contains("missing"));
    assert.ok(landed.querySelector("[data-play]") && landed.querySelector(".getTrack.got"));
    w.eval("redrawFound()");
    assert.equal(w.document.querySelectorAll('#trackRows > [data-id^="99"]').length, 1);
    assert.ok(w.eval("visible.findIndex((t) => t.id === '99') >= liveFrom"));
    w.eval("songs.delete('99'); landing.delete('99'); arrived.clear(); redrawFound()");
    // On the page of a found artist too.
    w.eval(`guests.set("new:deezer:2", { key: "new:deezer:2", name: "Artist", kind: "Artist", rows: [], albums: [],
      songs: ["Song 1", "New Song"].map((title, i) => ({ id: "deezer:" + i, source: "deezer", title, artist: "Artist", album: "Disc", duration: 120 })) });
      navigate("new:deezer:2")`);
    assert.deepEqual([...w.document.querySelectorAll("#trackRows > .song")].map((row) => !!row.querySelector("[data-play]")), [true, false]);
    w.eval("guests.delete('new:deezer:2'); navigate('search')");
    // Uncertain songs are shown before the download.
    w.eval(`window.checked = []; rows = ["a", "b", "c"].map((name) => ({ satir: name, arama: name, format: "opus", state: name === "a" ? "hazir" : "kontrol", video: "v", found: "Other" }));
      checkSongs().then((go) => checked.push(go))`);
    assert.equal($("#checkRows").children.length, 2);
    w.eval("showSummary()");
    assert.ok($("#baslat").classList.contains("warn"));
    click('#checkRows [data-act="accept"]');
    assert.equal($("#checkRows").children.length, 1);
    assert.ok($("#checkSongs").open);
    click('#checkRows [data-act="accept"]');
    // The last one closes the window without starting the download.
    assert.ok(!$("#checkSongs").open);
    assert.ok(!$("#baslat").classList.contains("warn"));
    await new Promise((r) => setTimeout(r, 20));
    assert.deepEqual([...w.checked], [false]);
    assert.equal(w.eval("checkSongs()"), true);
    w.eval("rows = []");
    // Every song pasted from Spotify is listed, or the page says why it is not.
    const plainFetch = w.fetch;
    const failing = new Set(["T9"]);
    w.fetch = async (url, opt) => {
      const body = JSON.parse(opt?.body || "{}");
      const answer = (data, ok = true) => ({ ok, json: async () => data });
      if (url === "/api/onizle")
        return answer(body.metin.split("\n").filter(Boolean).map((line) =>
          ({ satir: line, arama: line, format: "opus", playlist: line.includes("://") })));
      if (url === "/api/open") {
        const id = body.arama.match(/track\/(\w+)/)[1];
        if (failing.has(id)) return answer({ hata: "Could not read the Spotify page." }, false);
        // T1 and T2 are two recordings with the same name.
        const title = id === "T2" ? "Name T1" : "Name " + id;
        return answer({ songs: [{ satir: "spotify:track:" + id + " opus", arama: "Artist " + title, format: "opus", spotify: id,
          platform: "spotify", info: { title, artist: "Artist", album: "", duration: 100 } }] });
      }
      if (url === "/api/match") return answer({ ...body.song, video: "v" + body.song.spotify, matched: true });
      return plainFetch(url, opt);
    };
    const track = (id) => "https://open.spotify.com/track/" + id;
    w.eval("OPEN_PAUSE = 1");
    w.pasted = [...Array.from({ length: 10 }, (_, i) => track("T" + i)), track("T3") + "?si=x",
      "https://open.spotify.com/local/Some+Band/Demo/Home%20Song/213"].join("\n");
    w.eval("clearList(); addDownload(pasted)");
    await new Promise((r) => setTimeout(r, 700));
    assert.equal(w.eval("readySongs().length"), 10, "nine linked songs and the local file");
    assert.ok(w.eval("rows.some((o) => o.arama === 'Some Band - Home Song')"));
    assert.match($("#ozet").textContent, /1 could not be opened/);
    assert.match($("#uyarilar").textContent, /Name T3/, "the song that is in the list twice");
    failing.clear();
    click('#tablo [data-act="retry"]');
    await new Promise((r) => setTimeout(r, 400));
    assert.equal(w.eval("readySongs().length"), 11);
    assert.doesNotMatch($("#ozet").textContent, /could not be opened/);
    // A YouTube video is taken as a link, whatever its form, and playlists stay playlists.
    const video = "https://www.youtube.com/watch?v=XT8fiaJ7suA";
    for (const link of ["https://youtu.be/XT8fiaJ7suA?si=abc", video + "&list=RDXT8fiaJ7suA", "https://youtube.com/shorts/XT8fiaJ7suA"])
      assert.equal(w.eval(`takesLink("${link}") && videoLink("${link}")`), video);
    assert.equal(w.eval(`takesLink("${video}&list=PL123") && videoLink("${video}&list=PL123")`), "");
    assert.ok(!w.eval('takesLink("https://www.youtube.com/@someone") || takesLink("https://example.org/watch?v=XT8fiaJ7suA")'));
    w.eval("clearList()");
    // Names in the download list open their page of the live search.
    w.fetch = async (url, opt) => {
      if (url !== "/api/find") return plainFetch(url, opt);
      const { artist } = JSON.parse(opt.body);
      const artists = [["Other", 9, 1], ["New Band", 9, 2], ["New Band", 50, 3]].map(([name, fans, id]) => ({ source: "deezer", name, fans, id }));
      return { ok: true, json: async () => (artist ? { songs: [], albums: [] } : { songs: [], albums: [], artists }) };
    };
    w.eval(`navigate("downloads"); rows = [{ satir: "x", arama: "x", format: "opus", state: "hazir", info: { title: "X", artist: "New Band", album: "New Disc" } }]; drawRows()`);
    assert.equal($("#tablo [data-live-album]").dataset.artist, "New Band");
    click("#tablo [data-live-artist]");
    await new Promise((r) => setTimeout(r, 60));
    assert.equal(w.eval("page"), "new:deezer:3");
    // A song you have is marked and not downloaded again, unless the format, the length or, for an
    // album link, the album is another one.
    w.eval(`navigate("downloads"); window.have = (more, info) => ownFile({ satir: "x", arama: "x", format: "opus", ...more, info: { title: "Song 1", artist: "Artist", album: "Elsewhere", ...info } });
      songs.get("s0").format = "opus"`);
    assert.equal(w.eval("have()?.id"), "s0");
    assert.ok(!w.eval("have({ format: 'mp3' }) || have({ chosen: true }) || have({}, { title: 'Song 9' }) || have({ album_track: {} })"));
    assert.ok(!w.eval("have({}, { duration: songs.get('s0').d.sure + 60 })"));
    w.eval(`rows = ["Song 1", "Song 9"].map((title) => ({ satir: title, arama: title, format: "opus", state: "hazir", info: { title, artist: "Artist" } })); drawRows(); showSummary()`);
    assert.equal($("#baslat").textContent, "Download 1 song");
    assert.match($("#tablo .rozet").textContent, /Downloaded/);
    assert.equal($("#tablo [data-done]").dataset.done, "s0");
    // Its cover and album come from the file.
    assert.match($("#tablo .art img").getAttribute("src"), /^\/medya\/\w+\/kapak/);
    assert.equal($("#tablo .albumCell").textContent, "Disc");
    w.eval("navigate('downloads'); clearList()");
    w.fetch = plainFetch;
    // Jellyfin: sign in, see what would be copied, sync, and read the library again.
    const asked = [];
    const server = { connected: false, progress: { running: false } };
    w.fetch = async (url, opt) => {
      if (!url.startsWith("/api/jellyfin")) return plainFetch(url, opt);
      const body = JSON.parse(opt?.body || "{}"),
        action = url.slice(14);
      if (action) asked.push([action, body]);
      let answer = server;
      if (action === "connect") Object.assign(server, { connected: true, url: body.url, user: body.user, server: "Home", listen: true, send: true, get: false, auto: true, folder: "", places: ["/media/music"] });
      if (action === "settings") Object.assign(server, body);
      if (action === "check") answer = { send: 2, get: 1, sendBytes: 9e6, getBytes: 2e9, skipped: 3, waiting: 0, unplayable: 0 };
      if (action === "refresh") answer = { changed: true, count: 1 };
      if (action === "songs")
        answer = server.connected ? { moved: {}, rows: [{ id: "feedfeedfeedfeed", version: 0, date: "2026-01-02T03:04:05Z", format: "mp3", name: "Far", stream: true, tags: { baslik: "Far", sanatci: "Away", album: "Server Disc", sure: 100, kapak: true, art_id: "aa" } }] } : {};
      if (action === "sync") {
        answer = { started: true };
        server.progress = { running: false, sent: 2, got: 1, failed: 0 };
      }
      return { ok: true, json: async () => structuredClone(answer) };
    };
    const soon = () => new Promise((r) => setTimeout(r, 60));
    w.eval('navigate("settings")');
    await soon();
    assert.ok(!$("#jellyfinSignIn").hidden && $("#jellyfinReady").hidden);
    $("#jellyfinUrl").value = "nas:8096";
    $("#jellyfinUser").value = "me";
    $("#jellyfinPassword").value = "secret";
    $("#jellyfinSignIn").dispatchEvent(new w.Event("submit", { cancelable: true }));
    await soon();
    const copying = () => asked.splice(0).filter(([action]) => !["songs", "refresh"].includes(action));
    assert.deepEqual(copying(), [["connect", { url: "nas:8096", user: "me", password: "secret" }]]);
    // The songs of the server are in the library and play from there. They have no file to delete or show.
    const far = "songs.get('feedfeedfeedfeed')";
    assert.equal(w.eval(far + ".url"), "/medya/feedfeedfeedfeed?v=0");
    assert.ok(w.eval(far + ".added > 0 && [...albums.values()].some((a) => a.name === 'Server Disc')"));
    const farMenu = w.eval(`navigate("all"); menuForRow(visible.findIndex((t) => t.stream)).flat().map(([name]) => name)`);
    assert.ok(farMenu.includes("Play") && farMenu.includes("Add to playlist"));
    assert.ok(!farMenu.some((name) => /Delete|Explorer|another version/.test(name)));
    w.eval('navigate("settings")');
    await soon();
    // Without the folder there is nothing to copy.
    click("#jellyfinSync");
    await soon();
    assert.deepEqual(copying(), []);
    assert.equal($("#jellyfinPassword").value, "");
    assert.ok($("#jellyfinSignIn").hidden && !$("#jellyfinReady").hidden);
    assert.match($("#jellyfinPlaces").textContent, /\/media\/music/);
    $("#jellyfinFolder").value = "\\\\nas\\music";
    $("#jellyfinFolder").dispatchEvent(new w.Event("change"));
    await soon();
    assert.equal(copying()[0][1].folder, "\\\\nas\\music");
    click("#jellyfinSync");
    await soon();
    asked.length = 0;
    assert.match($("#confirm p").textContent, /2 songs \(9 MB\).*1 song \(2\.0 GB\)/);
    click("#confirm [data-yes]");
    await soon();
    const [synced] = copying();
    assert.equal(synced[0], "sync");
    assert.equal(synced[1].again, false);
    assert.match($("#jellyfinInfo").textContent, /2 songs sent · 1 song received/);
    w.fetch = plainFetch;
    // Without the tools the window cannot be closed, not even when the download failed.
    w.eval("window.answers = []; toolInfo = { ytdlp: '', ffmpeg: false }; toolsReady().then((ready) => answers.push(ready))");
    await new Promise((r) => setTimeout(r, 60));
    assert.ok($("#setup").open);
    const stays = () => {
      const esc = new w.KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
      w.document.dispatchEvent(esc);
      return esc.defaultPrevented && $("#setup").open;
    };
    assert.ok(stays());
    setup = { calisiyor: true, mesaj: "", oran: 0 };
    click("#setupGo");
    await new Promise((r) => setTimeout(r, 60));
    assert.ok(stays());
    setup = { calisiyor: false, basarili: false, mesaj: "No internet" };
    await new Promise((r) => setTimeout(r, 700));
    assert.ok(stays());
    assert.equal($("#setupGo").textContent, "Try again");
    assert.ok(!$("#setupGo").disabled);
    assert.deepEqual([...w.answers], []);
    // Once they are here, what was waiting goes on.
    setup = { calisiyor: false, basarili: true };
    click("#setupGo");
    await new Promise((r) => setTimeout(r, 200));
    assert.ok(!$("#setup").open);
    assert.deepEqual([...w.answers], [true]);
    console.log("UI smoke passed", batch);
  } finally {
    w.close();
  }
}, 100);
