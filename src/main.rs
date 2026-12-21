//! Vinyra: Bir metin dosyasindaki her satiri YouTube'da aratir ve
//! ilk sonucu istenen formatta (mp3, mp4, ...) indirir.
//!
//! Arguman verilmeden calistirilirsa (cift tiklama) tarayicida arayuz acilir.
//! Indirme isini yt-dlp yapar (ses donusumu / birlestirme icin ffmpeg gerekir).

// Cift tiklayinca siyah konsol penceresi acilmasin. Komut satirindan
// calistirilinca yazilar yine o terminale gider (bkz. konsola_baglan).
#![cfg_attr(windows, windows_subsystem = "windows")]

mod arayuz;
mod guncelleme;
mod indirici;
mod pencere;
mod uygulama;

use anyhow::{bail, Context, Result};
use clap::Parser;
use indirici::{Ayarlar, Format, Isim, Kalite, Sonuc};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

/// Listedeki her satiri YouTube'da aratip istenen formatta indiren Vinyra.
/// Arguman vermeden calistirirsaniz tarayicida arayuz acilir.
#[derive(Parser, Debug)]
#[command(name = "vinyra", version, about)]
struct Args {
    /// Aranacak metinlerin bulundugu dosya. Her satir: "sanatci sarki uzanti",
    /// or. "tarkan kuzu kuzu mp3". Uzanti yazilmazsa --format kullanilir.
    /// Bos birakilirsa arayuz acilir.
    liste: Option<PathBuf>,

    /// Satirda uzanti yoksa kullanilacak format
    #[arg(short, long, value_enum, default_value_t = Format::Mp3)]
    format: Format,

    /// Dosyalarin kaydedilecegi klasor
    #[arg(short, long, default_value = "indirilenler")]
    output: PathBuf,

    /// Kalite. Ses icin: 0 (en iyi) .. 10 veya bitrate (or. 192K).
    /// Video icin: maksimum yukseklik (or. 720, 1080, 2160).
    #[arg(short, long)]
    quality: Vec<String>,

    /// Dosya adi: liste = "Tarkan Kuzu Kuzu.mp3", youtube = video basligi
    #[arg(short, long, value_enum, default_value_t = Isim::Liste)]
    isim: Isim,

    /// Ayni anda kac indirme yapilsin (1-8)
    #[arg(short, long, default_value_t = 2)]
    jobs: usize,

    /// yt-dlp calistirilabilir dosyasinin yolu
    #[arg(long)]
    yt_dlp: Option<String>,

    /// Indirmeden sadece ne bulunacagini goster
    #[arg(long)]
    dry_run: bool,

    /// Daha once indirilenleri atlama (arsiv dosyasini kullanma)
    #[arg(long)]
    no_archive: bool,

    /// Sansursuz (explicit) surumu aramadan ilk YouTube sonucunu al (eski davranis)
    #[arg(long)]
    ilk_sonuc: bool,

    /// Arayuz icin port
    #[arg(long, default_value_t = 7878)]
    port: u16,

    /// Arayuzu uygulama penceresi yerine tarayicida ac (eski yontem)
    #[arg(long)]
    tarayici: bool,

    /// --tarayici ile: tarayiciyi otomatik acma
    #[arg(long)]
    no_browser: bool,
}

fn main() {
    let konsol = pencere::konsola_baglan();
    let args = Args::parse();
    let sonuc = match &args.liste {
        Some(_) => komut_satiri(args),
        None if args.tarayici || args.no_browser => {
            arayuz::calistir(args.yt_dlp.as_deref(), args.port, !args.no_browser)
        }
        None => uygulama::calistir(args.yt_dlp.as_deref(), args.port),
    };
    if let Err(e) = sonuc {
        eprintln!("HATA: {e:#}");
        // Cift tiklamayla acildiysa yazi gorunmez; hatayi pencereyle goster
        if !konsol {
            pencere::hata_kutusu(&format!("{e:#}"));
        }
        std::process::exit(1);
    }
}

/// Playlist satirlarini sarkilarina acar; acilamayanlarin satirini `hatalar`a yazar.
fn playlistleri_ac(
    ayarlar: &Ayarlar,
    gorevler: Vec<indirici::Gorev>,
    hatalar: &mut Vec<String>,
) -> Vec<indirici::Gorev> {
    let mut sonuc: Vec<indirici::Gorev> = Vec::new();
    for g in gorevler {
        if !g.playlist {
            sonuc.push(g);
            continue;
        }
        println!("Playlist aciliyor: {}", g.arama);
        match indirici::playlisti_ac(ayarlar, &g) {
            Ok(acilim) => {
                println!("  {} sarki bulundu", acilim.sarkilar.len());
                if let Some(u) = &acilim.uyari {
                    println!("  NOT: {u}");
                }
                for s in acilim.sarkilar {
                    if !sonuc.iter().any(|x| x.ayni_mi(&s)) {
                        sonuc.push(s);
                    }
                }
            }
            Err(e) => {
                eprintln!("  HATA: {e}");
                hatalar.push(g.satir.clone());
            }
        }
    }
    sonuc
}

