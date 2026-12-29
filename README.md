<p align="center"><img src="assets/vinyra-128.png" width="96" alt="Vinyra"></p>

<h1 align="center">Vinyra</h1>

<p align="center">A Windows music player and downloader for people who keep their own files.<br>
One portable exe. No account, no installer.</p>

<p align="center"><a href="https://github.com/mondieuu/vinyra/releases/latest"><b>Download Vinyra.exe</b></a> ·
<a href="CHANGELOG.md">What's new</a> · <a href="ROADMAP.md">Project status</a> · <a href="CONTRIBUTING.md">Contributing</a></p>

Paste a Spotify or YouTube link, or type a song name. Vinyra finds the right recording, saves it with its title, artist, album and cover, and plays it from your own library, also offline.

## Get started

1. Download **Vinyra.exe** from the [latest release](https://github.com/mondieuu/vinyra/releases/latest) and put it anywhere you like.
2. Open it. Windows may warn about an unknown publisher, because the file is not signed. **More info › Run anyway** opens it.
3. Choose where your songs should be saved. The default is `Music\Vinyra`.
4. Click **Download and start**. Vinyra gets the two free tools it needs, yt-dlp and FFmpeg (about 60 MB, or 145 MB on Windows versions that cannot open 7z files), checks them with SHA-256 and saves them in a `tools` folder inside your music folder.

Vinyra needs the tools, so it opens once they are there. It checks them at every opening and shows this window again when one is missing or does not work.

Vinyra needs Windows 10 or 11 (64-bit) and Microsoft's **WebView2**, which they normally include.

### Where things are

| What | Where |
| --- | --- |
| Songs | The folder you chose |
| yt-dlp, FFmpeg, FFprobe | `tools` in the folder you chose first |
| Playlists, likes, settings, covers | `tools\data` in the same folder |

**Do not delete the `tools` folder** if you want to keep your playlists and likes. Vinyra puts nothing in AppData; only the place of the `tools` folder is remembered in the registry, under `HKEY_CURRENT_USER\Software\Vinyra`. Versions up to 1.3.3 used AppData. Newer ones move those files into `tools\data` at the first start and remove the old folders.

Changing the music folder in Settings does not move your songs. Vinyra asks what to do with its `tools` folder: **Move and restart** takes it along, **Download again** gets new tools in the new folder. Your playlists come along either way, at the next start, so do not delete the old folder before that. If the new folder already has a Vinyra library, that one is kept as `tools\data-old-1`.

**Updates:** the tools update themselves in the background. When a new Vinyra is out, the app asks, replaces its own exe and restarts; your library stays. Versions up to 1.4.0 have to be replaced by hand once. **To remove Vinyra**, delete the exe and the folders above that you no longer want.

**Coming from 1.2?** That version had an installer and does not update to this one by itself. Download the exe, then uninstall the old version in Windows Settings. If you use its copies of yt-dlp and FFmpeg, Vinyra then asks to download them again.

## Download songs

1. Open **Downloads** with the button beside the search bar. Paste the link of a playlist, an album or a YouTube video, then press Enter. Songs selected in the Spotify desktop app with Ctrl+A and copied with Ctrl+C can be pasted too. For any other single song, type its name in the **search bar** and download it from there.
2. Check the list. **Ready** means title, artist and duration fit. **Check** means the closest match may be another song. The buttons beside the status choose another version or remove the song. Before the download, a window shows all songs to check once more.
3. Click **Download**. Up to 25 songs download at a time, and each can be played as soon as it is done.

- **Formats:** Opus (default), MP3, M4A, FLAC and WAV. Opus is YouTube's best sound, saved without converting it. FLAC and WAV make larger files, not better sound.
- **Explicit versions** are preferred over clean and radio edits.
- **Cancel one song** with the turning download button beside it, or by right-clicking it. The others go on.
- **Failed songs** are tried once more at the end. After that, **Retry failed songs** appears.
- **Playlists** are also saved in your library with their name, description, cover and order. Turn the switch to **Just download** if you do not want that.
- **Albums** are pinned next to your playlists.

| Link | Works |
| --- | --- |
| YouTube and YouTube Music | Playlists, albums and single videos. The picture of a video becomes its cover. An automatic mix only gives the video in its link. |
| Spotify | Albums, public playlists and copied songs. Only names, covers and order come from Spotify; the sound comes from YouTube. |
| Apple Music, Deezer | Albums and public playlists. The sound comes from YouTube. |

**Spotify playlists over 100 songs:** Spotify's public page stops at 100. Paste the playlist link, then select its songs in the Spotify desktop app with Ctrl+A, copy them with Ctrl+C and paste them into Downloads too. They join the same playlist.

## Your library

- **Home, Songs, Albums, Artists, Liked songs** and your own playlists. Everything can be sorted and searched.
- **Playlists:** drag songs in, change the order by dragging, or use **Add songs**. A playlist can hold a song several times. Right-click one to edit its name, description or cover.
- **Pin albums** next to your playlists with the pin on the album page.
- **Missing songs:** an album page also shows the songs you do not have, found on Deezer or Apple. Download one, or the rest together.
- **Hide singles** beside the sorting of Albums hides albums that came out as a single. An album of which you only have one song stays.
- **Play a selection:** select songs with Ctrl or Shift and press **Play**. Shuffle and repeat stay among them.
- **Undo:** Ctrl+Z brings back playlist changes and also deleted songs, which go to the Recycle Bin.
- **Playback** fades on pause and resume. Vinyra opens again with the last song and its position.
- **Backups:** the library file has up to seven daily backups. Songs keep their playlists when you rename or move their files inside the music folder.

| Key | Does |
| --- | --- |
| Space | Play or pause |
| Ctrl+K / Ctrl+F | Search the library / find on the page |
| Ctrl+click, Shift+click | Select songs |
| Ctrl+A / Ctrl+D | Select all / clear the selection |
| Ctrl+C / Ctrl+V | Copy songs / paste them into a playlist |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| F5 | Refresh the page |
| Ctrl+Q | Quit |

## Jellyfin

Vinyra plays the songs on your own [Jellyfin](https://jellyfin.org) server like your own, without downloading them, and can send your songs there.

Open **Settings › Jellyfin** and sign in with the address of the server, your user name and your password. The songs of the server then appear in your library. They need a connection to the server. New ones are looked for when Vinyra opens and every ten minutes.

**To send your songs to Jellyfin**, enter its **music folder** as this computer sees it, such as `\\server\music` or `Z:\Music`, and click **Sync now**. Jellyfin cannot receive songs over its web address, so Vinyra copies them into this folder, sorted by artist and album. **Download all songs from Jellyfin** copies the other way, for listening offline.

- The first sync shows how many songs would be copied. After that, Vinyra syncs when it opens and after every download. **Sync by itself** turns this off.
- A song is the same on both sides when title, artist, album and duration fit.
- **Nothing is ever deleted.** A song you delete on one side stays on the other and does not come back. **Bring back deleted songs** in the sync window copies it again.
- Songs in formats Vinyra does not play, such as OGG Vorbis or WMA, stay on the server.
- Only an administrator of the server can start its library scan. For other users, sent songs appear after the next scan of the server.
- The password is not saved. The sign-in is encrypted for your Windows user, so on another computer you sign in again. Use an `https://` address when the server is not in your own network.

## Song lists and command line

A list has one song or link per line, with an optional format at the end:

```text
tarkan kuzu kuzu mp3
mfö ele güne karşı flac
# this line is skipped
https://open.spotify.com/album/...
```

```powershell
.\Vinyra.exe example-list.txt                 # download a list as Opus
.\Vinyra.exe example-list.txt -f mp3 -q 320K  # as 320 kbps MP3
.\Vinyra.exe example-list.txt -o D:\Music     # into another folder
.\Vinyra.exe example-list.txt --dry-run       # only show what would be found
.\Vinyra.exe --help                           # all options
```

## Build it yourself

```powershell
powershell -ExecutionPolicy Bypass -File installer\portable.ps1   # makes dist\Vinyra.exe
```

You need [Rust](https://rustup.rs). See [CONTRIBUTING.md](CONTRIBUTING.md) for the setup, the code and releases.

Vinyra uses [yt-dlp](https://github.com/yt-dlp/yt-dlp) and [FFmpeg](https://ffmpeg.org) ([Windows build by gyan.dev](https://www.gyan.dev/ffmpeg/builds/)). It does not contain them. Only download content you have the right to download.
