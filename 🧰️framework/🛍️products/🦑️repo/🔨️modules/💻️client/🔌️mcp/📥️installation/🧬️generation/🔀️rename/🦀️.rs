//! 🔀️ Same-directory publication with explicit no-replace and replace operations.

use std::io;
use std::path::Path;

#[cfg(target_os = "linux")]
#[path = "../../../../../../../../🔨️modules/📁️filesystem/🛡️durability/🔀️rename/🦀️.rs"]
mod linux_rename;

/// 📌️ Commits a new directory entry or exchanges it with an existing predecessor.
#[cfg(unix)]
pub(super) fn publish_profile_at(directory: std::os::fd::RawFd, source: &std::ffi::CStr, target: &std::ffi::CStr, exchange: bool) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    let status = linux_rename::rename_at(directory, source, directory, target, if exchange {2} else {1});
    #[cfg(target_os = "macos")]
    let status = {
        use std::ffi::c_char;
        unsafe extern "C" { fn renameatx_np(odir: i32, from: *const c_char, ndir: i32, to: *const c_char, flags: u32) -> i32; }
        unsafe { renameatx_np(directory, source.as_ptr(), directory, target.as_ptr(), if exchange {2} else {4}) }
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    return Err(io::Error::from(io::ErrorKind::Unsupported));
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if status == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(unix)]
pub(super) fn publish(source: &Path, target: &Path, replace: bool) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    if replace { return std::fs::rename(source, target); }
    let from = CString::new(source.as_os_str().as_bytes())?;
    let to = CString::new(target.as_os_str().as_bytes())?;
    #[cfg(target_os = "linux")]
    let status = linux_rename::rename_at(-100, &from, -100, &to, 1);
    #[cfg(target_os = "macos")]
    let status = {
        use std::ffi::c_char;
        unsafe extern "C" { fn renamex_np(from: *const c_char, to: *const c_char, flags: u32) -> i32; }
        unsafe { renamex_np(from.as_ptr(), to.as_ptr(), 4) }
    };
    if status == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(windows)]
pub(super) fn publish(source: &Path, target: &Path, replace: bool) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" { fn MoveFileExW(source: *const u16, target: *const u16, flags: u32) -> i32; }
    let path = |value: &Path| value.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let from = path(source);
    let to = path(target);
    let flags = 8 | u32::from(replace);
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), flags) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}
