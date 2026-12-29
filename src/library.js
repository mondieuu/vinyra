document.body.insertAdjacentHTML(
  "afterbegin",
  `
<div id="frame">
 <div class="frameSide">
  <button id="navBack" title="Back" disabled><svg viewBox="0 0 24 24"><path d="M15.5 5l-7 7 7 7"/></svg></button>
  <button id="navForward" title="Forward" disabled><svg viewBox="0 0 24 24"><path d="M8.5 5l7 7-7 7"/></svg></button>
 </div>
 <div class="frameCenter">
  <button data-page="home" id="homeBtn" title="Home"><svg viewBox="0 0 24 24"><path d="M4 11l8-7 8 7v9h-5v-6H9v6H4z"/></svg></button>
  <form id="searchBox" role="search">
   <svg viewBox="0 0 24 24"><circle cx="10.5" cy="10.5" r="6"/><path d="M19.5 19.5l-4.7-4.7"/></svg><i class="record" aria-hidden="true"></i>
   <input type="text" id="search" maxlength="500" spellcheck="false" autocomplete="off" aria-label="Search your library and new music" placeholder="Search your library and new music">
   <button type="button" id="searchClear" title="Clear" hidden><svg viewBox="0 0 24 24"><path d="M6 6l12 12M6 18 18 6"/></svg></button>
  </form>
  <button id="downloadsBtn" data-page="downloads" title="Downloads"><svg viewBox="0 0 24 24"><path d="M12 3.5v12m-5-5 5 5 5-5M4 16.5v4h16v-4"/></svg><b id="downloadCount"></b></button>
 </div>
 <div class="frameSide" id="windowButtons"></div>
</div>
<button id="libraryToggle" aria-expanded="false" aria-controls="library"><svg width="18" height="18" viewBox="0 0 24 24" stroke="currentColor" stroke-linecap="round" stroke-width="2"><path d="M4 6h16M4 12h16M4 18h16"/></svg>Library</button>
<aside id="library">
 <div class="line"><strong>Library</strong><button id="grid" title="Grid view"><svg viewBox="0 0 24 24"><path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z"/></svg></button><button id="list" title="List view"><svg viewBox="0 0 24 24"><path d="M4 5h2m4 0h10M4 12h2m4 0h10M4 19h2m4 0h10"/></svg></button></div>
 <button data-page="home"><svg viewBox="0 0 24 24"><path d="M4 11l8-7 8 7v9h-5v-6H9v6H4z"/></svg>Home</button>
 <button data-page="all"><svg viewBox="0 0 24 24"><path d="M9.5 17.5v-12l11-2v12M9.5 17.5a3 3 0 1 1-6 0 3 3 0 1 1 6 0m11-2a3 3 0 1 1-6 0 3 3 0 1 1 6 0"/></svg>Songs</button>
 <button data-page="albums"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2.5"/><path d="M6.5 12A5.5 5.5 0 0 1 12 6.5"/></svg>Albums</button>
 <button data-page="artists"><svg viewBox="0 0 24 24"><circle cx="12" cy="7" r="4"/><path d="M4 21v-2a8 6 0 0 1 16 0v2"/></svg>Artists</button>
 <button data-page="likes"><svg viewBox="0 0 24 24"><path d="M12 7 10 5A4.95 4.95 0 0 0 3 12L12 21 21 12A4.95 4.95 0 0 0 14 5Z"/></svg>Liked songs</button>
 <button data-page="settings"><svg viewBox="0 0 24 24"><path d="M4 6h4m4 0h8M4 12h10m4 0h2M4 18h3m4 0h9"/><circle cx="10" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="9" cy="18" r="2"/></svg>Settings</button>
 <div class="line"><h2 id="playlistsTitle">Playlists</h2><button id="create" title="Create playlist"><svg viewBox="0 0 24 24"><path d="M5 12h14M12 5v14"/></svg></button></div>
 <div id="playlists"></div>
</aside>
<form id="finder" role="search" hidden>
 <svg viewBox="0 0 24 24"><circle cx="10.5" cy="10.5" r="6"/><path d="M19.5 19.5l-4.7-4.7"/></svg>
 <input type="text" id="findText" maxlength="200" spellcheck="false" autocomplete="off" aria-label="Find on this page" placeholder="Find on this page">
 <output id="findCount"></output>
 <button type="button" id="findPrev" title="Previous (Shift+Enter)"><svg viewBox="0 0 24 24"><path d="M6 15l6-6 6 6"/></svg></button>
 <button type="button" id="findNext" title="Next (Enter)"><svg viewBox="0 0 24 24"><path d="M6 9l6 6 6-6"/></svg></button>
 <button type="button" id="findClose" title="Close (Esc)"><svg viewBox="0 0 24 24"><path d="M6 6l12 12M6 18 18 6"/></svg></button>
</form>
<div id="contextMenu" role="menu" hidden></div>
<dialog id="confirm"><h2></h2><p></p>
<label class="settingRow" hidden><span><b></b><small></small></span><input type="checkbox" class="anahtar" role="switch"></label>
<div class="dialogActions"><button type="button" data-close>Cancel</button><button type="button" data-other hidden></button><button type="button" class="danger" data-yes></button></div></dialog>
<dialog id="setup"><img src="/icon.png" width="56" height="56" alt="">
 <h2 id="setupTitle"></h2>
 <section><h3>Where should your songs be saved?</h3>
  <div class="line folderRow"><input type="text" id="setupPath" spellcheck="false" autocomplete="off" aria-label="Music folder"><button type="button" id="setupBrowse">Choose folder</button></div>
  <small>Downloads go here, and your library is read from here. You can change it later in Settings.</small></section>
 <section id="setupTools"><h3>Download tools</h3>
  <ul><li id="setupYtdlp"><b>yt-dlp</b>finds and downloads the songs</li><li id="setupFfmpeg"><b>FFmpeg</b>converts them and adds covers</li></ul>
  <small>Vinyra needs these free tools. They come from their official sources (about 60 MB) and are saved in <span id="setupToolsPath"></span>.</small></section>
 <div id="setupProgress"><div id="setupBar"></div><p id="setupState" role="status"></p></div>
 <div class="dialogActions"><button type="button" id="setupQuit" hidden>Quit Vinyra</button><button type="button" class="ana" id="setupGo"></button></div></dialog>
<dialog id="artwork"><h2>Choose cover</h2><small id="artTitle"></small>
<div class="line artSources"><button data-source="apple">Apple Music</button><button data-source="deezer">Deezer</button><button data-source="spotify">Spotify</button><button data-source="youtube">YouTube</button></div>
<div id="artResults" aria-live="polite"></div>
<form method="dialog" class="dialogActions"><button>Cancel</button></form></dialog>
<dialog id="versions"><small id="versionStep"></small><h2>Choose a version</h2><p id="versionQuery"></p>
<div id="versionResults"></div><div class="dialogActions"><button id="cancelVersion">Cancel</button></div></dialog>
<dialog id="checkSongs"><h2>Check these songs first</h2><p id="checkState" role="status"></p>
<div id="checkRows"></div><div class="dialogActions"><button type="button" id="checkRemove">Remove all</button><button type="button" id="checkClose">Close</button></div></dialog>
<dialog id="listEditor"><form>
 <h2>Edit playlist</h2>
 <div class="line listCover"><button type="button" id="pickCover" title="Choose a picture"></button>
  <div><button type="button" id="pickCoverText">Choose picture</button><button type="button" id="dropCover">Remove picture</button><small>Without a picture the playlist shows covers of its songs.</small></div></div>
 <input type="file" id="coverFile" accept="image/*" hidden>
 <label>Name<input type="text" name="name" maxlength="150" required spellcheck="false"></label>
 <label>Description<textarea name="about" maxlength="1000" rows="4" spellcheck="false"></textarea></label>
 <div class="dialogActions"><button type="button" data-close>Cancel</button><button class="ana">Save</button></div>
</form></dialog>
<dialog id="picker">
 <div class="pickHead"><div><small>Add songs to</small><h2 id="pickTitle"></h2></div><button type="button" id="pickClose" title="Close"><svg viewBox="0 0 24 24"><path d="M6 6l12 12M6 18 18 6"/></svg></button></div>
 <div class="pickBar"><div class="chips" role="group" aria-label="Show"><button type="button" data-kind="songs">Songs</button><button type="button" data-kind="artists">Artists</button><button type="button" data-kind="albums">Albums</button></div>
  <label class="pickSearch"><svg viewBox="0 0 24 24"><circle cx="10.5" cy="10.5" r="6"/><path d="M19.5 19.5l-4.7-4.7"/></svg><input type="text" id="pickText" maxlength="200" spellcheck="false" autocomplete="off"></label></div>
 <div id="pickSort"></div>
 <div id="pickInside" hidden><button type="button" id="pickBack" title="Back"><svg viewBox="0 0 24 24"><path d="M15.5 5l-7 7 7 7"/></svg></button><b></b></div>
 <div id="pickRows"></div>
 <div id="cart" class="empty">
  <div id="cartSongs"><div></div></div>
  <div class="cartBar"><button type="button" id="cartOpen" aria-expanded="false" title="Show the picked songs"><span id="cartArt"></span><span><b></b><small></small></span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6"/></svg></button><button type="button" class="ana" id="cartAdd"></button></div>
 </div>
</dialog>
<dialog id="coverView" aria-label="Cover"></dialog>
<div id="nowArt" title="Make smaller"></div>
<main id="detail" hidden></main>
<main id="settingsPage" hidden>
 <section class="hero line" id="settingsHero">
  <span class="art"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h4m4 0h8M4 12h10m4 0h2M4 18h3m4 0h9"/><circle cx="10" cy="6" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="9" cy="18" r="2"/></svg></span>
  <div><small>Vinyra</small><h1>Settings</h1><span class="meta" id="settingsInfo"></span>
   <div class="actions"><button type="button" id="openFolder">Open music folder</button><button type="button" id="refresh">Rescan</button><span id="scanInfo" aria-live="polite"></span></div></div>
  <div id="scanBar"><div></div></div>
 </section>
 <section class="settingGroup"><h2>Music folder</h2>
  <div class="settingRow folderRow"><input id="folderPath" type="text" spellcheck="false" aria-label="Music folder"><button type="button" id="browseFolder">Choose folder</button></div>
  <p>Your library is read from this folder and downloads are saved in it. Changing it does not move your songs. Vinyra asks what to do with its own tools folder.</p>
 </section>
 <section class="settingGroup" id="jellyfin"><h2>Jellyfin</h2>
  <form id="jellyfinSignIn">
   <p>Play the songs on your own Jellyfin server without downloading them, and send your songs there. Your password is used once to sign in and is not saved.</p>
   <div class="settingRow folderRow"><input type="text" id="jellyfinUrl" spellcheck="false" required placeholder="http://192.168.1.10:8096" aria-label="Address of the Jellyfin server"></div>
   <div class="settingRow folderRow"><input type="text" id="jellyfinUser" spellcheck="false" required autocomplete="off" placeholder="User name" aria-label="Jellyfin user name"><input type="password" id="jellyfinPassword" autocomplete="off" placeholder="Password" aria-label="Jellyfin password"><button>Connect</button></div>
  </form>
  <div id="jellyfinReady" hidden>
   <div class="settingRow"><span><span id="jellyfinName"></span><small id="jellyfinInfo" aria-live="polite"></small></span><span class="line"><button type="button" id="jellyfinSync">Sync now</button><button type="button" id="jellyfinOut">Sign out</button></span></div>
   <label class="settingRow"><span>Show Jellyfin songs in my library<small>They play from the server, without downloading them. This needs a connection to it.</small></span><input type="checkbox" class="anahtar" role="switch" id="jellyfinListen"></label>
   <label class="settingRow"><span>Send my songs to Jellyfin<small>Copies them into the folder below, sorted by artist and album.</small></span><input type="checkbox" class="anahtar" role="switch" id="jellyfinSend"></label>
   <div class="settingRow folderRow"><input type="text" id="jellyfinFolder" spellcheck="false" placeholder="\\\\server\\music" aria-label="Music folder of Jellyfin"></div>
   <p id="jellyfinPlaces"></p>
   <label class="settingRow"><span>Download all songs from Jellyfin<small>Saves every song that is only there in your music folder. Not needed for listening.</small></span><input type="checkbox" class="anahtar" role="switch" id="jellyfinGet"></label>
   <label class="settingRow"><span>Sync by itself<small>When Vinyra opens and after every download. Starts after your first sync.</small></span><input type="checkbox" class="anahtar" role="switch" id="jellyfinAuto"></label>
   <p>Nothing is ever deleted. A song you delete on one side stays on the other and does not come back.</p>
  </div>
 </section>
 <section class="settingGroup"><h2>Downloads</h2>
  <div class="settingRow sourceRow"><span>Order of services<small id="sourceInfo"></small></span><button type="button" id="sourceReset">Use the automatic order</button></div>
  <ol id="sourceOrder"></ol>
 </section>
 <section class="settingGroup"><h2>Appearance</h2>
  <label class="settingRow"><span>Animations<small>Smooth scrolling, moving lists and button effects.</small></span><input type="checkbox" class="anahtar" role="switch" id="motionEnabled"></label>
 </section>
 <section class="settingGroup"><h2>Keyboard and mouse</h2>
  <div class="keyList">
   <span><kbd>Space</kbd>Play or pause</span><span><kbd>Ctrl K</kbd>Search for music</span>
   <span><kbd>Ctrl F</kbd>Find on this page</span><span><kbd>Ctrl Click</kbd>Select songs</span>
   <span><kbd>Shift Click</kbd>Select a range</span><span><kbd>Ctrl A</kbd>Select all songs</span>
   <span><kbd>Ctrl C</kbd>Copy the selected songs</span><span><kbd>Ctrl V</kbd>Paste them into a playlist</span>
   <span><kbd>Ctrl D</kbd>Clear the selection</span><span><kbd>Ctrl Z</kbd>Undo a change or deletion</span>
   <span><kbd>Ctrl Y</kbd>Redo it</span><span><kbd>Esc</kbd>Cancel a drag</span>
   <span><kbd>F5</kbd>Refresh this page</span><span><kbd>Ctrl Q</kbd>Quit Vinyra</span>
  </div>
 </section>
 <section class="settingGroup"><h2>Covers and albums</h2>
  <p>Album and artist names come from the music files. A cover comes from the file, then from a cover or folder picture next to it, then from other songs on the album. Right-click a song and pick <b>Choose cover</b> for another one, which only shows in Vinyra.</p>
  <p>Opening an album looks it up on Deezer and Apple Music to show the songs you do not have.</p>
 </section>
</main>
<dialog id="editor"><form id="editForm">
 <h2 id="editTitle"></h2><div id="choices"></div>
 <input type="text" id="newName" maxlength="80" required placeholder="Playlist name" aria-label="Playlist name">
 <button class="ana">Create</button><button type="button" id="cancel">Cancel</button>
</form></dialog>
<div id="player">
 <audio id="audio" hidden></audio>
 <div class="line" id="nowSide"><div id="now"></div><button id="like" title="Like"></button></div>
 <div>
  <div class="line controls">
   <button id="shuffle" title="Shuffle"></button><button id="prev" title="Previous"></button>
   <button id="play" title="Play"></button><button id="next" title="Next"></button><button id="repeat" title="Repeat"></button>
  </div>
  <div class="line timeline"><span id="elapsed">0:00</span><span class="slide"><i></i><b></b><input id="seek" type="range" value="0" max="1000" step="any" aria-label="Position"></span><span id="duration">0:00</span></div>
 </div>
 <div class="line sound"><button id="mute" title="Mute"></button><span id="volumeBar" class="slide"><output id="volumeTip"></output><i></i><b></b><input id="volume" type="range" max="100" step="2" value="80" aria-label="Volume"></span></div>
</div>
<div id="toast" role="status" hidden></div>
<div id="notices"></div>`,
);
// New versions are shown on a card at the top right of every page.
$("#notices").append($("#guncelleme"));

const libraryKey = "vinyra.library.1";
// Playlists, liked songs and settings are kept in a file. The browser storage has a copy,
// but it belongs to the port Vinyra runs on, so it is empty when that one was taken.
// `saved` is the time of the last change: the newer of the two is used.
let fileReadable = true;
const prefs = loadLibrary();
function loadLibrary() {
  let local = null,
    file = null;
  try {
    local = JSON.parse(localStorage.getItem(libraryKey));
  } catch {}
  try {
    // The page cannot be drawn without it, and it comes from this computer.
    const request = new XMLHttpRequest();
    request.open("GET", "/api/library", false);
    request.send();
    if (request.status !== 200) throw new Error();
    file = JSON.parse(request.responseText).library;
  } catch {
    // Never written over then, because it may still be saved.
    fileReadable = false;
  }
  if (!local?.lists || !local.likes) local = null;
  if (!file && !local) return { lists: [], likes: [], view: "list", volume: 80 };
  if (!file) return local;
  // From before there was a file, or from a time it could not be read. Nothing may get lost.
  if (local && !local.saved)
    return {
      ...file,
      ...local,
      lists: [...local.lists, ...file.lists.filter((list) => !local.lists.some((p) => p.key === list.key))],
      likes: [...new Set([...file.likes, ...local.likes])],
    };
  if (local && local.saved > (file.saved || 0)) return local;
  if (file.settings) localStorage.setItem(AYAR_ANAHTARI, file.settings);
  return file;
}
let sending = false,
  sendAgain = false,
  sendFailed = false;
