//! Vinyra: Bir metin dosyasindaki her satiri YouTube'da aratir ve
//! ilk sonucu istenen formatta (mp3, flac, ...) indirir.
//!
//! Arguman verilmeden calistirilirsa (cift tiklama) tarayicida arayuz acilir.
//! Indirme isini yt-dlp yapar (ses donusumu / birlestirme icin ffmpeg gerekir).

// Cift tiklayinca siyah konsol penceresi acilmasin. Komut satirindan
// calistirilinca yazilar yine o terminale gider (bkz. konsola_baglan).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod server;
mod updater;
mod tools;
mod catalog;
mod downloader;
mod matcher;
mod window;
mod desktop;
#[cfg(all(windows, not(target_env = "msvc")))]
mod loader;

use anyhow::{bail, Context, Result};
use clap::Parser;
use downloader::{Ayarlar, Format, Isim, Sonuc};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Finds every song on a list on YouTube and downloads it in the format you choose.
/// Run without arguments to open the app.
#[derive(Parser, Debug)]
#[command(name = "vinyra", version, about)]
struct Args {
    /// Text file with one song per line: "artist song extension",
    /// for example "tarkan kuzu kuzu mp3". Lines without an extension use --format.
    /// Leave empty to open the app.
    #[arg(value_name = "LIST")]
    liste: Option<PathBuf>,

    /// Format for lines without an extension
    #[arg(short, long, value_enum, default_value_t = Format::Opus)]
    format: Format,

    /// Folder to save files in
    #[arg(short, long, default_value = "downloads")]
    output: PathBuf,

    /// Audio quality: 0 (best) to 10, or a bitrate such as 192K
    #[arg(short, long, default_value = "0")]
    quality: String,

    /// File names: list = "Tarkan Kuzu Kuzu.mp3", youtube = video title
    #[arg(short = 'i', long = "name", alias = "isim", value_enum, default_value_t = Isim::Liste)]
    isim: Isim,

    /// Number of downloads at the same time (1-25)
    #[arg(short, long, default_value_t = downloader::MAX_AT_ONCE)]
    jobs: usize,

    /// Path to the yt-dlp executable
    #[arg(long)]
    yt_dlp: Option<String>,

    /// Show what would be found without downloading
    #[arg(long)]
    dry_run: bool,

    /// Download again even if a song was downloaded before
    #[arg(long)]
    no_archive: bool,

    /// Take the first YouTube result without looking for an explicit version
    #[arg(long = "first-result", alias = "ilk-sonuc")]
    ilk_sonuc: bool,

    /// Used by an update: waits until the old Vinyra has closed
    #[arg(long, hide = true)]
    after: Option<u32>,

    /// Port for the interface
    #[arg(long, default_value_t = 7878)]
    port: u16,

    /// Open the interface in a browser instead of the app window
    #[arg(long = "browser", alias = "tarayici")]
    tarayici: bool,

    /// Start the interface without opening a browser
    #[arg(long)]
    no_browser: bool,
}

fn main() {
    let konsol = window::konsola_baglan();
    let args = Args::parse();
    if let Some(id) = args.after {
        window::wait_for(id);
    }
    let sonuc = match &args.liste {
        Some(_) => komut_satiri(args),
        None if args.tarayici || args.no_browser => {
            server::calistir(args.yt_dlp.as_deref(), args.port, !args.no_browser)
        }
        None => desktop::calistir(args.yt_dlp.as_deref(), args.port),
    };
    if let Err(e) = sonuc {
        eprintln!("ERROR: {e:#}");
        // Cift tiklamayla acildiysa yazi gorunmez; hatayi pencereyle goster
        if !konsol {
            window::hata_kutusu(&format!("{e:#}"));
        }
        std::process::exit(1);
    }
}

/// Playlist satirlarini sarkilarina acar; acilamayanlarin satirini `hatalar`a yazar.
fn playlistleri_ac(
    ayarlar: &Ayarlar,
    gorevler: Vec<downloader::Gorev>,
    hatalar: &mut Vec<String>,
) -> Vec<downloader::Gorev> {
    let mut sonuc: Vec<downloader::Gorev> = Vec::new();
    for g in gorevler {
        if !g.playlist {
            sonuc.push(g);
            continue;
        }
        println!("Opening playlist: {}", g.arama);
        match downloader::playlisti_ac(ayarlar, &g) {
            Ok(acilim) => {
                println!("  {} songs found", acilim.sarkilar.len());
                if let Some(u) = &acilim.uyari {
                    println!("  NOTE: {u}");
                }
                for s in acilim.sarkilar {
                    if !sonuc.iter().any(|x| x.ayni_mi(&s)) {
                        sonuc.push(s);
                    }
                }
            }
            Err(e) => {
                eprintln!("  ERROR: {e}");
                hatalar.push(g.satir.clone());
            }
        }
    }
    sonuc
}

