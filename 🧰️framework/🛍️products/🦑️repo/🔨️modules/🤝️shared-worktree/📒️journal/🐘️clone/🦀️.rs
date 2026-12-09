//! 🐘️ The copy-on-write clone of a large blob: `clonefile` on macOS, `FICLONE` on Linux, nothing elsewhere; twin of `cloneFile` with `COPYFILE_FICLONE_FORCE`. An answer of `false` means the clone is not available (other volume, no support) and the caller streams the copy.

use std::{fs, io, path::Path};

/// 📏️ From this size on a copy first tries a clone.
pub const LARGE_BLOB_BYTES: u64 = 64 * 1024 * 1024;

#[cfg(target_os = "macos")]
fn clone_unsupported(code: i32) -> bool { matches!(code, 45 | 18 | 78 | 22 | 25 | 1 | 13) }

#[cfg(target_os = "linux")]
fn clone_unsupported(code: i32) -> bool { matches!(code, 95 | 18 | 38 | 22 | 25 | 1 | 13) }

#[cfg(target_os = "macos")]
fn clone_file(source: &Path, target: &Path) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    unsafe extern "C" { fn clonefile(source: *const std::ffi::c_char, target: *const std::ffi::c_char, flags: u32) -> i32; }
    let (from, to) = (CString::new(source.as_os_str().as_bytes())?, CString::new(target.as_os_str().as_bytes())?);
    if unsafe { clonefile(from.as_ptr(), to.as_ptr(), 0) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(target_os = "linux")]
fn clone_file(source: &Path, target: &Path) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    unsafe extern "C" { fn ioctl(fd: i32, request: u64, ...) -> i32; }
    let (input, output) = (fs::File::open(source)?, fs::OpenOptions::new().write(true).create_new(true).open(target)?);
    if unsafe { ioctl(output.as_raw_fd(), 0x4004_9409, input.as_raw_fd()) } == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn clone_unsupported(_: i32) -> bool { true }

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn clone_file(_: &Path, _: &Path) -> io::Result<()> { Err(io::Error::from_raw_os_error(1)) }

#[cfg(unix)]
fn same_volume(source: &Path, directory: &Path) -> io::Result<bool> { use std::os::unix::fs::MetadataExt; Ok(fs::metadata(source)?.dev() == fs::metadata(directory)?.dev()) }

#[cfg(not(unix))]
fn same_volume(_: &Path, _: &Path) -> io::Result<bool> { Ok(false) }

/// 🐘️ Clones `source` to the new file `target` when it is at least `LARGE_BLOB_BYTES` and lies on the volume of the target directory; `Ok(false)` when no clone was made (the target is removed again).
pub fn try_clone(source: &Path, target: &Path, size: u64) -> io::Result<bool> {
    if size < LARGE_BLOB_BYTES || !same_volume(source, target.parent().unwrap_or(Path::new(".")))? { return Ok(false); }
    match clone_file(source, target) {
        Ok(()) => Ok(true),
        Err(error) => { let _ = fs::remove_file(target); if error.raw_os_error().is_some_and(clone_unsupported) { Ok(false) } else { Err(error) } }
    }
}
