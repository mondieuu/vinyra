# Contributing to Vinyra

## Set up once

```powershell
winget install Git.Git
winget install Rustlang.Rustup
winget install OpenJS.NodeJS
git clone https://github.com/mondieuu/vinyra
cd vinyra
```

Rust works in two ways:

- **MSVC** (used by GitHub Actions): needs "Desktop development with C++" from the Visual Studio Build Tools.
- **GNU** (no Build Tools): `rustup default stable-x86_64-pc-windows-gnu`

To keep your real email out of commits, use GitHub's private address (GitHub › Settings › Emails).

## Build and test

```powershell
powershell -ExecutionPolicy Bypass -File installer\portable.ps1   # dist\Vinyra.exe
cargo test
npm install --no-save --no-package-lock jsdom                     # once
node tests/library.cjs
```

If antivirus software reports the file as in use, set `$env:CARGO_TARGET_DIR = "C:\rust-target"`.

`Cargo.lock` keeps some packages at older versions so the GNU toolchain can build them. Do not run `cargo update` without a reason.

To see the first launch again without touching your own library, set `$env:VINYRA_TOOLS` to an empty folder and start Vinyra from that terminal.

## Change something

1. Get the latest state: `git pull`
2. Make the change and run the tests.
3. Small fixes can go straight to `main`. Use a branch and a pull request for larger ones.

GitHub builds and tests every push to `main` and every pull request (**Check**).

## Publish a release

1. Add a section for the version to [CHANGELOG.md](CHANGELOG.md) and update [ROADMAP.md](ROADMAP.md). The section becomes the release notes.
2. Open the exe once and download a song with it.
3. Commit, then run:

```powershell
powershell -ExecutionPolicy Bypass -File installer\publish-release.ps1 1.3.0
```

The script checks the version, runs the Rust tests and pushes a commit and a `v1.3.0` tag. GitHub Actions (**Release**) then builds `Vinyra.exe` and publishes it. It is the only file of a release.

Use 1.3.**1** for fixes, 1.**4**.0 for new features and **2**.0.0 for changes that break something.

## Where things are

| File | What it does |
| --- | --- |
| `src/index.html` | Downloads page and first-launch setup |
| `src/library.js`, `src/library.css` | Library, player and design |
| `src/desktop.rs`, `src/desktop/` | App window, its position and the taskbar buttons |
| `src/server.rs` | Local server the page talks to, and running downloads |
| `src/server/` | Library scan, tag cache, library file and backups, covers, last played song, Jellyfin |
| `src/downloader.rs` | Links, lists, downloads, tags and file checks |
| `src/matcher.rs` | Choosing the right recording |
| `src/tools.rs` | Downloading and updating yt-dlp and FFmpeg |
| `src/updater.rs` | Looking for a new version |
| `src/main.rs` | Start and command line |
| `src/loader.rs` | WebView2 loader for the GNU toolchain (MSVC links it in) |
| `installer/portable.ps1` | Builds the single exe |
| `installer/publish-release.ps1` | Publishes a release |
| `tests/` | Interface test and source size count |

Vinyra is Rust for files, network and Windows, and plain HTML, CSS and JavaScript in WebView2 for the interface. Everything ships inside the exe. Older code has Turkish names and comments; new code is in English.
