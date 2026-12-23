#![windows_subsystem = "windows"]

use std::{env, fs, io, path::Path, process::Command};

fn place(path: &Path, data: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|existing| existing == data) {
        return Ok(());
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, data)?;
    fs::rename(temp, path)
}

fn main() -> io::Result<()> {
    let root = env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?;
    let dir = Path::new(&root)
        .join("VinyraPortable")
        .join(env!("VINYRA_BUILD"));
    fs::create_dir_all(&dir)?;
    let exe = dir.join("vinyra.exe");
    place(
        &dir.join("WebView2Loader.dll"),
        include_bytes!(env!("VINYRA_LOADER")),
    )?;
    place(&exe, include_bytes!(env!("VINYRA_EXE")))?;
    let status = Command::new(exe).args(env::args_os().skip(1)).status()?;
    std::process::exit(status.code().unwrap_or(1))
}
