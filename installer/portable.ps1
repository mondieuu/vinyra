# Builds Vinyra.exe: a single file that runs without installing or unpacking anything.
param([string]$OutputFile = "dist/Vinyra.exe")
$ErrorActionPreference = "Stop"
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    cargo build --release --locked
    if ($LASTEXITCODE) { throw "Release build failed" }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
    New-Item -ItemType Directory -Force (Split-Path $OutputFile -Parent) | Out-Null
    Copy-Item -LiteralPath (Join-Path $target "release/vinyra.exe") -Destination $OutputFile -Force
    & "$PSScriptRoot/set-icon.ps1" -Exe $OutputFile
} finally {
    Pop-Location
}
