//! 🧱️ POSIX filesystem probes via the operating system ABI.

use std::{ffi::CString, io, mem::MaybeUninit, os::unix::ffi::OsStrExt, path::Path};

pub(super) fn volume(directory: &Path) -> io::Result<super::Volume> {
    let path = CString::new(directory.as_os_str().as_bytes())?;
    let mut result = MaybeUninit::<libc::statvfs>::uninit();
    if unsafe { libc::statvfs(path.as_ptr(), result.as_mut_ptr()) } != 0 { return Err(io::Error::last_os_error()); }
    let result = unsafe { result.assume_init() };
    let size = if result.f_frsize == 0 { result.f_bsize } else { result.f_frsize };
    let bytes = |blocks| u64::try_from(u128::from(blocks) * u128::from(size)).map_err(io::Error::other);
    Ok(super::Volume {
        total_bytes: bytes(result.f_blocks)?,
        free_bytes: bytes(result.f_bfree)?,
        available_bytes: bytes(result.f_bavail)?,
    })
}

#[cfg(target_os = "linux")]
#[path = "🐧️linux/🦀️.rs"]
mod linux;

#[cfg(target_os = "linux")]
pub(super) use linux::{case_sensitive, exchange};

#[cfg(target_os = "macos")]
mod apfs;
#[cfg(target_os = "macos")]
pub(super) use apfs::{apfs_mount_space,apfs_volume_used_bytes};