function storeLibrary() {
  // Without the file this copy is not known to be the newest, so both are joined later.
  if (fileReadable) prefs.saved = Math.max(Date.now(), (prefs.saved || 0) + 1);
  else delete prefs.saved;
  prefs.settings = localStorage.getItem(AYAR_ANAHTARI);
  localStorage.setItem(libraryKey, JSON.stringify(prefs));
  sendLibrary();
}
// One at a time, so an older version never arrives last.
async function sendLibrary() {
  if (!fileReadable) return;
  sendAgain = true;
  if (sending) return;
  sending = true;
  while (sendAgain) {
    sendAgain = false;
    try {
      await api("/api/library", prefs);
      sendFailed = false;
    } catch (e) {
      if (!sendFailed) tell(e.message);
      sendFailed = true;
    }
  }
  sending = false;
}
window.keepSettings = () => {
  if (localStorage.getItem(AYAR_ANAHTARI) !== prefs.settings) storeLibrary();
};
// Descriptions from the web can have codes such as &#x27; for an apostrophe, sometimes
// encoded twice, and link tags.
function plainText(text) {
  const box = document.createElement("textarea");
  for (let i = 0; i < 3 && /&(#\w+|\w+);/.test(text); i++) {
    box.innerHTML = text;
    text = box.value;
  }
  return (text || "").replace(/<\/?(?:a|b|i|br|p|span)\b[^>]*>/gi, "").trim();
}
for (const list of prefs.lists) if (list.about) list.about = plainText(list.about);
document.documentElement.classList.toggle("motionOff", prefs.motion === false);
delete prefs.sort;
delete prefs.setupLater;
delete prefs.sorts;
delete prefs.orders;
delete prefs.cardOrders;
if (prefs.recent) prefs.recent = prefs.recent.filter((key) => !key.startsWith("new:"));
// Playlists made before this was saved keep the order they are in now.
prefs.lists.forEach((list, i) => (list.created ??= i + 1));
// Focus borders only belong to people moving with the keyboard. Without this the
// browser also shows them after a click followed by any key, and they stay there.
document.addEventListener(
  "keydown",
  (e) => {
    if (e.key === "Tab") document.documentElement.classList.add("keys");
  },
  true,
);
document.addEventListener(
  "pointerdown",
  () => document.documentElement.classList.remove("keys"),
  true,
);
const audioEl = $("#audio");
// How loud the song is because of a pause or resume, from 0 to 1, next to the volume.
let loudness = 1,
  fadeTimer,
  pausing = false;
// A song that fades out already counts as paused.
const isPaused = () => audioEl.paused || pausing;
let songs = new Map(),
  albums = new Map(),
  // Albums and artists from the search that are not in the library. Only while Vinyra is open.
  guests = new Map(),
  page = "home",
  visible = [],
  queue = [],
  position = -1;
let scanned = false;
// How the open page is sorted: { by, down }, or null. Leaving the page resets it.
let pageSort = null;
// The chosen order of albums, artists and playlists. Like the sorting of songs it only
// lasts while its page is open.
let cardOrders = {};
let pending,
  toastTimer,
  scanId = 0;
// A new message while one is shown: the old text leaves upwards, the new one comes from
// below, and the box gives a little and takes its new size in one movement.
function refreshToast(toast, last, text, from) {
  const timing = { duration: 380, easing: EASING };
  const to = [toast.offsetWidth, toast.offsetHeight];
  // The lines must not break differently while the box changes.
  text.style.width = Math.ceil(text.getBoundingClientRect().width) + "px";
  last.className = "leaving";
  toast.append(last);
  last.animate([{ opacity: 1 }, { opacity: 0, translate: "0 -16px" }], { duration: 170, easing: "ease-in", fill: "forwards" }).onfinish = () =>
    last.remove();
  text.animate([{ opacity: 0, translate: "0 16px" }, { opacity: 1, translate: "0 0" }], { ...timing, delay: 90, fill: "backwards" });
  toast.sizing = toast.animate(
    [
      { width: from[0] + "px", height: from[1] + "px", scale: 1 },
      { scale: 1.05, offset: 0.35 },
      { width: to[0] + "px", height: to[1] + "px", scale: 1 },
    ],
    timing,
  );
  toast.sizing.onfinish = () => (text.style.width = "");
}
function tell(message) {
  clearTimeout(toastTimer);
  const toast = $("#toast"),
    from = !toast.hidden && [toast.offsetWidth, toast.offsetHeight];
  const last = toast.querySelector("span:not(.leaving)");
  if (from && last) last.style.width = last.offsetWidth + 1 + "px";
  const text = document.createElement("span");
  text.textContent = message;
  toast.sizing?.cancel();
  toast.replaceChildren(text);
  toast.hidden = false;
  if (from?.[0] && last && prefs.motion !== false) refreshToast(toast, last, text, from);
  toastTimer = setTimeout(() => ($("#toast").hidden = true), 4200);
}
// Playlists and liked songs as they were after the last save, to see what changed.
const libraryState = () => ({
  lists: new Map(prefs.lists.map((list) => [list.key, JSON.stringify(list)])),
  order: prefs.lists.map((list) => list.key),
  likes: JSON.stringify(prefs.likes),
});
let lastState = libraryState();
const undone = [],
  done = [];
// `own` is false for changes the user did not make directly, such as a finished
// download. Those cannot be undone.
// `files` describes songs that were deleted in the same step.
function save(own = true, files = null) {
  storeLibrary();
  const rows = page === playingFrom ? placed : null;
  placed = null;
  const now = libraryState();
  const change = { lists: [] };
  for (const key of new Set([...lastState.lists.keys(), ...now.lists.keys()])) {
    const before = lastState.lists.get(key),
      after = now.lists.get(key);
    if (before !== after) change.lists.push({ key, before, after });
  }
  if (lastState.order.join() !== now.order.join())
    change.order = { before: lastState.order, after: now.order };
  if (lastState.likes !== now.likes)
    change.likes = { before: lastState.likes, after: now.likes };
  lastState = now;
  // Two copies that changed places look the same in the saved list.
  if (rows || change.lists.some(({ key }) => key === playingFrom) || (change.likes && playingFrom === "likes")) followList(rows, own);
  if (files) change.files = files;
  if (!change.lists.length && !change.order && !change.likes && !files) return;
  if (own) {
    done.push(change);
    if (done.length > 100) done.shift();
    undone.length = 0;
    return;
  }
  // Older steps would throw away what the download added to the same playlist.
  const touched = new Set(change.lists.map(({ key }) => key));
  for (const steps of [done, undone])
    for (let i = steps.length - 1; i >= 0; i--) {
      if (!steps[i].lists.some(({ key }) => touched.has(key))) continue;
      // Deleted files can still come back, only not into that playlist.
      if (steps[i].files) steps[i].lists = steps[i].lists.filter(({ key }) => !touched.has(key));
      else steps.splice(i, 1);
    }
}
function describeChange({ lists, order, likes }) {
  const songsMoved = (before, after, name) => {
    const missing = (from, other) => {
      const rest = [...other];
      return from.filter((id) => {
        const i = rest.indexOf(id);
        if (i >= 0) rest.splice(i, 1);
        return i < 0;
      }).length;
    };
    const added = missing(after, before);
    const removed = missing(before, after);
    if (added && removed) return "songs changed in " + name;
    if (added) return songCount(added) + " added to " + name;
    if (removed) return songCount(removed) + " removed from " + name;
    return before.join() === after.join() ? "details of " + name : "song order in " + name;
  };
  if (likes) return songsMoved(JSON.parse(likes.before), JSON.parse(likes.after), "Liked songs");
  if (!lists.length) return order ? "playlist order" : "change";
  const [before, after] = [lists[0].before, lists[0].after].map((text) => text && JSON.parse(text));
  if ((before || after).pin) return (after ? "pinned album " : "unpinned album ") + (after || before).name;
  if (!before) return "new playlist " + after.name;
  if (!after) return "removed playlist " + before.name;
  return songsMoved(before.ids, after.ids, after.name);
}
let restoring = false;
async function stepBack(redo) {
  if (restoring) return;
  const change = (redo ? undone : done).pop();
  if (!change) return tell(redo ? "Nothing to redo." : "Nothing to undo.");
  const { files } = change;
  let restored;
  if (files) {
    restoring = true;
    try {
      if (redo) {
        // Deleting again is a new step. The ones after it can still be redone.
        const rest = [...undone],
          last = done.at(-1);
        await deleteSongs(tracks(files.ids), prefs.lists.find((list) => list.key === files.list));
        undone.splice(0, Infinity, ...rest);
        if (done.at(-1) === last) undone.push(change);
        return;
      }
      ({ restored } = await api("/api/restore", { ids: files.ids, klasor: ayarlar().klasor }));
    } catch (e) {
      (redo ? undone : done).push(change);
      return tell(e.message);
    } finally {
      restoring = false;
    }
    if (!restored.length)
      return tell(files.ids.length === 1 ? "This song is no longer in the Recycle Bin." : "These songs are no longer in the Recycle Bin.");
    Object.assign((prefs.covers ??= {}), files.covers);
    Object.assign((prefs.faces ??= {}), files.faces);
  }
  (redo ? done : undone).push(change);
  const side = redo ? "after" : "before";
  for (const { key, [side]: text } of change.lists) {
    const i = prefs.lists.findIndex((list) => list.key === key);
    if (!text) prefs.lists.splice(i, 1);
    else if (i < 0) prefs.lists.push(JSON.parse(text));
    else prefs.lists[i] = JSON.parse(text);
  }
  if (change.order) {
    const place = new Map(change.order[side].map((key, i) => [key, i]));
    prefs.lists.sort((a, b) => (place.get(a.key) ?? 1e6) - (place.get(b.key) ?? 1e6));
  }
  if (change.likes) prefs.likes = JSON.parse(change.likes[side]);
  storeLibrary();
  lastState = libraryState();
  if (!files) followList(null, true);
  if (files) {
    await libraryScan(true);
    updateNow();
    const name = prefs.lists.find((list) => list.key === files.list)?.name;
    const lost = files.ids.length - restored.length;
    return tell(
      songCount(restored.length) + " restored" + (name ? " with the playlist " + name : "") +
        (lost ? `. ${songCount(lost)} no longer in the Recycle Bin.` : "."),
    );
  }
  renderMoving();
  updateNow();
  tell((redo ? "Redone: " : "Undone: ") + describeChange(change));
}
// The page the current queue was started from, when it is a collection.
let playingFrom = null;
// Albums can be pinned between the playlists. A pin has the key of its album, which holds
// the songs. Its `ids` only find the album again when its key changes.
const playlistOf = (key) => prefs.lists.find((p) => p.key === key && !p.pin);
const albumAt = (key) => albums.get(key) || (guests.get(key)?.kind === "Album" ? guests.get(key) : undefined);
// The services in the order their covers and details are used.
const sourceOrder = () => prefs.sources || ["deezer", "apple", "spotify", "youtube"];
const pinOf = (key) => prefs.lists.find((p) => p.key === key && p.pin);
function addPin(album) {
  prefs.lists.push({
    key: album.key,
    name: album.name,
    artist: album.artist,
    pin: true,
    created: Date.now(),
    ids: localRows(album).map((t) => t.id),
  });
}
function togglePin(key) {
  const pin = pinOf(key),
    album = albums.get(key);
  if (!pin && !album) return;
  if (pin) prefs.lists = prefs.lists.filter((p) => p !== pin);
  else addPin(album);
  save();
  renderMoving();
  tell(pin ? `${pin.name} unpinned` : `${album.name} pinned to playlists`);
}
function followPins() {
  let changed = false;
  for (const pin of prefs.lists) {
    if (!pin.pin || albums.has(pin.key)) continue;
    const song = pin.ids.map((id) => songs.get(id)).find((t) => t?.d.album);
    const key = song && albumKey(song.d);
    if (!key || !albums.has(key) || pinOf(key)) continue;
    pin.key = key;
    changed = true;
  }
  if (!changed) return;
  lastState = libraryState();
  storeLibrary();
}
// Only what is in the library. The pages of the live search are for looking and downloading,
// so music never plays "from" them and they are not remembered on Home.
function collection(key) {
  const list = playlistOf(key);
  if (list) return { ...list, rows: tracks(list.ids), kind: "Playlist" };
  if (key === "likes")
    return {
      key,
      name: "Liked songs",
      rows: tracks(prefs.likes),
      kind: "Playlist",
    };
  const album = albums.get(key);
  if (album) return { ...album, kind: "Album" };
  // Saved keys can be from before accents were ignored.
  const person = artistIndex.get(key) || (key?.startsWith("artist:") && artistIndex.get(artistKey(key.slice(7))));
  return person ? { ...person, kind: "Artist" } : undefined;
}
function recent(field, value, limit) {
  prefs[field] = [
    value,
    ...(prefs[field] || []).filter((old) => old !== value),
  ].slice(0, limit);
}
const songCount = (n) => n + (n === 1 ? " song" : " songs");
const normalize = (s) =>
  (s || "").trim().replace(/\s+/g, " ").normalize().toLowerCase();
const primary = (name) =>
  (name || "")
    .split(/[,;]|\s+(?:feat\.?|ft\.?|featuring|&|with)\s+/i)[0]
    .trim();
// Services write the same artist in different ways: "MF DOOM" and "MF Doom", "Beyonce" and
// "Beyoncé", "Jay-Z" and "Jay Z". These are one artist. Any other difference is not ignored,
// so two artists never become one.
const nameKey = (name) =>
  fold(name)
    .replace(/[‘’´`]/g, "'")
    .replace(/[-‐‑‒–—]/g, " ")
    .replace(/\s+/g, " ")
    .trim() || normalize(name);
const baseKey = (d) =>
  "album:" +
  JSON.stringify([
    nameKey(primary(artist(d))),
    normalize(d.album.replace(/\s*[(\[][^)\]]*\bremaster(?:ed)?\b[^)\]]*[)\]]/gi, "")) ||
      normalize(d.album),
  ]);
const aliases = new Map();
const albumKey = (d) => d.group || aliases.get(baseKey(d)) || baseKey(d);
function albumLink(d) {
  return `<button class="albumLink" data-page="${esc(albumKey(d))}">${esc(d.album)}</button>`;
}
// A playlist can hold a song several times. Each further one is a copy: the same song
// with a number, so rows, the selection and the queue can tell them apart.
const copyName = (id, n) => (n ? id + " #" + n : id);
const keyOf = (t) => copyName(t.id, t.copy);
// The rows of the live search that are your own songs. Their tick stays.
const liveTicks = new Set();
function copyOf(song, n) {
  if (!n) return song;
  song.copies ??= [];
  return (song.copies[n] ??= Object.create(song, { copy: { value: n } }));
}
// Calls `use` with each id and how many of it came before.
function eachCopy(ids, use) {
  const seen = new Map();
  return ids.map((id) => {
    const n = seen.get(id) || 0;
    seen.set(id, n + 1);
    return use(id, n);
  });
}
const tracks = (ids) =>
  eachCopy(ids, (id, n) => songs.has(id) && copyOf(songs.get(id), n)).filter(Boolean);
const uniqueSongs = (rows) => [...new Map(rows.map((t) => [t.id, t])).values()];
// Whether a row is the playing one. On the page it plays from that is one exact copy.
function isCurrent(t) {
  const now = queue[position];
  if (!now || now.id !== t?.id) return false;
  // It was taken out of this list and only plays to its end.
  if (now === guest && page === playingPage) return false;
  if (page === playingPage && visible.some((row) => keyOf(row) === keyOf(now))) return keyOf(t) === keyOf(now);
  return !t.copy;
}
const artist = (d) => d.album_artist || d.sanatci || "";
const clockText = (s) =>
  Math.floor(s / 60) + ":" + String(Math.floor(s % 60)).padStart(2, "0");
// "45 min 3 sec" for an album or a playlist
function totalTime(rows) {
  const all = Math.round(rows.reduce((sum, t) => sum + (t.d.sure || 0), 0));
  const [h, m, s] = [Math.floor(all / 3600), Math.floor(all / 60) % 60, all % 60];
  if (h) return h + " hr" + (m ? ` ${m} min` : "");
  return [m && m + " min", s && s + " sec"].filter(Boolean).join(" ");
}
// `key` names a playlist whose picture must not change when its songs are reordered:
// the songs that made it are remembered for as long as they are in the playlist.
// Lists use small covers, and cards and the top of a page larger ones. Loading the full
// picture for each row would take much more memory.
// Deezer and Apple give a tiny preview, so theirs is asked for in the size that is shown.
const sized = (image, size) =>
  catalogSize(image.replace(/^(\/medya\/[^/?]+\/kapak)(?=\?|$)/, "$1/" + size), size > 192 ? 500 : 250);
// Both put the image size in the file name.
function catalogSize(url, size) {
  return url?.replace(/=w\d+-h\d+/, `=w${size}-h${size}`).replace(/\/\d+x\d+(?=(?:bb|-)[^/]*$)/, `/${size}x${size}`);
}
function cover(rows, mosaic = false, own = null, key = null, size = 192) {
  if (own)
    return `<span class="art"><img draggable="false" loading="lazy" src="/cover/${esc(own)}/${size}" alt="" onerror="this.remove()"></span>`;
  const images = new Map();
  const used = [];
  if (key && rows.length) {
    const inside = new Set(rows);
    const known = tracks(prefs.faces?.[key] || []).filter((t) => inside.has(t));
    rows = new Set([...known, ...rows]);
  }
  // The cover in your own files goes before the catalog's picture of a missing song.
  rows = [...rows];
  if (rows.some((t) => t.remote)) rows.sort((x, y) => !!x.remote - !!y.remote);
  for (const t of rows) {
    const custom = prefs.covers?.[t.id];
    const image = coverUrl(custom) || t.art;
    if (!image) continue;
    const group = custom || (t.d.album ? albumKey(t.d) : t.d.art_id || image);
    if (!images.has(group)) {
      images.set(group, image);
      used.push(t.id);
    }
    if (!mosaic || images.size === 4) break;
  }
  if (key && used.length) (prefs.faces ??= {})[key] = used;
  const tiles = [...images.values()].map(
    (src) =>
      `<img draggable="false" loading="lazy" src="${esc(sized(src, size))}" alt="" onerror="this.remove()">`,
  );
  return `<span class="art${tiles.length > 1 ? " mosaic" : ""}">${tiles.join("")}</span>`;
}
// Songs whose file was renamed or moved: the id they had and the one they have now.
let movedIds = new Map();
function followMoves() {
  if (!movedIds.size) return;
  const change = (value) =>
    JSON.parse(
      JSON.stringify(value).replace(/(?<![0-9a-f])[0-9a-f]{16}(?![0-9a-f])/g, (id) => movedIds.get(id) ?? id),
    );
  const next = change(prefs);
  if (JSON.stringify(next) === JSON.stringify(prefs)) return;
  Object.assign(prefs, next);
  prefs.likes = [...new Set(prefs.likes)];
  for (const steps of [done, undone]) steps.splice(0, Infinity, ...change(steps));
  lastState = libraryState();
  storeLibrary();
}
async function libraryScan(moving) {
  const generation = ++scanId;
  try {
    const rows = await api("/api/kitaplik", { klasor: ayarlar().klasor });
    // Songs that are only on the Jellyfin server. A file on this computer comes first.
    const far = await api("/api/jellyfin/songs", { klasor: ayarlar().klasor }).catch(() => ({}));
    if (generation !== scanId) return;
    scanned = true;
    movedIds = new Map([...Object.entries(far.moved || {}), ...rows.flatMap((row) => (row.was || []).map((old) => [old, row.id]))]);
    for (const row of far.rows || []) rows.push({ ...row, added: Date.parse(row.date) || 0 });
    followMoves();
    songs = new Map();
    aliases.clear();
    const byArt = new Map();
    const covers = new Map();
    for (const { tags: d } of rows) {
      if (!d.album || !d.art_id) continue;
      const k = normalize(d.album) + ":" + d.art_id;
      if (!byArt.has(k)) byArt.set(k, baseKey(d));
      aliases.set(baseKey(d), byArt.get(k));
    }
    albums = new Map();
    const place = (song, key) => {
      const { d } = song;
      if (!albums.has(key))
        albums.set(key, {
          key,
          name: d.album,
          artist: artist(d),
          lead: primary(artist(d)),
          rows: [],
        });
      albums.get(key).rows.push(song);
    };
    for (const { id, name, version, added, format, stream, tags: d } of rows) {
      const song = {
        id,
        format,
        // Played from the Jellyfin server, without a file here
        stream,
        title: d.baslik || name,
        artist: d.sanatci || "",
        d,
        url: `/medya/${id}?v=${version || 0}`,
        added: added || version || 0,
        art: d.kapak ? `/medya/${id}/kapak?v=${version || 0}` : null,
      };
      if (d.art_id && song.art) {
        if (!covers.has(d.art_id)) covers.set(d.art_id, song.art);
        song.art = covers.get(d.art_id);
      }
      songs.set(id, song);
      if (!d.album) continue;
      place(song, albumKey(d));
    }
    // Songs that finished while the folder was being read are in the next answer.
    for (const [id, song] of landing) {
      if (songs.has(id) || !sonDurum?.calisiyor) landing.delete(id);
      else {
        songs.set(id, song);
        if (song.d.album) place(song, albumKey(song.d));
      }
    }
    loadReleases();
    for (const a of albums.values()) {
      const years = a.rows.map((t) => t.d.year).filter(Boolean);
      a.year = releases.get(a.key)?.release?.year || (years.length ? Math.min(...years) : 0);
      const credits = a.rows.map((t) => artist(t.d).split(/,\s*/));
      a.artist =
        credits[0]
          .filter((person) => credits.every((names) => names.some((n) => nameKey(n) === nameKey(person))))
          .join(", ") || a.lead;
      const art = a.rows.find((t) => t.art)?.art;
      if (art) for (const t of a.rows) t.art ??= art;
      a.rows.sort(
        (x, y) =>
          (parseInt(x.d.disc) || 1) - (parseInt(y.d.disc) || 1) ||
          (parseInt(x.d.track) || 999) - (parseInt(y.d.track) || 999) ||
          x.title.localeCompare(y.title),
      );
    }
    indexArtists();
    for (const t of songs.values()) t.artist = spell(t.artist);
    for (const a of albums.values()) a.artist = spell(a.artist);
    followPins();
    refreshQueue();
    // Also used as an event handler, so only a real `true` counts.
    if (moving === true) renderMoving();
    else renderLibrary();
    return true;
  } catch (e) {
    if (generation === scanId) tell(e.message);
  }
}
// Draws the page again and lets everything slide to its new place.
function renderMoving() {
  const { scrollTop } = document.body;
  animateMoves(() => {
    renderLibrary();
    document.body.scrollTop = scrollTop;
    updateTrackWindow();
  });
}
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
// Rescanning shows its progress like a download does. The files are often read in a
// blink, so the bar takes a moment to fill even then.
let rescanning = false;
$("#refresh").onclick = async () => {
  if (rescanning) return;
  rescanning = true;
  const bar = $("#scanBar"),
    known = new Set(songs.keys());
  const info = $("#scanInfo");
  const show = (part, text) => {
    bar.style.setProperty("--done", part * 100 + "%");
    info.textContent = text;
    info.classList.add("show");
  };
  $("#refresh").disabled = true;
  bar.classList.add("running");
  $("#settingsHero").classList.add("scanning");
  show(0.08, "Looking for songs…");
  let reading = true;
  (async () => {
    while (reading) {
      await wait(150);
      const { done, total } = await api("/api/scan").catch(() => ({}));
      if (reading && total)
        show(0.08 + (0.82 * done) / total, `Reading ${done} of ${songCount(total)}`);
    }
  })();
  const [ok] = await Promise.all([libraryScan(true), wait(700)]);
  reading = false;
  if (ok) {
    show(1, `Reading ${songs.size} of ${songCount(songs.size)}`);
    await wait(650);
    const fresh = [...songs.keys()].filter((id) => !known.has(id)).length;
    const lost = [...known].filter((id) => !songs.has(id)).length;
    show(
      1,
      [fresh && songCount(fresh) + " added", lost && songCount(lost) + " removed"].filter(Boolean).join(" · ") ||
        "Everything is up to date",
    );
  }
  bar.classList.remove("running");
  $("#settingsHero").classList.remove("scanning");
  $("#refresh").disabled = false;
  rescanning = false;
  const said = info.textContent;
  if (ok) await wait(3500);
  // Unless it was started again in the meantime.
  if (rescanning || info.textContent !== said) return;
  info.classList.remove("show");
  bar.style.setProperty("--done", "0%");
};
// F5 reads the library again and draws the open page where it is. The page itself is
// not loaded again, so the music goes on.
let refreshing = false;
async function refreshPage() {
  if (page === "settings") return $("#refresh").click();
  if (refreshing) return;
  refreshing = true;
  if (page === "downloads") anketle();
  const ok = await libraryScan(true);
  refreshJellyfin();
  refreshing = false;
  if (ok && prefs.motion !== false)
    $(page === "downloads" ? ".kap" : "#detail").animate([{ opacity: 0.35 }, { opacity: 1 }], {
      duration: 320,
      easing: "ease-out",
    });
}
$("#klasor").addEventListener("change", libraryScan);
$("#libraryToggle").onclick = (e) => {
  const toggle = e.currentTarget;
  toggle.setAttribute(
    "aria-expanded",
    toggle.getAttribute("aria-expanded") !== "true",
  );
};
const artistIndex = new Map();
function credits(text) {
  return [
    ...new Set(
      (text || "")
        .split(/,\s*|;\s*|\s+(?:feat\.?|ft\.?|featuring|&)\s+/i)
        .map((n) => n.trim())
        .filter(Boolean),
    ),
  ];
}
function artistKey(name) {
  return "artist:" + nameKey(name);
}
// Every artist has one spelling on all pages: the one most of your songs have. When two are
// used as often, the one of the service that comes first in Settings wins.
function indexArtists() {
  artistIndex.clear();
  const spellings = new Map();
  for (const t of songs.values()) {
    for (const name of new Set([
      ...credits(t.artist),
      ...credits(t.d.album_artist),
    ])) {
      const key = artistKey(name);
      if (!artistIndex.has(key)) artistIndex.set(key, { name, key, rows: [] });
      const rows = artistIndex.get(key).rows;
      if (rows.at(-1) !== t) rows.push(t);
      if (!spellings.has(key)) spellings.set(key, new Map());
      const used = spellings.get(key);
      used.set(name, (used.get(name) || 0) + 1);
    }
  }
  let services;
  for (const [key, used] of spellings) {
    if (used.size < 2) continue;
    const most = Math.max(...used.values());
    const best = [...used.keys()].filter((name) => used.get(name) === most);
    services ??= best.length > 1 ? serviceSpellings() : null;
    artistIndex.get(key).name = best.find((name) => name === services?.get(key)) || best[0];
  }
}
// How the catalogs write the artists of the albums that were looked up.
function serviceSpellings() {
  const names = new Map();
  const rows = [...releases.values()].flatMap(({ release }) => release?.rows || []);
  const rank = (r) => sourceOrder().indexOf(String(r.id).split(":")[0]);
  for (const r of rows.sort((x, y) => rank(x) - rank(y)))
    for (const name of credits(r.artist)) if (!names.has(artistKey(name))) names.set(artistKey(name), name);
  return names;
}
const spellName = (name) => artistIndex.get(artistKey(name))?.name || name;
// The same text with each artist you have written like everywhere else.
function spell(text) {
  let at = 0;
  for (const name of credits(text)) {
    const found = text.indexOf(name, at);
    if (found < 0) continue;
    const right = spellName(name);
    text = text.slice(0, found) + right + text.slice(found + name.length);
    at = found + right.length;
  }
  return text || "";
}
function artistLinks(text) {
  return credits(text)
    .map((n) =>
      artistIndex.has(artistKey(n))
        ? `<a class="artistLink" role="link" tabindex="0" data-page="${esc(artistKey(n))}">${esc(spellName(n))}</a>`
        : esc(n),
    )
    .join(", ");
}
function collections(title, items) {
  return items.length
    ? `<section class="collections">${title ? `<h2>${esc(title)}</h2>` : ""}<div>${items.map((a) => card(a, 0, false)).join("")}</div></section>`
    : "";
}
function artistCollections(profile) {
  const ids = new Set(profile.rows.map((t) => t.id));
  const discs = [...albums.values()].filter((a) =>
    a.rows.some((t) => ids.has(t.id)),
  );
  const lists = prefs.lists
    .filter((p) => !p.pin && p.ids.some((id) => ids.has(id)))
    .map((p) => ({ ...p, rows: tracks(p.ids) }));
  return (
    shelf("Albums", inOrder("albums", discs).map(shelfCard), { all: true }) +
    collections("Playlists", lists)
  );
}
// How albums, artists and playlists are ordered. `artists` is the Artists tab and
// `people` the artists on Home. Each choice starts in its most useful direction.
const ORDERS = {
  albums: { name: "Name", added: "Download date", year: "Release year" },
  people: { name: "Name", added: "Download date", year: "Release year" },
  artists: { name: "Name", songs: "Songs" },
  lists: { own: "Your order", name: "Name", created: "Created" },
  // The Add songs window
  pickSongs: { name: "Name", artist: "Artist", added: "Download date", duration: "Duration" },
  pickArtists: { name: "Name", songs: "Songs" },
  pickAlbums: { name: "Name", artist: "Artist", added: "Download date", year: "Release year" },
};
// Albums start with the newest, and by name within a year. The rest start with their first
// choice.
const firstOrder = (place) =>
  ["albums", "pickAlbums"].includes(place)
    ? { by: "year", down: true }
    : { by: Object.keys(ORDERS[place])[0], down: false };
const orderOf = (place) => cardOrders[place] || firstOrder(place);
const songYear = (t) => albums.get(albumKey(t.d))?.year || t.d.year || 0;
const ORDER_VALUES = {
  name: (a) => a.name ?? a.title,
  artist: (a) => a.artist,
  duration: (t) => t.d.sure,
  added: (a) => Math.max(0, ...(a.rows || [a]).map((t) => t.added || 0)),
  year: (a) => a.year || Math.max(0, ...a.rows.map(songYear)),
  songs: (a) => a.rows.length,
  created: (a) => a.created,
};
function inOrder(place, items) {
  const { by, down } = orderOf(place);
  if (by === "own") return [...items];
  const { name } = ORDER_VALUES;
  const rows = items.map((a) => [ORDER_VALUES[by](a), a]);
  rows.sort(([x, a], [y, b]) => {
    // Without the value they stay at the end in both directions.
    if (!x || !y) return !x - !y || titles.compare(name(a), name(b));
    const way = typeof x === "string" ? titles.compare(x, y) : x - y;
    return (down ? -way : way) || titles.compare(name(a), name(b));
  });
  return rows.map(([, a]) => a);
}
// Singles are only left out of the list of all albums. What counts is how the album came out,
// not how many of its songs you have. The answers are kept by album.
const singlesKey = "vinyra.singles.1";
const singles = new Map();
try {
  for (const [key, single] of JSON.parse(localStorage.getItem(singlesKey) || "[]")) singles.set(key, single);
} catch {
  localStorage.removeItem(singlesKey);
}
function noteSingle(key, single) {
  if (singles.get(key) === single) return;
  singles.set(key, single);
  localStorage.setItem(singlesKey, JSON.stringify([...singles]));
}
const releasedAsSingle = (release) => release.type === "single" || release.rows.length === 1;
// true, false, or undefined while it is not known. A single has up to three songs.
function isSingle(a) {
  const rows = localRows(a);
  if (rows.length > 3 || rows.some((t) => parseInt(t.d.track) > 3)) return false;
  if (singles.has(a.key)) return singles.get(a.key);
  loadReleases();
  const known = releases.get(a.key);
  return known?.lead === a.lead ? releasedAsSingle(known.release) : undefined;
}
// An album stays in the list until it is known to be a single.
function shownAlbums() {
  if (!prefs.hideSingles) return [...albums.values()];
  checkSingles();
  return [...albums.values()].filter((a) => !isSingle(a));
}
const seesAlbums = () => page === "albums" || (page === "home" && homeFilter === "albums");
// Albums that got no answer are asked again after the next start.
const askedSingles = new Set();
let checkingSingles = false;
const showChecking = () => $(".hideSingles")?.classList.toggle("checking", checkingSingles && !!prefs.hideSingles);
// Albums that a download has just brought.
const newAlbums = new Set();
function noteNewAlbums(job) {
  for (const { medya } of job.ogeler) {
    const t = songs.get(medya);
    if (t?.d.album) newAlbums.add(albumKey(t.d));
  }
  checkSingles();
}
// Looks up the albums that are not known yet, one after the other: new ones right after their
// download, and older ones while the list of albums is open.
async function checkSingles() {
  if (checkingSingles) return;
  const unknown = (a) => a?.lead && !askedSingles.has(a.key) && isSingle(a) === undefined;
  const next = () => {
    for (const key of newAlbums) {
      newAlbums.delete(key);
      if (unknown(albums.get(key))) return albums.get(key);
    }
    return prefs.hideSingles && seesAlbums() && [...albums.values()].find(unknown);
  };
  let a = next();
  if (!a) return;
  checkingSingles = true;
  let drawn = Date.now(),
    changed = false;
  // The page is drawn first.
  await Promise.resolve();
  showChecking();
  for (; a; a = next()) {
    askedSingles.add(a.key);
    const single = await lookupSingle(a);
    if (single !== undefined) noteSingle(a.key, single);
    if (single && page === a.key) renderLibrary();
    changed ||= !!single;
    // Cards leave together instead of one by one.
    if (changed && Date.now() - drawn > 1500 && seesAlbums()) {
      redrawCards();
      showChecking();
      changed = false;
      drawn = Date.now();
    }
    await new Promise((r) => setTimeout(r, 200));
  }
  checkingSingles = false;
  if (changed && seesAlbums()) redrawCards();
  showChecking();
}
async function lookupSingle(a) {
  let failed = false;
  for (const find of [fetchRelease, fetchReleaseBySongs])
    for (const source of ["deezer", "apple"])
      try {
        const release = await find(a, source);
        if (release) return releasedAsSingle(release);
      } catch {
        failed = true;
      }
  return failed ? undefined : namedLikeSong(a);
}
// For albums that no service knows: a single has the name of its song.
function namedLikeSong(a) {
  const rows = localRows(a);
  return rows.length === 1 && looseKey(rows[0].title) === looseKey(a.name);
}
const NO_ALBUMS = '<p class="emptyPage">All of your albums are singles. Turn off Hide singles to see them.</p>';
document.addEventListener("change", (e) => {
  const box = e.target.closest?.(".hideSingles");
  if (!box) return;
  if (e.target.checked) prefs.hideSingles = true;
  else delete prefs.hideSingles;
  storeLibrary();
  redrawCards();
  // The same switch goes on, so its movement is not cut off.
  $(".hideSingles")?.replaceWith(box);
  showChecking();
  e.target.focus({ preventScroll: true });
});
function orderBar(place) {
  const { by, down } = orderOf(place);
  const singles = place === "albums"
    ? `<label class="hideSingles" title="Hides albums that came out as a single. The songs stay in Songs, in search and on the artist's page."><i class="record" aria-hidden="true"></i>Hide singles<input type="checkbox" class="anahtar" role="switch" ${prefs.hideSingles ? "checked" : ""}></label>`
    : "";
  return `<div class="orderBar" role="group" aria-label="Sort">${singles}${Object.entries(ORDERS[place])
    .map(
      ([key, label]) =>
        `<button data-order="${place}:${key}" aria-pressed="${key === by}" class="${down ? "down" : ""}">${label}${key === "own" ? "" : '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6"/></svg>'}</button>`,
    )
    .join("")}</div>`;
}
function changeOrder(place, by) {
  const now = orderOf(place);
  if (by === "own" && now.by === by) return;
  cardOrders[place] = {
    by,
    down: now.by === by ? !now.down : !["name", "artist", "own"].includes(by),
  };
  if (place.startsWith("pick")) return drawPicker();
  redrawCards();
}
function redrawCards() {
  const { scrollTop } = document.body;
  animateMoves(() => {
    renderLibrary(false);
    document.body.scrollTop = scrollTop;
  });
}
// The right-click menu of a sort button. `place` is only given for cards.
function sortMenu(place) {
  const { by, down } = place ? orderOf(place) : {};
  const first = place && firstOrder(place);
  const sorted = place ? by !== first.by || down !== first.down : !!pageSort;
  const reset = () => {
    if (!place) return setSort(null);
    delete cardOrders[place];
    redrawCards();
  };
  return [[["Reset sorting", reset, sorted ? "" : "off"]]];
}
const pageHead = (title, place) =>
  `<div class="pageHead"><h1>${title}</h1>${orderBar(place)}</div>`;
function renderArtists() {
  visible = [];
  const people = inOrder("artists", [...artistIndex.values()]);
  $("#detail").innerHTML =
    pageHead("Artists", "artists") +
    (collections("", people) || '<p class="emptyPage">Songs with an artist tag appear here.</p>');
  refreshFinds();
}
// The albums of one decade, by its first year. 0 is for albums without a year.
const decadeOf = (a) => Math.floor((ORDER_VALUES.year(a) || 0) / 10) * 10;
const decadeName = (year) =>
  !year ? "No year" : year < 1930 ? year + "'s" : String(year % 100).padStart(2, "0") + "'s";
// Album cards, under a heading for each decade while they are sorted by release year.
function albumGrid(items) {
  const grid = (list) => `<div class="shelfGrid">${list.map(shelfCard).join("")}</div>`;
  if (orderOf("albums").by !== "year") return grid(items);
  const decades = new Map();
  for (const a of items) {
    const year = decadeOf(a);
    if (!decades.has(year)) decades.set(year, []);
    decades.get(year).push(a);
  }
  return [...decades]
    .map(([year, list]) => `<h3 class="decade">${decadeName(year)}${year ? `<small>${year}–${year + 9}</small>` : ""}</h3>${grid(list)}`)
    .join("");
}
function renderAlbums() {
  visible = [];
  const items = inOrder("albums", shownAlbums());
  $("#detail").innerHTML =
    pageHead("Albums", "albums") +
    (items.length
      ? albumGrid(items)
      : albums.size ? NO_ALBUMS : '<p class="emptyPage">Songs with an album tag appear here.</p>');
  syncPlayback();
}

const menu = $("#contextMenu");
function closeMenu() {
  menu.hidden = true;
  $("#qualityBtn").setAttribute("aria-expanded", "false");
  menu.replaceChildren();
}
// `groups` are lists of [label, action, kind], shown with a line between them.
// `chosen` marks the current option when the menu is a list of choices.
function openMenu(x, y, groups, chosen) {
  closeMenu();
  for (const actions of groups.filter((group) => group.length)) {
    if (menu.childElementCount) menu.append(document.createElement("hr"));
    for (const [label, action, kind] of actions) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = label;
      if (kind) button.className = kind;
      button.disabled = kind === "off";
      button.setAttribute("role", chosen ? "menuitemradio" : "menuitem");
      if (chosen) button.setAttribute("aria-checked", label === chosen);
      button.onclick = () => {
        closeMenu();
        action();
      };
      menu.append(button);
    }
  }
  if (!menu.childElementCount) return;
  menu.hidden = false;
  const left = Math.max(8, Math.min(x, innerWidth - menu.offsetWidth - 8));
  const top = Math.max(8, Math.min(y, innerHeight - menu.offsetHeight - 8));
  menu.style.left = left + "px";
  menu.style.top = top + "px";
  // It grows out of the pointer.
  menu.style.transformOrigin = `${x - left}px ${y - top}px`;
  (menu.querySelector("[aria-checked='true']") || menu.firstChild).focus({ preventScroll: true });
}
function toggleLikes(ids, liked) {
  prefs.likes = liked
    ? prefs.likes.filter((id) => !ids.includes(id))
    : [...new Set([...prefs.likes, ...ids])];
  save();
  updateNow();
  renderLibrary();
}
// Every menu has the same order: everyday actions, then changes, then places to go.
function songMenu(t, group, play) {
  // Something for one song ends a selection it is part of, so it is clear that the
  // other songs are not changed.
  const forOne = (action) => {
    if (selected.has(keyOf(t))) clearSelection();
    action(t);
  };
  const local = group.filter((s) => !s.remote),
    remote = group.filter((s) => s.remote);
  const basic = [],
    edit = [],
    go = [];
  if (!t.remote) basic.push(play);
  if (local.length) {
    const liked = prefs.likes.includes(t.id);
    basic.push(
      [liked ? "Remove from liked songs" : "Like", () => toggleLikes(local.map((s) => s.id), liked)],
      ["Add to playlist", () => editList(local)],
    );
  }
  const job = albumJobs.get(page),
    wanted = remote.filter((s) => !isHere(s) && !isComing(job, s.id)),
    coming = remote.filter((s) => canCancel(job, s.id));
  if (wanted.length)
    basic.push([
      wanted.length > 1 ? "Download " + songCount(wanted.length) : "Download",
      () => {
        clearSelection();
        return albumAt(page) ? downloadAlbum(albumAt(page), wanted) : downloadFound(wanted);
      },
    ]);
  if (coming.length)
    basic.push([
      coming.length > 1 ? `Cancel ${coming.length} downloads` : "Cancel download",
      () => cancelSongs(coming.filter((s) => canCancel(job, s.id)).map((s) => job.items.get(s.id))),
    ]);
  if (!t.remote) {
    if (!t.stream) edit.push(["Find another version", () => forOne(findAnother)]);
    edit.push(
      ["Choose cover", () => forOne(chooseCover)],
    );
    if (prefs.covers?.[t.id])
      edit.push([
        "Use original cover",
        () => {
          delete prefs.covers[t.id];
          save();
          renderLibrary();
          updateNow();
        },
      ]);
  }
  const { d } = t;
  if (d.album && albums.has(albumKey(d)) && page !== albumKey(d))
    go.push(["Go to album", () => navigate(albumKey(d))]);
  const [first] = credits(t.artist);
  if (first && artistIndex.has(artistKey(first)) && page !== artistKey(first))
    go.push(["Go to " + first, () => navigate(artistKey(first))]);
  if (!t.remote && !t.stream)
    go.push(["Show in File Explorer", () => api("/api/show", t.id).catch((e) => tell(e.message))]);
  return [basic, edit, go];
}
function menuForRow(i) {
  const t = visible[i];
  // The menu of a song outside the selection is only about that song.
  if (selected.size && !selected.has(keyOf(t))) clearSelection();
  const group = selected.has(keyOf(t))
    ? visible.filter((s) => selected.has(keyOf(s)))
    : [t];
  const chosen = chosenSongs();
  const groups = songMenu(t, group, chosen
    ? ["Play " + songCount(chosen.length), () => playCollection(chosen, chosen.indexOf(t), page, true)]
    : ["Play", () => playRow(i)]);
  const local = group.filter((s) => !s.remote);
  const list = playlistOf(page);
  if (list)
    groups[1].push([
      "Remove from playlist",
      () => {
        // Only the chosen copies of a song.
        const out = new Set(local.map(keyOf));
        if (!pageSort) placed = visible.filter((t) => !out.has(keyOf(t)));
        list.ids = eachCopy(list.ids, (id, n) => !out.has(copyName(id, n)) && id).filter(Boolean);
        selected.clear();
        save();
        renderMoving();
      },
    ]);
  const files = uniqueSongs(local.filter((t) => !t.stream));
  if (files.length && page !== "home")
    groups[1].push([
      files.length > 1 ? `Delete ${files.length} songs` : "Delete song",
      () => askDeleteSongs(files),
      "danger",
    ]);
  return groups;
}
// Playlists, albums and artists, on their card or on their own page.
function collectionMenu(key) {
  const item = collection(key);
  const rows = (item?.rows || []).filter((t) => !t.remote);
  const list = playlistOf(key);
  const basic = [],
    edit = [];
  if (rows.length)
    basic.push(
      ["Play", () => playCollection(rows, 0, key)],
      ["Add to playlist", () => editList(rows)],
    );
  // An album whose files are missing can still be unpinned.
  if (pinOf(key)) basic.push(["Unpin from playlists", () => togglePin(key)]);
  else if (item?.kind === "Album" && rows.length) basic.push(["Pin to playlists", () => togglePin(key)]);
  if (list)
    edit.push(
      ["Edit details", () => editDetails(list)],
      ["Delete playlist", () => askDeleteList(list), "danger"],
    );
  // A song shown here can belong to another album, which keeps it.
  const own = item?.kind === "Album" ? rows.filter((t) => albumKey(t.d) === key && !t.stream) : [];
  if (own.length)
    edit.push(["Delete album", () => askDeleteAlbum(item, own), "danger"]);
  if (item?.kind === "Artist" && ownSongs(item).length)
    edit.push(["Delete artist", () => askDeleteArtist(item), "danger"]);
  return [basic, edit, key === page ? [] : [["Open", () => navigate(key)]]];
}
document.addEventListener("contextmenu", (e) => {
  if (e.target.closest("input,textarea,[contenteditable],dialog")) return;
  e.preventDefault();
  const row = e.target.closest("[data-row]"),
    card = e.target.closest("[data-page]"),
    sorter = e.target.closest("[data-sort],[data-order]"),
    playing = queue[position];
  let groups;
  const place = e.target.closest("#tablo > .song") ? runningPlace(e.target) : -1;
  if (place >= 0) groups = [[["Cancel download", () => cancelSongs([place])]]];
  else if (sorter) groups = sortMenu(sorter.dataset.order?.split(":")[0]);
  else if (row) groups = menuForRow(+row.dataset.row);
  else if (card) groups = collectionMenu(card.dataset.page);
  else if (e.target.closest("#detail .hero") && collection(page)) groups = collectionMenu(page);
  else if (e.target.closest("#now, #nowArt") && playing)
    groups = songMenu(playing, [playing], [isPaused() ? "Play" : "Pause", togglePlayback]);
  else groups = [[["New playlist", () => editList()]], [["Settings", () => navigate("settings")]]];
  openMenu(e.clientX, e.clientY, groups);
});

// Asks before something is deleted or lost. `option` is [name, explanation] of a switch, which
// is off at first. Answers false, or { option } with the choice. `other` is a second way to
// go on, for a question where nothing gets lost. Its answer is "other". `stay` names the
// button that changes nothing.
function askFirst(title, text, action, option, other, stay = "Cancel") {
  const dialog = $("#confirm");
  dialog.querySelector("h2").textContent = title;
  dialog.querySelector("p").textContent = text;
  const yes = dialog.querySelector("[data-yes]"),
    second = dialog.querySelector("[data-other]");
  yes.textContent = action;
  yes.className = other ? "ana" : "danger";
  second.hidden = !other;
  second.textContent = other || "";
  second.onclick = () => dialog.close("other");
  const row = dialog.querySelector("label"),
    choice = row.querySelector("input");
  row.hidden = !option;
  choice.checked = false;
  row.querySelector("b").textContent = option?.[0] || "";
  row.querySelector("small").textContent = option?.[1] || "";
  dialog.returnValue = "";
  yes.onclick = () => dialog.close("yes");
  dialog.querySelector("[data-close]").textContent = stay;
  dialog.querySelector("[data-close]").onclick = () => dialog.close();
  dialog.showModal();
  return new Promise((resolve) => (dialog.onclose = () => resolve(dialog.returnValue === "other" ? "other" : dialog.returnValue === "yes" && { option: choice.checked })));
}
const plural = (n, word) => n + " " + word + (n === 1 ? "" : "s");
async function askDeleteSongs(rows) {
  const one = rows.length === 1;
  const sure = await askFirst(
    one ? `Delete “${rows[0].title}”?` : `Delete ${rows.length} songs?`,
    `${one ? "It" : "They"} will also be removed from your playlists and Liked songs. The ${one ? "file goes" : "files go"} to the Recycle Bin.`,
    one ? "Delete song" : "Delete songs",
  );
  if (sure) deleteSongs(rows);
}
// Takes a playlist away. The caller saves it.
function dropList(list) {
  prefs.lists = prefs.lists.filter((p) => p.key !== list.key);
  markup.delete("#playlists");
  if (page === list.key) navigate("home");
  else renderMoving();
}
async function askDeleteList(list) {
  const rows = uniqueSongs(tracks(list.ids)).filter((t) => !t.stream);
  const sure = await askFirst(
    `Are you sure you want to delete “${list.name}”?`,
    "This deletes the playlist. Its songs stay in your library.",
    "Delete playlist",
    rows.length && [
      "Also delete the songs inside",
      `${songCount(rows.length)} will also be removed from your other playlists and Liked songs. The files go to the Recycle Bin.`,
    ],
  );
  if (!sure) return;
  if (sure.option) return deleteSongs(rows, list);
  dropList(list);
  save();
  tell("Playlist deleted. Press Ctrl+Z to bring it back.");
}
async function askDeleteAlbum(album, rows) {
  const sure = await askFirst(
    `Are you sure you want to delete “${album.name}”?`,
    `This deletes the album and its ${songCount(rows.length)}. They will also be removed from your playlists and Liked songs. The files go to the Recycle Bin.`,
    "Delete album",
  );
  if (sure) deleteSongs(rows);
}
// Songs where the artist comes first. On the others they are only a guest.
const ownSongs = (person) =>
  person.rows.filter((t) =>
    !t.stream && [t.artist, t.d.album_artist].some((names) => {
      const [first] = credits(names);
      return first && artistKey(first) === person.key;
    }),
  );
async function askDeleteArtist(person) {
  const rows = ownSongs(person);
  const ids = new Set(rows.map((t) => t.id));
  const discs = [...albums.values()].filter((a) => {
    const local = a.rows.filter((t) => !t.remote);
    return local.length && local.every((t) => ids.has(t.id));
  }).length;
  const guest = person.rows.length - rows.length;
  const sure = await askFirst(
    `Are you sure you want to delete ${person.name}?`,
    `This deletes ${songCount(rows.length)}${discs ? " and " + plural(discs, "album") : ""} by ${person.name}. They will also be removed from your playlists and Liked songs. The files go to the Recycle Bin.` +
      (guest ? ` ${songCount(guest)} by other artists featuring ${person.name} will stay.` : ""),
    "Delete artist",
  );
  if (sure) deleteSongs(rows);
}
// Deletes songs, and the playlist they were in when `list` is given, as one step that
// Ctrl+Z brings back.
async function deleteSongs(rows, list) {
  const current = queue[position];
  const stopped = rows.some((t) => t.id === current?.id);
  // The player lets go of the file first.
  if (stopped) {
    stopFade();
    audioEl.pause();
    audioEl.removeAttribute("src");
    audioEl.load();
  }
  let gone;
  try {
    const { deleted } = await api("/api/delete", { ids: rows.map((t) => t.id), klasor: ayarlar().klasor });
    gone = new Set(deleted);
    for (const id of gone) landing.delete(id);
  } catch (e) {
    gone = new Set();
    tell(e.message);
  }
  if (stopped && !gone.has(current.id) && queue[position] === current) audioEl.src = current.url;
  if (!gone.size) return tell(list ? "The songs could not be deleted, so the playlist was kept." : rows.length === 1 ? "The song could not be deleted." : "The songs could not be deleted.");
  const stays = (id) => !gone.has(id);
  const files = {
    ids: [...gone],
    list: list?.key,
    covers: Object.fromEntries(Object.entries(prefs.covers || {}).filter(([id]) => gone.has(id))),
    faces: structuredClone(prefs.faces || {}),
  };
  const playing = queue[position];
  queue = queue.filter((t) => stays(t.id));
  originalQueue = originalQueue.filter((t) => stays(t.id));
  position = queue.indexOf(playing);
  prefs.likes = prefs.likes.filter(stays);
  prefs.recentSongs = (prefs.recentSongs || []).filter(stays);
  if (list) dropList(list);
  // A pinned album goes with its last song.
  prefs.lists = prefs.lists.filter((p) => {
    const rows = p.pin && localRows(albums.get(p.key));
    return !rows?.length || rows.some((t) => stays(t.id));
  });
  for (const list of prefs.lists) {
    list.ids = list.ids.filter(stays);
    if (list.order) list.order = list.order.filter(([, id]) => stays(id));
  }
  for (const [key, ids] of Object.entries(prefs.faces || {})) prefs.faces[key] = ids.filter(stays);
  for (const id of gone) delete prefs.covers?.[id];
  for (const o of sonDurum?.ogeler || []) if (gone.has(o.medya)) o.medya = null;
  save(true, files);
  selected.clear();
  anchor = null;
  updateNow();
  // Its page is empty now.
  if (/^(album|artist):/.test(page) && collection(page)?.rows.every((t) => t.remote || gone.has(t.id)))
    navigate(page.startsWith("album:") ? "albums" : "artists");
  await libraryScan(true);
  const left = rows.length - gone.size;
  tell(`${list ? "Playlist and " : ""}${songCount(gone.size)} deleted. Press Ctrl+Z to bring ${gone.size > 1 || list ? "them" : "it"} back.` + (left ? ` ${songCount(left)} could not be deleted.` : ""));
}
// The click that only closes a menu keeps the selection.
let closedMenu = false;
document.addEventListener("pointerdown", (e) => {
  closedMenu = !menu.hidden && !menu.contains(e.target);
  // The quality button closes its own menu when it is pressed again.
  if (!menu.contains(e.target) && !e.target.closest("#qualityBtn")) closeMenu();
});
// A record gets its own layer before it first moves and keeps it, so it does not
// jump by part of a pixel when the movement starts and ends.
document.addEventListener("pointerover", (e) => {
  e.target.closest?.(".disc:not(.ready)")?.classList.add("ready");
});
window.addEventListener("blur", closeMenu);
window.addEventListener("resize", closeMenu);
document.addEventListener(
  "scroll",
  (e) => {
    if (e.target !== menu) closeMenu();
  },
  true,
);
menu.onkeydown = (e) => {
  if (e.key === "Escape" || e.key === "Tab") closeMenu();
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    const items = [...menu.querySelectorAll("button")];
    const at = items.indexOf(e.target) + (e.key === "ArrowDown" ? 1 : -1);
    items.at(at % items.length).focus();
  }
};

// Every setting is saved as soon as it changes.
function renderSettings() {
  const field = $("#folderPath");
  if (document.activeElement !== field) field.value = $("#klasor").value;
  showSources();
  loadJellyfin();
  $("#motionEnabled").checked = prefs.motion !== false;
  $("#browseFolder").hidden = !window.ipc;
  $("#settingsInfo").textContent = scanned
    ? [songCount(songs.size), plural(albums.size, "album"), plural(artistIndex.size, "artist")].join(" · ")
    : "Reading your library…";
}
// Also called by the window after a folder was picked.
window.setMusicFolder = async (path) => {
  if ($("#setup").open) {
    if (path.trim()) $("#setupPath").value = path.trim();
    return showToolsPath();
  }
  const field = $("#folderPath"),
    saved = $("#klasor").value;
  const folder = path.trim();
  field.value = folder || saved;
  if (!folder || folder === saved) return;
  const stay = (message) => {
    field.value = saved;
    if (message) tell(message);
  };
  // Vinyra's own files are in the folder used so far. They come along, or new ones are
  // downloaded into the new folder.
  try {
    const { tools } = await api("/api/tools-folder", { klasor: folder });
    if (tools) {
      const busy = "Songs are still downloading. Change the folder when they are done.";
      if (sonDurum?.calisiyor) return stay(busy);
      const answer = await askFirst(
        "Move the tools folder too?",
        `Vinyra keeps its download tools, playlists and covers in ${tools}. Move them to the new folder, or download the tools again there. Your playlists come along either way. Your songs stay where they are.`,
        "Move and restart",
        null,
        "Download again",
      );
      if (!answer) return stay();
      if (sonDurum?.calisiyor) return stay(busy);
      await api("/api/tools-folder", { klasor: folder, move: answer !== "other" });
      if (answer === "other") return await newTools(folder);
      $("#klasor").value = folder;
      ayarlariKaydet();
      // The library is in use until Vinyra closes, so it moves when it opens again.
      return await restartNew();
    }
  } catch (e) {
    return $("#klasor").value === folder ? tell(e.message) : stay(e.message);
  }
  $("#klasor").value = folder;
  if (await libraryScan()) {
    ayarlariKaydet();
    tell("Music folder changed.");
  } else $("#klasor").value = field.value = saved;
};
$("#folderPath").onchange = (e) => window.setMusicFolder(e.target.value);
$("#browseFolder").onclick = () => window.ipc?.postMessage("folder");
$("#openFolder").onclick = () =>
  api("/api/klasor-ac", { klasor: $("#klasor").value }).catch((e) => tell(e.message));
// Which service gives the covers and details. Without a choice a link keeps those of its own
// service.
function showSources() {
  const own = !!prefs.sources;
  $("#sourceInfo").textContent = own
    ? "Covers and song details come from the first service that knows the song. Spotify only counts for Spotify links, because it has no open search."
    : "Automatic: songs from a link keep the cover and details of that service. Move a service to choose your own order.";
  $("#sourceReset").hidden = !own;
  const order = sourceOrder();
  const list = order
    .map(
      (source, i) =>
        `<li data-key="${source}"><b>${i + 1}</b><span>${SERVICES[source]}</span>${[-1, 1]
          .map((way) => `<button type="button" data-move="${way}" title="Move ${way < 0 ? "up" : "down"}" aria-label="Move ${SERVICES[source]} ${way < 0 ? "up" : "down"}" ${order[i + way] ? "" : "disabled"}><svg viewBox="0 0 24 24"><path d="${way < 0 ? "M6 15l6-6 6 6" : "M6 9l6 6 6-6"}"/></svg></button>`)
          .join("")}</li>`,
    )
    .join("");
  setCards("#sourceOrder", list);
}
function setSources(order) {
  if (order) prefs.sources = order;
  else delete prefs.sources;
  storeLibrary();
  animateMoves(showSources);
  // The album pages are looked up again in the new order.
  releases?.clear();
  localStorage.removeItem(cacheKey);
  guests.clear();
  online = { text: "", answers: new Map() };
  libraryScan();
}
$("#sourceOrder").onclick = (e) => {
  const button = e.target.closest("[data-move]");
  if (!button) return;
  const source = button.closest("li").dataset.key,
    way = +button.dataset.move;
  const order = [...sourceOrder()],
    i = order.indexOf(source);
  order.splice(i + way, 0, ...order.splice(i, 1));
  setSources(order);
  const items = $(`#sourceOrder [data-key="${source}"]`).querySelectorAll("button");
  (items[way < 0 ? 0 : 1].disabled ? items[way < 0 ? 1 : 0] : items[way < 0 ? 0 : 1]).focus({ preventScroll: true });
};
$("#sourceReset").onclick = () => setSources(null);
$("#motionEnabled").onchange = (e) => {
  prefs.motion = e.target.checked;
  document.documentElement.classList.toggle("motionOff", !prefs.motion);
  save();
};
// ---------- Jellyfin ----------
let jellyfin = {},
  jellyfinTimer = null,
  // Songs that finished downloading while a sync was running need another one.
  jellyfinAgain = false,
  jellyfinBusy = false;
const sizeText = (bytes) =>
  bytes >= 1e9 ? (bytes / 1e9).toFixed(1) + " GB" : Math.max(1, Math.round(bytes / 1e6)) + " MB";
function jellyfinResult({ sent, got, failed, error }) {
  const parts = [sent && songCount(sent) + " sent", got && songCount(got) + " received", failed && songCount(failed) + " failed"];
  return [parts.filter(Boolean).join(" · "), error].filter(Boolean).join(". ");
}
function showJellyfin() {
  const { connected, progress: p = {} } = jellyfin;
  $("#jellyfinSignIn").hidden = !!connected;
  $("#jellyfinReady").hidden = !connected;
  for (const [id, value] of [["Url", jellyfin.url], ["User", jellyfin.user], ["Folder", jellyfin.folder]]) {
    const field = $("#jellyfin" + id);
    // Not over an address that is just being typed.
    if (document.activeElement !== field && (connected || !field.value)) field.value = value || "";
  }
  for (const id of ["Listen", "Send", "Get", "Auto"]) $("#jellyfin" + id).checked = !!jellyfin[id.toLowerCase()];
  $("#jellyfinName").textContent = `${jellyfin.server} · ${jellyfin.user}`;
  const steps = { comparing: "Comparing both sides…", scanning: "Asking Jellyfin to scan…", sending: "Sending", getting: "Getting" };
  $("#jellyfinInfo").textContent = p.running
    ? p.total && p.song && p.stage !== "scanning" ? `${steps[p.stage]} ${Math.min(p.done + 1, p.total)} of ${p.total}: ${p.song}` : steps[p.stage] || ""
    : jellyfinResult(p) || (jellyfin.started ? "Connected" : "Connected");
  $("#jellyfinSync").textContent = p.running ? "Stop" : "Sync now";
  $("#jellyfinSync").disabled = jellyfinBusy;
  $("#jellyfinPlaces").textContent = jellyfin.places?.length
    ? `This is the music folder of Jellyfin as this computer sees it, usually a shared folder. On the server it is ${jellyfin.places.join(" or ")}.`
    : "This is the music folder of Jellyfin as this computer sees it, usually a shared folder.";
}
async function loadJellyfin() {
  clearTimeout(jellyfinTimer);
  const was = jellyfin.progress?.running;
  try {
    jellyfin = await api("/api/jellyfin");
  } catch {
    if (was) jellyfinTimer = setTimeout(loadJellyfin, 3000);
    return;
  }
  showJellyfin();
  const p = jellyfin.progress;
  if (p?.running) return void (jellyfinTimer = setTimeout(loadJellyfin, 700));
  if (!was) return;
  if (p.got || p.sent) await refreshJellyfin(true);
  const result = jellyfinResult(p);
  if (result) tell("Jellyfin: " + result);
  if (jellyfinAgain) syncJellyfin();
}
// Looks for new songs on the server now and then. The ones known so far are shown at once.
async function refreshJellyfin(draw) {
  const { changed, count } = await api("/api/jellyfin/refresh", {}).catch((e) => (draw && tell(e.message), {}));
  if ((changed || draw) && !dragging) await libraryScan(true);
  return count;
}
setInterval(() => refreshJellyfin(), 10 * 60 * 1000);
// Started by the page. Does nothing until the user has synced once.
async function syncJellyfin() {
  jellyfinAgain = false;
  try {
    const { started, busy } = await api("/api/jellyfin/sync", { klasor: ayarlar().klasor, auto: true });
    if (busy) jellyfinAgain = true;
    if (started) watchJellyfin();
  } catch {
    // Songs are downloading again, and the sync comes after them.
  }
}
function watchJellyfin() {
  jellyfin.progress = { running: true, stage: "comparing" };
  showJellyfin();
  loadJellyfin();
}
async function jellyfinCall(action, body) {
  if (jellyfinBusy) return;
  jellyfinBusy = true;
  showJellyfin();
  try {
    return await api("/api/jellyfin/" + action, body);
  } catch (e) {
    tell(e.message);
  } finally {
    jellyfinBusy = false;
    showJellyfin();
  }
}
$("#jellyfinSignIn").onsubmit = async (e) => {
  e.preventDefault();
  const [url, user, password] = ["Url", "User", "Password"].map((id) => $("#jellyfin" + id).value);
  // What was typed stays when it does not work.
  Object.assign(jellyfin, { url, user });
  const state = await jellyfinCall("connect", { url, user, password });
  if (!state) return;
  $("#jellyfinPassword").value = "";
  jellyfin = state;
  showJellyfin();
  const count = await refreshJellyfin(true);
  if (count) tell(`${songCount(count)} on Jellyfin are in your library now.`);
};
$("#jellyfinOut").onclick = async () => {
  const state = await jellyfinCall("disconnect", {});
  if (state) jellyfin = state;
  showJellyfin();
  if (state) await libraryScan(true);
};
async function saveJellyfin() {
  const body = { klasor: ayarlar().klasor, folder: $("#jellyfinFolder").value };
  for (const id of ["Listen", "Send", "Get", "Auto"]) body[id.toLowerCase()] = $("#jellyfin" + id).checked;
  const state = await jellyfinCall("settings", body);
  if (state) jellyfin = state;
  showJellyfin();
  return !!state;
}
for (const id of ["Send", "Get", "Auto", "Folder"]) $("#jellyfin" + id).onchange = saveJellyfin;
$("#jellyfinListen").onchange = async () => (await saveJellyfin()) && refreshJellyfin(true);
$("#jellyfinSync").onclick = () => {
  if (jellyfin.progress?.running) return void api("/api/jellyfin/stop", {}).catch((e) => tell(e.message));
  startJellyfin();
};
async function startJellyfin() {
  // Getting songs works without the folder.
  const noFolder = jellyfin.send && !jellyfin.folder;
  // Nothing to copy either way, so only the list of songs is read again.
  if (!jellyfin.get && !(jellyfin.send && jellyfin.folder)) {
    const count = await refreshJellyfin(true);
    if (count != null) tell(`${songCount(count)} on Jellyfin. ${noFolder ? "Enter its music folder to send your songs." : ""}`.trim());
    return;
  }
  const klasor = ayarlar().klasor;
  $("#jellyfinInfo").textContent = "Comparing both sides…";
  const plan = await jellyfinCall("check", { klasor });
  if (!plan) return;
  const { send, get, skipped, waiting, unplayable } = plan;
  let again = false;
  if (send || get || skipped) {
    const text = [
      send && `${songCount(send)} (${sizeText(plan.sendBytes)}) will be sent to Jellyfin.`,
      get && `${songCount(get)} (${sizeText(plan.getBytes)}) will be downloaded from Jellyfin.`,
      !send && !get && "There is nothing new on either side.",
      noFolder && "Your songs are not sent until you enter the music folder of Jellyfin.",
      waiting && `${songCount(waiting)} sent before will appear after Jellyfin has scanned its library.`,
      unplayable && `${songCount(unplayable)} on Jellyfin cannot be played by Vinyra and will stay there.`,
      "Nothing will be deleted.",
    ];
    const asked = askFirst(
      "Sync with Jellyfin?", text.filter(Boolean).join(" "), "Sync",
      skipped && ["Bring back deleted songs", `${songCount(skipped)} deleted on one side will be copied again.`],
    );
    // Nothing gets lost here.
    $("#confirm [data-yes]").className = "ana";
    const answer = await asked;
    if (!answer) return;
    again = answer.option;
  }
  const answer = await jellyfinCall("sync", { klasor, again });
  if (answer?.started) watchJellyfin();
  if (!send && !get && !again) tell(waiting ? "Jellyfin has not scanned the sent songs yet." : noFolder ? "Nothing new on Jellyfin. Enter its music folder to send your songs." : "Both sides have the same songs.");
}
window.taskbarAction = (action) => {
  if (["like", "prev", "play", "next"].includes(action))
    $("#" + action).click();
};

function coverUrl(value) {
  if (!value) return null;
  if (/^[\w-]{11}$/.test(value))
    return "https://i.ytimg.com/vi/" + value + "/hqdefault.jpg";
  if (
    /^https:\/\/(?:i\.ytimg\.com|i\.scdn\.co|image-cdn-[a-z0-9-]+\.spotifycdn\.com|(?:yt3|lh3)\.googleusercontent\.com|[\w-]+\.mzstatic\.com|[\w-]+\.dzcdn\.net)\//i.test(
      value,
    )
  )
    return value;
  return null;
}

// Changes what is in a box and lets it, and the window around it, grow or shrink softly.
function resizeSoftly(box, change) {
  const from = box.offsetHeight;
  box.sizing?.cancel();
  change();
  const to = box.offsetHeight;
  if (prefs.motion === false || !box.closest("dialog").open || from === to) return;
  const look = { overflow: "hidden", maxHeight: "none" };
  box.sizing = box.animate([{ height: from + "px", ...look }, { height: to + "px", ...look }], { duration: 320, easing: EASING });
}
const showSoftly = (box) =>
  prefs.motion !== false && box.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 260, easing: "ease-out" });
