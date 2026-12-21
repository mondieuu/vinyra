# Yeni Vinyra sürümü yayınlar:
#   powershell -ExecutionPolicy Bypass -File kurulum\surum-yayinla.ps1 1.3.0
# Cargo.toml sürümünü değiştirir, testleri çalıştırır, commit + "v1.3.0" etiketi oluşturup pushlar.
# GitHub Actions kurulum dosyasını üretip sürüm sayfasına ekler; kurulu uygulamalar
# bir sonraki açılışta kendini günceller.
param([Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Surum)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

if (git status --porcelain) { throw "Commit edilmemiş değişiklikler var; önce onları commit edin." }
$eski = (Select-String Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
if ([version]$Surum -le [version]$eski) { throw "Yeni sürüm ($Surum) mevcut sürümden ($eski) büyük olmalı." }

$t = [IO.File]::ReadAllText("Cargo.toml")
[IO.File]::WriteAllText("Cargo.toml", $t.Replace("version = `"$eski`"", "version = `"$Surum`""), (New-Object Text.UTF8Encoding $false))
cargo test --release          # Cargo.lock'taki sürüm de güncellenir
if ($LASTEXITCODE) { throw "Testler başarısız" }

git add Cargo.toml Cargo.lock
git commit -m "Vinyra $Surum"
git tag "v$Surum"
git push origin HEAD "v$Surum"
"v$Surum pushlandı. Kurulum dosyası birkaç dakika içinde: https://github.com/mondieuu/vinyra/releases/latest"
