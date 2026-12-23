# Changelog

## 1.4.0

- Vinyra no longer uses AppData. Playlists, likes, settings and covers are in `tools\data` inside your music folder. Files from older versions are moved there at the first start.
- `Vinyra.exe` runs directly instead of unpacking a copy of itself for every version. The old copies are removed.
- The download tools are required: the window that gets them stays until they work.

## 1.3.3

- The window for missing download tools has no Later button anymore.

## 1.3.2

- Vinyra checks its download tools at every opening and shows a window when one is missing or does not work. Before, choosing Later once turned this off for good.
- The "Update available" card is shown on every page, not only on Downloads.

## 1.3.1

- The download tools arrive much faster: a smaller FFmpeg file from a faster server, and both tools at the same time.
- Songs can be added while the tools download. They wait and then start by themselves.
- The "tools are missing" box is gone. Tool progress and new versions are shown on small cards at the top right of Downloads.

## 1.3.0

The first portable release: one `Vinyra.exe`, without an installer.

**If you have 1.2.0 or 1.2.1:** it does not update to this version by itself. Download the exe, then uninstall the old version in Windows Settings. Your songs are kept.

### New
- First-launch window that asks where songs are saved and downloads yt-dlp and FFmpeg into a `tools` folder there.
- A full music library: Home, Songs, Albums, Artists, Liked songs, playlists, search and sorting.
- A player with shuffle, repeat, smooth pause and resume, a sound wave and taskbar controls.
- Playlists with drag and drop, copies of songs, own covers and descriptions, and undo.
- Albums can be pinned next to playlists. Album pages show and download the songs you are missing.
- Playlist links open into a list that you can check before downloading, and become playlists in the library.
- Library file with daily backups. Playlists follow files that were renamed or moved.

### Changed
- The whole app is in English.
- Opus is the default format, and up to 25 songs download at a time.
- Better matching by title, artist and duration, with explicit versions first.
- Vinyra tells you when a new version is out, instead of installing it.
- Long lists, covers and starts are faster. See [PERFORMANCE.md](PERFORMANCE.md).

### Removed
- The Windows installer and automatic app updates.
- Video downloads.

## 1.2.1

- YouTube's category is no longer saved as the genre of a song.

## 1.2.0

- First version on GitHub: song lists, YouTube and Spotify playlists, desktop window, installer and automatic updates.