function chooseCover(t) {
  const dialog = $("#artwork"),
    results = $("#artResults"),
    query = [t.artist, t.title].filter(Boolean).join(" ");
  $("#artTitle").textContent = t.title;
  const searches = new Map();
  const say = (text) => resizeSoftly(results, () => (results.textContent = text));
  results.replaceChildren();
  async function show(source) {
    const token = Symbol();
    dialog.searchToken = token;
    for (const b of dialog.querySelectorAll("[data-source]"))
      b.setAttribute("aria-pressed", String(b.dataset.source === source));
    // The covers of the last source stay, dimmed, so the window changes its size once.
    if (results.querySelector("button")) results.classList.add("waiting");
    else say("Looking for covers…");
    try {
      if (!searches.has(source))
        searches.set(
          source,
          source === "youtube"
            ? api("/api/versions", query)
            : api(
                "/api/katalog",
                source === "spotify"
                  ? { source, artist: primary(t.artist), title: plainName(t.title), album: t.d.album || "" }
                  : { source, term: [primary(t.artist), t.d.album || t.title].join(" ") },
              ),
        );
      const data = await searches.get(source);
      if (!dialog.open || dialog.searchToken !== token) return;
      const rows =
        source === "deezer" ? data.data : data;
      const seen = new Set();
      const choices = [];
      for (const r of rows || []) {
        const url = coverUrl(
          source === "youtube"
            ? r.cover || r.id
            : source === "spotify"
              ? r.thumbnail_url?.replace("ab67616d00001e02", "ab67616d0000b273")
              : source === "deezer"
                ? r.cover_big || r.cover_medium
                : r.artworkUrl100?.replace("100x100bb", "600x600bb"),
        );
        if (!url || seen.has(url)) continue;
        seen.add(url);
        const btn = document.createElement("button"),
          img = new Image(),
          label = document.createElement("span");
        btn.className = "coverChoice";
        label.textContent = r.collectionName || r.title || t.title;
        btn.title = [
          label.textContent,
          r.artistName || r.artist?.name || r.channel,
        ]
          .filter(Boolean)
          .join(" · ");
        img.alt = "";
        img.onload = () => {
          btn.style.order = String(
            Math.round(
              100 * Math.abs(Math.log(img.naturalWidth / img.naturalHeight)),
            ),
          );
        };
        img.onerror = () => {
          if (!btn.isConnected) return btn.remove();
          resizeSoftly(results, () => {
            btn.remove();
            if (!results.childNodes.length) results.textContent = "No covers found.";
          });
        };
        img.src = url;
        btn.append(img, label);
        btn.onclick = () => {
          prefs.covers ??= {};
          prefs.covers[t.id] = url;
          save();
          dialog.close();
          renderLibrary();
          updateNow();
        };
        choices.push(btn);
      }
      results.classList.remove("waiting");
      if (!choices.length)
        return say("No covers found. Try another source.");
      resizeSoftly(results, () => results.replaceChildren(...choices));
      results.scrollTop = 0;
      showSoftly(results);
    } catch (e) {
      searches.clear();
      if (dialog.searchToken !== token) return;
      results.classList.remove("waiting");
      say(e.message);
    }
  }
  for (const b of dialog.querySelectorAll("[data-source]"))
    b.onclick = () => show(b.dataset.source);
  const order = prefs.sources || ["apple", "deezer", "spotify", "youtube"];
  $(".artSources").append(...order.map((source) => dialog.querySelector(`[data-source="${source}"]`)));
  dialog.showModal();
  show(order[0]);
}
// Details of the version chosen last, next to the id the picker returns.
let pickedVersion = {};
async function chooseVersion(query, step) {
  const dialog = $("#versions");
  dialog.querySelector("h2").textContent = "Choose a version";
  $("#versionQuery").textContent = query;
  $("#versionStep").textContent = step;
  $("#versionResults").textContent = "Searching YouTube…";
  dialog.returnValue = "";
  dialog.showModal();
  const closed = new Promise(
    (resolve) => (dialog.onclose = () => resolve(dialog.returnValue)),
  );
  const token = Symbol();
  dialog.searchToken = token;
  api("/api/versions", query)
    .then((results) => {
      if (!dialog.open || dialog.searchToken !== token) return;
      const choices = [];
      for (const row of results) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "version";
        btn.innerHTML = `<span class="versionArt${row.cover ? " square" : ""}"><img alt="" src="${row.cover ? esc(row.cover.replace(/=w\d+-h\d+/, "=w120-h120")) : `https://i.ytimg.com/vi/${esc(row.id)}/mqdefault.jpg`}"></span><span>${esc(row.title)}${row.explicit ? ' <span class="rozet">E</span>' : ""}<small>${[row.channel || "YouTube", row.album, row.duration ? clockText(row.duration) : ""].filter(Boolean).map(esc).join(" · ")}</small></span>`;
        btn.onclick = () => {
          pickedVersion = row;
          dialog.close(row.id);
        };
        choices.push(btn);
      }
      const box = $("#versionResults");
      resizeSoftly(box, () => (choices.length ? box.replaceChildren(...choices) : (box.textContent = "Nothing found.")));
      showSoftly(box);
    })
    .catch((e) => {
      const box = $("#versionResults");
      if (dialog.searchToken === token) resizeSoftly(box, () => (box.textContent = e.message));
    });
  return closed;
}
$("#cancelVersion").onclick = () => $("#versions").close("");
async function findAnother(t) {
  const base = t.title
    .replace(
      /\s*[(\[][^)\]]*\b(?:mix|remix|remaster(?:ed)?|live|version|edit)\b[^)\]]*[)\]]\s*$/i,
      "",
    )
    .trim();
  const q = [t.artist, base || t.title]
    .filter(Boolean)
    .join(" - ")
    .replace(/[\r\n]/g, " ")
    .trim();
  const id = await chooseVersion(q, "Another version");
  if (!id) return;
  navigate("downloads");
  await baslat(q + " " + ayarlar().format, [], { [q]: id });
}

const selected = new Set();
let anchor = null;
function selectedSongs(remote) {
  return visible.filter((t) => selected.has(keyOf(t)) && !!t.remote === remote);
}
function syncSelection() {
  for (const row of document.querySelectorAll(".song[data-row]")) {
    const active = selected.has(keyOf(visible[row.dataset.row]));
    row.classList.toggle("selected", active);
    row.querySelector(".title").setAttribute("aria-pressed", String(active));
  }
  showHeaderPlay();
}
// The selected songs, when there are enough to play them as a list of their own.
function chosenSongs() {
  const rows = selected.size > 1 ? selectedSongs(false).filter((t) => t.url) : [];
  return rows.length > 1 ? rows : null;
}
const playsOnly = (rows) =>
  position >= 0 && playingOnly && originalQueue.length === rows.length && rows.every((t) => originalQueue.includes(t));
