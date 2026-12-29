# Project status

Last updated: 29 December 2026

Vinyra should let you find a song, get the right recording with good details, and play it offline from one library. The player must stay quick even when an online service is slow or down.

## Now

**Vinyra is portable since 1.3.0.** Since 1.4.0 it also keeps nothing in AppData. What it contains is in the [changelog](CHANGELOG.md).

| Area | Status |
| --- | --- |
| Player and library | Done |
| Playlists, likes, undo, backups | Done |
| Downloads from YouTube, Spotify, Apple Music and Deezer links | Done. Spotify links stop at 100 songs, the rest can be pasted. Apple Music and Deezer are new in 1.5.0. |
| Album pages and missing songs | Done |
| Limits for every cache, and a library of 10,000 songs | Done, see [PERFORMANCE.md](PERFORMANCE.md) |
| First-launch setup and tools folder | New in 1.3.0 |
| Portable exe as the only download | New in 1.3.0 |
| Search for new music, order of services, playing a selection, hiding singles, large covers | New in 1.5.0 |
| Jellyfin sync | New in 1.7.0. Tested with a stand-in server, not yet with every Jellyfin version. |
| Automatic app updates | Vinyra replaces its own exe after asking. New in 1.5.0, first used by the version after it. |

## Known limits

- The exe is not signed, so Windows warns the first time it is opened.
- 1.2.0 and 1.2.1 cannot update themselves to 1.3.0.
- A music folder inside OneDrive also uploads the `tools` folder. Choose another folder to avoid that.
- Spotify has no open search, so the search bar asks Deezer, Apple Music and YouTube Music. Spotify links work as before.
- Apple Music allows about 20 questions in a minute. After that its results are missing for a moment.
- Versions up to 1.4.0 still have to be replaced by hand once.
- YouTube changes often. When downloads stop working, a yt-dlp update usually fixes it.
- Automated tests do not cover real sound, real downloads or how animations look.

## Next

1. **Library export.** Move playlists, likes and chosen covers to another computer.
2. **More languages.**

An iPhone version was looked at and set aside for now.

## History

| When | What |
| --- | --- |
| Before 1.2.0 | A command-line tool that downloaded song lists with yt-dlp and FFmpeg |
| 1.2.0 | Desktop window, installer and automatic updates |
| After 1.2.0 | Library and player, playlists, album pages, matching by title, artist and duration, new design, English interface |
| 1.3.0 | Portable exe, first-launch setup, pinned albums, library file with backups |