fn komut_satiri(args: Args) -> Result<()> {
    let liste = args.liste.clone().expect("liste");
    let icerik = fs::read_to_string(&liste)
        .with_context(|| format!("Could not read the list: {}", liste.display()))?;
    let gorevler = downloader::listeyi_coz(&icerik, args.format, args.isim);
    if gorevler.is_empty() {
        bail!("The list is empty: {}", liste.display());
    }

    let ses_kalite = downloader::kalite_coz(&args.quality)?;

    let (yt_dlp, ffmpeg) = downloader::araclari_bul(args.yt_dlp.as_deref());
    let ayarlar = Ayarlar {
        yt_dlp,
        ffmpeg,
        output: args.output.clone(),
        ses_kalite,
        dry_run: args.dry_run,
        arsiv: !args.no_archive,
        sansursuz: !args.ilk_sonuc,
        sources: Vec::new(),
    };

    match downloader::ytdlp_surumu(&ayarlar.yt_dlp) {
        Some(v) => println!("yt-dlp version: {v}"),
        None => bail!(downloader::YTDLP_KURULUM),
    }
    if !ayarlar.dry_run {
        if !downloader::ffmpeg_var_mi(&ayarlar) {
            eprintln!("WARNING: {}", downloader::FFMPEG_KURULUM);
        }
        fs::create_dir_all(&ayarlar.output)
            .with_context(|| format!("Could not create the folder: {}", ayarlar.output.display()))?;
    }

    // Playlist linklerini icindeki sarkilara ac
    let mut playlist_hatalari = Vec::new();
    let gorevler = playlistleri_ac(&ayarlar, gorevler, &mut playlist_hatalari);

    let jobs = args.jobs.clamp(1, downloader::MAX_AT_ONCE);
    println!(
        "{} songs | default format: {} | folder: {} | at once: {}{}",
        gorevler.len(),
        args.format.ext(),
        ayarlar.output.display(),
        jobs,
        if ayarlar.dry_run { " | DRY RUN" } else { "" }
    );
    println!("{}", "-".repeat(70));

    let baslangic = Instant::now();
    let toplam = gorevler.len();
    let gorevler = Arc::new(gorevler);
    let ayarlar = Arc::new(ayarlar);
    let siradaki = Arc::new(AtomicUsize::new(0));
    let basarisizlar: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(playlist_hatalari));
    let basarili = Arc::new(AtomicUsize::new(0));
    let atlandi = Arc::new(AtomicUsize::new(0));

    let isciler: Vec<_> = (0..jobs)
        .map(|_| {
            let gorevler = Arc::clone(&gorevler);
            let ayarlar = Arc::clone(&ayarlar);
            let siradaki = Arc::clone(&siradaki);
            let basarisizlar = Arc::clone(&basarisizlar);
            let basarili = Arc::clone(&basarili);
            let atlandi = Arc::clone(&atlandi);
            thread::spawn(move || loop {
                let i = siradaki.fetch_add(1, Ordering::SeqCst);
                let Some(gorev) = gorevler.get(i) else { break };
                let etiket = format!("[{}/{}]", i + 1, toplam);
                let ad = gorev.baslik.as_deref().unwrap_or(&gorev.arama);
                println!("{etiket} searching: {ad} ({})", gorev.format.ext());

                match downloader::indir(&ayarlar, gorev, &|_| {}) {
                    Sonuc::Indirildi { yol, id } => {
                        let ad = yol.file_name().unwrap_or_default().to_string_lossy();
                        let d = downloader::dogrula(&ayarlar, &yol, gorev.format);
                        if d.durum == "hata" {
                            // Bozuk dosyayi sil, bir sonraki calistirmada yeniden insin
                            let _ = fs::remove_file(&yol);
                            downloader::arsivden_sil(&ayarlar, gorev.format, &id);
                            eprintln!("{etiket} ERROR: {}\n        File check: {}", gorev.satir, d.sorunlar.join(", "));
                            basarisizlar.lock().unwrap().push(gorev.satir.clone());
                        } else {
                            basarili.fetch_add(1, Ordering::SeqCst);
                            println!(
                                "{etiket} OK  -> {ad}  [artist: {} | cover: {}]{}",
                                d.sanatci.as_deref().unwrap_or("-"),
                                if d.kapak { "yes" } else { "no" },
                                if d.sorunlar.is_empty() { String::new() } else { format!("  WARNING: {}", d.sorunlar.join(", ")) }
                            );
                        }
                    }
                    Sonuc::Bulundu(bilgi) => {
                        basarili.fetch_add(1, Ordering::SeqCst);
                        println!("{etiket} FOUND -> {bilgi}");
                    }
                    Sonuc::ZatenVar => {
                        atlandi.fetch_add(1, Ordering::SeqCst);
                        println!("{etiket} SKIPPED (already downloaded): {}", gorev.satir);
                    }
                    Sonuc::Hata(mesaj) => {
                        eprintln!("{etiket} ERROR: {}\n        {mesaj}", gorev.satir);
                        basarisizlar.lock().unwrap().push(gorev.satir.clone());
                    }
                }
            })
        })
        .collect();

    for t in isciler {
        let _ = t.join();
    }

    let basarisizlar = basarisizlar.lock().unwrap();
    println!("{}", "-".repeat(70));
    println!(
        "Done ({:.0} s): {} downloaded, {} skipped, {} failed",
        baslangic.elapsed().as_secs_f64(),
        basarili.load(Ordering::SeqCst),
        atlandi.load(Ordering::SeqCst),
        basarisizlar.len()
    );

    let yol = ayarlar.output.join("failed-downloads.txt");
    if basarisizlar.is_empty() && !ayarlar.dry_run {
        let _ = fs::remove_file(&yol);
    }
    if !basarisizlar.is_empty() {
        fs::create_dir_all(&ayarlar.output)?;
        fs::write(&yol, basarisizlar.join("\n") + "\n")
            .with_context(|| format!("Could not write {}", yol.display()))?;
        println!(
            "Failed lines were saved to '{}'. Use that file as the list to try them again.",
            yol.display()
        );
        std::process::exit(2);
    }
    Ok(())
}