function clearSelection() {
  selected.clear();
  anchor = null;
  syncSelection();
}
// In a search your song can be among your own and in the live search. A selection over both
// parts takes it once.
function addSelected(t) {
  if (page !== "search" || !t.copy || !selected.has(t.id)) selected.add(keyOf(t));
}
function selectRow(i, e) {
  const id = keyOf(visible[i]);
  const multi = e.ctrlKey || e.metaKey;
  const start = visible.findIndex((t) => keyOf(t) === anchor);
  if (!multi) selected.clear();
  if (e.shiftKey && start >= 0) {
    for (let n = Math.min(i, start); n <= Math.max(i, start); n++)
      addSelected(visible[n]);
  } else {
    if (multi && selected.has(id)) selected.delete(id);
    else selected.add(id);
    anchor = id;
  }
  syncSelection();
}
$("#detail").addEventListener("click", (e) => {
  const row = e.target.closest(".song[data-row]");
  if (!row || e.target.closest("button:not(.title), .artistLink")) return;
  if (e.ctrlKey || e.metaKey || e.shiftKey) selectRow(+row.dataset.row, e);
  else if (!closedMenu) clearSelection();
});
// A click on an empty place anywhere ends the selection. Buttons, menus, windows and
// the player keep it, because they can be used with the selected songs.
document.addEventListener("click", (e) => {
  if (!selected.size || closedMenu || e.ctrlKey || e.metaKey || e.shiftKey) return;
  // The clicked part is gone when a button has drawn the page again.
  if (!e.target.isConnected) return;
  if (e.target.closest("[data-row], button, input, textarea, select, label, a, dialog, .artistLink, #contextMenu, #player, #finder, #notices")) return;
  clearSelection();
});
$("#detail").addEventListener("dblclick", (e) => {
  const row = e.target.closest("[data-song]");
  if (!row || e.target.closest("button:not(.title), .artistLink") || e.shiftKey || e.ctrlKey)
    return;
  playRow(+row.dataset.row);
});
// The first click has already opened the page. Music that plays from it goes on.
$("#library").addEventListener("dblclick", (e) => {
  const key = e.target.closest('#playlists > .card, [data-page="likes"]')?.dataset.page;
  if (!key || key !== page || e.shiftKey || e.ctrlKey) return;
  if (key === playingFrom && position >= 0) {
    if (isPaused()) resume();
  } else playCollection(visible, 0);
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && e.target.matches(".artistLink")) return e.target.click();
  // Closes like the window's own button, which asks while songs are downloading.
  if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && !e.repeat && e.key.toLowerCase() === "q") {
    e.preventDefault();
    return window.ipc?.postMessage("close");
  }
  if (e.key === "F5" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r")) {
    e.preventDefault();
    if (!e.repeat && !dragging && !document.querySelector("dialog[open]")) refreshPage();
    return;
  }
  if (
    (e.ctrlKey || e.metaKey) &&
    e.key.toLowerCase() === "k" &&
    !document.querySelector("dialog[open]")
  ) {
    e.preventDefault();
    $("#search").select();
    return;
  }
  const letter = e.key.toLowerCase();
  if (((e.ctrlKey || e.metaKey) && letter === "f") || e.key === "F3") {
    e.preventDefault();
    if (document.querySelector("dialog[open]")) return;
    if (e.key === "F3" && !finder.hidden) moveFind(e.shiftKey ? -1 : 1);
    else openFinder();
    return;
  }
  // Text boxes keep their own undo.
  if (
    (e.ctrlKey || e.metaKey) && !e.altKey && ["z", "y"].includes(letter) && !dragging &&
    !document.querySelector("dialog[open]") &&
    !e.target.closest("input:not([type=range]),textarea,[contenteditable]")
  ) {
    e.preventDefault();
    stepBack(letter === "y" || e.shiftKey);
    return;
  }
  // Text that is marked or typed keeps the normal copy and paste.
  if (
    (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && ["c", "v"].includes(letter) && !dragging &&
    !document.querySelector("dialog[open]") &&
    !e.target.closest("input:not([type=range]),textarea,[contenteditable]") &&
    (letter === "v" || (selected.size && !String(getSelection())))
  ) {
    e.preventDefault();
    if (e.repeat) return;
    if (letter === "c") copySongs();
    else pasteSongs();
    return;
  }
  if (e.key === "Escape" && !finder.hidden && !document.querySelector("dialog[open]"))
    return closeFinder();
  if (
    (e.code === "Space" || e.key === " ") &&
    !e.defaultPrevented &&
    !e.ctrlKey &&
    !e.altKey &&
    !e.metaKey &&
    !e.isComposing &&
    !document.querySelector("dialog[open]") &&
    menu.hidden &&
    !e.target.closest(
      "input:not([type=range]),textarea,select,[contenteditable],#birak",
    )
  ) {
    e.preventDefault();
    if (e.repeat) return;
    togglePlayback();
    pressByKey($("#play"));
    // The Play button of the open list and of the song's row too.
    if (visible.some((t) => t.id === queue[position]?.id)) pressByKey($("#collectionPlay"));
    pressByKey($("#trackRows .song.current [data-play]"));
    return;
  }
  if ((e.ctrlKey || e.metaKey) && letter === "d") {
    e.preventDefault();
    if (selected.size && !document.querySelector("dialog[open]")) clearSelection();
    return;
  }
  if (
    ["home", "downloads", "settings"].includes(page) ||
    document.querySelector("dialog[open]") ||
    e.target.closest("input,textarea,select,[contenteditable]")
  )
    return;
  if (e.key === "Escape") clearSelection();
  if (e.key === "Enter" && e.target.matches(".song[data-song] .title")) {
    e.preventDefault();
    playRow(Number(e.target.closest("[data-song]").dataset.song));
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "a") {
    e.preventDefault();
    for (const song of visible) addSelected(song);
    syncSelection();
  }
});

const visits = ["home"];
// Scroll position and home filter of each visit, for going back to it.
const places = [];
function leavePage() {
  places[cursor] = { top: document.body.scrollTop, filter: homeFilter };
}
let cursor = 0;
function visitAt(delta) {
  for (let i = cursor + delta; i >= 0 && i < visits.length; i += delta) {
    const key = visits[i];
    if (
      key !== page &&
      (["home", "downloads", "settings", "all", "albums", "artists"].includes(key) ||
        (key === "search" && $("#search").value.trim()) ||
        guests.has(key) ||
        collection(key))
    )
      return i;
  }
  return -1;
}
function step(delta) {
  const i = visitAt(delta);
  if (i < 0) return;
  leavePage();
  cursor = i;
  navigate(visits[i], true);
}
function browse(e) {
  if (![3, 4].includes(e.button)) return;
  e.preventDefault();
  if (e.type !== "mouseup" || document.querySelector("dialog[open]")) return;
  step(e.button === 3 ? -1 : 1);
}
$("#navBack").onclick = () => step(-1);
$("#navForward").onclick = () => step(1);
for (const type of ["mousedown", "mouseup", "auxclick"])
  window.addEventListener(type, browse, true);
function navigate(key, restoring = false) {
  if (key !== page) {
    closeFinder();
    selected.clear();
    anchor = null;
  }
  $("#libraryToggle").setAttribute("aria-expanded", "false");
  if (key.startsWith("album:") && !albumAt(key))
    return tell("Album not found. Rescan your music folder in Settings.");
  if (key !== page && !restoring) {
    leavePage();
    visits.splice(cursor + 1, Infinity, key);
    places.length = cursor + 1;
    if (visits.length > 100) {
      visits.shift();
      places.shift();
    }
    cursor = visits.length - 1;
  }
  const changed = key !== page;
  if (changed) {
    pageSort = null;
    cardOrders = {};
  }
  page = key;
  const place = restoring ? places[cursor] : null;
  if (key === "home") homeFilter = place?.filter || "all";
  renderLibrary(!markup.has("#playlists"));
  $("#navBack").disabled = visitAt(-1) < 0;
  $("#navForward").disabled = visitAt(1) < 0;
  window.scrollTo(0, 0);
  glide = null;
  document.body.scrollTop = place?.top || 0;
  updateTrackWindow();
  if (changed && prefs.motion !== false)
    $({ downloads: ".kap", settings: "#settingsPage" }[key] || "#detail").animate(
      [{ opacity: 0.15 }, { opacity: 1 }],
      { duration: 240, easing: "ease-out" },
    );
}
function card(a, i, drag) {
  return `<button class="card line" title="${esc(a.name)}" aria-label="${esc(a.name)}" data-page="${esc(a.key)}" ${drag ? `data-lists="${i}"` : ""} ${drag && a.pin ? "data-pin" : ""}>
 ${cover(a.rows, a.key.startsWith("list:"), a.cover, a.key.startsWith("list:") && a.key)}<span class="cardLabel">${esc(a.name)}<small>${esc(a.artist || songCount(a.rows.length))}</small></span></button>`;
}
const playButton = (attribute, name) =>
  `<button class="cardPlay" ${attribute} aria-label="Play ${esc(name)}">${symbolSvg("play")}</button>`;
function shelfCard(a) {
  const round = a.key.startsWith("artist:");
  const mosaic = a.key === "likes" || a.key.startsWith("list:");
  const disc = a.key.startsWith("album:");
  const art = cover(a.rows, mosaic, a.cover, mosaic && a.key, 480);
  const about = round ? "Artist" : a.artist || songCount(a.rows.length);
  // The year is shown while it decides the order.
  const year = (disc || round) && orderOf(disc ? "albums" : "people").by === "year" && ORDER_VALUES.year(a);
  return `<div class="shelfCard${round ? " round" : disc ? " disc" : ""}" data-key="${esc(a.key)}"><button class="shelfOpen" data-page="${esc(a.key)}" title="${esc(a.name)}">
 ${disc ? `<span class="sleeve"><i></i>${art}</span>` : art}<span class="shelfName">${esc(a.name)}</span><small>${esc(year ? year + " · " + about : about)}</small></button>${playButton(`data-playkey="${esc(a.key)}"`, a.name)}</div>`;
}
function songCard(t, i) {
  return `<div class="shelfCard" data-row="${i}"><button class="shelfOpen" data-play="${i}" title="${esc(t.title)}">
 ${cover([t], false, null, null, 480)}<span class="shelfName">${esc(t.title)}</span><small>${esc(t.artist || "—")}</small></button>${playButton(`data-play="${i}"`, t.title)}</div>`;
}
function shelf(title, cards, { filter, all, place, grid } = {}) {
  if (!cards.length && !grid) return "";
  return `<section class="shelf"><div class="shelfHead"><h2>${esc(title)}</h2>${filter && !all ? `<button data-filter="${filter}">Show all</button>` : place ? orderBar(place) : ""}</div>
 ${grid || `<div class="${all ? "shelfGrid" : "shelfRow"}">${(all ? cards : cards.slice(0, 20)).join("")}</div>`}</section>`;
}
let homeFilter = "all";
function renderHome() {
  const history = tracks(prefs.recentSongs || []);
  const keysOf = (pick) => [...new Set(history.flatMap(pick))];
  const found = (keys) => keys.map(collection).filter((c) => c?.rows.length);
  const lists = found(prefs.lists.filter((p) => !p.pin).map((p) => p.key));
  const likes = found(["likes"]);
  const heardAlbums = found(
    keysOf((t) => (t.d.album ? [albumKey(t.d)] : [])),
  );
  const heardArtists = found(
    keysOf((t) => (primary(t.artist) ? [artistKey(primary(t.artist))] : [])),
  );
  const added = (a) => Math.max(...a.rows.map((t) => t.added || 0));
  const newest = [...albums.values()]
    .map((a) => [added(a), a])
    .sort((x, y) => y[0] - x[0])
    .map(([, a]) => a);
  const chips = [
    ["all", "All"],
    ["lists", "Playlists"],
    ["albums", "Albums"],
    ["artists", "Artists"],
    ["songs", "Recently played"],
  ];
  const everything = homeFilter === "all";
  visible = ["all", "songs"].includes(homeFilter) ? history : [];
  const merge = (first, rest) => [
    ...new Map([...first, ...rest].map((c) => [c.key, c])).values(),
  ];
  let body;
  if (everything) {
    // Most recently played collections first, then the rest of the library.
    const quick = merge(found(prefs.recent || []), [
      ...likes,
      ...lists,
      ...heardArtists,
      ...heardAlbums,
      ...newest,
    ]).slice(0, 8);
    body =
      `<div class="quick">${quick
        .map(
          (a) =>
            `<div class="quickItem"><button data-page="${esc(a.key)}" title="${esc(a.name)}">${cover(a.rows, a.key === "likes" || a.key.startsWith("list:"), a.cover, (a.key === "likes" || a.key.startsWith("list:")) && a.key)}<span>${esc(a.name)}</span></button>${playButton(`data-playkey="${esc(a.key)}"`, a.name)}</div>`,
        )
        .join("")}</div>` +
      shelf("Recently played", history.slice(0, 20).map(songCard), {
        filter: "songs",
      }) +
      shelf("Your playlists", [...likes, ...lists].map(shelfCard), {
        filter: "lists",
      }) +
      shelf("Recent artists", heardArtists.map(shelfCard), {
        filter: "artists",
      }) +
      shelf("Recent albums", heardAlbums.map(shelfCard), {
        filter: "albums",
      }) +
      shelf("Newly added albums", newest.slice(0, 20).map(shelfCard), {
        filter: "albums",
      });
  } else {
    const place = { lists: "lists", albums: "albums", artists: "people" }[homeFilter];
    const cards = {
      lists: () => [...likes, ...inOrder("lists", lists)].map(shelfCard),
      albums: () => inOrder("albums", shownAlbums()),
      artists: () => inOrder("people", [...artistIndex.values()]).map(shelfCard),
      songs: () => history.map(songCard),
    }[homeFilter]();
    body =
      shelf(chips.find(([key]) => key === homeFilter)[1], cards, {
        all: true,
        place,
        grid: homeFilter === "albums" && albums.size && (cards.length ? albumGrid(cards) : NO_ALBUMS),
      }) || '<p class="emptyPage">Nothing here yet.</p>';
  }
  const hour = new Date().getHours();
  const greeting =
    hour < 5
      ? "Good night"
      : hour < 12
        ? "Good morning"
        : hour < 18
          ? "Good afternoon"
          : "Good evening";
  $("#detail").innerHTML = songs.size
    ? `<div class="chips" role="group" aria-label="Filter">${chips
        .map(
          ([key, label]) =>
            `<button data-filter="${key}" aria-pressed="${key === homeFilter}">${label}</button>`,
        )
        .join("")}</div>${everything ? `<h1>${greeting}</h1>` : ""}${body}`
    : !scanned
      ? `<h1>${greeting}</h1>`
      : `<h1>${greeting}</h1><p class="emptyPage">Your library is empty. Add songs from Downloads.</p><button class="ana emptyAction" data-page="downloads">Go to Downloads</button>`;
}

