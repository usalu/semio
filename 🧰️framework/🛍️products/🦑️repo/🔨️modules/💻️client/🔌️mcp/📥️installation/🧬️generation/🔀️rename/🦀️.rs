//! 🔀️ Same-directory installation publication.

#[path = "../../../../../../../../🔨️modules/📁️filesystem/🛡️durability/🔀️rename/📌️publication/🦀️.rs"]
mod publication;
pub(super) use publication::publish;
#[cfg(unix)]
use std::io;

/// 📌️ Commits a new directory entry or exchanges it with an existing predecessor.
#[cfg(unix)]
pub(super) fn publish_profile_at(directory: std::os::fd::RawFd, source: &std::ffi::CStr, target: &std::ffi::CStr, exchange: bool) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    let status = publication::rename_at(directory, source, directory, target, if exchange {2} else {1});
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
