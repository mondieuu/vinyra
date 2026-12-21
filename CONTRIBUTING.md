# Vinyra'ya katkı

Bu rehber, projeye güncelleme atacak herkes için kısa bir yol haritası.

## 1. Hazırlık (bir kez)

```powershell
winget install Git.Git
winget install GitHub.cli
winget install Rustlang.Rustup
winget install yt-dlp.yt-dlp
winget install Gyan.FFmpeg
gh auth login
gh repo clone mondieuu/vinyra
cd vinyra
```

Rust için iki seçenek var:

- **MSVC (önerilen, GitHub Actions bunu kullanır):** Visual Studio Build Tools'ta
  "C++ ile masaüstü geliştirme" bileşeni gerekir.
- **GNU:** `rustup default stable-x86_64-pc-windows-gnu`. Build Tools gerektirmez.

Commit'lerde gerçek e-postanız görünmesin istiyorsanız GitHub'ın gizli adresini kullanın
(GitHub → Settings → Emails → "Keep my email addresses private"):

```powershell
git config user.email "KULLANICI_ID+KULLANICI_ADI@users.noreply.github.com"
```

## 2. Çalıştırma

```powershell
cargo build
```

Uygulama penceresi `WebView2Loader.dll` dosyasının `vinyra.exe`'nin yanında olmasını ister.
İlk derlemeden sonra bir kez kopyalayın:

```powershell
Copy-Item (Get-ChildItem "$env:USERPROFILE\.cargo\registry\src\*\webview2-com-sys-*\x64\WebView2Loader.dll" | Select-Object -First 1) target\debug\
.\target\debug\vinyra.exe
```

Otomatik güncelleme yalnızca kurulum ile kurulmuş kopyalarda çalışır. Kaynaktan çalıştırdığınız
sürüm kendini güncellemeye çalışmaz.

## 3. Değişiklik yapma

1. Çalışmaya başlamadan önce son hâli alın: `git pull`
2. Değişikliklerinizi yapın, sonra `cargo test` çalıştırın.
3. Küçük düzeltmeleri doğrudan `main`'e pushlayabilirsiniz. Büyük değişiklikleri ayrı bir dalda
   yapıp pull request açın, böylece diğer kişi göz atabilir:

   ```powershell
   git switch -c yeni-ozellik
   git commit -am "Ne yaptığınızı anlatan kısa açıklama"
   git push -u origin yeni-ozellik
   gh pr create --fill
   ```

Her push ve pull request'te GitHub, programın derlendiğini ve testlerin geçtiğini otomatik denetler
(**Denetle** işi). Kırmızı çarpı görürseniz Actions sekmesinden hatayı okuyun.

`Cargo.lock` bazı paketleri bilerek eski sürümde tutuyor (GNU araç zinciriyle derlenebilmesi için).
Gerekmedikçe `cargo update` çalıştırmayın.

## 4. Sürüm yayınlama

Değişiklikler `main`'e girdikten sonra, **ikinizden yalnızca biri** şunu çalıştırır:

```powershell
powershell -ExecutionPolicy Bypass -File kurulum\surum-yayinla.ps1 1.3.0
```

Betik son hâli çeker, sürümün daha önce kullanılmadığını denetler, sürümü artırıp `v1.3.0`
etiketini pushlar. GitHub Actions birkaç dakika içinde kurulum dosyasını üretir ve Releases
sayfasına yükler. Kullanıcıların uygulaması bir sonraki açılışta kendini günceller.

Sürüm numarası:

| Değişiklik                         | Örnek           |
| ---------------------------------- | --------------- |
| Hata düzeltmesi                    | 1.2.0 → 1.2.1   |
| Yeni özellik                       | 1.2.1 → 1.3.0   |
| Büyük, geriye uyumsuz değişiklik   | 1.3.0 → 2.0.0   |

Sürüm yayınlanınca bütün kullanıcılara gider. Yayınlamadan önce uygulamayı bir kez açıp bir
şarkı indirerek deneyin.

## Dosyalar

| Dosya                           | İçerik                                         |
| ------------------------------- | ---------------------------------------------- |
| `src/indirici.rs`               | Arama, indirme, etiketleme, playlist           |
| `src/arayuz.rs`, `arayuz.html`  | Arayüz ve yerel sunucu                         |
| `src/uygulama.rs`               | Uygulama penceresi                             |
| `src/guncelleme.rs`             | Otomatik güncelleme                            |
| `kurulum/vinyra.iss`            | Windows kurulum dosyası (Inno Setup)           |
| `.github/workflows/denetle.yml` | Her push/PR'da derleme + test                  |
| `.github/workflows/surum.yml`   | Etiket pushlanınca kurulum dosyası + sürüm      |