// Search ignores case and accents, including the Turkish dotted and dotless i.
// For searching: also without apostrophes and dots, so "dont" finds "Don't" and "mf doom"
// finds "M.F. DOOM".
const plainWords = (s) => fold(s).replace(/['’‘`´".]/g, "");
// All words of a search, in any order.
const searchWords = (text) => plainWords(text).split(/\s+/).filter(Boolean);
const songWords = (t) => (t.words ??= plainWords([t.title, t.artist, t.d.album].join(" ")));
// Is a typed word this one with another ending ("gözyaşlarını", "Gözyaşları"), or with one
// wrong letter?
function nearWord(typed, word) {
  if (typed.length < 5 || word.length < 4) return false;
  let same = 0;
  while (same < word.length && typed[same] === word[same]) same++;
  if (same >= 4 && same >= word.length - 1 && typed.length - same <= 4) return true;
  // The first letter has to be right, or "house" would find "mouse".
  if (!same || Math.abs(typed.length - word.length) > 1) return false;
  const [a, b] = [typed.slice(same), word.slice(same)];
  return a.slice(1) === b.slice(1) || a.slice(1) === b || a === b.slice(1);
}
const nearText = (words, text) => {
  const known = text.split(/[^\p{L}\p{N}]+/u);
  return words.length > 0 && words.every((w) => text.includes(w) || known.some((k) => nearWord(w, k)));
};
const fold = (s) =>
  (s || "")
    .toLocaleLowerCase("tr")
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .replaceAll("ı", "i");
// Ctrl+F: finds songs, albums, artists and playlists on the open page. Long lists
// only keep the rows near the screen, so songs are searched in the list itself.
const finder = $("#finder");
let finds = [],
  findAt = 0;
function collectFinds() {
  const words = searchWords($("#findText").value);
  if (!words.length) return [];
  const hit = (s) => words.every((w) => s.includes(w));
  const cards = [
    ...document.querySelectorAll(
      "#detail:not([hidden]) :is(.shelfCard, .quickItem, .collections .card), .kap:not([hidden]) #tablo > .song",
    ),
  ]
    .filter((el) => hit(plainWords(el.textContent)))
    .map((el) => ({ el }));
  const rows = $("#trackRows")
    ? visible.flatMap((t, i) =>
        hit(songWords(t)) ? [{ i }] : [],
      )
    : [];
  return [...cards, ...rows];
}
const findElement = ({ el, i }) => el || $(`#trackRows > [data-row="${i}"]`);
function markFinds() {
  const rows = new Set(finds.map(({ i }) => i));
  const now = finds[findAt];
  for (const el of document.querySelectorAll(".found")) el.classList.remove("found", "foundNow");
  for (const { el } of finds) el?.classList.add("found");
  for (const row of $("#trackRows")?.children || [])
    if (rows.has(+row.dataset.row)) row.classList.add("found");
  if (now) findElement(now)?.classList.add("foundNow");
  $("#findCount").textContent = finds.length
    ? `${findAt + 1} / ${finds.length}`
    : $("#findText").value.trim()
      ? "None"
      : "";
  $("#findPrev").disabled = $("#findNext").disabled = finds.length < 2;
}
// The page was drawn again, so the found items may be new elements.
function refreshFinds() {
  if (finder.hidden) return;
  finds = collectFinds();
  findAt = Math.max(0, Math.min(findAt, finds.length - 1));
  markFinds();
}
function moveFind(by) {
  if (!finds.length) return;
  findAt = (findAt + by + finds.length) % finds.length;
  markFinds();
  const { el, i } = finds[findAt];
  const body = document.body;
  const view = body.getBoundingClientRect();
  const strip = el?.closest(".shelfRow");
  if (strip) strip.scrollLeft = el.offsetLeft - (strip.clientWidth - el.offsetWidth) / 2;
  const box = el?.getBoundingClientRect();
  const top = box
    ? box.top
    : trackWindow
      ? $("#trackRows").getBoundingClientRect().top + i * rowStep($("#trackRows"))
      : findElement({ i }).getBoundingClientRect().top;
  slideTo(top - view.top + body.scrollTop - (body.clientHeight - (box?.height || 56)) / 2, () => null);
}
function openFinder() {
  finder.hidden = false;
  requestAnimationFrame(() => finder.classList.add("open"));
  $("#findText").focus();
  $("#findText").select();
  refreshFinds();
}
function closeFinder() {
  if (finder.hidden) return;
  finder.classList.remove("open");
  finder.hidden = true;
  finds = [];
  markFinds();
}
$("#findText").oninput = () => {
  finds = collectFinds();
  findAt = 0;
  markFinds();
  moveFind(0);
};
finder.onsubmit = (e) => e.preventDefault();
finder.onkeydown = (e) => {
  if (e.key === "Enter" && e.target.id === "findText") {
    e.preventDefault();
    moveFind(e.shiftKey ? -1 : 1);
  }
};
$("#findPrev").onclick = () => moveFind(-1);
$("#findNext").onclick = () => moveFind(1);
$("#findClose").onclick = closeFinder;

const isLink = (s) => /^(?:https?:\/\/|spotify:)\S+$/i.test(s);
let searchTimer;
function runSearch() {
  searchOnline();
  clearTimeout(searchTimer);
  const text = $("#search").value.trim();
  if (!text) {
    // Back to where the search began, at the same place on the page.
    if (page === "search") visitAt(-1) < 0 ? navigate("home") : step(-1);
  } else if (page === "search") {
    clearSelection();
    renderLibrary(false);
    document.body.scrollTop = 0;
  } else navigate("search");
}
$("#search").oninput = () => {
  $("#searchClear").hidden = !$("#search").value;
  clearTimeout(searchTimer);
  searchTimer = setTimeout(runSearch, 120);
};
$("#search").onkeydown = (e) => {
  if (e.key === "Escape") e.target.blur();
};
$("#searchBox").onsubmit = (e) => {
  e.preventDefault();
  runSearch();
};
$("#searchClear").onclick = () => {
  $("#search").value = "";
  $("#searchClear").hidden = true;
  runSearch();
  $("#search").focus();
};

const markup = new Map();
function setCards(selector, html) {
  if (markup.get(selector) === html) return;
  $(selector).innerHTML = html;
  markup.set(selector, html);
}
// Keep a buffer on both sides of the viewport. Retain overlapping nodes
// so pointer hover, focus and drag gestures survive normal scrolling.
let trackWindow;
const rowStep = (host) =>
  parseFloat(getComputedStyle(host).getPropertyValue("--row-step"));
function updateTrackWindow() {
  if (!trackWindow) return;
  const { host, render } = trackWindow;
  const body = document.body;
  const stride = rowStep(host);
  const offset =
    body.getBoundingClientRect().top - host.getBoundingClientRect().top;
  const first = Math.max(0, Math.floor(offset / stride) - 10);
  const end = Math.min(
    visible.length,
    Math.ceil((offset + body.clientHeight) / stride) + 10,
  );
  if (trackWindow.first === first && trackWindow.end === end) return;
  trackWindow.first = first;
  trackWindow.end = end;
  const needed = new Set();
  for (let i = first; i < end; i++) needed.add(i);
  for (const row of Array.from(host.children)) {
    const i = Number(row.dataset.row);
    if (
      !needed.delete(i) &&
      !row.contains(document.activeElement) &&
      visible[i] !== dragging?.song
    )
      row.remove();
  }
  let cursor = host.firstElementChild;
  for (const i of needed) {
    while (cursor && +cursor.dataset.row < i)
      cursor = cursor.nextElementSibling;
    const row = render(i);
    row.style.top = "calc(" + i + " * var(--row-step))";
    host.insertBefore(row, cursor);
  }
  shiftItems();
  if (!finder.hidden) markFinds();
}
document.body.addEventListener("scroll", updateTrackWindow, { passive: true });
window.addEventListener("resize", updateTrackWindow);
// Draws one row of the open list.
let drawRow;
function renderTracks(album, p) {
  const host = $("#trackRows");
  function markupForRow(i, t = visible[i]) {
    const current = isCurrent(t);
    const playing = current && !isPaused() && !audioEl.ended;
    const chosen = selected.has(keyOf(t));
    return `<div data-row="${i}" data-id="${esc(keyOf(t))}" class="song line ${t.remote ? "missing" : ""} ${current ? "current" : ""} ${chosen ? "selected" : ""}" ${t.remote ? "" : `data-song="${i}"`} ${p ? `data-tracks="${i}"` : ""}>
 <span class="trackNumber">${numbers.get(keyOf(t)) ?? i + 1}${t.remote ? "" : `<button data-play="${i}" aria-label="${playing ? "Pause" : "Play"} ${esc(t.title)}">${symbolSvg(playing ? "pause" : "play")}</button>`}</span>${cover([t])}
 <div class="trackText"><button class="title" aria-pressed="${chosen}">${esc(t.title)}</button><small>${artistLinks(t.artist)}</small></div>
 ${album ? "" : t.found && t.d.album ? foundAlbumLink(t, i) : t.d.album ? albumLink(t.d) : "<span class=albumLink>—</span>"}<small class="length">${t.d.sure > 0 ? clockText(t.d.sure) : "—"}</small>
 ${album && ticks.has(t.id) ? `<button class="getTrack got" disabled title="Downloaded" aria-label="Downloaded">${getIcon(CHECK)}</button>` : liveTicks.has(keyOf(t)) ? `<button class="getTrack got" disabled title="In your library" aria-label="In your library">${getIcon(CHECK)}</button>` : t.remote && !isHere(t) ? `<button class="getTrack" data-get="${i}" title="Not downloaded · Download song" aria-label="Download ${esc(t.title)}">${getIcon(GET_ICON)}</button>` : ""}
</div>`;
  }
  // YouTube Music does not say which album page it is.
  const foundAlbumLink = (t, i) =>
    t.found.album_id
      ? `<button class="albumLink" data-found-album="${i}">${esc(t.d.album)}</button>`
      : `<span class="albumLink">${esc(t.d.album)}</span>`;
  const template = document.createElement("template");
  drawRow = (i, song) => {
    template.innerHTML = markupForRow(i, song);
    return template.content.firstElementChild;
  };
  if (!visible.length) {
    host.textContent = "No songs yet.";
    return;
  }
  if (visible.length <= 120) {
    host.innerHTML = visible.map((_, i) => markupForRow(i)).join("");
    return;
  }
  host.classList.add("windowed");
  host.style.height = "calc(" + visible.length + " * var(--row-step))";
  trackWindow = { host, render: drawRow };
  updateTrackWindow();
}

const titles = new Intl.Collator("tr", { numeric: true });
const oldest = (a, b) =>
  a.added - b.added || titles.compare(a.title, b.title);
// A song keeps its own number however the page is sorted.
let numbers = new Map();
// Expects a copy of the rows in the order the page has without sorting.
function sortSongs(rows, { by, down } = {}) {
  if (!by) return rows;
  if (by === "added") return down ? rows.reverse() : rows;
  const value = {
    name: (t) => t.title,
    album: (t) => t.d.album,
    duration: (t) => t.d.sure,
  }[by];
  const compare = by === "duration" ? (a, b) => a - b : titles.compare;
  return rows.sort((a, b) => {
    const x = value(a),
      y = value(b);
    // Songs without the value stay at the end in both directions.
    if (!x || !y) return !x - !y;
    return down ? compare(y, x) : compare(x, y);
  });
}
function sortState(by) {
  const active = pageSort?.by === by;
  const down = active && !!pageSort.down;
  const order =
    by === "added" ? (down ? "last first" : "first to last") : active ? (down ? "descending" : "ascending") : "off";
  return { active, down, title: `Sort by ${by === "added" ? "number" : by}: ${order}` };
}
function trackHeader({ album, sortable } = {}) {
  const heading = (by, label, style = "") => {
    if (!sortable) return `<span class="${style}">${label}</span>`;
    const { active, down, title } = sortState(by);
    return `<span class="${style}"><button data-sort="${by}" class="${active ? "active" : ""} ${down ? "down" : ""}" title="${title}"><b>${label}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6"/></svg></b></button></span>`;
  };
  return `<div class="trackHeader"><div class="columnNames">${heading("added", "#")}${heading("name", "Name")}${album ? "" : heading("album", "Album", "albumHeading")}${heading("duration", "Duration", "timeHeading")}</div></div>`;
}
// One order at a time: ascending, descending, then off. The # column already
// counts up without sorting, so it only switches to last first and back.
let drawList = () => {};
function changeSort(by) {
  const same = pageSort?.by === by;
  setSort(same && pageSort.down ? null : { by, down: same || by === "added" });
}
function setSort(sort) {
  pageSort = sort;
  anchor = null;
  const body = document.body;
  const top =
    $("#trackRows").getBoundingClientRect().top -
    body.getBoundingClientRect().top +
    body.scrollTop -
    50;
  const scroll = Math.min(body.scrollTop, Math.max(0, top));
  animateMoves(() => {
    drawList();
    body.scrollTop = scroll;
    updateTrackWindow();
  });
  for (const button of document.querySelectorAll("#detail [data-sort]")) {
    const { active, down, title } = sortState(button.dataset.sort);
    button.classList.toggle("active", active);
    button.classList.toggle("down", down);
    button.title = title;
  }
}

// Slides list items from their old place to the new one after `change` moved them.
const MOVING =
  "#trackRows > .song, #sourceOrder > li, #playlists > .card, #tablo > .song, .shelfGrid > .shelfCard, .collections .card";
// A pinned album can be in the sidebar and on the page at the same time.
const itemKey = ({ dataset: d }) => d.id || (d.lists ? "side " + d.page : d.page) || d.key;
const EASING = "cubic-bezier(0.22, 0.65, 0.32, 1)";
// Pictures that are already loaded stay, so rebuilt rows do not flash.
function keepArt(old, el) {
  const kept = old?.querySelector(".art"),
    art = el?.querySelector(".art");
  if (kept && art && kept.outerHTML === art.outerHTML) art.replaceWith(kept);
}
// Changes an element into its new version and keeps every part that stays the same.
function morph(old, next) {
  for (const { name } of [...old.attributes]) if (!next.hasAttribute(name)) old.removeAttribute(name);
  for (const { name, value } of next.attributes) if (old.getAttribute(name) !== value) old.setAttribute(name, value);
  const a = [...old.childNodes],
    b = [...next.childNodes];
  if (a.length !== b.length || a.some((node, i) => node.nodeName !== b[i].nodeName)) return old.replaceChildren(...b);
  a.forEach((node, i) => {
    if (node.nodeType === 1) morph(node, b[i]);
    else if (node.data !== b[i].data) node.data = b[i].data;
  });
}
// Draws the page again after something was dropped. Everything is already in its place,
// so the rows and cards themselves are kept and nothing blinks.
function renderStill() {
  const key = (el) => el.classList[0] + ":" + itemKey(el);
  const before = new Map([...document.querySelectorAll(MOVING)].map((el) => [key(el), el]));
  const hero = $("#detail .hero"),
    { scrollTop, style } = document.body;
  // The browser would scroll along with a row that was moved.
  style.overflowAnchor = "none";
  renderLibrary();
  document.body.scrollTop = scrollTop;
  updateTrackWindow();
  keepArt(hero, $("#detail .hero"));
  for (const el of document.querySelectorAll(MOVING)) {
    const old = before.get(key(el));
    if (!old || old === el || old.isConnected) continue;
    morph(old, el);
    el.replaceWith(old);
  }
  document.body.scrollTop = scrollTop;
  requestAnimationFrame(() => requestAnimationFrame(() => (style.overflowAnchor = "")));
}
// The old row of every new row, or -1. What is the same at the start and the end of both
// lists stays together, so of several copies of a song the right one comes or goes.
function oldRows(old, now) {
  const most = Math.min(old.length, now.length);
  let head = 0,
    tail = 0;
  while (head < most && old[head] === now[head]) head++;
  while (tail < most - head && old.at(-1 - tail) === now.at(-1 - tail)) tail++;
  const rest = new Map();
  for (let i = head; i < old.length - tail; i++) rest.set(old[i], [...(rest.get(old[i]) || []), i]);
  return now.map((id, i) =>
    i < head ? i : i >= now.length - tail ? i - now.length + old.length : (rest.get(id)?.shift() ?? -1),
  );
}
function animateMoves(change) {
  const before = new Map(),
    hero = $("#detail .hero"),
    from = page,
    old = visible.map((t) => t.id);
  const isRow = (el) => el.parentElement.id === "trackRows";
  for (const el of document.querySelectorAll(MOVING))
    before.set(isRow(el) ? +el.dataset.row : itemKey(el), { el, box: el.getBoundingClientRect(), row: isRow(el) });
  change();
  const items = [...document.querySelectorAll(MOVING)];
  const rows = from === page ? oldRows(old, visible.map((t) => t.id)) : [];
  const was = new Map(items.map((el) => [el, before.get(isRow(el) ? (rows[el.dataset.row] ?? -1) : itemKey(el))]));
  keepArt(hero, $("#detail .hero"));
  for (const [el, last] of was) if (last && last.el !== el) keepArt(last.el, el);
  if (prefs.motion === false) return;
  const hidden = (box) => !box || box.bottom < 0 || box.top > innerHeight;
  const moves = items.map((el) => [el, was.get(el)?.box, el.getBoundingClientRect()]);
  let leaving = false;
  if (from === page) {
    const kept = new Set(rows);
    for (const [key, { el, box, row }] of before) {
      const gone = row ? !kept.has(key) : el.matches(".card[data-lists]") && !prefs.lists.some((p) => p.key === el.dataset.page);
      if (!gone || hidden(box)) continue;
      leaving = true;
      fadeAway(el, box, row ? $("#detail") : $("#library"));
    }
  }
  for (const [el, from, to] of moves) {
    if (hidden(from) && hidden(to)) continue;
    const x = from ? from.left - to.left : 0;
    const y = from ? Math.max(-320, Math.min(320, from.top - to.top)) : 14;
    if (!x && !y) continue;
    const back = leaving ? backing(el) : {};
    el.animate(
      [
        { ...back, transform: `translate(${x}px, ${y}px)`, ...(from ? {} : { opacity: 0 }) },
        { ...back, transform: "none", ...(from ? {} : { opacity: 1 }) },
      ],
      { duration: 320, easing: EASING },
    );
  }
}
// A copy of a row or card that is only looked at. It is not one of the list any more.
function lookOf(el, box) {
  const copy = el.cloneNode(true);
  for (const name of Object.keys(copy.dataset)) delete copy.dataset[name];
  copy.classList.add("gather");
  copy.style.cssText = `left:${box.left}px;top:${box.top}px;width:${box.width}px;height:${box.height}px`;
  return copy;
}
// Rows are see-through. While something leaves behind them they get the color of the page
// under their own look, so it is really covered.
function backing(el) {
  const { backgroundColor: color, boxShadow } = getComputedStyle(el);
  const base = el.closest("#library") ? "var(--yuzey)" : "var(--zemin)";
  return {
    backgroundColor: base,
    backgroundImage: `linear-gradient(${color}, ${color})`,
    boxShadow: (boxShadow === "none" ? "" : boxShadow + ", ") + "0 0 0 1px " + base,
  };
}
// What was removed leaves the way a new song arrived: down and out, while the others close
// the gap. It starts fast like every other movement. A curve played backwards starts
// slowly, which looks like a delay.
function fadeAway(el, box, host) {
  const copy = lookOf(el, box);
  copy.classList.add("gone");
  host.append(copy);
  copy.animate(
    [
      { opacity: 1, transform: "none" },
      { opacity: 0, transform: "translate(0, 14px)" },
    ],
    { duration: 220, easing: EASING, fill: "forwards" },
  ).onfinish = () => copy.remove();
}
// Fades a new row in, one shortly after another.
function appear(el, n) {
  if (prefs.motion === false || n > 24) return;
  el.animate(
    [
      { opacity: 0, transform: "translateY(10px)" },
      { opacity: 1, transform: "none" },
    ],
    { duration: 280, delay: n * 22, easing: EASING, fill: "backwards" },
  );
}

// The header is never taller than its cover. A long name gets smaller letters first
// and then ends with "…".
function fitTitle() {
  const title = $("#detail .hero h1");
  if (!title) return;
  const box = title.parentElement;
  title.style.fontSize = title.style.webkitLineClamp = "";
  const full = parseFloat(getComputedStyle(title).fontSize);
  for (const size of [1, 0.86, 0.74, 0.64]) {
    title.style.fontSize = Math.max(20, full * size) + "px";
    if (box.scrollHeight <= box.clientHeight) return;
  }
  const line = parseFloat(getComputedStyle(title).lineHeight);
  const room = title.offsetHeight - (box.scrollHeight - box.clientHeight);
  title.style.webkitLineClamp = Math.max(1, Math.floor((room + 1) / line));
}
window.addEventListener("resize", fitTitle);
function renderLibrary(rebuild = true) {
  endDrag();
  trackWindow = null;
  liveTicks.clear();
  if (rebuild) {
    $("#library").classList.toggle("grid", prefs.view === "grid");
    for (const mode of ["grid", "list"])
      $("#" + mode).setAttribute("aria-pressed", prefs.view === mode);
    setCards(
      "#playlists",
      prefs.lists
        .map((p, i) =>
          card(
            p.pin
              ? { ...p, ...albums.get(p.key), rows: albums.get(p.key)?.rows || [], pin: true }
              : { ...p, rows: tracks(p.ids) },
            i,
            true,
          ),
        )
        .join("") || "<small>Use + to create your first playlist.</small>",
    );
    $("#playlistsTitle").textContent = prefs.lists.some((p) => p.pin) ? "Playlists and albums" : "Playlists";
  }
  // An open album or artist belongs to its tab.
  const tab = albumAt(page) ? "albums" : artistIndex.has(page) || guests.has(page) ? "artists" : null;
  document
    .querySelectorAll("#library [data-page], #homeBtn")
    .forEach((el) => el.classList.toggle("active", el.dataset.page === page || el.dataset.page === tab));
  $("#downloadsBtn").classList.toggle("active", page === "downloads");
  numbers = new Map();
  $(".kap").hidden = page !== "downloads";
  $("#settingsPage").hidden = page !== "settings";
  $("#detail").hidden = ["downloads", "settings"].includes(page);
  $("#detail").classList.toggle("homePage", page === "home");
  $("#detail").classList.toggle("albumPage", !!albumAt(page));
  if (page === "home" || page === "search") {
    if (page === "home") renderHome();
    else renderSearch();
    return syncPlayback();
  }
  if (page === "downloads" || page === "settings") {
    if (page === "settings") renderSettings();
    $("#detail").replaceChildren();
    visible = [];
    return syncPlayback();
  }
  if (page === "artists") return renderArtists();
  if (page === "albums") return renderAlbums();
  if (guests.get(page)?.kind === "Artist") {
    renderFoundArtist(guests.get(page));
    return syncPlayback();
  }
  const profile = artistIndex.get(page);
  const p = playlistOf(page),
    album = albumAt(page);
  if (album && !album.attempted && album.lead) openAlbum(album);
  const name =
    profile?.name ||
    p?.name ||
    album?.name ||
    { all: "Songs", likes: "Liked songs" }[page];
  if (!name) return navigate("all");
  const rows = profile
    ? profile.rows
    : p
      ? tracks(p.ids)
      : album
        ? album.rows
        : page === "likes"
          ? tracks(prefs.likes)
          : [...songs.values()].sort(oldest);
  const order = () => {
    numbers = new Map(rows.map((t, i) => [keyOf(t), i + 1]));
    visible = sortSongs([...rows], pageSort || {});
  };
  order();
  $("#detail").innerHTML = `<div class="hero line">${cover(profile?.rows || rows, !!p || page === "likes", p?.cover, p?.key || (page === "likes" && page), 480)}<div>
 <small>${profile ? "Artist" : album ? (isSingle(album) ? "Single" : "Album") : p ? "Playlist" : "Library"}</small>
 <h1 title="${esc(name)}">${esc(name)}</h1><div class="meta">${album?.artist ? artistLinks(album.artist) + " · " : ""}${album?.year ? album.year + " · " : ""}${[songCount(visible.length), !profile && page !== "all" && totalTime(visible)].filter(Boolean).join(" · ")}</div>
 ${p?.about ? `<p class="about" title="${esc(p.about)}">${esc(p.about)}</p>` : ""}
 ${album ? `<small class="albumStatus">${catalogStatus(album)}</small>` : ""}
 <div class="actions">${visible.some((t) => t.url) ? '<button class="ana" id="collectionPlay"></button>' : ""}
 ${
   album
     ? `${(album.complete ? !missingTracks(album).length : album.loading || isSingle(album)) ? "" : `<button id="download" title="Saved as ${ayarlar().format.toUpperCase()}. Change the format in Downloads.">Download full album</button>`}<button id="pin" ${albums.has(page) ? "" : "hidden"} aria-pressed="${!!pinOf(page)}" aria-label="Pin to playlists" title="${pinOf(page) ? "Unpin from playlists" : "Pin to playlists"}">${symbolSvg("pin")}</button>`
     : ""
 }
 ${p ? '<button id="addSongs">Add songs</button><button id="editDetails">Edit details</button>' : ""}</div></div></div>
 ${profile ? artistCollections(profile) : ""}
 ${trackHeader({ album, sortable: true })}
 <div id="trackRows"></div>`;
  fitTitle();
  drawList = () => {
    order();
    trackWindow = null;
    $("#trackRows").replaceChildren();
    renderTracks(album, p);
    syncPlayback();
  };
  renderTracks(album, p);
  syncPlayback();
  if ($("#collectionPlay"))
    $("#collectionPlay").onclick = () => {
      const chosen = chosenSongs();
      if (chosen && !playsOnly(chosen)) playCollection(chosen, 0, page, true);
      else if (visible.some((t) => t.id === queue[position]?.id)) togglePlayback();
      else playCollection(visible, 0);
    };
  if (p) {
    $("#addSongs").onclick = () => openPicker(p);
    $("#editDetails").onclick = () => editDetails(p);
  }
  if (album) {
    // Not there when all songs are, or while the album is looked up.
    if ($("#download")) $("#download").onclick = () => downloadAlbum(album);
    $("#pin").onclick = () => {
      const last = getComputedStyle($("#pin svg")).rotate;
      togglePin(album.key);
      if (prefs.motion !== false) $("#pin svg")?.animate([{ rotate: last }, {}], { duration: 260, easing: EASING });
    };
    if ($("#lookup"))
      $("#lookup").onclick = () => {
        lookupAlbum(album);
        renderLibrary();
      };
  }
}
// Covers grow or shrink to their new place while the names fade in. They are painted on a
// canvas over the list, in every frame in the size they have at that moment. Scaled copies
// would become sharp only when they stop, which looks like a twitch at the end.
const noteIcon = new Image();
noteIcon.src =
  "data:image/svg+xml," +
  encodeURIComponent(
    "<svg xmlns='http://www.w3.org/2000/svg' width='96' height='96' viewBox='0 0 24 24' stroke='white' stroke-width='2' fill='none' stroke-linecap='round' stroke-linejoin='round'><path d='M9.5 17.5v-12l11-2v12M9.5 17.5a3 3 0 1 1-6 0 3 3 0 1 1 6 0m11-2a3 3 0 1 1-6 0 3 3 0 1 1 6 0'/></svg>",
  );
// Like "object-fit: cover".
function paintCover(ctx, img, x, y, w, h) {
  const { naturalWidth: iw, naturalHeight: ih } = img;
  if (!img.complete || !iw || !ih || !w || !h) return;
  const part = Math.min(iw / w, ih / h);
  const sw = w * part,
    sh = h * part;
  ctx.drawImage(img, (iw - sw) / 2, (ih - sh) / 2, sw, sh, x, y, w, h);
}
let viewSwitch = null;
function switchView(mode) {
  if (prefs.view === mode) return;
  const library = $("#library");
  const cards = [...document.querySelectorAll("#playlists > .card")];
  const dpr = devicePixelRatio;
  const whole = (n) => Math.round(n * dpr) / dpr;
  // Where something is drawn: always on whole pixels, whatever its size says.
  const place = (el) => {
    const r = el.getBoundingClientRect();
    const x = whole(r.left),
      y = whole(r.top);
    return { x, y, w: whole(r.right) - x, h: whole(r.bottom) - y };
  };
  const round = (el) => parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0;
  const look = (card) => {
    const art = card.querySelector(".art"),
      at = place(art);
    return {
      ...at,
      r: round(art),
      ring: +(prefs.view === "grid" && card.classList.contains("active")),
      // The pictures of a mosaic, as parts of the cover.
      tiles: art.classList.contains("mosaic")
        ? [...art.querySelectorAll("img")].map((img) => {
            const p = place(img);
            return { x: (p.x - at.x) / at.w, y: (p.y - at.y) / at.h, w: p.w / at.w, h: p.h / at.h };
          })
        : [],
      plate: { ...place(card), r: round(card), colors: { [getComputedStyle(card).backgroundColor]: 1 } },
    };
  };
  // A switch that is still running is taken over where it is.
  const before = cards.map((card) => viewSwitch?.now.get(card) || look(card));
  viewSwitch?.end();
  prefs.view = mode;
  save();
  library.classList.toggle("grid", mode === "grid");
  for (const name of ["grid", "list"]) $("#" + name).setAttribute("aria-pressed", mode === name);
  if (prefs.motion === false) return;
  const after = cards.map(look);
  const box = place(library);
  const seen = (p) => p.w && p.y + p.h > box.y && p.y < box.y + box.h;
  const shown = cards.map((card, i) => ({ card, from: before[i], to: after[i] }))
    .filter(({ from, to }) => from.w && to.w && (seen(from) || seen(to)));
  if (!shown.length) return;

  const surface = (id) => {
    const canvas = document.createElement("canvas");
    canvas.id = id;
    canvas.width = Math.round(box.w * dpr);
    canvas.height = Math.round(box.h * dpr);
    canvas.style.cssText = `left:${box.x}px;top:${box.y}px;width:${box.w}px;height:${box.h}px`;
    const ctx = canvas.getContext("2d");
    ctx.imageSmoothingQuality = "medium";
    return { canvas, ctx };
  };
  const covers = surface("viewSwitch"),
    // The backgrounds of the cards move too, but behind the names, so they are in the panel.
    plates = surface("viewPlates");
  const accent = getComputedStyle(library).getPropertyValue("--accent"),
    // Lines are as thick as whole pixels allow.
    line = Math.floor(2 * dpr) / dpr,
    gap = Math.floor(dpr) / dpr;
  for (const one of shown) {
    const art = one.card.querySelector(".art");
    one.images = [...art.querySelectorAll("img")];
    // Drawn at once when they are seen again, not a moment later.
    for (const img of one.images) img.decoding = "sync";
    one.back = one.to.tiles.length ? getComputedStyle(art).backgroundColor : null;
  }

  const mix = (a, b, k) => a + (b - a) * k;
  const between = (a, b, k) => {
    const p = {};
    for (const key of ["x", "y", "w", "h", "r"]) p[key] = mix(a[key], b[key], k);
    return p;
  };
  const shape = (ctx, { x, y, w, h, r }, out = 0) => {
    ctx.beginPath();
    ctx.roundRect(x - out, y - out, w + 2 * out, h + 2 * out, r + out);
  };
  const now = new Map();
  const paint = (k) => {
    for (const { ctx } of [covers, plates]) {
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height);
      ctx.setTransform(dpr, 0, 0, dpr, -box.x * dpr, -box.y * dpr);
    }
    for (const { card, from, to, images, back } of shown) {
      const p = between(from, to, k);
      p.ring = mix(from.ring, to.ring, k);
      p.tiles = to.tiles.map((tile, i) => between({ r: 0, ...(from.tiles[i] || tile) }, { r: 0, ...tile }, k));
      p.plate = between(from.plate, to.plate, k);
      p.plate.colors = {};
      for (const color of new Set([...Object.keys(from.plate.colors), ...Object.keys(to.plate.colors)]))
        p.plate.colors[color] = mix(from.plate.colors[color] || 0, to.plate.colors[color] || 0, k);
      now.set(card, p);

      shape(plates.ctx, p.plate);
      for (const [color, strength] of Object.entries(p.plate.colors)) {
        plates.ctx.globalAlpha = strength;
        plates.ctx.fillStyle = color;
        plates.ctx.fill();
      }

      const { ctx } = covers;
      ctx.save();
      shape(ctx, p);
      ctx.clip();
      if (!images.length) {
        const fill = ctx.createLinearGradient(p.x, p.y, p.x + p.w, p.y + p.h);
        fill.addColorStop(0, "#512d2c");
        fill.addColorStop(0.6, "#b25748");
        fill.addColorStop(1, "#f4a093");
        ctx.fillStyle = fill;
        ctx.fillRect(p.x, p.y, p.w, p.h);
        paintCover(ctx, noteIcon, p.x + p.w / 4, p.y + p.h / 4, p.w / 2, p.h / 2);
      } else if (p.tiles.length) {
        ctx.fillStyle = back;
        ctx.fillRect(p.x, p.y, p.w, p.h);
        images.forEach((img, i) => {
          const t = p.tiles[i];
          if (t) paintCover(ctx, img, p.x + t.x * p.w, p.y + t.y * p.h, t.w * p.w, t.h * p.h);
        });
      } else paintCover(ctx, images[0], p.x, p.y, p.w, p.h);
      ctx.restore();
      if (p.ring) {
        ctx.globalAlpha = p.ring;
        ctx.strokeStyle = accent;
        ctx.lineWidth = line;
        shape(ctx, p, gap + line / 2);
        ctx.stroke();
        ctx.globalAlpha = 1;
      }
    }
  };

  // Starts and stops gently.
  const timing = { duration: 340, easing: "cubic-bezier(0.45, 0.05, 0.25, 1)", fill: "both" };
  const clear = "rgba(0, 0, 0, 0)";
  const hiding = shown.map(({ card }) => card.animate([{ backgroundColor: clear }, { backgroundColor: clear }], timing));
  const names = [];
  // By color and not by opacity, which would change how the letters are drawn.
  if (mode === "list")
    for (const { card } of shown)
      for (const text of card.querySelectorAll(".cardLabel, .cardLabel small"))
        names.push(text.animate([{ color: "transparent" }, { color: "transparent", offset: 0.25 }, { color: getComputedStyle(text).color }], timing));
  library.classList.add("switching");
  paint(0);
  library.append(plates.canvas);
  document.body.append(covers.canvas);
  const clock = covers.canvas.animate(null, timing);

  const { scrollTop } = library;
  const scrolled = () => library.scrollTop !== scrollTop && run.end();
  // The real cards are seen again, exactly where the painted ones stopped.
  const reveal = () => {
    library.classList.remove("switching");
    plates.canvas.remove();
    for (const a of [...hiding, ...names]) a.cancel();
  };
  const run = {
    now,
    end() {
      if (viewSwitch !== run) return;
      viewSwitch = null;
      reveal();
      library.removeEventListener("scroll", scrolled);
      window.removeEventListener("resize", run.end);
      covers.canvas.remove();
    },
  };
  viewSwitch = run;
  library.addEventListener("scroll", scrolled);
  window.addEventListener("resize", run.end);
  let left = 3;
  const frame = () => {
    if (viewSwitch !== run) return;
    const k = clock.effect.getComputedTiming().progress ?? 1;
    if (left === 3) paint(k);
    if (k === 1) {
      if (left === 3) reveal();
      // The last picture stays a moment, until the covers under it are surely drawn.
      if (!left--) return run.end();
    }
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
for (const mode of ["list", "grid"]) $("#" + mode).onclick = () => switchView(mode);
function editList(song) {
  pending = song ? [song].flat() : [];
  $("#editTitle").textContent = song ? "Add to playlist" : "New playlist";
  $("#choices").innerHTML = song
    ? prefs.lists
        .map(
          (p, i) =>
            p.pin ? "" : `<button type="button" data-choice="${i}">${esc(p.name)}</button>`,
        )
        .join("")
    : "";
  $("#newName").value = "";
  $("#editor").showModal();
  $("#newName").focus();
}
$("#create").onclick = () => {
  const items = selectedSongs(false);
  editList(items.length ? items : undefined);
};
$("#cancel").onclick = () => $("#editor").close();
$("#editForm").onsubmit = (e) => {
  e.preventDefault();
  const name = $("#newName").value.trim();
  if (!name) return;
  const key = "list:" + crypto.randomUUID();
  markup.delete("#playlists");
  prefs.lists.push({ name, key, created: Date.now(), ids: pending.map((t) => t.id) });
  save();
  $("#editor").close();
  navigate(key);
};
document.addEventListener("click", (e) => {
  const b = e.target.closest("button, .artistLink");
  if (!b) return;
  const { page: key, choice, play, playkey, filter, sort } = b.dataset;
  if (sort) return changeSort(sort);
  if (b.dataset.order) return changeOrder(...b.dataset.order.split(":"));
  if (key) navigate(key);
  if (filter) {
    if (filter !== homeFilter) cardOrders = {};
    homeFilter = filter;
    renderLibrary(false);
    document.body.scrollTop = 0;
    return;
  }
  if (playkey) {
    if (playkey === playingFrom && position >= 0) togglePlayback();
    else playCollection(collection(playkey)?.rows || [], 0, playkey);
    return;
  }

  if (b.dataset.get != null) {
    const album = albumAt(page),
      t = visible[+b.dataset.get],
      job = albumJobs.get(page);
    if (isComing(job, t.id)) askCancel(t.title, () => (canCancel(job, t.id) ? job.items.get(t.id) : -1));
    else if (album) downloadAlbum(album, t);
    else downloadFound([t]);
    return;
  }
  if (choice != null) {
    const p = prefs.lists[choice];
    $("#editor").close();
    addSong(p, pending);
  }

  if (play != null && !visible[play].url) return tell("This song cannot be played.");
  if (play != null) {
    const chosen = chosenSongs(),
      at = chosen ? chosen.indexOf(visible[play]) : -1;
    if (isCurrent(visible[play])) togglePlayback();
    else if (at >= 0) playCollection(chosen, at, page, true);
    else playRow(Number(play));
  }
});
function addSong(list, song) {
  const ids = [song].flat().map((t) => t.id);
  list.ids.push(...ids);
  save();
  renderStill();
  tell(songCount(ids.length) + " added to " + list.name);
}

// Ctrl+C keeps the selected songs and Ctrl+V adds them to the open playlist: after the
// selected songs, or at the end. The new ones are selected then.
let copied = [];
function copySongs() {
  const rows = selectedSongs(false);
  if (!rows.length) return;
  copied = rows.map((t) => t.id);
  tell(songCount(rows.length) + " copied. Press Ctrl+V in a playlist.");
}
function pasteSongs() {
  const ids = copied.filter((id) => songs.has(id));
  if (!ids.length) return tell("Select songs and press Ctrl+C first.");
  if (page === "likes") return likeSongs(ids.map((id) => songs.get(id)));
  const list = playlistOf(page);
  if (!list) return tell("Open a playlist to paste songs.");
  const last = pageSort ? -1 : visible.findLastIndex((t) => selected.has(keyOf(t)));
  const at = last < 0 ? visible.length : last + 1;
  list.ids.splice(idPlace(list.ids, at), 0, ...ids);
  if (!pageSort) placed = visible.toSpliced(at, 0, ...ids.map(() => null));
  save();
  clearSelection();
  renderMoving();
  if (!pageSort) {
    for (const t of visible.slice(at, at + ids.length)) selected.add(keyOf(t));
    syncSelection();
  }
  tell(songCount(ids.length) + " added to " + list.name);
}
// Where a row is among the ids of its list. Songs whose file is missing are not on the
// page, so rows are counted without them.
const idPlace = (ids, row) => ids.flatMap((id, i) => (songs.has(id) ? [i] : []))[row] ?? ids.length;

// Songs dropped on Liked songs. The ones that are liked already keep their place.
function likeSongs(songs) {
  const ids = uniqueSongs(songs).map((t) => t.id).filter((id) => !prefs.likes.includes(id));
  if (!ids.length) return tell(songs.length === 1 ? "This song is already in Liked songs." : "Those songs are already in Liked songs.");
  prefs.likes = [...prefs.likes, ...ids];
  save();
  renderStill();
  if (ids.includes(queue[position]?.id)) updateNow();
  splash($('#library [data-page="likes"] svg'));
  tell(songCount(ids.length) + " added to Liked songs");
}

// "Add songs" on a playlist: songs, artists and albums are picked into a cart in the
// corner and join the playlist together. Closing the window empties the cart, so it
// asks first when something was picked.
let picker = null;
const PLUS = "M5 12h14M12 5v14",
  CHECK = "M5 12.5l4.5 4.5L19 7.5";
const lineSvg = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
const pickList = () => prefs.lists.find((p) => p.key === picker.key);
const localRows = (item) => (item?.rows || []).filter((t) => !t.remote);
function openPicker(list) {
  for (const place of Object.values(PICK_ORDERS)) delete cardOrders[place];
  picker = { key: list.key, kind: "songs", inside: null, picked: new Set() };
  $("#pickTitle").textContent = list.name;
  $("#pickText").value = "";
  openCart(false);
  drawPicker();
  drawCart();
  $("#picker").showModal();
  $("#pickText").focus();
}
const PICK_ORDERS = { songs: "pickSongs", artists: "pickArtists", albums: "pickAlbums" };
function pickItems() {
  const words = searchWords($("#pickText").value);
  const hit = (text) => words.every((w) => text.includes(w));
  const { kind, inside } = picker;
  if (inside || kind === "songs") {
    const rows = inside ? localRows(collection(inside)) : [...songs.values()];
    const found = rows.filter((t) => hit(songWords(t)));
    return inside ? found : inOrder("pickSongs", found);
  }
  const found = [...(kind === "albums" ? albums : artistIndex).values()].filter(
    (a) => localRows(a).length && hit(plainWords(a.name + " " + (a.artist || ""))),
  );
  return inOrder(PICK_ORDERS[kind], found);
}
// What the list is sorted by, shown at the end of each row unless it is already there.
const PICK_VALUES = {
  duration: clockText,
  added: (time) => new Date(time).toLocaleDateString("en-GB", { day: "numeric", month: "short", year: "numeric" }),
  year: String,
};
function pickValue(item) {
  if (picker.inside) return "";
  const { by } = orderOf(PICK_ORDERS[picker.kind]);
  const value = PICK_VALUES[by] && ORDER_VALUES[by](item);
  return value > 0 ? PICK_VALUES[by](value) : PICK_VALUES[by] ? "—" : "";
}
function pickRow(item) {
  const group = !!item.rows;
  const rows = group ? localRows(item) : [item];
  const name = group ? item.name : item.title;
  const about = group
    ? [item.artist, picker.kind === "albums" && ORDER_VALUES.year(item), songCount(rows.length)].filter(Boolean).join(" · ")
    : [item.artist, item.d.album].filter(Boolean).join(" · ") || "—";
  return `<div class="pickRow${item.key?.startsWith("artist:") ? " round" : ""}" data-item="${esc(group ? item.key : item.id)}">${cover(rows)}
 <button type="button" class="pickName" ${group ? `title="Show the songs of ${esc(name)}"` : ""}><b>${esc(name)}</b><small>${esc(about)}</small></button><small class="pickNote"></small><small class="pickValue">${pickValue(item)}</small>
 <button type="button" class="pickTake">${lineSvg(PLUS)}</button></div>`;
}
function drawPicker() {
  const { kind, inside } = picker;
  for (const b of document.querySelectorAll("#picker [data-kind]"))
    b.setAttribute("aria-pressed", String(b.dataset.kind === kind));
  $("#pickText").placeholder = inside ? "Search these songs" : "Search " + kind;
  $("#pickInside").hidden = !inside;
  // The songs of an opened artist or album keep their own order.
  $("#pickSort").hidden = !!inside;
  const sorting = $("#pickSort :focus")?.dataset.order;
  $("#pickSort").innerHTML = inside ? "" : orderBar(PICK_ORDERS[kind]);
  if (sorting) $(`#pickSort [data-order="${sorting}"]`)?.focus({ preventScroll: true });
  $("#pickInside b").textContent = inside ? collection(inside)?.name || "" : "";
  picker.items = pickItems();
  picker.shown = 0;
  $("#pickRows").innerHTML = picker.items.length
    ? ""
    : `<p class="pickEmpty">${songs.size ? "Nothing found." : "Your library is empty."}</p>`;
  $("#pickRows").scrollTop = 0;
  morePicks();
}
// Long lists are drawn in parts while scrolling.
function morePicks() {
  const next = picker.items.slice(picker.shown, picker.shown + 100);
  if (!next.length) return;
  picker.shown += next.length;
  $("#pickRows").insertAdjacentHTML("beforeend", next.map(pickRow).join(""));
  markPicks();
}
$("#pickRows").addEventListener("scroll", (e) => {
  const el = e.currentTarget;
  if (el.scrollTop + el.clientHeight > el.scrollHeight - 600) morePicks();
});
const pickIds = (key) => (songs.has(key) ? [key] : localRows(collection(key)).map((t) => t.id));
// The songs of an item that are not in the playlist yet, or all of them to add again.
function openPicks(key, inside) {
  const ids = pickIds(key),
    fresh = ids.filter((id) => !inside.has(id));
  return fresh.length ? fresh : ids;
}
function markPicks() {
  const inside = new Set(pickList().ids);
  for (const row of $("#pickRows").querySelectorAll(".pickRow")) {
    const open = openPicks(row.dataset.item, inside);
    const again = open.length > 0 && inside.has(open[0]);
    const taken = open.filter((id) => picker.picked.has(id)).length;
    const all = open.length > 0 && taken === open.length;
    row.classList.toggle("picked", all);
    row.classList.toggle("inList", again && !taken);
    row.querySelector(".pickNote").textContent = again && !taken
      ? "In playlist"
      : taken && !all
        ? `${taken} of ${open.length}`
        : "";
    const button = row.querySelector(".pickTake");
    button.disabled = !open.length;
    button.title = all ? "Take out" : again ? "Pick again" : open.length > 1 ? "Pick all songs" : "Pick";
    button.querySelector("path").setAttribute("d", all ? CHECK : PLUS);
  }
}
function takePicks(key, art) {
  const inside = new Set(pickList().ids);
  const open = openPicks(key, inside);
  if (!open.length) return;
  const { picked } = picker;
  const remove = open.every((id) => picked.has(id));
  for (const id of open) remove ? picked.delete(id) : picked.add(id);
  markPicks();
  drawCart();
  if (!remove) flyToCart(art);
}
// The cover of what was picked flies into the cart.
function flyToCart(art) {
  if (prefs.motion === false) return;
  const home = $("#picker").getBoundingClientRect(),
    from = art.getBoundingClientRect(),
    to = $("#cartArt").getBoundingClientRect();
  const copy = art.cloneNode(true);
  copy.classList.add("flying");
  copy.style.left = from.left - home.left - 1 + "px";
  copy.style.top = from.top - home.top - 1 + "px";
  $("#picker").append(copy);
  const x = to.left - from.left,
    y = to.top - from.top;
  copy.animate(
    [
      { transform: "none", opacity: 1 },
      { transform: `translate(${x * 0.55}px, ${y * 0.35 - 24}px) scale(1.06)`, opacity: 1, offset: 0.45 },
      { transform: `translate(${x}px, ${y}px) scale(0.8)`, opacity: 0.3 },
    ],
    { duration: 520, easing: "ease-in-out" },
  ).onfinish = () => copy.remove();
  $("#cart .cartBar").animate([{ scale: 1 }, { scale: 1.035 }, { scale: 1 }], {
    duration: 420,
    delay: 360,
    easing: "ease-in-out",
  });
}
function openCart(open) {
  $("#cart").classList.toggle("open", open);
  $("#cartOpen").setAttribute("aria-expanded", String(open));
  $("#cartOpen").title = open ? "Hide the picked songs" : "Show the picked songs";
}
function drawCart() {
  const rows = tracks([...picker.picked]);
  $("#cart").classList.toggle("empty", !rows.length);
  // An emptied cart keeps its last look while it slides away.
  if (!rows.length) return openCart(false);
  const minutes = Math.max(1, Math.round(rows.reduce((sum, t) => sum + (t.d.sure || 0), 0) / 60));
  $("#cartArt").innerHTML = rows.slice(-3).map((t) => cover([t])).join("");
  $("#cartOpen b").textContent = songCount(rows.length);
  $("#cartOpen small").textContent = minutes < 60 ? minutes + " min" : `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
  $("#cartAdd").textContent = "Add " + songCount(rows.length);
  $("#cartSongs > div").innerHTML = rows
    .toReversed()
    .map(
      (t) => `<div class="cartSong" data-item="${esc(t.id)}">${cover([t])}<span><b>${esc(t.title)}</b><small>${esc(t.artist || "—")}</small></span><button type="button" title="Take out">${lineSvg("M6 6l12 12M6 18 18 6")}</button></div>`,
    )
    .join("");
}
$("#picker").addEventListener("click", (e) => {
  const kind = e.target.closest("[data-kind]")?.dataset.kind;
  if (kind) {
    if (picker.kind === kind && !picker.inside) return;
    Object.assign(picker, { kind, inside: null });
    $("#pickText").value = "";
    return drawPicker();
  }
  const out = e.target.closest(".cartSong button");
  if (out) {
    picker.picked.delete(out.parentElement.dataset.item);
    markPicks();
    return drawCart();
  }
  const row = e.target.closest(".pickRow");
  if (!row) return;
  const { item } = row.dataset;
  // A row of an artist or album opens it. Its button picks all of its songs.
  if (songs.has(item) || e.target.closest(".pickTake")) return takePicks(item, row.querySelector(".art"));
  picker.back = { text: $("#pickText").value, top: $("#pickRows").scrollTop, shown: picker.shown };
  picker.inside = item;
  $("#pickText").value = "";
  drawPicker();
});
$("#pickBack").onclick = () => {
  const { text, top, shown } = picker.back;
  picker.inside = null;
  $("#pickText").value = text;
  drawPicker();
  while (picker.shown < shown && picker.shown < picker.items.length) morePicks();
  $("#pickRows").scrollTop = top;
};
$("#pickText").oninput = () => drawPicker();
async function closePicker() {
  const { size } = picker.picked;
  if (
    !size ||
    (await askFirst(
      "Are you sure you want to close?",
      `The ${size === 1 ? "song" : size + " songs"} you picked will not be added to “${pickList().name}”.`,
      "Close",
    ))
  )
    $("#picker").close();
}
$("#pickClose").onclick = closePicker;
// A press and release outside a window closes it like its Cancel button. Selecting text
// inside and letting go outside does not.
const closers = { picker: closePicker, listEditor: () => closeDetails(), setup: () => {} };
for (const dialog of document.querySelectorAll("dialog")) {
  const outside = (e) => {
    const { left, right, top, bottom } = dialog.getBoundingClientRect();
    return e.target === dialog && (e.clientX < left || e.clientX > right || e.clientY < top || e.clientY > bottom);
  };
  let pressedOutside = false;
  dialog.addEventListener("pointerdown", (e) => (pressedOutside = !e.button && outside(e)));
  dialog.addEventListener("click", (e) => {
    if (pressedOutside && outside(e)) (closers[dialog.id] || (() => dialog.close("")))();
    pressedOutside = false;
  });
}
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || !$("#picker").open || $("#confirm").open) return;
  e.preventDefault();
  if (!e.repeat) closePicker();
});
$("#picker").addEventListener("cancel", (e) => {
  e.preventDefault();
  if (!$("#confirm").open) closePicker();
});
$("#cartOpen").onclick = () => openCart(!$("#cart").classList.contains("open"));
$("#cartAdd").onclick = () => {
  const list = pickList(),
    rows = tracks([...picker.picked]);
  if (!rows.length) return;
  $("#picker").close();
  addSong(list, rows);
};

// Recreates downloaded playlists with their name, description and order. Songs
// that failed keep their place in `order` and join when a later download succeeds.
// Also called while a download runs, so its finished songs are there right away.
const builtLists = new Set();
let saving = Promise.resolve();
const savePlaylists = (job, ended) => (saving = saving.then(() => updatePlaylists(job, ended)).catch((e) => tell(e.message)));
async function updatePlaylists({ no, listeler = [], ogeler }, ended) {
  const before = JSON.stringify(prefs.lists);
  const done = new Map(ogeler.map((o) => [o.satir, o.medya]));
  const created = [],
    pinned = [];
  for (const [n, { ad, album, aciklama, kaynak, kapak, uyeler }] of listeler.entries()) {
    if (builtLists.has(no + ":" + n)) continue;
    if (album) {
      // The album most of its songs are in, which is only sure at the end.
      if (!ended) continue;
      const keys = uyeler
        .map((i) => songs.get(ogeler[i].medya))
        .filter((t) => t?.d.album)
        .map((t) => albumKey(t.d));
      const times = (key) => keys.filter((k) => k === key).length;
      const found = albums.get(keys.reduce((best, key) => (times(key) > times(best) ? key : best), keys[0]));
      if (!found) continue;
      builtLists.add(no + ":" + n);
      if (pinOf(found.key)) continue;
      addPin(found);
      pinned.push(found.name);
      continue;
    }
    let list = prefs.lists.find((p) => p.source === kaynak);
    if (!list) {
      if (!uyeler.some((i) => ogeler[i].medya)) continue;
      list = { key: "list:" + crypto.randomUUID(), source: kaynak, created: Date.now(), ids: [] };
      prefs.lists.push(list);
      created.push(ad || "Playlist");
    }
    builtLists.add(no + ":" + n);
    // Details the user changed by hand are never replaced.
    if (!list.edited) {
      list.name = ad || list.name || "Playlist";
      list.about = plainText(aciklama);
      if (kapak)
        list.cover =
          (await api("/api/cover", { url: kapak }).catch(() => null))?.id ||
          list.cover;
    }
    list.order = uyeler.map((i) => [ogeler[i].satir, null]);
  }
  for (const list of prefs.lists) {
    if (!list.order) continue;
    let at = -1;
    for (const entry of list.order) {
      const fresh = !entry[1] && done.get(entry[0]);
      if (fresh) entry[1] = fresh;
      const place = list.ids.indexOf(entry[1]);
      if (place >= 0) at = place;
      else if (fresh) list.ids.splice(++at, 0, fresh);
    }
    if (list.order.every(([, id]) => id)) delete list.order;
  }
  if (JSON.stringify(prefs.lists) === before) return;
  save(false);
  renderMoving();
  if (created.length)
    tell(
      created.length === 1
        ? `Playlist created: ${created[0]}`
        : `${created.length} playlists created`,
    );
  else if (pinned.length)
    tell(pinned.length === 1 ? `Pinned to playlists: ${pinned[0]}` : `${pinned.length} albums pinned to playlists`);
}

$("#listEditor [data-close]").onclick = () => $("#listEditor").close();
// Crops the picture to a square and makes it small enough to load quickly.
async function squarePicture(file) {
  const image = await createImageBitmap(file);
  const side = Math.min(image.width, image.height);
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = Math.min(side, 800);
  canvas
    .getContext("2d")
    .drawImage(
      image,
      (image.width - side) / 2,
      (image.height - side) / 2,
      side,
      side,
      0,
      0,
      canvas.width,
      canvas.height,
    );
  return canvas.toDataURL("image/jpeg", 0.92).split(",")[1];
}
let closeDetails = () => $("#listEditor").close();
function editDetails(list) {
  const dialog = $("#listEditor");
  const form = dialog.querySelector("form");
  const { name, about } = form.elements;
  let picture = list.cover || null;
  const show = () => {
    $("#pickCover").innerHTML = cover(tracks(list.ids), true, picture, list.key, 480);
    $("#dropCover").hidden = !picture;
  };
  name.value = list.name;
  about.value = list.about || "";
  show();
  $("#pickCover").onclick = $("#pickCoverText").onclick = () =>
    $("#coverFile").click();
  $("#dropCover").onclick = () => {
    picture = null;
    show();
  };
  $("#coverFile").onchange = async (e) => {
    const file = e.target.files[0];
    e.target.value = "";
    if (!file) return;
    try {
      picture = (await api("/api/cover", { data: await squarePicture(file) })).id;
      show();
    } catch {
      tell("This picture could not be used. Try a JPG or PNG.");
    }
  };
  form.onsubmit = (e) => {
    e.preventDefault();
    if (!name.value.trim()) return name.focus();
    list.name = name.value.trim();
    list.about = about.value.trim();
    if (picture) list.cover = picture;
    else delete list.cover;
    list.edited = true;
    save();
    dialog.close();
    renderLibrary();
  };
  // Changes are not thrown away by a click beside the window.
  const before = [name.value, about.value, picture].join("\n");
  closeDetails = async () => {
    if (
      [name.value, about.value, picture].join("\n") === before ||
      (await askFirst("Close without saving?", `Your changes to “${list.name}” will be lost.`, "Close"))
    )
      dialog.close();
  };
  dialog.showModal();
  name.focus();
}

// The song or playlist itself is lifted and follows the pointer, and the others
// slide aside to show where it will land. Only positions change until it is dropped.
let pressed;
let dragging;
// The board also knows the places in `group`: every item that moves together.
function orderBoard(drag) {
  const board = makeBoard(drag);
  if (!board) return;
  board.group = drag.list
    ? new Set([board.from])
    : new Set(visible.flatMap((t, i) => (drag.ids.has(keyOf(t)) ? [i] : [])));
  board.count = drag.list ? prefs.lists.length : visible.length;
  return board;
}
// Where an element is in its list, with parts of a pixel. The offsets are whole pixels,
// so an item would land slightly beside its place. They are right for a moving element.
function exactPlace(el, host) {
  const a = el.getBoundingClientRect(),
    b = host.getBoundingClientRect();
  const near = (exact, whole) => (Math.abs(exact - whole) <= 1 ? exact : whole);
  return [
    near(a.left - b.left, el.offsetLeft - host.offsetLeft),
    near(a.top - b.top, el.offsetTop - host.offsetTop),
  ];
}
function makeBoard({ song, list }) {
  if (list) {
    const host = $("#playlists");
    const boxes = [...host.children].map((el) => [
      ...exactPlace(el, host),
      el.offsetWidth,
      el.offsetHeight,
    ]);
    const from = prefs.lists.indexOf(list);
    return {
      host,
      from,
      index: (el) => +el.dataset.lists,
      place: (i) => boxes[i],
      at(x, y) {
        const far = ([left, top, w, h]) =>
          Math.hypot(x - left - w / 2, y - top - h / 2);
        return boxes.reduce((best, box, i) => (far(box) < far(boxes[best]) ? i : best), 0);
      },
    };
  }
  const host = $("#trackRows");
  if (host.children.length < 2) return;
  const step = trackWindow
    ? rowStep(host)
    : exactPlace(host.children[1], host.children[0])[1];
  const from = visible.indexOf(song);
  return {
    host,
    from,
    index: (el) => +el.dataset.row,
    place: (i) => [0, i * step],
    at: (x, y) => Math.max(0, Math.min(visible.length - 1, Math.floor(y / step))),
  };
}
// The places for a song that is not in this list yet. The songs after it make room.
function insertBoard() {
  const host = $("#trackRows");
  const step =
    host.children.length > 1 && !trackWindow ? exactPlace(host.children[1], host.children[0])[1] : trackWindow ? rowStep(host) : 58;
  return {
    host, step,
    insert: true,
    count: visible.length,
    group: new Set(),
    index: (el) => +el.dataset.row,
    place: (i) => [0, i * step],
    at: (x, y) => Math.max(0, Math.min(visible.length, Math.floor(y / step))),
  };
}
function shiftItems() {
  if (!dragging || dragging.given) return;
  const { board, ids } = dragging;
  if (!board && dragging.playing) return;
  if (!board) {
    for (const row of $("#trackRows")?.children || [])
      row.classList.toggle("dragged", ids.has(row.dataset.id));
    return;
  }
  for (const el of board.host.children) {
    const i = board.index(el);
    const slot = board.slots ? board.slots[i] : i;
    const [x, y] = board.place(i),
      [toX, toY] = board.place(slot);
    el.style.transform = slot === i ? "" : `translate(${toX - x}px, ${toY - y}px)`;
    // Long lists rebuild rows while scrolling, so the gap is marked again here.
    el.classList.toggle("dragged", board.group.has(i));
  }
}
// Moves the group so that the item under the pointer lands on `slot`. Without a
// slot everything returns to its place.
function moveTo(slot) {
  const board = dragging?.board;
  if (!board || board.to === slot) return;
  board.to = slot;
  board.order = board.slots = null;
  if (board.insert) {
    // The gap is marked like the one of a moved song, and the row shows its number.
    board.host.classList.toggle("inserting", slot !== null);
    board.host.style.setProperty("--gap", (slot || 0) * board.step + "px");
    dragging.item.querySelector(".trackNumber")?.replaceChildren(String((slot || 0) + 1));
  }
  if (slot !== null && board.insert) board.slots = Array.from({ length: board.count }, (_, i) => (i < slot ? i : i + 1));
  else if (slot !== null) {
    const all = Array.from({ length: board.count }, (_, i) => i);
    const group = all.filter((i) => board.group.has(i));
    const rest = all.filter((i) => !board.group.has(i));
    const head = Math.max(0, Math.min(rest.length, slot - group.indexOf(board.from)));
    board.order = [...rest.slice(0, head), ...group, ...rest.slice(head)];
    board.slots = [];
    board.order.forEach((i, at) => (board.slots[i] = at));
  }
  shiftItems();
}
function hoverList(el) {
  for (const old of document.querySelectorAll(".dropTarget"))
    if (old !== el) old.classList.remove("dropTarget");
  el?.classList.add("dropTarget");
}
// Songs are ordered in playlists and liked songs. From every other list they can only
// be dragged to a playlist.
const orderable = () =>
  page === "likes" || !!playlistOf(page);
function liftItem({ source, x, y }) {
  // The playing song can be dragged out of the player to a playlist or Liked songs.
  const playing = source.id === "now";
  const song = playing ? songs.get(queue[position]?.id) : visible[source.dataset.song];
  const list = prefs.lists[source.dataset.lists];
  if (!song && !list) return;
  letGo(true);
  let box = source.getBoundingClientRect();
  const rows = $("#trackRows");
  // Over a list that takes it, the playing song is a whole row like its other songs.
  const wide = playing && orderable() && !pageSort && rows;
  let grab = [x - box.left, y - box.top];
  if (wide) {
    source = drawRow(0, song);
    for (const name of ["data-song", "data-row", "data-tracks"]) source.removeAttribute(name);
    source.classList.remove("selected");
    box = { left: box.left, top: box.top, width: rows.clientWidth, height: rows.querySelector(".song")?.offsetHeight || 56 };
    grab = [72, box.height / 2];
  } else if (playing) {
    box = { left: box.left, top: box.top, width: 240, height: 56 };
    source = document.createElement("div");
    source.className = "song line";
    source.innerHTML = `${cover([song])}<div class="trackText"><span class="title">${esc(song.title)}</span><small>${esc(song.artist)}</small></div>`;
  }
  const lift = document.createElement("div");
  lift.id = "lift";
  const item = source.cloneNode(true);
  item.removeAttribute("style");
  item.style.width = box.width + "px";
  item.style.height = box.height + "px";
  // Every selected song moves along: a stack under the first one, with their number.
  const group = !song ? [] : selected.has(keyOf(song)) && !playing ? selectedSongs(false) : [song];
  const under = Array.from({ length: Math.min(2, group.length - 1) }, () => {
    const layer = document.createElement("div");
    layer.className = "under";
    layer.style.height = box.height + "px";
    return layer;
  });
  if (group.length > 1) {
    const badge = document.createElement("b");
    badge.className = "liftCount";
    badge.textContent = group.length;
    item.append(badge);
  }
  lift.append(...under.reverse(), item);
  dragging = {
    group, under, ids: new Set(group.map(keyOf)),
    song, list, source, lift, item, x, y, playing,
    grab,
    size: [box.width, box.height],
  };
  // Placed under the pointer before it is shown, so it does not fly in from the side.
  holdItem(playing);
  lift.style.transform = `translate(${x}px, ${y}px)`;
  // Inside the same area, so the lifted item keeps its exact look.
  (playing && !wide ? $("#toast").parentElement : song ? $("#detail") : $("#library")).append(lift);
  if (playing) {
    // Between the songs of the open list. A liked song is only moved, since a song is
    // liked once.
    const own = page === "likes" && visible.find((t) => t.id === song.id);
    if (wide) dragging.board = own ? orderBoard({ song: own, ids: dragging.ids }) : insertBoard();
  } else if (list || (orderable() && !pageSort)) dragging.board = orderBoard(dragging);
  if (group.length > 1) gatherRows(box);
  source.classList.add("dragged");
  shiftItems();
  document.body.classList.add("ordering");
  if (song) document.body.classList.add("dragSong");
  // The first frame is drawn in place, then the item rises.
  item.getBoundingClientRect();
  item.classList.add("moving", "up");
  for (const layer of under) layer.classList.add("moving", "spread");
  followPointer();
  requestAnimationFrame(scrollWhileDragging);
}
// The other selected rows on the screen fly into the stack.
function gatherRows(to) {
  if (prefs.motion === false) return;
  const rows = [...$("#trackRows").children].filter(
    (row) => dragging.ids.has(row.dataset.id) && row !== dragging.source,
  );
  for (const row of rows) {
    const box = row.getBoundingClientRect();
    if (box.bottom < 0 || box.top > innerHeight) continue;
    const copy = lookOf(row, box);
    $("#detail").append(copy);
    copy
      .animate(
        [
          { transform: "none", opacity: 1 },
          { transform: `translate(${to.left - box.left}px, ${to.top - box.top}px) scale(0.97)`, opacity: 0 },
        ],
        { duration: 280, easing: EASING, fill: "forwards" },
      )
      .finished.catch(() => {})
      .then(() => copy.remove());
  }
}
// Over the sidebar a song row shrinks, so the playlists stay visible under it.
function holdItem(small = false) {
  const { item, grab, size, under } = dragging;
  const width = small ? Math.min(240, size[0]) : size[0];
  item.classList.toggle("small", small);
  item.style.width = width + "px";
  dragging.offset = [Math.min(grab[0], small ? 24 : width), grab[1]];
  item.style.translate = dragging.offset.map((n) => -n + "px").join(" ");
  for (const layer of under) {
    layer.style.setProperty("--width", item.style.width);
    layer.style.translate = item.style.translate;
  }
}
function followPointer() {
  const { song, board, lift, x, y, grab, size } = dragging;
  lift.style.transform = `translate(${x}px, ${y}px)`;
  const under = document.elementFromPoint(x, y);
  const card = song && under?.closest('[data-lists]:not([data-pin]), #library [data-page="likes"]');
  hoverList(card);
  dragging.card = card;
  const host = board?.host || (song ? $("#trackRows") : null);
  const box = host?.getBoundingClientRect();
  const over =
    !card &&
    (host?.closest("#library, #detail").contains(under) || (board?.insert && under === document.body)) &&
    y > box.top - 24 && y < box.bottom + 24 + (board?.step || 0);
  if (song) holdItem(dragging.playing ? !(over && board) : !!card || !!under?.closest("#library"));
  dragging.over = !!(over && board);
  // The song stays in this list when it is only added to another one.
  document.body.classList.toggle("copying", !!song && (!!card || !board || (!!dragging.playing && !over)));
  dragging.blocked = !!(over && !board && orderable() && !dragging.playing);
  if (over && board)
    moveTo(board.at(x - grab[0] + size[0] / 2 - box.left, y - grab[1] + size[1] / 2 - box.top));
  else if (board) moveTo(null);
}
function scrollWhileDragging() {
  if (!dragging || dragging.landing) return;
  requestAnimationFrame(scrollWhileDragging);
  const { x, y, list } = dragging;
  const side = $("#library");
  const inside = document.elementFromPoint(x, y)?.closest("#library");
  const el = inside ? side : document.body;
  const box = el.getBoundingClientRect();
  // Only the list under the pointer scrolls, not one beside the player or the top bar.
  if ((list && !inside) || y < box.top || y > box.bottom) return;
  const edge = 56;
  const speed = y < box.top + edge ? y - box.top - edge : y > box.bottom - edge ? y - box.bottom + edge : 0;
  if (!speed) return;
  const before = el.scrollTop;
  el.scrollTop += Math.max(-edge, Math.min(edge, speed)) / 4;
  if (el.scrollTop === before) return;
  if (el === document.body) updateTrackWindow();
  followPointer();
}
// The lifted item lies above the page, so it has to move along when the page scrolls
// under it. It keeps its distance to `el`, which was at `at`.
function stickTo(drag, el, at = el.getBoundingClientRect()) {
  const token = (drag.stuck = {});
  const { x = 0, y = 0 } = drag.shift || {};
  const step = () => {
    if (drag.stuck !== token || !drag.lift.isConnected || !el.isConnected) return;
    const box = el.getBoundingClientRect();
    drag.shift = { x: x + box.left - at.left, y: y + box.top - at.top };
    drag.lift.style.translate = `${drag.shift.x}px ${drag.shift.y}px`;
    requestAnimationFrame(step);
  };
  step();
}
// Glides the lifted item to a box on the screen.
function landOn(box) {
  const { lift, offset } = dragging;
  if (prefs.motion === false || !box) return Promise.resolve();
  return lift.animate(
    [
      { transform: lift.style.transform, opacity: 1 },
      {
        transform: `translate(${box.left + offset[0]}px, ${box.top + offset[1]}px)`,
        opacity: 1,
      },
    ],
    // The same time and curve as .landing in the style sheet. The end is very slow, so
    // it cannot be seen when the item stops.
    { duration: 380, easing: "cubic-bezier(0.22, 0.8, 0.2, 1)", fill: "forwards" },
  ).finished.catch(() => {});
}
// Shrinks the lifted songs into a playlist, Liked songs or back into the player, which gives a little as they
// go in.
function dropInto(card) {
  const { lift, item, offset, size, x, y } = dragging;
  if (prefs.motion === false) return Promise.resolve();
  const box = (card.querySelector(".art, svg") || card).getBoundingClientRect();
  const width = parseFloat(item.style.width);
  const small = Math.min(0.3, (box.width * 0.6) / width);
  // The middle of the item ends on the middle of the picture.
  const left = box.left + box.width / 2 - small * (width / 2 - offset[0]);
  const top = box.top + box.height / 2 - small * (size[1] / 2 - offset[1]);
  lift.style.transformOrigin = "0 0";
  card.animate([{ scale: 1 }, { scale: 1.06, offset: 0.4 }, { scale: 1 }], { duration: 380, delay: 270, easing: "ease-in-out" });
  return lift.animate(
    [
      { transform: `translate(${x}px, ${y}px) scale(1)`, opacity: 1 },
      { opacity: 1, offset: 0.6 },
      { transform: `translate(${left}px, ${top}px) scale(${small})`, opacity: 0 },
    ],
    { duration: 380, easing: "cubic-bezier(0.45, 0, 0.25, 1)", fill: "forwards" },
  ).finished.catch(() => {});
}
// The real row or card takes over from the lifted item, which looks the same by now.
// Its own background, and the other songs that were dragged along, come in softly.
function settle(drag, box) {
  const { lift, song, list, board, source } = drag;
  if (prefs.motion === false || !box) return lift.remove();
  if (!lift.isConnected) (song ? $("#detail") : $("#library")).append(lift);
  for (const motion of lift.getAnimations?.() || []) motion.cancel();
  // The rows the songs are in now.
  const now = (i) => String(board.slots ? board.slots[i] : i);
  const at = !board ? source.dataset.row : board.insert ? String(board.to) : now(board.from);
  const spots = new Set(board && !board.insert ? [...board.group].map(now) : [at]);
  const place = list
    ? $("#playlists").children[prefs.lists.indexOf(list)]
    : [...($("#trackRows")?.children || [])].find((row) => row.dataset.row === at);
  // Without its row on the screen there is nothing to take over from it.
  if (!place) return lift.remove();
  drag.shift = null;
  stickTo(drag, place, box);
  lift.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 140, easing: "ease-in-out", fill: "forwards" }).onfinish = () =>
    lift.remove();
  const from = { backgroundColor: "#ffffff0d", boxShadow: "inset 0 0 0 1px #0000" };
  const timing = { duration: 320, easing: "ease-in-out" };
  if (list) return place.animate([{ ...from, offset: 0 }], timing);
  for (const row of $("#trackRows")?.children || [])
    if (spots.has(row.dataset.row))
      row.animate([{ ...from, ...(row.dataset.row === at ? {} : { opacity: 0 }), offset: 0 }], timing);
}
function endDrag(keepLift = false) {
  if (!dragging) return;
  const { lift, source, board } = dragging;
  dragging = null;
  hoverList(null);
  if (!keepLift) lift.remove();
  document.body.classList.remove("ordering", "dragSong", "copying");
  source.classList.remove("dragged");
  for (const el of document.querySelectorAll(".dragged")) el.classList.remove("dragged");
  board?.host.classList.remove("inserting");
  for (const el of board?.host.children || []) el.style.transform = "";
}
async function dropItem(cancelled = false) {
  const drag = dragging;
  if (!drag || drag.landing) return;
  drag.landing = true;
  const { song, list, board, over, blocked, item } = drag;
  const card = !cancelled && drag.card;
  item.classList.remove("up");
  for (const layer of drag.under) layer.classList.remove("spread");
  if (card) {
    const dest = prefs.lists[card.dataset.lists];
    drag.lift.classList.add("given");
    // Its own row is complete again while the song goes in.
    drag.given = true;
    for (const el of document.querySelectorAll(".dragged")) el.classList.remove("dragged");
    await dropInto(card);
    if (dragging !== drag) return;
    endDrag();
    if (dest) return addSong(dest, drag.group);
    return likeSongs(drag.group);
  }
  // Let go somewhere else: it goes back into the player.
  if (drag.playing && !(board && over && !cancelled)) {
    await dropInto($("#nowSide"));
    if (dragging === drag) endDrag();
    return;
  }
  const moved = !cancelled && over && (board.insert || board.order?.some((i, at) => i !== at));
  if (board && !moved) moveTo(null);
  if (drag.song) holdItem();
  let box = drag.source.isConnected && drag.source.getBoundingClientRect();
  if (board) {
    const host = board.host.getBoundingClientRect();
    const [left, top] = board.place(board.insert ? board.to : board.slots ? board.slots[board.from] : board.from);
    box = { left: host.left + left, top: host.top + top };
  }
  // Rows are drawn on whole screen pixels, so the item stops on one too.
  const whole = (n) => Math.round(n * devicePixelRatio) / devicePixelRatio;
  if (box) box = { left: whole(box.left), top: whole(box.top) };
  drag.lift.classList.add("landed");
  for (const el of drag.lift.children) el.classList.add("landing");
  if (board || drag.source.isConnected) stickTo(drag, board?.host || drag.source);
  await landOn(box);
  // The page was rebuilt while the item was landing.
  if (dragging !== drag) return;
  if (box) drag.lift.style.transform = `translate(${box.left + drag.offset[0]}px, ${box.top + drag.offset[1]}px)`;
  endDrag(true);
  if (blocked && !cancelled) tell("Turn sorting off to change the order.");
  if (!moved) return settle(drag, box);
  if (list) prefs.lists = board.order.map((i) => prefs.lists[i]);
  else if (board.insert) {
    const owner = page === "likes" ? null : playlistOf(page);
    const ids = [...(owner?.ids || prefs.likes)];
    ids.splice(idPlace(ids, board.to), 0, song.id);
    placed = visible.toSpliced(board.to, 0, null);
    if (owner) owner.ids = ids;
    else prefs.likes = ids;
    tell("1 song added to " + (owner?.name || "Liked songs"));
  } else {
    // Songs whose file is missing are not on the page and keep their place.
    placed = board.order.map((i) => visible[i]);
    const moving = placed.map((t) => t.id);
    const shown = new Set(moving);
    const owner = page === "likes" ? null : playlistOf(page);
    const ids = (owner?.ids || prefs.likes).map((id) => (shown.has(id) ? moving.shift() : id));
    if (owner) owner.ids = ids;
    else prefs.likes = ids;
  }
  save();
  renderStill();
  if (board.insert && page === "likes") updateNow();
  settle(drag, box);
}
document.addEventListener("pointerdown", (e) => {
  pressed = null;
  if (e.button || dragging || e.pointerType === "touch") return;
  if (startBand(e)) return;
  const source = e.target.closest("[data-song],[data-lists],#now");
  if (source) pressed = { source, x: e.clientX, y: e.clientY };
});
document.addEventListener("pointermove", (e) => {
  if (pressed && !(e.buttons & 1)) pressed = null;
  if (pressed && Math.hypot(e.clientX - pressed.x, e.clientY - pressed.y) > 5) {
    if (pressed.source.isConnected) liftItem(pressed);
    pressed = null;
  }
  if (!dragging || dragging.landing) return;
  if (!(e.buttons & 1)) return dropItem(true);
  dragging.x = e.clientX;
  dragging.y = e.clientY;
  followPointer();
});
document.addEventListener("pointerup", (e) => {
  pressed = null;
  if (!dragging || dragging.landing) return;
  // Where it was really let go, also after a quick movement.
  dragging.x = e.clientX;
  dragging.y = e.clientY;
  followPointer();
  skipClick();
  dropItem();
});
// Letting go of a dragged item is not a click on it.
function skipClick() {
  const stop = (e) => {
    e.preventDefault();
    e.stopPropagation();
  };
  window.addEventListener("click", stop, true);
  setTimeout(() => window.removeEventListener("click", stop, true), 40);
}

// Holding Ctrl or Shift and dragging draws a rectangle that adds the songs it touches
// to the selection. Its start belongs to the list, so it stays there while scrolling.
let band = null;
function startBand(e) {
  if (!e.ctrlKey && !e.metaKey && !e.shiftKey) return false;
  const host = $("#trackRows"),
    body = document.body;
  if (!host?.children.length || e.target.closest("input, textarea")) return false;
  // Beside or below the songs counts too, but not the scrollbar.
  const empty = e.target === body && e.clientX < body.getBoundingClientRect().left + body.clientWidth;
  if (!empty && !e.target.closest("#detail")) return false;
  const box = host.getBoundingClientRect();
  band = {
    from: [e.clientX - box.left, e.clientY - box.top],
    x: e.clientX, y: e.clientY,
    page, before: new Set(selected), touched: "",
  };
  return true;
}
function drawBand() {
  const host = $("#trackRows");
  if (!host || page !== band.page) return endBand();
  const { from, x, y, before } = band;
  const box = host.getBoundingClientRect(),
    area = document.body.getBoundingClientRect();
  const x0 = box.left + from[0],
    y0 = box.top + from[1];
  const left = Math.max(area.left, Math.min(x0, x)),
    right = Math.min(area.right, Math.max(x0, x)),
    top = Math.min(y0, y),
    bottom = Math.max(y0, y);
  // Only the part on the page is drawn, the rest is scrolled away.
  const shownTop = Math.max(area.top, Math.min(area.bottom, top)),
    shownBottom = Math.max(area.top, Math.min(area.bottom, bottom));
  Object.assign(band.box.style, {
    left: left + "px",
    top: shownTop + "px",
    width: Math.max(0, right - left) + "px",
    height: shownBottom - shownTop + "px",
  });
  const touched = [];
  if (right > box.left && left < box.right) {
    if (trackWindow) {
      const step = rowStep(host);
      const last = Math.min(visible.length - 1, Math.floor((bottom - box.top) / step));
      for (let i = Math.max(0, Math.floor((top - box.top) / step)); i <= last; i++) touched.push(i);
    } else
      for (const row of host.children) {
        const { top: t, bottom: b } = row.getBoundingClientRect();
        if (b > top && t < bottom && row.dataset.row) touched.push(+row.dataset.row);
      }
  }
  const state = touched[0] + ":" + touched.length;
  if (state === band.touched) return;
  band.touched = state;
  selected.clear();
  for (const id of before) selected.add(id);
  for (const i of touched) addSelected(visible[i]);
  // A later Shift+click continues from the song where the rectangle began.
  if (touched.length) anchor = keyOf(visible[y < y0 ? touched.at(-1) : touched[0]]);
  syncSelection();
}
function scrollBand() {
  if (!band?.box) return;
  requestAnimationFrame(scrollBand);
  const { top, bottom } = document.body.getBoundingClientRect(),
    edge = 40;
  const speed = band.y < top + edge ? band.y - top - edge : band.y > bottom - edge ? band.y - bottom + edge : 0;
  if (!speed) return;
  const before = document.body.scrollTop;
  document.body.scrollTop += Math.max(-edge, Math.min(edge, speed)) / 3;
  if (document.body.scrollTop === before) return;
  updateTrackWindow();
  drawBand();
}
function endBand(undo) {
  if (!band) return;
  const { box, before } = band;
  band = null;
  if (!box) return;
  box.remove();
  if (!undo) return;
  selected.clear();
  for (const id of before) selected.add(id);
  syncSelection();
}
document.addEventListener("pointermove", (e) => {
  if (!band) return;
  if (!(e.buttons & 1)) return endBand();
  const moved = Math.hypot(e.clientX - band.x, e.clientY - band.y);
  if (!band.box) {
    if (moved <= 5) return;
    band.box = document.createElement("div");
    band.box.id = "band";
    document.body.append(band.box);
    requestAnimationFrame(scrollBand);
  }
  band.x = e.clientX;
  band.y = e.clientY;
  drawBand();
});
document.addEventListener("pointerup", () => {
  if (band?.box) skipClick();
  endBand();
});
document.addEventListener("pointercancel", () => endBand());
window.addEventListener("blur", () => endBand());
document.addEventListener("pointercancel", () => dropItem(true));
window.addEventListener("blur", () => dropItem(true));
window.addEventListener(
  "keydown",
  (e) => {
    if (e.key !== "Escape" || !(dragging || band?.box)) return;
    e.preventDefault();
    e.stopPropagation();
    if (band) endBand(true);
    else dropItem(true);
  },
  true,
);
// The browser's own dragging would show a picture or text beside the item.
document.addEventListener("dragstart", (e) => {
  if (!e.target.closest?.("input, textarea")) e.preventDefault();
});

const cacheKey = "vinyra.releases.3";
for (const old of [1, 2]) localStorage.removeItem("vinyra.releases." + old);
let releases;
function loadReleases() {
  if (releases) return;
  try {
    releases = new Map(JSON.parse(localStorage.getItem(cacheKey) || "[]"));
  } catch {
    releases = new Map();
  }
}
function openAlbum(a) {
  loadReleases();
  const saved = releases.get(a.key);
  try {
    if (
      saved &&
      saved.lead === a.lead &&
      saved.release.rows.every(
        (r) => r.remote && r.d && typeof r.title === "string",
      ) &&
      combineRelease(a, saved.release)
    ) {
      a.attempted = true;
      if (Date.now() - saved.time < 86400000) return;
    }
  } catch {
    releases.delete(a.key);
  }
  lookupAlbum(a);
}
function cacheRelease(a, release) {
  releases.delete(a.key);
  releases.set(a.key, { lead: a.lead, time: Date.now(), release });
  noteSingle(a.key, releasedAsSingle(release));
  while (releases.size > 60) releases.delete(releases.keys().next().value);
  try {
    let data = JSON.stringify([...releases]);
    while (data.length > 750000) {
      releases.delete(releases.keys().next().value);
      data = JSON.stringify([...releases]);
    }
    localStorage.setItem(cacheKey, data);
  } catch {
    localStorage.removeItem(cacheKey);
  }
}
// "KIŞ" and "Kış" are the same word, so both kinds of i count as one.
const letters = (s) => normalize(s).replaceAll("ı", "i").replace(/[^\p{L}\p{N}]/gu, "");
function titleKey(name) {
  return letters(
    normalize(name).replace(/\s*[(\[]?(?:feat\.?|ft\.?|featuring)\s+.*$/i, ""),
  );
}
// Names without "(2008 Remastered)", "[Deluxe Edition]" or " - Single". Words such as
// live and remix stay, because those are different recordings.
const EDITION =
  "(?:remaster(?:ed)?|deluxe|expanded|anniversary|edition|complete|bonus|explicit|mono|stereo|single version|album version|original version|reissue)";
function plainName(name) {
  return (
    (name || "")
      .replace(new RegExp(`\\s*[(\\[][^)\\]]*\\b${EDITION}\\b[^)\\]]*[)\\]]`, "gi"), "")
      .replace(new RegExp(`\\s+-\\s+[^-]*\\b(?:${EDITION}|single|ep)\\b[^-]*$`, "i"), "")
      .trim() || name
  );
}
const looseKey = (name) => titleKey(plainName(name));
const sameSong = (a, b) => titleKey(a) === titleKey(b) || looseKey(a) === looseKey(b);
function sameArtist(a, b) {
  const [x, y] = [a, b].map((n) => letters(primary(n).replace(/^the\s+/i, "")));
  if (!x || !y) return false;
  // "Louis Armstrong" and "Louis Armstrong And His Orchestra"
  return x === y || (Math.min(x.length, y.length) > 4 && (x.startsWith(y) || y.startsWith(x)));
}
// Albums from either catalog in one shape.
function catalogAlbums(source, results) {
  const rows = source === "deezer" ? results?.data : results;
  return (rows || [])
    .map((r) =>
      source === "deezer"
        ? {
            id: (r.album || r).id,
            name: (r.album || r).title,
            artist: r.artist?.name,
            type: r.record_type,
          }
        : {
            id: r.collectionId,
            name: r.collectionName,
            artist: r.artistName,
            count: r.trackCount,
            type: / - Single$/i.test(r.collectionName) ? "single" : "album",
          },
    )
    .filter((r) => r.id && r.name);
}
// Reads the tracklists and stops at the first one that has every local song.
async function bestRelease(a, source, matches, least = 0) {
  let best;
  for (const match of matches) {
    const release = await readRelease(a, source, match);
    if (!release) continue;
    const score = releaseScore(a, release, release.type);
    if (score > (best?.score || least)) best = { score, release };
    if (score >= 1) break;
  }
  return best?.release;
}
async function fetchRelease(a, source) {
  const found = catalogAlbums(
    source,
    await api("/api/katalog", { source, term: a.lead + " " + plainName(a.name) }),
  );
  // Singles and other editions can share the album's name, so exact names go first.
  const exact = (r) => normalize(r.name) === normalize(a.name);
  const named = found
    .filter((r) => looseKey(r.name) === looseKey(a.name) && sameArtist(r.artist, a.lead))
    .sort((x, y) => exact(y) - exact(x));
  return bestRelease(a, source, named.slice(0, 5));
}
// For an album name no catalog knows: looks for the songs and takes the album that
// has them with the same duration. Names that share more words are tried first.
async function fetchReleaseBySongs(a, source) {
  const found = new Map();
  for (const t of a.rows.filter((t) => !t.remote).slice(0, 3)) {
    const results = await api("/api/katalog", {
      source,
      term: primary(t.artist || a.lead) + " " + plainName(t.title),
      songs: true,
    });
    for (const r of catalogAlbums(source, results)) {
      if (!sameArtist(r.artist, primary(t.artist)) && !sameArtist(r.artist, a.lead)) continue;
      const known = found.get(r.id) || { ...r, hits: 0 };
      known.hits++;
      found.set(r.id, known);
    }
  }
  const wanted = new Set(normalize(plainName(a.name)).split(/[^\p{L}\p{N}]+/u).filter(Boolean));
  const shared = (r) =>
    new Set(normalize(r.name).split(/[^\p{L}\p{N}]+/u).filter((w) => wanted.has(w))).size;
  const likely = [...found.values()].sort((x, y) => shared(y) - shared(x) || y.hits - x.hits);
  // A single song is not enough to take a different album with a different length.
  return bestRelease(a, source, likely.slice(0, 5), 0.89);
}
// 1 means every local song fits with the same duration. 0 means none do.
function releaseScore(a, release, type) {
  const local = a.rows.filter((t) => !t.remote);
  const left = [...release.rows];
  let score = 0;
  for (const song of local) {
    const same = left.filter((r) => sameSong(r.title, song.title));
    if (!same.length) continue;
    const gap = (r) => Math.abs((r.d.sure || 0) - (song.d.sure || 0));
    const match = same.sort((x, y) => gap(x) - gap(y))[0];
    left.splice(left.indexOf(match), 1);
    score += gap(match) <= 5 ? 1 : 0.8;
  }
  score /= local.length || 1;
  const last = Math.max(0, ...local.map((t) => parseInt(t.d.track) || 0));
  if (type === "single" || release.rows.length < last) score *= 0.5;
  return score;
}
async function readRelease(a, source, match) {
  const dz = source === "deezer";
  const { id } = match;
  const data = await api("/api/katalog", { source, id });
  const list = dz
    ? data.tracks?.data
    : data.filter((r) => r.kind === "song" && r.collectionId === id);
  if (!list?.length || list.length < (dz ? data.nb_tracks : match.count))
    return;
  const albumArtist = dz
    ? data.contributors
        ?.filter((c) => c.role === "Main")
        .map((c) => c.name)
        .join(", ") || data.artist?.name || match.artist
    : data.find((r) => r.collectionType)?.artistName || match.artist;
  const rows = list.map((r, i) => ({
    id: source + ":" + (dz ? r.id : r.trackId),
    title: dz ? r.title : r.trackName,
    artist: dz ? r.artist?.name || albumArtist : r.artistName,
    remote: true,
    art: dz ? data.cover_medium : r.artworkUrl100,
    d: {
      album: a.name,
      album_artist: albumArtist,
      sure: dz ? r.duration : r.trackTimeMillis / 1000,
      track: r.trackNumber || r.track_position || i + 1,
      disc: r.discNumber || r.disk_number || 1,
    },
  }));
  return {
    rows,
    albumArtist,
    name: (dz && data.title) || match.name,
    type: dz ? data.record_type : match.type,
    year: parseInt(dz ? data.release_date : list[0].releaseDate) || 0,
  };
}
function combineRelease(a, release) {
  if (!release) return false;
  const remaining = a.rows.filter((t) => !t.remote);
  const localCount = remaining.length;
  const rows = release.rows.map((remote) => {
    let i = remaining.findIndex((local) => local.id === arrived.get(remote.id));
    if (i === -1)
      i = remaining.findIndex((local) => titleKey(local.title) === titleKey(remote.title));
    if (i === -1) i = remaining.findIndex((local) => sameSong(local.title, remote.title));
    // Already in the library with another album: that file is played here too.
    if (i === -1 && isHere(remote)) return songs.get(arrived.get(remote.id));
    if (i === -1) return { ...remote, artist: spell(remote.artist), d: { ...remote.d, group: a.key } };
    return remaining.splice(i, 1)[0];
  });
  if (remaining.length === localCount) return false;
  // Preserve extra local versions even when the catalog lists another edition.
  a.rows = rows.concat(remaining);
  a.artist = spell(release.albumArtist);
  a.year = release.year || a.year;
  a.foundAs = release.name && letters(release.name) !== letters(a.name) ? release.name : "";
  a.complete = true;
  return true;
}
function lookupAlbum(a) {
  if (a.loading) return a.loading;
  a.attempted = true;
  a.loading = (async () => {
    await Promise.resolve();
    let failed = false;
    try {
      const sources = sourceOrder().filter((source) => ["deezer", "apple"].includes(source));
      for (const [find, source] of [fetchRelease, fetchReleaseBySongs].flatMap((find) => sources.map((s) => [find, s]))) {
        try {
          const release = await find(a, source);
          if (combineRelease(a, release)) {
            cacheRelease(a, release);
            return true;
          }
        } catch {
          failed = true;
        }
      }
      if (!failed && isSingle(a) === undefined) noteSingle(a.key, namedLikeSong(a));
      return false;
    } finally {
      a.loading = null;
      if (page === a.key && albumAt(page) === a) renderLibrary();
    }
  })();
  return a.loading;
}
// Songs of album pages that were downloaded since Vinyra opened, with the file each
// became. It is the answer even when the file has another title or album.
const arrived = new Map();
const isHere = (t) => songs.has(arrived.get(t.id));
// Songs that are playable before the library was read again.
const landing = new Map();
// Songs whose tick is showing. Each one has its own time.
const ticks = new Set();
function noteArrived() {
  for (const job of albumJobs.values())
    for (const id of job.items.keys()) {
      const { o, status } = jobStatus(job, id);
      if (!o?.medya || !["tamam", "atlandi"].includes(status) || job.landed.has(id)) continue;
      job.landed.add(id);
      landSong(job, id, o.medya);
    }
}
// Turns the row of a finished song into a playable one. Only that row is drawn again,
// so nothing on the page moves.
function landSong(job, id, file) {
  arrived.set(id, file);
  showTick(file);
  const a = albumAt(job.key),
    old = a ? a.rows.find((t) => t.id === id) : job.found?.get(id);
  if (!old || a?.rows.some((t) => t.id === file)) return;
  let song = songs.get(file);
  if (!song) {
    song = {
      id: file,
      title: old.title,
      artist: old.artist,
      d: a ? { ...old.d, group: a.key } : old.d,
      // The album of a found song opens from its service until the library knows it.
      found: old.found,
      url: `/medya/${file}?v=${Date.now()}`,
      added: Date.now(),
      art: a?.rows.find((t) => !t.remote && t.art && albumKey(t.d) === a.key)?.art || old.art,
    };
    songs.set(file, song);
    landing.set(file, song);
  }
  if (a) a.rows[a.rows.indexOf(old)] = song;
  const i = page === job.key ? visible.findIndex((t) => t.id === id) : -1;
  if (i < 0) return;
  visible[i] = a ? song : ownRow(song, visible);
  const key = keyOf(visible[i]);
  numbers.set(key, numbers.get(id));
  if (selected.delete(id)) selected.add(key);
  if (anchor === id) anchor = key;
  const row = $(`#trackRows > [data-id="${CSS.escape(id)}"]`);
  if (row) {
    const next = drawRow(i);
    next.style.cssText = row.style.cssText;
    keepArt(row, next);
    row.replaceWith(next);
  }
  const status = $("#detail .albumStatus");
  if (status && a?.complete) status.innerHTML = catalogStatus(a);
}
function showTick(id) {
  ticks.add(id);
  setTimeout(() => {
    ticks.delete(id);
    if (liveTicks.has(id)) return;
    const tick = $(`#trackRows > [data-id="${CSS.escape(id)}"] .getTrack.got`);
    if (!tick) return;
    if (prefs.motion === false) return tick.remove();
    tick.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 260, easing: EASING, fill: "forwards" }).onfinish = () => tick.remove();
  }, 1500);
}
function missingTracks(a) {
  return a.rows.filter((t) => t.remote && !isHere(t));
}
function catalogStatus(a) {
  if (a.complete) {
    const count = missingTracks(a).length;
    return (
      (count
        ? `${a.rows.length - count} downloaded · ${count} missing`
        : "All songs downloaded") + (a.foundAs ? ` · found as ${esc(a.foundAs)}` : "")
    );
  }
  // There is nothing more to get.
  if (isSingle(a)) return "";
  return a.loading
    ? "Looking up the album…"
    : 'Only your own songs · <button id="lookup">Search again</button>';
}
function fullCover(url) {
  return catalogSize(url, 1000);
}
async function downloadAlbum(a, one) {
  if (!a.complete && !(await lookupAlbum(a)))
    return tell("Could not find the full album.");
  return startPageJob(a.key, a.name, one ? [one].flat() : missingTracks(a), (rows) => startAlbumSongs(a, rows));
}
function startAlbumSongs(a, rows) {
  const batch = rows
    .map(
      (t) =>
        `${t.artist} - ${t.title}`.replace(/[\r\n]/g, " ") +
        " " +
        ayarlar().format,
    )
    .join("\n");
  const tags = rows.map((t) => ({
    album: a.name,
    album_artist: a.artist,
    title: t.title,
    artist: t.artist,
    track: t.d.track,
    disc: t.d.disc,
    cover: fullCover(t.art),
    duration: Math.round(t.d.sure || 0),
  }));
  return baslat(batch, tags, {}, { name: a.name, cover: tags[0].cover });
}
// Downloads songs from their page, which stays open and shows how far they are.
async function startPageJob(key, name, wanted, start) {
  const rows = wanted.filter((t) => !isHere(t) && !isComing(albumJobs.get(key), t.id));
  if (!rows.length) return tell(wanted.some((t) => !isHere(t)) ? "Already downloading." : "All songs downloaded.");
  const job = albumJobs.get(key) || { key, name, no: 0, items: new Map(), landed: new Set() };
  albumJobs.set(key, job);
  for (const t of rows) {
    job.items.set(t.id, -1);
    job.landed.delete(t.id);
    if (t.found) (job.found ??= new Map()).set(t.id, t);
  }
  showAlbumJob();
  const started = await start(rows);
  if (!started) {
    for (const t of rows) job.items.delete(t.id);
    if (!job.items.size) albumJobs.delete(key);
    if (page !== "downloads") tell($("#uyari").textContent);
    if (page === key) renderLibrary();
    return;
  }
  // Songs of an earlier download are not part of this one.
  if (job.no && job.no !== started.no)
    for (const [id, i] of job.items) if (i >= 0) job.items.delete(id);
  job.no = started.no;
  albumJobs.set(key, job);
  rows.forEach((t, i) => job.items.set(t.id, started.places[i]));
  showAlbumJob();
}
// Albums that are downloading: { key, name, no, items }. `no` is the download they
// are in and `items` has the place of each song in its list, or -1 before it starts.
const albumJobs = new Map();
const GET_ICON = "M12 3.5v12m-5-5 5 5 5-5M4 16.5v4h16v-4";
// The progress circle and the icon are one drawing, so the icon is always in its middle.
const getIcon = (d) =>
  `<svg viewBox="0 0 30 30" aria-hidden="true"><circle cx="15" cy="15" r="13.75"/><circle class="part" cx="15" cy="15" r="13.75" pathLength="100" transform="rotate(-90 15 15)"/><path d="${d}"/></svg>`;
