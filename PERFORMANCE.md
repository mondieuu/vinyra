# Vinyra desktop performance

The biggest change was limiting the number of song rows in the page. On a 5,001-track library the first view went from 67,845 elements to 3,054. The full list remains available for playback, navigation, selection and playlist operations.

## Windows measurements

The table uses the matched pair of runs with Windows private working set counters enabled. CPU is the process tree's share of all 12 logical processors over each sampling interval. RAM is one snapshot of resident private pages about three seconds into each phase. It excludes shared pages and GPU memory. Numbers are rounded.

| Phase | CPU before | CPU after | Private RAM before | Private RAM after |
| --- | ---: | ---: | ---: | ---: |
| Downloads page after scan | 0.02% | 0.15% | 137 MiB | 131 MiB |
| Playing a local WAV | 3.36% | 0.63% | 191 MiB | 167 MiB |
| Scrolling Songs | 10.18% | 4.42% | 500 MiB | 226 MiB |
| Stationary after scrolling | 0.03% | 0.03% | 542 MiB | 311 MiB |

Initial idle CPU was slightly higher in both optimized runs. The difference is less than 0.2 percentage points in these short tests. Memory remained elevated immediately after browsing. A longer session is needed to characterize retention over time.

## Test conditions

- Windows x64 portable builds running the desktop app with isolated profiles. The measured tree included the launcher, Rust executable and WebView2 descendants, eight processes at idle and nine during playback and browsing. The test driver ran separately.
- Each profile scanned 5,000 synthetic MP3s with 500 album names, 100 artists and identical embedded PNG artwork, plus a 90-second, 44.1 kHz mono WAV. Shared artwork favors cache reuse. Distinct large covers, network access and other audio formats can change the results.
- The 1,196 × 899 WebView displayed Downloads for about 7.5 seconds and played audio for about 7.5 seconds. Playback paused before opening Songs. After the list settled, the test scrolled about 12,800 CSS pixels over eight seconds and rested for 5.5 seconds.
- The driver sampled Windows process CPU times and working sets approximately every 350 ms. Opening time ran from the Songs click through layout and two animation frame callbacks. Scrolling callbacks measure page responsiveness, not physical display frames.

| Metric across repeated runs | Before (3 runs) | After (2 runs) |
| --- | ---: | ---: |
| Open Songs | 875–885 ms | 13–14 ms |
| Rows mounted on open | 5,001 | 17 |
| Animation frame callbacks during scroll | 140–142 | 1,321 |
| Frame intervals over 25 ms | 138–139 | 0 |
| Playback CPU | 3.24–3.36% | 0.47–0.63% |
| Scrolling CPU | 9.72–10.18% | 3.97–4.42% |
| Sum of working sets while scrolling, including shared pages | 872–880 MiB | 590–601 MiB |

## 10,000 songs (25 December 2026)

A synthetic folder with 4,000 MP3, 3,000 Opus, 1,500 M4A, 1,000 FLAC and 500 WAV files of 4 seconds, 1,000 albums, 300 artists and a different 1000 × 1000 cover of about 1 MB for each album (12 GB). The page ran in headless Microsoft Edge with the Vinyra server, because the current WebView2 refuses remote debugging. Each version ran twice. The numbers are ranges over all four runs, because the versions did not differ in speed.

| What | Result |
| --- | ---: |
| First start, all tags read | 6.1–8.6 s |
| Later starts | 0.9 s |
| Open Songs | 17–21 ms |
| Open Albums (1,000 cards) | 238–325 ms |
| Open Artists | 55–79 ms |
| Search while typing | 2–12 ms |
| Frames over 25 ms while scrolling Songs for 6 s | 0–3 |
| Frames over 25 ms while scrolling Albums for 8 s | 4–25 |
| Private memory of the page while scrolling Albums | 369–387 MiB |
| The same, 10 s after long browsing | 81–86 MiB |
| Private memory of `Vinyra.exe` | 12–27 MiB |

In the real window, minimizing brought the page from 52 to 2 MiB (before the change it stayed at 41 MiB). Not measured: hours of use, playback while minimized, and downloads.

Limits of the caches:

| Cache | Limit |
| --- | --- |
| Small covers, `tools\data\thumbs` | 256 MB, the ones not used for the longest time go first. 1,000 albums used 175 MB. |
| Chosen playlist covers, `tools\data\covers` | Removed a month after they were made when no playlist or backup uses them |
| Known songs, `songs.json` | All songs, and the newest 500 missing files of the music folder |
| Online covers and other browser files | 64 MB (`--disk-cache-size`) |
| Answers of the music catalogs | 8 MB and 30 minutes, in memory |
| Album pages with their missing songs | 60 albums or 750 KB |
| Official covers while downloading | The last 8, in memory |

## Implementation

Lists over 120 tracks render the viewport plus ten rows on either side. Overlapping rows retain their DOM nodes. Offscreen selections and queue entries use the full library model. Matching embedded front covers reuse an image URL. Playback progress updates follow the slider's physical pixel travel and stop when the page is hidden. Hover durations and easing are unchanged.

Added on 2026-12-24 and not measured yet: lists load 192-pixel covers and cards 480-pixel ones, made once with Windows Imaging and kept in `tools\data\thumbs`. Tags are kept in `songs.json`, so a start only reads new and changed files. Official covers are fetched while the song downloads. yt-dlp's faster lookup modes were tried and rejected: they gave a video's sound instead of Opus or failed with a bot check.

Keep Rust for the file, network and Windows layers and JavaScript for the interactive view. Changing language percentages alone will not reduce the WebView2 baseline. The next useful simplification is to move the remaining inline download scripts and styles into separate files and consolidate duplicate style rules, with visual regression tests.
