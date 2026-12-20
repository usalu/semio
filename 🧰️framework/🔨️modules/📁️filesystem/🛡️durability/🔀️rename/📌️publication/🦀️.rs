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

#[cfg(windows)]
pub(crate) fn rename_by_handle(file: &std::fs::File, destination: &Path, replace: bool) -> io::Result<()> {
    use std::{ffi::c_void, os::windows::{ffi::OsStrExt, io::{AsRawHandle, RawHandle}}};

    const FILE_RENAME_INFO: u32 = 3;
    const MAXIMUM_NATIVE_UNITS: usize = 262;
    #[repr(C)]
    struct Rename {
        replace: u32,
        root: RawHandle,
        bytes: u32,
        name: [u16; MAXIMUM_NATIVE_UNITS + 1],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetFileInformationByHandle(file: RawHandle, class: u32, data: *const c_void, bytes: u32) -> i32;
    }

    let mut info = Rename {
        replace: u32::from(replace),
        root: std::ptr::null_mut(),
        bytes: 0,
        name: [0; MAXIMUM_NATIVE_UNITS + 1],
    };
    for (index, unit) in destination.as_os_str().encode_wide().enumerate() {
        if index >= MAXIMUM_NATIVE_UNITS || unit == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Bounded native name required"));
        }
        info.name[index] = unit;
        info.bytes += 2;
    }
    let length = std::mem::offset_of!(Rename, name) as u32 + info.bytes + 2;
    if unsafe { SetFileInformationByHandle(file.as_raw_handle(), FILE_RENAME_INFO, std::ptr::from_ref(&info).cast(), length) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
