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
  );
let batch, albumTracks, stored;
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
    const cached = w.localStorage.getItem("vinyra.releases.2");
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
    // Without the tools the window cannot be closed, until they download or that failed.
    w.eval("toolInfo = {}; openSetup()");
    assert.ok($("#setupHide").hidden);
    const esc = new w.KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    w.document.dispatchEvent(esc);
    assert.ok(esc.defaultPrevented);
    setup = { calisiyor: true, mesaj: "", oran: 0 };
    click("#setupGo");
    await new Promise((r) => setTimeout(r, 60));
    assert.ok(!$("#setupHide").hidden);
    setup = { calisiyor: false, basarili: false, mesaj: "No internet" };
    await new Promise((r) => setTimeout(r, 700));
    assert.equal($("#setupHide").textContent, "Close");
    click("#setupHide");
    assert.ok(!$("#setup").open);
    click("#downloadsBtn");
    // Closed while the tools download: a card follows them and downloads wait for them.
    setup = { calisiyor: true, mesaj: "Getting the download tools… 40%", oran: 0.4 };
    w.eval("toolInfo = { ytdlp: '', ffmpeg: false }; watchSetup()");
    await new Promise((r) => setTimeout(r, 60));
    assert.ok(!$("#toolCard").hidden && !$("#notices").classList.contains("elsewhere"));
    assert.equal($("#toolCard").style.getPropertyValue("--done"), "40%");
    w.eval("window.answers = []; toolsReady().then((ready) => answers.push(ready))");
    await new Promise((r) => setTimeout(r, 60));
    assert.deepEqual([...w.answers], []);
    assert.ok($("#baslat").disabled);
    assert.equal($("#baslat").textContent, "Waiting for the tools…");
    setup = { calisiyor: false, basarili: true };
    await new Promise((r) => setTimeout(r, 1200));
    assert.deepEqual([...w.answers], [true]);
    assert.ok($("#toolCard").hidden);
    // A failed download lets the waiting songs go and offers another try.
    setup = { calisiyor: true, mesaj: "", oran: 0 };
    w.eval("toolInfo = { ytdlp: '', ffmpeg: false }; toolsReady().then((ready) => answers.push(ready)); watchSetup()");
    await new Promise((r) => setTimeout(r, 60));
    setup = { calisiyor: false, basarili: false, mesaj: "No internet" };
    await new Promise((r) => setTimeout(r, 1200));
    assert.deepEqual([...w.answers], [true, false]);
    assert.ok($("#toolCard").classList.contains("failed") && !$("#toolCard").hidden);
    console.log("UI smoke passed", batch);
  } finally {
    w.close();
  }
}, 100);
