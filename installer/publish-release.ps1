# Publishes a new Vinyra version. Anyone who can write to the repository can use it:
#   powershell -ExecutionPolicy Bypass -File installer\publish-release.ps1 1.4.0
#
# 1. Checks that you are on a clean main branch and gets the latest state from GitHub.
# 2. Checks that the version is new and higher than the last one.
# 3. Changes the version in Cargo.toml and Cargo.lock and runs the tests (if Rust is installed).
# 4. Pushes the commit "Vinyra 1.4.0" and the tag "v1.4.0" together.
# GitHub Actions then builds the portable Vinyra.exe and adds it to the release page.
param([Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

function Invoke-Git {
    git @args
    if ($LASTEXITCODE) { throw "git $args failed." }
}

$branch = git rev-parse --abbrev-ref HEAD
if ($branch -ne "main") { throw "Releases are only published from main (now: $branch)." }
if (git status --porcelain) { throw "There are uncommitted changes. Commit them first." }
if (!(Select-String CHANGELOG.md -Pattern "^## $([regex]::Escape($Version))\b")) { throw "CHANGELOG.md has no section for $Version." }

Write-Host "Getting the latest state from GitHub..."
Invoke-Git fetch origin --tags
Invoke-Git pull --ff-only origin main

$old = (Select-String Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
if ([version]$Version -le [version]$old) { throw "The new version ($Version) must be higher than $old." }
$last = git tag --list "v*" | ForEach-Object { try { [version]$_.Substring(1) } catch { } } | Sort-Object -Descending | Select-Object -First 1
if ($last -and [version]$Version -le $last) { throw "v$Version must be higher than the last release (v$last)." }
if (git ls-remote --tags origin "refs/tags/v$Version") { throw "v$Version is already published." }

$utf8 = New-Object Text.UTF8Encoding $false
$toml = [IO.File]::ReadAllText("$PWD\Cargo.toml")
$toml = ([regex]'(?m)^version = "[^"]+"').Replace($toml, "version = `"$Version`"", 1)
[IO.File]::WriteAllText("$PWD\Cargo.toml", $toml, $utf8)
$lock = [IO.File]::ReadAllText("$PWD\Cargo.lock")
$lock = ([regex]'(name = "vinyra"\r?\nversion = ")[^"]+"').Replace($lock, "`${1}$Version`"", 1)
[IO.File]::WriteAllText("$PWD\Cargo.lock", $lock, $utf8)

if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host "Running the tests..."
    cargo test --release --locked
    if ($LASTEXITCODE) {
        git checkout -- Cargo.toml Cargo.lock
        throw "The tests failed. The version change was taken back."
    }
} else {
    Write-Warning "Rust is not installed here. The tests run on GitHub Actions."
}

Invoke-Git add Cargo.toml Cargo.lock
Invoke-Git commit -m "Vinyra $Version"
Invoke-Git tag -a "v$Version" -m "Vinyra $Version"
git push --atomic origin HEAD:main "v$Version"
if ($LASTEXITCODE) {
    # Nothing was sent if someone else pushed in the meantime. Take the local change back.
    git tag -d "v$Version" | Out-Null
    git reset --keep HEAD~1
    throw "The push was rejected, probably because of a newer change. Run the script again."
}
"v$Version was pushed. Vinyra.exe is ready in a few minutes:"
"  https://github.com/mondieuu/vinyra/actions"
"  https://github.com/mondieuu/vinyra/releases/latest"
