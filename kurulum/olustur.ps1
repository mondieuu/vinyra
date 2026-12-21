# Vinyra kurulum dosyasini uretir: programi derler, gerekli araclari toplar,
# Inno Setup ile "cikti\Vinyra-Kurulum-x.y.z.exe" dosyasini olusturur.
# Gerekenler: Rust, Inno Setup 6, yt-dlp ve FFmpeg (winget ile ya da PATH'te).
# Not: Resmi kurulum dosyasini GitHub Actions uretir; bu betik yalnizca yerel deneme icindir.
# Kullanim:  powershell -ExecutionPolicy Bypass -File kurulum\olustur.ps1
$ErrorActionPreference = "Stop"
$proje = Split-Path $PSScriptRoot -Parent
Set-Location $proje

$surum = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$hedef = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $proje "target" }

Write-Host "1/4 Program derleniyor ($surum)..."
cargo build --release
if ($LASTEXITCODE) { throw "Derleme basarisiz" }

Write-Host "2/4 Dosyalar toplaniyor..."
$dagitim = Join-Path $proje "dagitim"
Remove-Item -Recurse -Force $dagitim -ErrorAction SilentlyContinue
Remove-Item (Join-Path $proje "cikti\*.exe") -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$dagitim\lisanslar" | Out-Null
Copy-Item "$hedef\release\vinyra.exe" $dagitim
Copy-Item "kaynaklar\vinyra.ico" $dagitim

# WebView2Loader.dll: wry'nin kullandigi webview2-com-sys paketinden
$kargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$kayit = Get-ChildItem "$kargo\registry\src" -Directory
$yukleyici = $kayit | ForEach-Object { Get-ChildItem $_.FullName -Directory -Filter "webview2-com-sys-*" } |
    Sort-Object Name -Descending | Select-Object -First 1
Copy-Item (Join-Path $yukleyici.FullName "x64\WebView2Loader.dll") $dagitim

$paketler = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages"
# Araclar once winget paket klasorunde, yoksa PATH'te aranir
$ytdlp = Get-ChildItem $paketler -Directory -Filter "yt-dlp.yt-dlp*" -ErrorAction SilentlyContinue | Select-Object -First 1
$ytdlpExe = if ($ytdlp) { Join-Path $ytdlp.FullName "yt-dlp.exe" } else { (Get-Command yt-dlp.exe -ErrorAction SilentlyContinue).Source }
if (-not $ytdlpExe) { throw "yt-dlp bulunamadi: winget install yt-dlp.yt-dlp" }
Copy-Item $ytdlpExe $dagitim

$ff = Get-ChildItem $paketler -Directory -Filter "Gyan.FFmpeg*" -ErrorAction SilentlyContinue | Select-Object -First 1
$ffbin = if ($ff) {
    $k = Get-ChildItem $ff.FullName -Directory | Where-Object { Test-Path (Join-Path $_.FullName "bin\ffmpeg.exe") } | Select-Object -First 1
    Join-Path $k.FullName "bin"
} else { Split-Path -Parent (Get-Command ffmpeg.exe -ErrorAction SilentlyContinue).Source }
if (-not $ffbin -or -not (Test-Path "$ffbin\ffprobe.exe")) { throw "FFmpeg bulunamadi: winget install Gyan.FFmpeg" }
Copy-Item "$ffbin\ffmpeg.exe", "$ffbin\ffprobe.exe" $dagitim
$fflisans = Join-Path (Split-Path -Parent $ffbin) "LICENSE"
if (Test-Path $fflisans) { Copy-Item $fflisans "$dagitim\lisanslar\FFmpeg-LICENSE.txt" }
@"
Vinyra su ucretsiz araclari kullanir:

yt-dlp      https://github.com/yt-dlp/yt-dlp      Lisans: Unlicense (kamu malı)
FFmpeg      https://ffmpeg.org                    Lisans: GPL v3 (bkz. FFmpeg-LICENSE.txt)
            Windows derlemesi: https://www.gyan.dev/ffmpeg/builds/
WebView2    Microsoft Edge WebView2 (WebView2Loader.dll), Microsoft'un dagitim izniyle
"@ | Set-Content -Encoding utf8 "$dagitim\lisanslar\OKUBENI.txt"

Write-Host "3/4 Inno Setup araniyor..."
$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 bulunamadi: winget install JRSoftware.InnoSetup" }

Write-Host "4/4 Kurulum dosyasi olusturuluyor..."
& $iscc "/DKaynak=$dagitim" "/DSurum=$surum" "kurulum\vinyra.iss"
if ($LASTEXITCODE) { throw "Inno Setup basarisiz" }
Get-ChildItem (Join-Path $proje "cikti") -Filter "*.exe" | ForEach-Object { "{0}  {1:N1} MB" -f $_.FullName, ($_.Length / 1MB) }
