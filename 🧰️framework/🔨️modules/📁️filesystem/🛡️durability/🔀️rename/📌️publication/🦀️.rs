//! 📌 Publishes a filesystem entry with explicit replacement semantics.
use std::{io, path::Path};

#[cfg(target_os = "linux")]
#[path = "../🦀️.rs"]
mod linux_rename;

#[cfg(target_os = "linux")]
pub(crate) use linux_rename::rename_at;

#[cfg(unix)]
pub(crate) fn publish(source: &Path, target: &Path, replace: bool) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    if replace { return std::fs::rename(source, target); }
    let from = CString::new(source.as_os_str().as_bytes())?;
    let to = CString::new(target.as_os_str().as_bytes())?;
    #[cfg(target_os = "linux")]
    let status = rename_at(-100, &from, -100, &to, 1);
    #[cfg(target_os = "macos")]
    let status = {
        use std::ffi::c_char;
        unsafe extern "C" { fn renamex_np(from: *const c_char, to: *const c_char, flags: u32) -> i32; }
        unsafe { renamex_np(from.as_ptr(), to.as_ptr(), 4) }
    };
    if status == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(windows)]
pub(crate) fn publish(source: &Path, target: &Path, replace: bool) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" { fn MoveFileExW(source: *const u16, target: *const u16, flags: u32) -> i32; }
    let path = |value: &Path| value.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let from = path(source);
    let to = path(target);
    let flags = 8 | u32::from(replace);
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), flags) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
