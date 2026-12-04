//! 🪟️ Uses the Windows filesystem ABI to read caller-available space.

use std::{io, os::windows::ffi::OsStrExt, path::Path};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetDiskFreeSpaceExW(directory: *const u16, available: *mut u64, total: *mut u64, free: *mut u64) -> i32;
}

pub(super) fn volume(path: &Path) -> io::Result<super::Volume> {
    let mut name: Vec<_> = path.as_os_str().encode_wide().collect();
    if name.contains(&0) { return Err(io::Error::new(io::ErrorKind::InvalidInput, "preflight path contains a null character")); }
    name.push(0);
    let (mut available_bytes, mut total_bytes, mut free_bytes) = (0, 0, 0);
    if unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut available_bytes, &mut total_bytes, &mut free_bytes) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(super::Volume { available_bytes, total_bytes, free_bytes })
}