fn komut_satiri(args: Args) -> Result<()> {
    let liste = args.liste.clone().expect("liste");
    let icerik = fs::read_to_string(&liste)
        .with_context(|| format!("Liste dosyasi okunamadi: {}", liste.display()))?;
    let gorevler = indirici::listeyi_coz(&icerik, args.format, args.isim);
    if gorevler.is_empty() {
        bail!("Liste bos: {}", liste.display());
    }

    let mut ses_kalite = "0".to_string();
    let mut video_kalite = 1080;
    for q in &args.quality {
        match indirici::kalite_coz(q)? {
            Kalite::Ses(s) => ses_kalite = s,
            Kalite::Video(v) => video_kalite = v,
        }
    }

    let (yt_dlp, ffmpeg) = indirici::araclari_bul(args.yt_dlp.as_deref());
    let ayarlar = Ayarlar {
        yt_dlp,
        ffmpeg,
        output: args.output.clone(),
        ses_kalite,
        video_kalite,
        dry_run: args.dry_run,
        arsiv: !args.no_archive,
        sansursuz: !args.ilk_sonuc,
    };

    match indirici::ytdlp_surumu(&ayarlar.yt_dlp) {
        Some(v) => println!("yt-dlp surumu: {v}"),
        None => bail!(indirici::YTDLP_KURULUM),
    }
    if !ayarlar.dry_run {
        if !indirici::ffmpeg_var_mi(&ayarlar) {
            eprintln!("UYARI: {}", indirici::FFMPEG_KURULUM);
        }
        fs::create_dir_all(&ayarlar.output)
            .with_context(|| format!("Klasor olusturulamadi: {}", ayarlar.output.display()))?;
    }

    // Playlist linklerini icindeki sarkilara ac
    let mut playlist_hatalari = Vec::new();
    let gorevler = playlistleri_ac(&ayarlar, gorevler, &mut playlist_hatalari);

    let jobs = args.jobs.clamp(1, 8);
    println!(
        "{} satir bulundu | varsayilan format: {} | klasor: {} | paralel: {}{}",
        gorevler.len(),
        args.format.ext(),
        ayarlar.output.display(),
        jobs,
        if ayarlar.dry_run { " | DENEME MODU" } else { "" }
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
                println!("{etiket} araniyor: {ad} ({})", gorev.format.ext());

                match indirici::indir(&ayarlar, gorev, &|_| {}) {
                    Sonuc::Indirildi { yol, id } => {
                        let ad = yol.file_name().unwrap_or_default().to_string_lossy();
                        let d = indirici::dogrula(&ayarlar, &yol, gorev.format);
                        if d.durum == "hata" {
                            // Bozuk dosyayi sil, bir sonraki calistirmada yeniden insin
                            let _ = fs::remove_file(&yol);
                            indirici::arsivden_sil(&ayarlar, gorev.format, &id);
                            eprintln!("{etiket} HATA: {}\n        Dogrulama: {}", gorev.satir, d.sorunlar.join(", "));
                            basarisizlar.lock().unwrap().push(gorev.satir.clone());
                        } else {
                            basarili.fetch_add(1, Ordering::SeqCst);
                            println!(
                                "{etiket} OK  -> {ad}  [sanatci: {} | kapak: {}]{}",
                                d.sanatci.as_deref().unwrap_or("-"),
                                if d.kapak { "var" } else { "yok" },
                                if d.sorunlar.is_empty() { String::new() } else { format!("  UYARI: {}", d.sorunlar.join(", ")) }
                            );
                        }
                    }
                    Sonuc::Bulundu(bilgi) => {
                        basarili.fetch_add(1, Ordering::SeqCst);
                        println!("{etiket} BULUNDU -> {bilgi}");
                    }
                    Sonuc::ZatenVar => {
                        atlandi.fetch_add(1, Ordering::SeqCst);
                        println!("{etiket} ATLANDI (daha once indirilmis): {}", gorev.satir);
                    }
                    Sonuc::Hata(mesaj) => {
                        eprintln!("{etiket} HATA: {}\n        {mesaj}", gorev.satir);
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
        "Bitti ({:.0} sn): {} basarili, {} atlandi, {} hatali",
        baslangic.elapsed().as_secs_f64(),
        basarili.load(Ordering::SeqCst),
        atlandi.load(Ordering::SeqCst),
        basarisizlar.len()
    );

    let yol = ayarlar.output.join("basarisiz.txt");
    if basarisizlar.is_empty() && !ayarlar.dry_run {
        let _ = fs::remove_file(&yol);
    }
    if !basarisizlar.is_empty() {
        fs::create_dir_all(&ayarlar.output)?;
        fs::write(&yol, basarisizlar.join("\n") + "\n")
            .with_context(|| format!("{} yazilamadi", yol.display()))?;
        println!(
            "Hatali satirlar '{}' dosyasina yazildi; tekrar denemek icin bu dosyayi liste olarak verebilirsiniz.",
            yol.display()
        );
        std::process::exit(2);
    }
    Ok(())
}
