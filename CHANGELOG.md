# Changelog

## 1.7.0

- **Jellyfin:** connect your own Jellyfin server in Settings. Its songs appear in your library with their albums and artists and play from the server, without downloading them. They can be searched, liked and added to playlists like your own.
- **Sending:** Vinyra can also send your songs to the server, after every download too. Downloading all songs of the server is possible, but off at first. Before the first sync a window shows how many songs would be copied each way.
- Songs are sent by copying them into Jellyfin's music folder, because Jellyfin cannot receive songs over its web address. This computer needs access to that folder, such as a shared folder.
- Syncing never deletes anything. A song you delete on one side stays on the other and does not come back, unless you ask for it.

## 1.6.0

- **Links of single YouTube videos** can be pasted into the download box again, for music that is only an ordinary video. The picture of the video becomes the cover.
- **Downloaded songs play in the live search:** a song you have keeps its place there, on the search page and on the page of an artist, with a tick and a play button. It can be played as soon as it is downloaded.
- **Songs you already have** are marked "Downloaded" in the download list, can be played there and are not downloaded again. They still join the playlist of the link. Another format or another version of the song is downloaded.
- **Artists and albums in Downloads are links:** click an artist to open their page in the live search, or an album to open it from your library or, when you do not have it, from the live search.

## 1.5.0

- **Search for new music:** the search bar also finds songs, albums and artists you do not have, on Deezer, Apple Music and YouTube Music. Pick songs with Ctrl+click or open a whole album and download from there. A small record turns while it searches. A song that several services have is shown once.
- **Apple Music and Deezer links** work: albums and playlists.
- The download box takes only playlist and album links, and songs copied in the Spotify desktop app. Single songs are found in the search bar. TXT files can no longer be dropped on the window.
- **Songs copied in Spotify:** two songs with the same name are both listed, and songs from your computer are found by their name. A song that is in the list twice is named, and a link that could not be opened is counted, can be tried again and stays after the download.
- **Songs to check:** when a match is not certain, the Download button is yellow and a window shows these songs before the download. Use the closest match, choose another version or remove them. The window closes after the last one, then Download starts the download, and an uncertain match is never downloaded under the wrong name.
- The page of a single no longer offers to download the full album.
- **Hide singles:** a switch beside the sorting of Albums hides albums that came out as a single. An album of which you only have one song stays.
- **Play a selection:** select songs with Ctrl or Shift and press Play. Only those play, and shuffle and repeat stay among them.
- The sound wave above the position bar is gone.
- When the app window cannot be opened at once, Vinyra tries again for a few seconds instead of closing with an error.
- Searching ignores capital and Turkish letters, apostrophes and dots. When nothing fits exactly, it also finds words with another ending or one wrong letter.
- **Cancel one song:** click the turning download button beside a song, or right-click it. The other songs go on.
- Album and playlist pages show their total time.
- **Order of services** in Settings chooses whose covers and song details are used.
- **Updates:** from this version on, Vinyra downloads its new version, puts it in the place of the old one and restarts, after you click Update. Versions up to 1.4.0 have to be replaced by hand once: download `Vinyra.exe` and put it in the place of the old one. Your library stays.
- Click the cover of a playlist or album to see it in full quality. Click the cover of the playing song to enlarge it into the side panel.
- An artist has one spelling everywhere, also when services write the name differently.
- Albums with more than 25 songs are found completely on Deezer.
- Changing the music folder asks what to do with Vinyra's `tools` folder: move it, or download the tools again in the new folder. Playlists come along either way.
- The setting "Let me choose the version" is gone. "Find another version" is still in the right-click menu.
- Files are named after the real song ("Artist - Title"), not after the words you typed. If the song's details are not known, the YouTube title is used.
- Choosing two songs with the same search words, such as "Ahiyan" twice, no longer replaces the first song in the download list.
- Albums with missing songs no longer show a blurry cover. The cover in your own files is used first, and online covers are loaded in the size that is shown.
- Right-click a song and choose "Show in File Explorer" to see its file.
- Switching between grid and list moves the corners and the orange border of the covers smoothly.
- A song that is on two albums can be downloaded for both. Each album gets its own file with its own cover, and neither replaces the other.
- Small covers use at most 256 MB on the disk. Covers of songs you no longer have are removed.
- The list of known songs forgets old deleted files, and the browser part keeps at most 64 MB of online covers.
- A minimized window gives back memory it does not need.
- Covers of playlists are loaded in the size that is shown.
- Album pages that were looked up in the last half hour open without asking the internet again.
- A different recording with the same name no longer replaces the file you already have.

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