const jobStatus = (job, id) => {
  const o = job.no === sonDurum?.no ? sonDurum.ogeler[job.items.get(id)] : null;
  return { o, status: o?.durum || "bekliyor" };
};
const isComing = (job, id) => !!job?.items.has(id) && !["hata", "iptal"].includes(jobStatus(job, id).status);
const CANCELLABLE = ["bekliyor", "araniyor", "indiriliyor", "isleniyor"];
// Songs that were just sent have no place in the download yet.
const canCancel = (job, id) =>
  job?.items.get(id) >= 0 && !!sonDurum?.calisiyor && job.no === sonDurum.no && CANCELLABLE.includes(jobStatus(job, id).status);
async function cancelSongs(places) {
  places = places.filter((place) => place >= 0);
  if (!places.length) return;
  try {
    await api("/api/cancel", { no: sonDurum.no, songs: places });
    await anketle();
  } catch (e) {
    tell(e.message);
  }
}
// `place` is asked again after the answer, because the song may be done by then.
async function askCancel(title, place) {
  if (place() < 0) return;
  const { no } = sonDurum;
  const sure = await askFirst(`Cancel “${title}”?`, "This song will not be downloaded. The others go on.", "Cancel download", null, null, "Keep downloading");
  if (sure && sonDurum.no === no) cancelSongs([place()]);
}
function showAlbumJob() {
  const job = albumJobs.get(page);
  if (!job) return;
  let part = 0,
    done = 0,
    out = 0;
  for (const id of job.items.keys()) {
    const { o, status } = jobStatus(job, id);
    const ready = ["tamam", "atlandi"].includes(status);
    const failed = status === "hata",
      cancelled = status === "iptal";
    if (cancelled) out++;
    const share = ready || failed ? 1 : status === "indiriliyor" ? o.yuzde / 125 : ["isleniyor", "dogrulaniyor"].includes(status) ? 0.85 : 0;
    if (!cancelled) part += share;
    if (ready) done++;
    const button = $(`#trackRows > [data-id="${CSS.escape(id)}"] .getTrack`);
    if (!button) continue;
    button.classList.toggle("getting", !ready && !failed && !cancelled);
    button.classList.toggle("got", ready);
    button.classList.toggle("failed", failed);
    button.disabled = !failed && !cancelled && !canCancel(job, id);
    button.style.setProperty("--part", share * 100);
    button.title = ready ? "Downloaded" : cancelled ? "Not downloaded · Download song" : failed ? "Not downloaded · Try again" : (share ? `Downloading · ${Math.round(share * 100)}%` : "Waiting") + " · Click to cancel";
    button.querySelector("path").setAttribute("d", ready ? CHECK : GET_ICON);
  }
  // The rest of the album can still be added while only some songs are coming.
  const header = $("#download"),
    album = albumAt(page);
  if (!header || !album || missingTracks(album).some((t) => !isComing(job, t.id) && jobStatus(job, t.id).status !== "hata")) {
    // Songs that were cancelled can be downloaded again.
    if (header?.classList.contains("getting")) {
      header.disabled = false;
      header.classList.remove("getting");
      header.textContent = "Download full album";
    }
    return;
  }
  const count = job.items.size - out;
  header.disabled = true;
  header.classList.add("getting");
  header.style.setProperty("--done", (100 * part) / (count || 1) + "%");
  header.textContent = sonDurum?.durdur_istendi ? "Stopping…" : `Downloading ${done} of ${count}`;
}
function takeAlbumJobs(no) {
  const jobs = [...albumJobs.values()].filter((job) => job.no === no);
  for (const job of jobs) albumJobs.delete(job.key);
  return jobs;
}
// Called once the finished songs are in the library.
function endAlbumJobs(jobs, items) {
  if (!jobs.length) return;
  if (jobs.some((job) => job.key === page)) renderMoving();
  if (page === "downloads") return;
  const all = jobs.flatMap((job) => [...job.items.values()]).map((i) => items[i]?.durum).filter((status) => status !== "iptal");
  // Everything was cancelled.
  if (!all.length) return;
  const failed = all.filter((status) => !["tamam", "atlandi"].includes(status)).length;
  tell(
    failed
      ? songCount(failed) + " could not be downloaded. Open Downloads to choose a version or try again."
      : `${songCount(all.length)} downloaded · ${jobs.map((job) => job.name).join(", ")}`,
  );
}

