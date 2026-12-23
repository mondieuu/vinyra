# Project status

Last updated: 24 December 2026

Vinyra should let you find a song, get the right recording with good details, and play it offline from one library. The player must stay quick even when an online service is slow or down.

## Now

**Vinyra is portable since 1.3.0.** Since 1.4.0 it also keeps nothing in AppData. What it contains is in the [changelog](CHANGELOG.md).

| Area | Status |
| --- | --- |
| Player and library | Done |
| Playlists, likes, undo, backups | Done |
| Downloads from YouTube and Spotify | Done. Spotify links stop at 100 songs, the rest can be pasted. |
| Album pages and missing songs | Done |
| First-launch setup and tools folder | New in 1.3.0 |
| Portable exe as the only download | New in 1.3.0 |
| Automatic app updates | Removed with the installer. The app shows when a new version is out. |

## Known limits

- The exe is not signed, so Windows warns the first time it is opened.
- 1.2.0 and 1.2.1 cannot update themselves to 1.3.0.
- A music folder inside OneDrive also uploads the `tools` folder. Choose another folder to avoid that.
- YouTube changes often. When downloads stop working, a yt-dlp update usually fixes it.
- Automated tests do not cover real sound, real downloads or how animations look.

## Next

1. **Connect Spotify.** Read playlists of any length from only their link, through Spotify's official connection. It needs a Spotify Premium account and a free Client ID.
2. **Portable updates.** Let Vinyra replace its own exe after asking.
3. **Large libraries.** Test 10,000 files in mixed formats with different covers, and memory after long use.
4. **Library export.** Move playlists, likes and chosen covers to another computer.
5. **Sidebar choices.** Choose which tabs are shown and in what order.
6. **Order of sources.** Choose which service comes first for covers and song details.
7. **New songs in search.** Show songs you do not have in the search bar and download them there.
8. **More links.** Apple Music and Deezer.
9. **More languages.**

An iPhone version was looked at and set aside for now.

## History

| When | What |
| --- | --- |
| Before 1.2.0 | A command-line tool that downloaded song lists with yt-dlp and FFmpeg |
| 1.2.0 | Desktop window, installer and automatic updates |
| After 1.2.0 | Library and player, playlists, album pages, matching by title, artist and duration, new design, English interface |
| 1.3.0 | Portable exe, first-launch setup, pinned albums, library file with backups |
