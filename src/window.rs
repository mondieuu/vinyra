//! Konsol penceresi olmadan calisan program icin kucuk Windows yardimcilari.

#[cfg(windows)]
mod sistem {
    #[link(name = "kernel32")]
    extern "system" {
        pub fn AttachConsole(process_id: u32) -> i32;
        pub fn GetStdHandle(std_handle: u32) -> isize;
        pub fn OpenProcess(access: u32, inherit: i32, process_id: u32) -> isize;
        pub fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
        pub fn CloseHandle(handle: isize) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        pub fn MessageBoxW(hwnd: isize, metin: *const u16, baslik: *const u16, tur: u32) -> i32;
    }
}

/// Programi baslatan terminal varsa yazilari ona yonlendirir.
/// Terminal ya da yonlendirilmis cikis varsa true doner.
#[cfg(windows)]
pub fn konsola_baglan() -> bool {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    unsafe {
        // Cikis bir dosyaya/boruya yonlendirildiyse zaten calisiyordur
        let h = sistem::GetStdHandle(STD_OUTPUT_HANDLE);
        if h != 0 && h != -1 {
            return true;
        }
        sistem::AttachConsole(ATTACH_PARENT_PROCESS) != 0
    }
}

/// Waits until a program has closed, but not longer than 20 seconds.
#[cfg(windows)]
pub fn wait_for(process_id: u32) {
    const SYNCHRONIZE: u32 = 0x0010_0000;
    unsafe {
        let handle = sistem::OpenProcess(SYNCHRONIZE, 0, process_id);
        if handle != 0 {
            sistem::WaitForSingleObject(handle, 20_000);
            sistem::CloseHandle(handle);
        }
    }
}

#[cfg(not(windows))]
pub fn wait_for(_process_id: u32) {}

#[cfg(not(windows))]
pub fn konsola_baglan() -> bool {
    true
}

#[cfg(windows)]
fn kutu(mesaj: &str, tur: u32) -> i32 {
    let genis = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let metin = genis(mesaj);
    let baslik = genis("Vinyra");
    const MB_TASKMODAL: u32 = 0x2000;
    unsafe { sistem::MessageBoxW(0, metin.as_ptr(), baslik.as_ptr(), tur | MB_TASKMODAL) }
}

/// Hata penceresi gosterir.
#[cfg(windows)]
pub fn hata_kutusu(mesaj: &str) {
    const MB_ICONERROR: u32 = 0x10;
    kutu(mesaj, MB_ICONERROR);
}

/// Evet/Hayir sorusu sorar; Evet ise true.
#[cfg(windows)]
pub fn soru(mesaj: &str) -> bool {
    const MB_YESNO: u32 = 0x4;
    const MB_ICONWARNING: u32 = 0x30;
    const MB_DEFBUTTON2: u32 = 0x100;
    const IDYES: i32 = 6;
    kutu(mesaj, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES
}

#[cfg(not(windows))]
pub fn hata_kutusu(_mesaj: &str) {}

#[cfg(not(windows))]
pub fn soru(_mesaj: &str) -> bool {
    true
}

/// Bu programi ve baslattigi tum alt programlari (yt-dlp, ffmpeg) sonlandirir.
/// Pencere indirme surerken kapatilinca yarim kalan indirmeler arkada calismasin diye.
pub fn tum_agaci_kapat() -> ! {
    #[cfg(windows)]
    {
        let _ = crate::downloader::komut("taskkill")
            .args(["/F", "/T", "/PID", &std::process::id().to_string()])
            .status();
    }
    std::process::exit(0)
}