const icons = {
  shuffle:
    "M3 6h3c5 0 7 12 12 12h3m-3-3 3 3-3 3M3 18h3q2 0 4-3m4-6q2-3 4-3h3m-3-3 3 3-3 3",
  prev: "M4 4h3v16H4zM20 4 8 12l12 8Z",
  next: "M17 4h3v16h-3zM4 4l12 8-12 8Z",
  play: "M7 5L13.6 8.9L13.6 15.1L7 19ZM13 8.5L19 12L19 12L13 15.5Z",
  pause: "M6.5 5L9 5L9 19L6.5 19ZM15 5L17.5 5L17.5 19L15 19Z",
  pin: "M12 17v5M9 10.8a2 2 0 0 1-1.1 1.8l-1.8.9A2 2 0 0 0 5 15.2V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.8a2 2 0 0 0-1.1-1.7l-1.8-.9A2 2 0 0 1 15 10.8V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z",
  heart: "M12 7 10 5A4.95 4.95 0 0 0 3 12L12 21 21 12A4.95 4.95 0 0 0 14 5Z",
  repeat:
    "M4 11V9a3 3 0 0 1 3-3h13l-3-3m3 3-3 3M20 13v2a3 3 0 0 1-3 3H4l3 3m-3-3 3-3",
  mute: "M2.5 9h4l5-5v16l-5-5h-4zM15.5 9q3 3 0 6m3-9q6 6 0 12",
  muted: "M2.5 9h4l5-5v16l-5-5h-4zM15.5 9l6 6m0-6-6 6",
};
function symbolSvg(name) {
  const solid = ["prev", "next"].includes(name);
  const sharp = ["play", "pause"].includes(name);
  if (sharp)
    return `<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2" stroke-linejoin="round" fill="currentColor"><path d="${icons[name]}"/></svg>`;
  return `<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" stroke="${solid ? "none" : "currentColor"}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="${solid ? "currentColor" : "none"}"><path d="${icons[name]}"/></svg>`;
}
function icon(id, name = id) {
  setSymbol($("#" + id), name);
}
// Keeps the drawn icon in its place and only changes its shape.
function setSymbol(button, name) {
  const path = button.querySelector("path");
  if (!path) button.insertAdjacentHTML("afterbegin", symbolSvg(name));
  else if (path.getAttribute("d") !== icons[name]) path.setAttribute("d", icons[name]);
}
for (const id of ["shuffle", "prev", "play", "next", "repeat", "mute"])
  icon(id);
