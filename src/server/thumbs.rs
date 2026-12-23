//! Small versions of covers. A list shows a cover at 42 pixels, while the one in the song is
//! often 1000 pixels wide. They are made once with Windows' own image code and kept.

use super::*;

/// Lists, and cards and the top of a page.
pub(super) const SIZES: [u32; 2] = [192, 480];

fn file(key: &str, size: u32) -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Vinyra").join("thumbs");
    Some(dir.join(format!("{key}-{size}.jpg")))
}

/// `key` is the id of the picture itself, so the same key always means the same picture.
pub(super) fn kept(key: &str, size: u32) -> Option<Vec<u8>> {
    std::fs::read(file(key, size)?).ok().filter(|data| data.starts_with(&[0xff, 0xd8, 0xff]))
}

/// `None` when the picture is small already or cannot be read. Then it is used as it is.
pub(super) fn make(data: &[u8], size: u32, key: Option<&str>) -> Option<Vec<u8>> {
    // Decoding large pictures takes memory, so only a few are done at once.
    static TURN: [Mutex<()>; 4] = [const { Mutex::new(()) }; 4];
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let _turn = TURN[NEXT.fetch_add(1, Ordering::Relaxed) % TURN.len()].lock().unwrap_or_else(|e| e.into_inner());
    let small = shrink(data, size)?;
    if let Some(file) = key.and_then(|key| file(key, size)) {
        // Two requests can make the same one, so each writes its own file first.
        let part = file.with_extension(format!("{}.part", NEXT.fetch_add(1, Ordering::Relaxed)));
        let saved = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&part, &small))
            .and_then(|_| std::fs::rename(&part, &file));
        if saved.is_err() {
            let _ = std::fs::remove_file(&part);
        }
    }
    Some(small)
}

#[cfg(not(windows))]
fn shrink(_data: &[u8], _size: u32) -> Option<Vec<u8>> {
    None
}

#[cfg(windows)]
fn shrink(data: &[u8], size: u32) -> Option<Vec<u8>> {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    unsafe {
        let ready = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let small = scale(data, size).ok().flatten();
        if ready {
            CoUninitialize();
        }
        small
    }
}

/// Scales the shorter side to `size`, because covers are cut to a square on the page.
#[cfg(windows)]
unsafe fn scale(data: &[u8], size: u32) -> windows::core::Result<Option<Vec<u8>>> {
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::SHCreateMemStream;
    let factory: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
    let Some(input) = SHCreateMemStream(Some(data)) else { return Ok(None) };
    let picture = factory
        .CreateDecoderFromStream(&input, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?
        .GetFrame(0)?;
    let (mut width, mut height) = (0, 0);
    picture.GetSize(&mut width, &mut height)?;
    let short = width.min(height);
    if short <= size {
        return Ok(None);
    }
    let part = |side: u32| ((side as u64 * size as u64 + short as u64 / 2) / short as u64) as u32;
    let (width, height) = (part(width), part(height));
    let scaler = factory.CreateBitmapScaler()?;
    scaler.Initialize(&picture, width, height, WICBitmapInterpolationModeFant)?;
    let pixels = WICConvertBitmapSource(&GUID_WICPixelFormat24bppBGR, &scaler)?;

    let Some(output) = SHCreateMemStream(None) else { return Ok(None) };
    let encoder = factory.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
    encoder.Initialize(&output, WICBitmapEncoderNoCache)?;
    let mut frame = None;
    encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
    let Some(frame) = frame else { return Ok(None) };
    frame.Initialize(None)?;
    frame.SetSize(width, height)?;
    let mut format = GUID_WICPixelFormat24bppBGR;
    frame.SetPixelFormat(&mut format)?;
    frame.WriteSource(&pixels, std::ptr::null())?;
    frame.Commit()?;
    encoder.Commit()?;

    let mut info = STATSTG::default();
    output.Stat(&mut info, STATFLAG_NONAME)?;
    output.Seek(0, STREAM_SEEK_SET, None)?;
    let mut small = vec![0u8; info.cbSize as usize];
    let mut read = 0;
    output.Read(small.as_mut_ptr().cast(), small.len() as u32, Some(&mut read)).ok()?;
    small.truncate(read as usize);
    Ok(small.starts_with(&[0xff, 0xd8, 0xff]).then_some(small))
}

#[cfg(windows)]
#[test]
fn makes_small_covers() {
    let small = shrink(SIMGE_PNG, 64).expect("a small picture");
    assert!(small.starts_with(&[0xff, 0xd8, 0xff]));
    assert!(shrink(SIMGE_PNG, 128).is_none());
    assert!(shrink(b"not a picture", 64).is_none());
}
