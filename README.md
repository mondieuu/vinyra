<p align="center"><img src="kaynaklar/vinyra-128.png" width="96" alt="Vinyra"></p>

# Vinyra

Bir TXT listesindeki (veya YouTube/Spotify playlist'indeki) her şarkıyı YouTube'da bulur ve istediğiniz formatta indirir. Windows masaüstü uygulamasıdır.

## Kurulum

**[Vinyra-Kurulum.exe](https://github.com/mondieuu/vinyra/releases/latest/download/Vinyra-Kurulum.exe)** dosyasını indirip çalıştırın
(her zaman son sürüm; tüm sürümler: [Releases](https://github.com/mondieuu/vinyra/releases)). Yönetici izni istemez; tek seferde şunları kurar:

- Vinyra uygulaması (Başlat menüsü ve isterseniz masaüstü kısayolu)
- yt-dlp (YouTube'dan indirme), FFmpeg ve FFprobe (dönüştürme, etiket, doğrulama)

Ayrıca bir şey kurmanız gerekmez.

**Otomatik güncelleme:** Vinyra her açılışta GitHub'da yeni sürüm olup olmadığına bakar. Varsa kurulum
dosyasını indirir, doğrular ve sessizce kurar; uygulama birkaç saniye içinde yeni sürümle yeniden açılır.
O sırada şarkı indiriliyorsa güncelleme indirmeler bitene kadar bekler.

yt-dlp, uygulama her açıldığında arka planda kendini günceller
(YouTube değiştikçe eski sürüm indiremez hale gelir). Uygulama Windows'un **WebView2** bileşenini
kullanır; Windows 10/11'de normalde vardır, yoksa kurulum bunu söyler.
Eski adıyla **YT Robot** kuruluysa kurulum onun yerine geçer; eski klasörü ve kısayolları kaldırır.
Kaldırmak için: **Ayarlar › Uygulamalar › Vinyra › Kaldır**. İndirdiğiniz şarkılar silinmez.

## Kullanım

1. Başlat menüsünden ya da masaüstünden **Vinyra**'yı açın; kendi penceresinde açılır.
2. TXT dosyanızı pencereye sürükleyin (veya tıklayıp seçin). İndirme otomatik başlar.
3. Bitince **Klasörü aç** ile indirilenleri görün. Varsayılan klasör: `Müzik\Vinyra`
   (klasörü değiştirdiyseniz **Müzik** düğmesi geri getirir).

Pencereyi kapatınca program kapanır; indirme sürüyorsa önce sorar.
Program açıkken tekrar açmaya çalışırsanız mevcut pencere öne gelir.

## Liste biçimi

Her satır: **sanatçı + şarkı + uzantı**

```text
tarkan kuzu kuzu mp3
sezen aksu gidiyorum mp3
barış manço dağlar dağlar mp4
mfö ele güne karşı flac
# bu satır atlanır
https://www.youtube.com/watch?v=XXXXXXXXXXX mp3
```

- Dosya adı listedeki metinden oluşur: `tarkan kuzu kuzu mp3` → **Tarkan Kuzu Kuzu.mp3**
  (isterseniz ayarlardan YouTube başlığını seçebilirsiniz).
- Uzantılar: `mp3 m4a opus flac wav` (ses), `mp4 mkv webm` (video).
- Uzantı yazılmazsa arayüzde seçili varsayılan format kullanılır.
- `Tarkan - Kuzu Kuzu.mp3` gibi noktalı yazım da olur.
- Daha önce indirilenler atlanır. Hata verenler için **Hatalıları tekrar dene** düğmesi çıkar.
  YouTube'un geçici hatalarında program her şarkıyı kendiliğinden 3 kez dener.

## Playlist

Listeye bir satır olarak playlist linki yazılabilir; içindeki tüm şarkılar ayrı ayrı iner:

```
https://www.youtube.com/playlist?list=PL... mp3
https://music.youtube.com/playlist?list=OLAK5uy_... flac
https://open.spotify.com/playlist/... mp3
https://open.spotify.com/album/... mp3
https://open.spotify.com/track/... mp3
```

- **YouTube playlist:** Dosya adı videonun başlığından gelir. Gizli ya da silinmiş videolar atlanır.
  Sansürsüz tercih açıksa her şarkı YouTube Music'te de aranır; aynı şarkının "E" işaretli
  sürümü bulunursa o iner, bulunamazsa playlist'teki video iner.
- **Spotify:** Şarkı adları Spotify'ın herkese açık sayfasından okunur (hesap gerekmez), her şarkı
  "sanatçı + şarkı" olarak YouTube Music'te aranır, dosya adı `Sanatçı - Şarkı` olur.
  Spotify'ın açık sayfası playlist başına **en fazla 100 şarkı** gösterir; daha uzun listelerin ilk 100'ü iner.
  Gizli (sadece size açık) Spotify listeleri okunamaz.
- Aynı şarkı listede iki kez geçse de bir kez iner.
- `list=RD...` olan otomatik karışıklar (mix) playlist sayılmaz; o linkteki tek şarkı iner.

## Sansürsüz sürüm

**Sansürsüz sürümü tercih et** (varsayılan açık):

- Ses formatlarında şarkı YouTube Music'te aranır. Aynı şarkının birden fazla sürümü varsa
  "E" (explicit) işaretli olan seçilir. Klip yerine albüm kaydı indiği için etiketler de daha doğru olur.
- YouTube Music'te bulunamazsa ya da format video ise YouTube'un ilk 6 sonucuna bakılır:
  "Sansürlü / Clean / Censored / Radio Edit" geçenler atlanır, "Sansürsüz / Explicit / Dirty" geçenler öne alınır.
- Daha önce sansürlü inmiş bir şarkı, listeyi yeniden çalıştırınca sansürsüz sürümle değiştirilir.
- Sınır: Video için sansürsüz bir yükleme yoksa (çoğu resmi klip TV için temizlenmiştir), sansürsüz video da bulunamaz.
- Komut satırında eski davranış (ilk YouTube sonucu) için: `--ilk-sonuc`

## Etiketler ve doğrulama

- Her dosyaya **sanatçı**, **şarkı adı** ve **kare albüm kapağı** yazılır.
  "Tarkan - Kuzu Kuzu (Official Video)" → sanatçı: Tarkan, şarkı: Kuzu Kuzu.
- Her şarkı iner inmez kontrol edilir: dosya açılıyor mu, ses var mı, süre makul mü,
  sanatçı ve kapak var mı. Sonuç tablodaki **Doğrulama** sütununda görünür.
- Liste bitince klasör **listeye göre baştan doğrulanır**: daha önce inmiş şarkılar da kontrol edilir.
  - **Eksik** (dosya klasörde yok) veya **bozuk** çıkan şarkı silinip otomatik tekrar indirilir.
  - Hata verenler de bir tur daha denenir ("2. deneme"). Bunu ayarlardaki
    **Hatalıları otomatik tekrar indir** kutusuyla kapatabilirsiniz.
- Aynı listeyi tekrar yüklemek, klasörü listeyle karşılaştırıp sadece eksik/bozuk olanları indirir.

## Komut satırı ile kullanım

```powershell
vinyra liste.txt                       # satırda uzantı yoksa mp3
vinyra liste.txt -f mp4 -q 720         # uzantısız satırlar 720p mp4
vinyra liste.txt -q 320K -q 1080       # ses 320 kbps, video en fazla 1080p
vinyra liste.txt -o D:\Muzik -j 4      # başka klasör, aynı anda 4 indirme
vinyra liste.txt --dry-run             # indirmeden ne bulunacağını göster
vinyra liste.txt -i youtube            # dosya adı = YouTube başlığı
```

## Kurulum olmadan

Kurulumsuz kullanmak isterseniz `yt-dlp.exe`, `ffmpeg.exe`, `ffprobe.exe` ve `WebView2Loader.dll`
dosyalarını `vinyra.exe`'nin yanına koyun (ya da `winget install yt-dlp.yt-dlp` ve `winget install Gyan.FFmpeg`).
Arayüzü eski yöntemle tarayıcıda açmak için: `vinyra --tarayici`.
## Derleme

```powershell
winget install Rustlang.Rustup   # sonra: cargo build --release (MSVC) ya da GNU araç zinciri:
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup default stable-x86_64-pc-windows-gnu
cargo build --release
```

Antivirüs "dosya kullanımda" hatası verirse: `$env:CARGO_TARGET_DIR = "C:\rust-target"`.

Kurulum dosyasını bu bilgisayarda üretmek için (Inno Setup 6 gerekir: `winget install JRSoftware.InnoSetup`):

```powershell
powershell -ExecutionPolicy Bypass -File kurulum\olustur.ps1    # → cikti\Vinyra-Kurulum-x.y.z.exe
```

## Yeni sürüm yayınlama

```powershell
powershell -ExecutionPolicy Bypass -File kurulum\surum-yayinla.ps1 1.3.0
```

Son hâli çeker, sürümü artırır, testleri çalıştırır, commit ve `v1.3.0` etiketini pushlar. GitHub Actions
(`.github/workflows/surum.yml`) programı derler, yt-dlp ve FFmpeg'i ekleyip kurulum dosyasını üretir ve
**Releases** sayfasına `Vinyra-Kurulum.exe` olarak yükler. Kurulu uygulamalar bir sonraki açılışta güncellenir.

Projeye katkıda bulunacaksanız (hazırlık, değişiklik akışı, sürüm kuralları): [CONTRIBUTING.md](CONTRIBUTING.md).

Simge: `kaynaklar\simge-olustur.ps1`. Kaynak: `src/indirici.rs` (indirme), `src/arayuz.rs` + `src/arayuz.html`
(arayüz), `src/uygulama.rs` (uygulama penceresi), `src/guncelleme.rs` (otomatik güncelleme), `src/main.rs` (komut satırı), `kurulum/vinyra.iss` (kurulum).

Yalnızca indirme hakkınız olan içerikleri indirin (YouTube kullanım şartları / telif hakları).