// Where the playing song came from: its playlist, album, artist or the Songs tab.
let playingPage = null;
function playingPlace() {
  const t = queue[position];
  if (playingPage === "downloads") return { key: "downloads", name: "Downloads" };
  // Music from an artist page of the live search belongs to that page.
  const live = guests.get(playingPage);
  if (live?.kind === "Artist") return live;
  const from = playingFrom && collection(playingFrom);
  if (t !== guest && from?.rows.some((r) => r.id === t.id)) return from;
  const album = t.d.album && albums.get(albumKey(t.d));
  if (playingPage === "all" || !album) return { key: "all", name: "Songs" };
  return album;
}
function showPlaying() {
  const t = queue[position];
  if (!t) return;
  // The page of an artist or playlist that already shows the song stays open.
  const { key } = playingPlace();
  const stay = key === page || (page === "search" && playingPage === "search" && visible.some(isCurrent));
  if (!stay) navigate(key);
  if (key === "downloads") return showPlayingDownload(t.id, stay);
  const i = visible.findIndex(isCurrent);
  if (i < 0) return;
  const body = document.body;
  const host = $("#trackRows");
  const row = host.querySelector(`[data-row="${i}"]`);
  const edge = body.getBoundingClientRect().top - body.scrollTop;
  // In long lists the row may not be in the page yet.
  const top = trackWindow
    ? host.getBoundingClientRect().top +
      i * rowStep(host)
    : row.getBoundingClientRect().top;
  const to = top - edge - body.clientHeight / 2 + 28;
  const find = () => host.querySelector(`[data-row="${i}"]`);
  if (stay) return slideTo(to, find);
  body.scrollTop = to;
  updateTrackWindow();
  pulse(find());
}
// Lights a row up for a moment, so it is easy to find.
function pulse(row) {
  if (!row || prefs.motion === false) return;
  row.animate(
    [
      { backgroundColor: "#ff927e00" },
      { backgroundColor: "#ff927e4d", offset: 0.2 },
      { backgroundColor: "#ff927e4d", offset: 0.45 },
      { backgroundColor: "#ff927e00" },
    ],
    { duration: 1300, easing: "ease-in-out" },
  );
}
// Slides the page to a position with the same easing as the wheel.
function slideTo(to, row) {
  const el = document.body;
  const max = () => el.scrollHeight - el.clientHeight;
  to = Math.max(0, Math.min(max(), to));
  if (prefs.motion === false || Math.abs(to - el.scrollTop) < 1) {
    el.scrollTop = to;
    updateTrackWindow();
    return pulse(row());
  }
  glide = {
    el, side: "scrollTop", max, to, pace: 150,
    at: el.scrollTop,
    shown: el.scrollTop,
    time: performance.now(),
    // Lights the row up as soon as it comes into view, not after the slide.
    seen() {
      const box = row()?.getBoundingClientRect();
      const view = el.getBoundingClientRect();
      if (!box || box.top < view.top + 40 || box.bottom > view.bottom - 10) return;
      this.seen = null;
      pulse(row());
    },
    done: updateTrackWindow,
  };
  requestAnimationFrame(glideFrame);
}
$("#now").addEventListener("click", (e) => {
  if (e.target.closest(".playingTitle")) showPlaying();
  // A narrow window has no side panel to show it in.
  else if (e.target.closest(".art") && queue[position]) innerWidth > 660 ? enlargeNow(true) : showPlaying();
});
$("#nowArt").onclick = () => enlargeNow(false);
// The cover of the playing song, large at the bottom of the side panel.
function drawNowArt() {
  const t = queue[position];
  document.body.classList.toggle("bigArt", !!(prefs.bigArt && t));
  setCards("#nowArt", prefs.bigArt && t ? cover([t], false, null, null, 480) : "");
}
// The cover grows out of the player and shrinks back into it. The name and the heart move
// along, and the side panel gives way exactly as fast as the cover needs the room.
let enlarging = [];
function enlargeNow(on) {
  const art = () => $(prefs.bigArt ? "#nowArt .art" : "#now .art"),
    beside = [$("#now > div"), $("#like")],
    panel = $("#library");
  const from = art().getBoundingClientRect(),
    lefts = beside.map((el) => el.getBoundingClientRect().left),
    edge = () => parseFloat(getComputedStyle(panel).bottom) || 0;
  const oldEdge = edge();
  for (const motion of enlarging) motion.cancel();
  prefs.bigArt = on;
  storeLibrary();
  drawNowArt();
  if (prefs.motion === false) return;
  const to = art().getBoundingClientRect(),
    newEdge = edge();
  const timing = { duration: 340, easing: EASING };
  // The ground behind the cover, as high as the panel has given way.
  const ground = document.createElement("div");
  ground.id = "nowGround";
  document.body.append(ground);
  const base = Math.min(oldEdge, newEdge),
    high = Math.abs(newEdge - oldEdge);
  ground.style.height = high + "px";
  const cut = (at) => ({ clipPath: `inset(${high - (at - base)}px 0 0)` });
  const rise = ground.animate([cut(oldEdge), cut(newEdge)], timing);
  rise.onfinish = rise.oncancel = () => ground.remove();
  enlarging = [rise, panel.animate([{ bottom: oldEdge + "px" }, { bottom: newEdge + "px" }], timing)];
  if (from.width && to.width)
    enlarging.push(art().animate(
      [
        { transformOrigin: "0 0", transform: `translate(${from.left - to.left}px, ${from.top - to.top}px) scale(${from.width / to.width})` },
        { transformOrigin: "0 0", transform: "none" },
      ],
      timing,
    ));
  // Both are measured before one of them moves.
  const moved = beside.map((el, i) => lefts[i] - el.getBoundingClientRect().left);
  beside.forEach((el, i) => enlarging.push(el.animate([{ translate: moved[i] + "px 0" }, { translate: "0 0" }], timing)));
}
// The cover of the open page in full quality. The small one is behind it until it is loaded.
function wholePicture(src) {
  const own = src.replace(/^(\/medya\/[^/?]+\/kapak|\/cover\/[^/?]+)\/\d+/, "$1");
  return own === src ? catalogSize(src, /\.mzstatic\.com\//.test(src) ? 2000 : 1000) : own;
}
$("#detail").addEventListener("click", (e) => {
  const art = e.target.closest(".hero .art");
  const pictures = [...(art?.querySelectorAll("img") || [])].map((img) => img.getAttribute("src"));
  if (!pictures.length) return;
  const box = document.createElement("span");
  box.className = "art" + (pictures.length > 1 ? " mosaic" : "");
  for (const src of pictures) {
    const img = new Image();
    img.draggable = false;
    img.style.background = `url(${JSON.stringify(src)}) center / cover`;
    img.onerror = () => {
      img.onerror = null;
      img.src = src;
    };
    img.src = wholePicture(src);
    box.append(img);
  }
  $("#coverView").replaceChildren(box);
  $("#coverView").showModal();
});
$("#coverView").onclick = () => $("#coverView").close();
// Paint that splashes out of a heart, the same on its left and right: three drops with
// their tip toward the heart. They follow its outline, so all have the same gap to it.
// Each has a point of the right half of the drawn heart, the direction away from it, and
// how far the outline is from that point. The left side is the right side in a mirror.
const DROPS = [
  [17.5, 8.5, -45, 4.95],
  [17.5, 8.5, 8, 4.95],
  [18, 15, 45, 0],
];
// The length of a drop and its gap to the outline, in the units of the drawn heart.
const DROP_LENGTH = 8.4,
  DROP_GAP = 4;
const DROP =
  '<svg viewBox="0 0 24 12"><path d="M1 6C7 3.4 12 1 17.5 1a5 5 0 0 1 0 10C12 11 7 8.6 1 6Z" fill="#ff856f" stroke="#c44b36" stroke-width="1.4" stroke-linejoin="round"/><path d="M14.5 3.6c2.4-.9 4.8-.2 5.4 1.8" fill="none" stroke="#fff" stroke-width="1.3" stroke-linecap="round"/></svg>';
function splash(el) {
  const box = el?.getBoundingClientRect();
  const unit = parseFloat(el && getComputedStyle(el).width) / 24;
  if (prefs.motion === false || !unit || !box?.width || document.hidden) return;
  const host = document.createElement("div");
  host.className = "splash";
  host.style.left = box.left + box.width / 2 + "px";
  host.style.top = box.top + box.height / 2 + "px";
  $("#toast").parentElement.append(host);
  const drops = ["", "scaleX(-1)"].flatMap((mirror) => {
    const half = document.createElement("div");
    half.style.transform = mirror;
    host.append(half);
    return DROPS.map(([x, y, angle, edge]) => {
      const drop = document.createElement("i"),
        length = DROP_LENGTH * unit,
        height = length / 2,
        far = edge + DROP_GAP + DROP_LENGTH / 2;
      drop.style.cssText = `width:${length}px;height:${height}px;margin:${-height / 2}px ${-length / 2}px`;
      drop.innerHTML = DROP;
      half.append(drop);
      const at = (part, size) =>
        `translate(${(x - 12) * unit}px, ${(y - 12) * unit}px) rotate(${angle}deg) translateX(${(edge + (far - edge) * part) * unit}px) scale(${size})`;
      return drop.animate(
        [
          { transform: at(0, 0.2), opacity: 0, easing: "ease-out" },
          { transform: at(0.45, 1), opacity: 1, offset: 0.14, easing: "cubic-bezier(0.15, 0.75, 0.3, 1)" },
          { transform: at(1, 1), opacity: 1, offset: 0.6, easing: "ease-in" },
          { transform: at(1.15, 0), opacity: 1 },
        ],
        { duration: 620, fill: "both" },
      ).finished;
    });
  });
  Promise.allSettled(drops).then(() => host.remove());
}
let heart = {};
// Paint rises in the heart like a small wave when a song is liked, and runs out again
// when it is not liked any more. The heart gives way a little at the same time.
function paintHeart(liked) {
  const paint = $("#like .paint");
  const steps = 18;
  const frames = Array.from({ length: steps + 1 }, (_, n) => {
    const part = n / steps,
      // Fast at first, so the heart answers the click at once.
      smooth = 1 - (1 - part) ** 2,
      level = liked ? 88 - 85 * smooth : 12 + 85 * smooth,
      height = 7 * Math.sin(Math.PI * part);
    const wave = Array.from({ length: 13 }, (_, i) => {
      const x = i * 10 - 10;
      return `${x}% ${(level + height * Math.sin(x / 14 + part * 9)).toFixed(2)}%`;
    });
    return { visibility: "visible", clipPath: `polygon(${wave.join(",")},110% 110%,-10% 110%)` };
  });
  const beat = liked ? [1, 1.2, 0.95, 1] : [1, 0.8, 1.04, 1];
  return [
    paint.animate(frames, { duration: 340 }),
    ...[...$("#like").querySelectorAll("svg")].map((svg) =>
      svg.animate(beat.map((scale) => ({ scale, easing: "ease-out" })), { duration: 400 }),
    ),
  ];
}
function updateNow() {
  const t = queue[position];
  $("#now").innerHTML =
    cover(t ? [t] : []) +
    `<div>${t ? `<button class="playingTitle" title="Show in ${esc(playingPlace().name)}">${esc(t.title)}</button>` : "Vinyra"}<small>${artistLinks(t?.artist)}</small></div>`;
  drawNowArt();
  const liked = t && prefs.likes.includes(t.id);
  icon("like", "heart");
  if (!$("#like .paint")) {
    $("#like").insertAdjacentHTML("beforeend", symbolSvg("heart"));
    $("#like").lastElementChild.classList.add("paint");
  }
  $("#like").setAttribute("aria-pressed", String(!!liked));
  $("#like").title = liked ? "Remove from liked songs" : "Like";
  window.ipc?.postMessage(liked ? "liked" : "unliked");
  $("#like").disabled = !t || t.remote;
  $("#like").classList.toggle("active", !!liked);
  // Only when the playing song has just been liked, not when a liked song starts.
  const changed = t && heart.id === t.id && heart.liked !== !!liked;
  if (changed || heart.id !== t?.id) for (const motion of heart.motions || []) motion.cancel();
  if (changed && prefs.motion !== false) {
    heart.motions = paintHeart(liked);
    if (liked) splash($("#like svg"));
  }
  heart = { ...heart, id: t?.id, liked: !!liked };
}
function stopFade(level = loudness) {
  clearInterval(fadeTimer);
  pausing = false;
  loudness = level;
  setLoudness();
}
// Squared, because that sounds even to the ear.
function setLoudness() {
  audioEl.volume = (prefs.volume / 100) * loudness ** 2;
}
function fadeTo(level, then) {
  clearInterval(fadeTimer);
  const from = loudness,
    since = performance.now(),
    time = (level ? 400 : 300) * Math.abs(level - from);
  const step = () => {
    const part = time ? Math.min(1, (performance.now() - since) / time) : 1;
    loudness = from + (level - from) * part;
    setLoudness();
    if (part < 1) return;
    clearInterval(fadeTimer);
    then?.();
  };
  fadeTimer = setInterval(step, 10);
  step();
}
// The buttons change at once. The song stops when it has faded out.
function pause() {
  if (isPaused()) return;
  pausing = true;
  fadeTo(0, () => {
    audioEl.pause();
    pausing = false;
  });
  playbackChanged();
}
// Fades in when the sound really starts, also when Windows started it.
audioEl.addEventListener("playing", () => {
  misses = 0;
  if (!pausing && loudness < 1) fadeTo(1);
});
for (const [action, run] of [["play", () => resume()], ["pause", () => pause()]])
  navigator.mediaSession?.setActionHandler(action, run);
function resume() {
  loadNext?.();
  if (pausing) {
    pausing = false;
    fadeTo(1);
    return playbackChanged();
  }
  const { src } = audioEl;
  audioEl.play().catch((e) => {
    if (e.name === "NotSupportedError") skipBroken(src);
    else if (e.name !== "AbortError") tell("Could not play this song.");
  });
}
// A song that cannot be played, mostly because its file is gone, does not stop the music:
// the next one starts, or the one before it when going back. `misses` counts them in a
// row, so a list without any playable song ends.
let playWay = 1,
  misses = 0;
function skipBroken(src) {
  const t = queue[position];
  // The next one has already been started.
  if (!t || audioEl.src !== src) return;
  misses++;
  const last = playWay > 0 && position === queue.length - 1 && !repeatMode;
  // A server that is away would fail for every song.
  const away = t.stream && misses >= 3;
  if (last || away || misses >= queue.length) {
    misses = 0;
    stopFade();
    audioEl.pause();
    playbackChanged();
    return tell(t.stream ? `“${t.title}” cannot be played. Jellyfin may not be reachable.` : `“${t.title}” cannot be played. Its file may be missing.`);
  }
  tell(`Skipped “${t.title}”. ${t.stream ? "Jellyfin did not send it" : "Its file may be missing"}.`);
  startTrack((position + playWay + queue.length) % queue.length, playWay);
}
// Also when a file disappears while it plays. A song that only waits is left alone.
audioEl.addEventListener("error", () => {
  if (audioEl.error && !audioEl.paused) skipBroken(audioEl.src);
});
function startTrack(i, way = 1) {
  const t = queue[i];
  if (!t) return;
  playWay = way;
  if (guest && t !== guest) {
    // The song that was taken out of the list has ended.
    const old = guest;
    guest = null;
    queue = queue.filter((s) => s !== old);
    originalQueue = originalQueue.filter((s) => s !== old);
    i = queue.indexOf(t);
  }
  if (!t.url) {
    pause();
    return tell("This song cannot be played.");
  }
  scrubbing = false;
  position = i;
  startAt = null;
  loadNext = null;
  audioEl.src = t.url;
  // A new song starts at full volume.
  stopFade(1);
  keepPlaying({ at: 0 });
  recent("recentSongs", t.id, 100);
  save();
  resume();
  updateNow();
  syncPlayback();
}
let repeatMode = 0,
  shuffle = false,
  originalQueue = [],
  // How the list was sorted when it was started
  playingSort = null,
  // Only the songs that were selected play, not the whole list.
  playingOnly = false,
  // The playing song after it was taken out of its list. It plays to its end.
  guest = null,
  // The rows of the open list after a change, as the songs they were before. A new one is
  // null. This tells copies of a song apart.
  placed = null;

// After a scan the songs are new objects with fresh details.
function refreshQueue() {
  if (position < 0) return;
  const old = guest;
  const fresh = (t) => {
    const song = songs.get(movedIds.get(t.id) ?? t.id);
    if (t === old) return song ? (guest = guest === old ? Object.create(song) : guest) : t;
    return song ? copyOf(song, t.copy) : t;
  };
  queue = queue.map(fresh);
  originalQueue = originalQueue.map(fresh);
  followList();
}
// The music follows its playlist: songs that are added, removed or moved change what
// comes next. The playing song stops when the user takes it out (`own`). In Liked songs it
// goes on, because clicking the heart should not stop the music, and also when only its
// file was not found by a scan.
function followList(rows, own = false) {
  if (position < 0 || !(playingFrom === "likes" || playlistOf(playingFrom))) return;
  const now = queue[position];
  let list = sortSongs(collection(playingFrom).rows.filter((t) => t.url), playingSort || {});
  if (playingOnly && !rows && originalQueue.every((t) => list.includes(t))) return;
  if (list.length === originalQueue.length && list.every((t, i) => t === originalQueue[i]) && !rows) return;
  const before =
    rows?.length === list.length && !playingSort
      ? rows
      : oldRows(originalQueue.map((t) => t.id), list.map((t) => t.id)).map((i) => originalQueue[i]);
  const after = new Map();
  before.forEach((t, i) => t && after.set(t, list[i]));
  // A selection loses songs with its list, but does not get new ones.
  if (playingOnly) {
    const chosen = new Set(originalQueue);
    list = list.filter((_, i) => chosen.has(before[i]));
  }
  const order = [...list];
  let current = after.get(now);
  if (current) guest = null;
  else {
    current = guest = now === guest ? guest : Object.create(now);
    let at = 0;
    for (let i = originalQueue.indexOf(now) - 1; i >= 0 && !at; i--)
      at = order.indexOf(after.get(originalQueue[i])) + 1;
    order.splice(at, 0, current);
  }
  if (shuffle) {
    // The mixed order stays. New songs get a random place after the playing one.
    const mixed = queue.map((t) => (t === now ? current : after.get(t))).filter(Boolean);
    const known = new Set(mixed);
    const from = mixed.indexOf(current) + 1;
    for (const t of list)
      if (!known.has(t)) mixed.splice(from + Math.floor(Math.random() * (mixed.length - from + 1)), 0, t);
    queue = mixed;
  } else queue = [...order];
  originalQueue = order;
  position = queue.indexOf(current);
  if (guest && own && playingFrom !== "likes") stopGuest();
  else keepPlaying({ list: true });
}
// Fades the song out that was taken out of its playlist. The one after it is ready in the
// player, but waits until Play is pressed. `loadNext` puts it there after the fade.
let loadNext = null;
function stopGuest() {
  const old = guest,
    next = queue[position + 1] || queue[0];
  guest = null;
  queue = queue.filter((t) => t !== old);
  originalQueue = originalQueue.filter((t) => t !== old);
  position = queue.indexOf(next);
  startAt = 0;
  loadNext = () => {
    loadNext = null;
    stopFade();
    audioEl.pause();
    const t = queue[position];
    if (t) audioEl.src = t.url;
    else {
      startAt = null;
      audioEl.removeAttribute("src");
      audioEl.load();
    }
    playbackChanged();
  };
  if (isPaused()) loadNext();
  else {
    pausing = true;
    fadeTo(0, () => loadNext?.());
    playbackChanged();
  }
  keepPlaying({ at: 0, list: true });
  updateNow();
}

// Vinyra opens again with the same song, list and position. `startAt` is the position
// that waits for the file of a restored song to load.
let startAt = null,
  keptAt = 0;
function keepPlaying({ at = startAt ?? audioEl.currentTime, list, now = true } = {}) {
  const t = queue[position];
  if (!t || t.remote) return;
  keptAt = performance.now();
  const ids = (rows) => rows.map((row) => row.id);
  const copies = (rows) => rows.map((row) => row.copy || 0);
  api("/api/playing", {
    at: { id: t.id, at, index: position },
    now,
    list: list && {
      queue: ids(queue),
      copies: copies(queue),
      order: shuffle ? ids(originalQueue) : null,
      orderCopies: shuffle ? copies(originalQueue) : null,
      sort: playingSort,
      from: playingFrom,
      only: playingOnly,
      page: playingPage,
      shuffle,
      repeat: repeatMode,
    },
  }).catch(() => {});
}
async function restorePlaying() {
  const { list, at } = await api("/api/playing").catch(() => ({}));
  if (!list?.queue || !at || position >= 0) return;
  const newest = (id) => movedIds.get(id) ?? id;
  const read = (ids, copies) =>
    copies ? ids.map((id, i) => songs.has(newest(id)) && copyOf(songs.get(newest(id)), copies[i])) : tracks(ids.map(newest));
  const all = read(list.queue, list.copies),
    rows = all.filter(Boolean),
    id = newest(at.id);
  // Which copy it was, when the list is still the same.
  const i = all[at.index]?.id === id ? rows.indexOf(all[at.index]) : rows.findIndex((t) => t.id === id);
  if (i < 0) return;
  queue = rows;
  position = i;
  originalQueue = list.order ? read(list.order, list.orderCopies).filter(Boolean) : rows.slice();
  playingSort = list.sort || null;
  playingOnly = !!list.only;
  shuffle = !!list.shuffle;
  repeatMode = list.repeat || 0;
  playingFrom = list.from && collection(list.from) ? list.from : null;
  playingPage = list.page === "downloads" ? "all" : list.page;
  startAt = at.at || 0;
  audioEl.src = rows[i].url;
  showModes();
  updateNow();
  syncPlayback();
}
audioEl.addEventListener("timeupdate", () => {
  if (!audioEl.paused && performance.now() - keptAt > 1000) keepPlaying({ now: false });
});
for (const type of ["pause", "seeked"])
  audioEl.addEventListener(type, () => startAt === null && audioEl.src && keepPlaying());
function showModes() {
  $("#shuffle").classList.toggle("active", shuffle);
  $("#repeat").classList.toggle("active", repeatMode !== 0);
  $("#repeat").classList.toggle("one", repeatMode === 2);
  $("#repeat").title = ["Repeat", "Repeat all", "Repeat one"][repeatMode];
}
function orderQueue(selected) {
  queue = originalQueue.slice();
  position = queue.indexOf(selected);
  if (!shuffle || position < 0) return;
  queue.splice(position, 1);
  for (let i = queue.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [queue[i], queue[j]] = [queue[j], queue[i]];
  }
  queue.unshift(selected);
  position = 0;
}
// With `only` the rows are a selection. Shuffle and repeat stay inside it.
function playCollection(rows, index, from = page, only = false) {
  const playable = rows.filter((t) => t.url);
  if (!playable.length) return tell("There is nothing to play.");
  originalQueue = playable;
  playingOnly = only;
  playingSort = (only || rows === visible) && pageSort ? { ...pageSort } : null;
  guest = null;
  const first = rows[index]?.url ? rows[index] : playable[0];
  orderQueue(first);
  playingFrom = collection(from) ? from : null;
  playingPage = from;
  const key = playingFrom || (first.d.album && albumKey(first.d));
  if (key) recent("recent", key, 24);
  startTrack(position);
  keepPlaying({ at: 0, list: true });
}
// Plays the open list from one of its rows. In a search, your own songs and the live search
// are two lists.
function playRow(i) {
  const rows = page !== "search" || !liveFrom ? visible : i < liveFrom ? visible.slice(0, liveFrom) : visible.slice(liveFrom);
  playCollection(rows, rows.indexOf(visible[i]));
}
function advance(ended = false) {
  if (!queue.length) return;
  if (ended && repeatMode === 2) return startTrack(position);
  if (ended && position === queue.length - 1 && !repeatMode) return;
  startTrack((position + 1) % queue.length);
}
function togglePlayback() {
  if (position < 0) {
    playCollection(
      visible.length && page !== "downloads" ? visible : [...songs.values()],
      0,
    );
  } else if (isPaused()) resume();
  else pause();
}
$("#play").onclick = togglePlayback;
$("#prev").onclick = () => {
  if (audioEl.currentTime > 3) audioEl.currentTime = 0;
  else if (queue.length)
    startTrack((position + queue.length - 1) % queue.length, -1);
};
$("#next").onclick = () => advance();
$("#shuffle").onclick = () => {
  shuffle = !shuffle;
  orderQueue(queue[position]);
  showModes();
  keepPlaying({ list: true });
};
$("#repeat").onclick = () => {
  repeatMode = (repeatMode + 1) % 3;
  showModes();
  keepPlaying({ list: true });
};
$("#like").onclick = () => {
  const id = queue[position].id;
  prefs.likes = prefs.likes.includes(id)
    ? prefs.likes.filter((i) => i !== id)
    : [...prefs.likes, id];
  save();
  updateNow();
  if (page === "likes") renderLibrary();
};
// A song that ends while it fades out was paused, so the next one does not start.
audioEl.onended = () => (loadNext ? loadNext() : pausing ? stopFade(0) : advance(true));
// The Play button of a page. It says how many songs it plays while some are selected.
function showHeaderPlay() {
  const header = $("#collectionPlay");
  if (!header) return;
  const chosen = chosenSongs(),
    other = chosen && !playsOnly(chosen),
    pause = !other && !isPaused() && !audioEl.ended && visible.some((t) => t.id === queue[position]?.id);
  setSymbol(header, pause ? "pause" : "play");
  if (!header.querySelector("span")) header.append(document.createElement("span"));
  header.querySelector("span").textContent = pause ? "Pause" : other ? "Play " + songCount(chosen.length) : "Play";
}
function syncPlayback() {
  showAlbumJob();
  if (page === "downloads") drawDownloads();
  const playing = !isPaused() && !audioEl.ended;
  const current = queue[position]?.id;
  const symbol = playing ? "pause" : "play";
  icon("play", symbol);
  $("#play").title = playing ? "Pause" : "Play";
  for (const button of document.querySelectorAll(".cardPlay")) {
    const { play: row, playkey } = button.dataset;
    const active =
      position >= 0 &&
      (playkey ? playkey === playingFrom : isCurrent(visible[row]));
    button.classList.toggle("playing", active);
    setSymbol(button, active ? symbol : "play");
  }
  showHeaderPlay();
  refreshFinds();
  for (const row of document.querySelectorAll(".song[data-song]")) {
    const track = visible[row.dataset.song];
    const active = isCurrent(track);
    if (!active && !row.classList.contains("current")) continue;
    row.classList.toggle("current", active);
    const button = row.querySelector("[data-play]");
    setSymbol(button, active ? symbol : "play");
    button.setAttribute(
      "aria-label",
      (active && playing ? "Pause" : "Play") + " " + track.title,
    );
  }
}
audioEl.onplay = audioEl.onpause = playbackChanged;
function playbackChanged() {
  window.ipc?.postMessage(isPaused() ? "paused" : "playing");
  syncPlayback();
}
// Pressing a button. It gives way softly and eases back when it is let go. Wide buttons
// shrink by the same few pixels as small ones, so nothing jumps. A quick click still
// shows the whole movement.
const ROUND =
  "#player button:not(.playingTitle), #frame button, #finder button, .cardPlay, .trackNumber button, .act button, .getTrack, #grid, #list, #create, .pickTake, #pickClose, #pickBack, .cartSong button";
const PRESS = "cubic-bezier(0.3, 0, 0.2, 1)";
let held = null;
function pressLook(button) {
  const cover = button.matches(".shelfOpen") || (button.matches(".quickItem > :first-child"));
  if (cover) return [button.parentElement, { scale: "0.975" }];
  if (button.matches("#library.grid .card, .coverChoice")) return [button, { scale: "0.965" }];
  if (button.matches(ROUND)) return [button, { scale: "0.9", filter: "brightness(0.85)" }];
  const scale = Math.max(0.94, 1 - 7 / (button.offsetWidth || 100));
  return [button, { scale: String(scale), filter: "brightness(0.86)" }];
}
function letGo(now) {
  if (!held) return;
  const { el, motion, since } = held;
  held = null;
  if (now === true) return motion.cancel();
  setTimeout(
    () => {
      const { scale, filter } = getComputedStyle(el);
      motion.cancel();
      el.animate([{ scale, filter, offset: 0 }], { duration: 520, easing: EASING });
    },
    Math.max(0, 170 - (performance.now() - since)),
  );
}
function press(button) {
  letGo();
  if (!button || button.disabled || prefs.motion === false) return;
  const [el, look] = pressLook(button);
  const motion = el.animate([{ ...look, offset: 1 }], { duration: 240, easing: PRESS, fill: "forwards" });
  held = { el, motion, since: performance.now() };
}
// A shortcut moves its button like a quick click does.
function pressByKey(button) {
  press(button);
  letGo();
}
document.addEventListener(
  "pointerdown",
  (e) => press(e.button ? null : e.target.closest?.("button")),
  true,
);
for (const type of ["pointerup", "pointercancel"]) window.addEventListener(type, () => letGo(), true);
window.addEventListener("blur", () => letGo());

const seek = $("#seek"),
  elapsed = $("#elapsed"),
  total = $("#duration");
let progressTimer,
  scrubbing = false;
function slider(el, value) {
  el.value = value;
  el.parentElement.style.setProperty("--at", (100 * el.valueAsNumber) / el.max + "%");
}
function displayTime(el, seconds) {
  const time = clockText(seconds);
  if (el.textContent !== time) el.textContent = time;
}
function drawProgress() {
  const duration = Number.isFinite(audioEl.duration) ? audioEl.duration : 0;
  seek.disabled = !duration;
  displayTime(total, duration || queue[position]?.d.sure || 0);
  if (!scrubbing) {
    displayTime(elapsed, audioEl.currentTime);
    slider(seek, duration ? (seek.max * audioEl.currentTime) / duration : 0);
  }
}
// Moves the bar a quarter of a screen pixel at a time, which looks continuous. Native
// media events still refresh the timestamps and handle seeks immediately.
function animateProgress() {
  clearTimeout(progressTimer);
  if (document.hidden || audioEl.paused || audioEl.ended || scrubbing) return;
  const duration = audioEl.duration;
  if (!Number.isFinite(duration) || !duration) return;
  const width = Math.max(1, seek.clientWidth - 12);
  slider(seek, (seek.max * audioEl.currentTime) / duration);
  const interval =
    (duration * 1000) / (width * 4 * devicePixelRatio * audioEl.playbackRate);
  progressTimer = setTimeout(
    animateProgress,
    Math.min(120, Math.max(16, interval)),
  );
}
audioEl.onplaying = animateProgress;
document.addEventListener("visibilitychange", animateProgress);
audioEl.ontimeupdate = audioEl.ondurationchange = drawProgress;
audioEl.onloadedmetadata = () => {
  if (startAt !== null) {
    // A song that had ended starts again.
    if (startAt < audioEl.duration - 1) audioEl.currentTime = startAt;
    startAt = null;
  }
  const song = queue[position];
  if (song && !song.remote && Number.isFinite(audioEl.duration)) {
    song.d.sure = audioEl.duration;
    document.querySelectorAll(".song[data-song]").forEach((el) => {
      if (visible[el.dataset.song]?.id === song.id)
        displayTime(el.querySelector(".length"), song.d.sure);
    });
  }
  drawProgress();
};
seek.oninput = () => {
  if (!Number.isFinite(audioEl.duration)) return;
  scrubbing = true;
  slider(seek, +seek.value);
  displayTime(elapsed, (audioEl.duration * seek.value) / seek.max);
};
seek.onchange = () => {
  if (Number.isFinite(audioEl.duration))
    audioEl.currentTime = (audioEl.duration * seek.value) / seek.max;
  scrubbing = false;
  drawProgress();
  animateProgress();
};
seek.onpointercancel = seek.onblur = () => {
  scrubbing = false;
  drawProgress();
  animateProgress();
};
audioEl.onemptied = () => {
  scrubbing = false;
  drawProgress();
};
drawProgress();

// The dot of the bar is a little larger while it is held.
const holdSeek = (on) => seek.parentElement.classList.toggle("held", on);
seek.addEventListener("pointerdown", (e) => {
  if (!e.button && !seek.disabled) holdSeek(true);
});
for (const type of ["pointerup", "pointercancel", "blur"])
  window.addEventListener(type, () => {
    holdSeek(false);
    // Letting go where the bar was picked up sends no change event.
    setTimeout(() => scrubbing && seek.onchange());
  });

prefs.volume = Math.round(prefs.volume / 2) * 2;
function volume() {
  setLoudness();
  const value = audioEl.muted ? 0 : prefs.volume;
  slider($("#volume"), value);
  $("#volume").title = Math.round(value) + "%";
  const state = value ? "mute" : "muted";
  if ($("#mute").dataset.icon !== state) {
    icon("mute", state);
    $("#mute").dataset.icon = state;
  }
  $("#mute").title = value ? "Mute" : "Unmute";
}
let volumeTipTimer;
function changeVolume() {
  volume();
  const tip = $("#volumeTip");
  tip.textContent = $("#volume").title;
  tip.classList.add("show");
  clearTimeout(volumeTipTimer);
  volumeTipTimer = setTimeout(() => tip.classList.remove("show"), 900);
}
$("#volume").oninput = (e) => {
  prefs.volume = +e.target.value;
  audioEl.muted = false;
  changeVolume();
};
$("#volume").onchange = save;
$(".sound").addEventListener(
  "wheel",
  (e) => {
    if (!e.deltaY || e.ctrlKey) return;
    e.preventDefault();
    const current = audioEl.muted ? 0 : prefs.volume;
    prefs.volume = Math.max(
      0,
      Math.min(100, Math.round(current / 2) * 2 - Math.sign(e.deltaY) * 2),
    );
    audioEl.muted = false;
    changeVolume();
    save();
  },
  { passive: false },
);
$("#mute").onclick = () => {
  if (!prefs.volume) {
    prefs.volume = 80;
    audioEl.muted = false;
    save();
  } else audioEl.muted = !audioEl.muted;
  changeVolume();
};
volume();

// Eased wheel scrolling. The browser drops its own when Windows animations are
// off, and Vinyra has a separate animation setting.
let glide = null;
function glideFrame(now) {
  if (!glide) return;
  const { el, side, max } = glide;
  // Something else moved the page, such as the scrollbar or a new page.
  if (!el.isConnected || Math.abs(el[side] - glide.shown) > 2) {
    glide = null;
    return;
  }
  // A frame's timestamp can be slightly older than the wheel event.
  const elapsed = Math.max(0, Math.min(50, now - glide.time));
  glide.time = now;
  const left = glide.to - glide.at;
  glide.at =
    Math.abs(left) < 0.5
      ? glide.to
      : glide.at + left * (1 - Math.exp(-elapsed / (glide.pace || 75)));
  el[side] = glide.at;
  glide.shown = el[side];
  glide.seen?.();
  if (glide.at === glide.to || glide.to > max()) {
    const { done } = glide;
    glide = null;
    done?.();
  }
  else requestAnimationFrame(glideFrame);
}
function scrollerFor(target, sideways, delta) {
  for (let el = target; el instanceof Element; el = el.parentElement) {
    const room = sideways
      ? el.scrollWidth - el.clientWidth
      : el.scrollHeight - el.clientHeight;
    const style = getComputedStyle(el);
    const at = sideways ? el.scrollLeft : el.scrollTop;
    if (
      room >= 1 &&
      /auto|scroll/.test(sideways ? style.overflowX : style.overflowY) &&
      (delta < 0 ? at > 0 : at < room - 1)
    )
      return el;
    // The sidebar, player and dialogs must not scroll the page behind them.
    if (style.position === "fixed") return;
  }
}
document.addEventListener(
  "wheel",
  (e) => {
    if (e.defaultPrevented || e.ctrlKey || prefs.motion === false) return;
    const sideways = e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY);
    const raw = sideways ? e.deltaX || e.deltaY : e.deltaY;
    const delta = raw * [1, 32, innerHeight][e.deltaMode];
    // Touchpads send small steps that are already smooth.
    if (Math.abs(delta) < 40) {
      glide = null;
      return;
    }
    const el = scrollerFor(e.target, sideways, delta);
    if (!el) return;
    e.preventDefault();
    const side = sideways ? "scrollLeft" : "scrollTop";
    const max = () =>
      sideways
        ? el.scrollWidth - el.clientWidth
        : el.scrollHeight - el.clientHeight;
    // The wheel takes over from a slide to the playing song.
    const same = glide?.el === el && glide.side === side && !glide.done;
    const from = same ? glide.to : el[side];
    const to = Math.max(0, Math.min(max(), from + delta));
    if (same) {
      glide.to = to;
      return;
    }
    glide = {
      el,
      side,
      max,
      to,
      at: el[side],
      shown: el[side],
      time: performance.now(),
    };
    requestAnimationFrame(glideFrame);
  },
  { passive: false },
);
updateNow();
renderLibrary();
// The first start with a file moves everything there.
if (prefs.lists.length || prefs.likes.length || prefs.saved) storeLibrary();
if (!fileReadable) tell("The file with your playlists could not be read. Vinyra uses its own copy for now.");
if (window.ipc?.postMessage) {
  const send = (action) => window.ipc.postMessage(action);
  const frame = $("#frame");
  $("#windowButtons").innerHTML = `<button data-action="min" title="Minimize"><svg viewBox="0 0 16 16"><path d="M2 8h12"/></svg></button>
    <button data-action="max" title="Maximize / Restore"><svg viewBox="0 0 16 16"><path d="M2.5 2.5h11v11h-11z"/><path d="M2.5 5.5h8v8h-8zM5 5V2.5h8.5V11H11"/></svg></button>
    <button data-action="close" title="Close"><svg viewBox="0 0 16 16"><path d="M3 3l10 10M3 13 13 3"/></svg></button>`;
  frame.onclick = (e) => {
    const action = e.target.closest("button")?.dataset.action;
    if (action) send(action);
  };
  frame.onmousedown = (e) => {
    if (e.button !== 0 || e.target.closest("button,#searchBox")) return;
    if (e.detail === 2) send("max");
    else {
      const { clientX: x, clientY: y } = e;
      frame.onmousemove = (move) => {
        if (!move.buttons) frame.onmousemove = null;
        else if (Math.hypot(move.clientX - x, move.clientY - y) > 3) {
          frame.onmousemove = null;
          send("drag");
        }
      };
    }
  };
  window.addEventListener("mouseup", () => (frame.onmousemove = null));
  for (const edge of ["n", "s", "e", "w", "ne", "nw", "se", "sw"]) {
    const handle = document.createElement("div");
    handle.className = "edge";
    handle.style.cursor = edge + "-resize";
    for (const side of edge)
      handle.style[{ n: "top", s: "bottom", w: "left", e: "right" }[side]] =
        "0";
    handle.style.width =
      edge.length === 2 ? "8px" : /[ns]/.test(edge) ? "100%" : "4px";
    handle.style.height =
      edge.length === 2 ? "8px" : /[ew]/.test(edge) ? "100%" : "4px";
    handle.onmousedown = (e) => {
      if (e.button === 0) send(edge);
    };
    document.body.append(handle);
  }
  document.documentElement.classList.add("desktop");
  send("ready");
}
