param([string]$OutputFile = "dist/Vinyra.exe")
$ErrorActionPreference = "Stop"
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    cargo build --release --locked
    if ($LASTEXITCODE) { throw "Release build failed" }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
    $release = (Resolve-Path (Join-Path $target "release")).Path
    $loader = Get-ChildItem "$release/build/webview2-com-sys/*/out/x64/WebView2Loader.dll","$release/build/webview2-com-sys-*/out/x64/WebView2Loader.dll" -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (!$loader) {
        # The MSVC toolchain links it in, so it is only in the package itself.
        $cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE/.cargo" }
        $loader = Get-ChildItem "$cargo/registry/src/*/webview2-com-sys-*/x64/WebView2Loader.dll" -ErrorAction SilentlyContinue | Select-Object -First 1
    }
    if (!$loader) { throw "Missing x64 WebView2 loader" }
    Copy-Item -LiteralPath $loader.FullName -Destination $release -Force
    & "$PSScriptRoot/set-icon.ps1" -Exe (Join-Path $release "vinyra.exe")
    $env:VINYRA_LOADER = $loader.FullName
    $env:VINYRA_EXE = Join-Path $release "vinyra.exe"
    $env:VINYRA_BUILD = (Get-FileHash $env:VINYRA_EXE).Hash.Substring(0,16) + (Get-FileHash $env:VINYRA_LOADER).Hash.Substring(0,16)
    New-Item -ItemType Directory -Force dist | Out-Null
    rustc --edition 2021 -O -C strip=symbols installer/portable.rs -o $OutputFile
    if ($LASTEXITCODE) { throw "Portable build failed" }
    & "$PSScriptRoot/set-icon.ps1" -Exe $OutputFile
} finally {
    Pop-Location
}
