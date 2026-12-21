# Yeni Vinyra sürümü yayınlar (repoya yazma izni olan herkes kullanabilir):
#   powershell -ExecutionPolicy Bypass -File kurulum\surum-yayinla.ps1 1.3.0
#
# 1. main dalında ve temiz olduğunuzu denetler, GitHub'daki son hâli çeker.
# 2. Sürümün daha önce kullanılmadığını ve son sürümden büyük olduğunu denetler.
# 3. Cargo.toml ve Cargo.lock'taki sürümü değiştirir, (Rust kuruluysa) testleri çalıştırır.
# 4. "Vinyra 1.3.0" commit'ini ve "v1.3.0" etiketini birlikte pushlar.
# GitHub Actions kurulum dosyasını üretip sürüm sayfasına ekler; kurulu uygulamalar
# bir sonraki açılışta kendini günceller.
param([Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Surum)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

function Invoke-Git {
    git @args
    if ($LASTEXITCODE) { throw "git $args başarısız oldu." }
}

$dal = git rev-parse --abbrev-ref HEAD
if ($dal -ne "main") { throw "Sürüm yalnızca main dalından yayınlanır (şu an: $dal). Önce değişikliklerinizi main'e alın." }
if (git status --porcelain) { throw "Commit edilmemiş değişiklikler var; önce onları commit edin." }

Write-Host "GitHub'daki son hâl alınıyor..."
Invoke-Git fetch origin --tags
Invoke-Git pull --ff-only origin main

$eski = (Select-String Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
if ([version]$Surum -le [version]$eski) { throw "Yeni sürüm ($Surum) mevcut sürümden ($eski) büyük olmalı." }
$sonEtiket = git tag --list "v*" | ForEach-Object { try { [version]$_.Substring(1) } catch { } } | Sort-Object -Descending | Select-Object -First 1
if ($sonEtiket -and [version]$Surum -le $sonEtiket) { throw "v$Surum, yayınlanmış son sürümden (v$sonEtiket) büyük olmalı." }
if (git ls-remote --tags origin "refs/tags/v$Surum") { throw "v$Surum zaten yayınlanmış." }

$utf8 = New-Object Text.UTF8Encoding $false
$toml = [IO.File]::ReadAllText("Cargo.toml")
$toml = ([regex]'(?m)^version = "[^"]+"').Replace($toml, "version = `"$Surum`"", 1)
[IO.File]::WriteAllText("Cargo.toml", $toml, $utf8)
$kilit = [IO.File]::ReadAllText("Cargo.lock")
$kilit = ([regex]'(name = "vinyra"\r?\nversion = ")[^"]+"').Replace($kilit, "`${1}$Surum`"", 1)
[IO.File]::WriteAllText("Cargo.lock", $kilit, $utf8)

if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host "Testler çalıştırılıyor..."
    cargo test --release --locked
    if ($LASTEXITCODE) {
        git checkout -- Cargo.toml Cargo.lock
        throw "Testler başarısız; sürüm değişikliği geri alındı."
    }
} else {
    Write-Warning "Rust kurulu değil; testler GitHub Actions'ta çalışacak."
}

Invoke-Git add Cargo.toml Cargo.lock
Invoke-Git commit -m "Vinyra $Surum"
Invoke-Git tag -a "v$Surum" -m "Vinyra $Surum"
git push --atomic origin HEAD:main "v$Surum"
if ($LASTEXITCODE) {
    # Bu arada başka biri pushladıysa hiçbir şey gönderilmez; yerel değişikliği geri alıp tekrar denemeyi isteriz.
    git tag -d "v$Surum" | Out-Null
    git reset --keep HEAD~1
    throw "Push reddedildi (muhtemelen bu arada başka bir değişiklik pushlandı). Betiği tekrar çalıştırın."
}
"v$Surum pushlandı. Kurulum dosyası birkaç dakika içinde hazır olur:"
"  https://github.com/mondieuu/vinyra/actions"
"  https://github.com/mondieuu/vinyra/releases/latest"
