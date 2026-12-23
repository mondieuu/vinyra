//! The GNU toolchain cannot link Microsoft's WebView2 loader into the exe like MSVC does.
//! These functions take the place of its import library, so the exe starts without the DLL
//! next to it. The DLL is inside the exe and is placed in the data folder when needed.

use std::ffi::c_void;
use windows::core::{s, HRESULT, HSTRING, PCSTR, PCWSTR, PWSTR};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

const DLL: &[u8] = include_bytes!("../assets/WebView2Loader.dll");

fn find(name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    let file = crate::tools::data_dir()?.join("WebView2Loader.dll");
    if !std::fs::read(&file).is_ok_and(|data| data == DLL) {
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, DLL).ok()?;
    }
    unsafe { GetProcAddress(LoadLibraryW(&HSTRING::from(file.as_path())).ok()?, name) }
}

#[no_mangle]
unsafe extern "system" fn CreateCoreWebView2EnvironmentWithOptions(
    browser: PCWSTR,
    data: PCWSTR,
    options: *mut c_void,
    done: *mut c_void,
) -> HRESULT {
    type Create = unsafe extern "system" fn(PCWSTR, PCWSTR, *mut c_void, *mut c_void) -> HRESULT;
    match find(s!("CreateCoreWebView2EnvironmentWithOptions")) {
        Some(f) => std::mem::transmute::<_, Create>(f)(browser, data, options, done),
        None => E_FAIL,
    }
}

#[no_mangle]
unsafe extern "system" fn GetAvailableCoreWebView2BrowserVersionString(browser: PCWSTR, version: *mut PWSTR) -> HRESULT {
    type Version = unsafe extern "system" fn(PCWSTR, *mut PWSTR) -> HRESULT;
    match find(s!("GetAvailableCoreWebView2BrowserVersionString")) {
        Some(f) => std::mem::transmute::<_, Version>(f)(browser, version),
        None => E_FAIL,
    }
}
