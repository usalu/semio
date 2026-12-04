//! 📖️ Reads a workspace path relative to the admitted root descriptor.

/// 🪢️ Resolves all components below one directory handle in one no-follow kernel lookup when supported.
pub(super) fn read_at(anchor: &std::fs::File, path: &str) -> Option<std::io::Result<std::fs::File>> {
    if path.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Some(Err(std::io::Error::other("Canonical anchored path required")));
    }
    fast::read(anchor, path)
}

#[cfg(target_os = "macos")]
mod fast {
    use std::{ffi::{c_char,c_int,c_void,CString},fs::File,io,os::fd::{AsRawFd,FromRawFd},sync::LazyLock};
    const O_CLOEXEC: c_int = 0x01000000;
    const O_NONBLOCK: c_int = 4;
    const O_NOFOLLOW_ANY: c_int = 0x20000000;
    unsafe extern "C" {
        fn openat(directory: c_int, name: *const c_char, flags: c_int, ...) -> c_int;
        fn sysctlbyname(name: *const c_char, data: *mut c_void, length: *mut usize, write: *mut c_void, size: usize) -> c_int;
    }
    static SUPPORTED: LazyLock<bool> = LazyLock::new(|| {
        let mut bytes = [0u8; 64];
        let mut length = bytes.len();
        let status = unsafe { sysctlbyname(c"kern.osrelease".as_ptr(), bytes.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
        status == 0 && bytes.split(|byte| *byte == b'.').next().and_then(|part|std::str::from_utf8(part).ok()?.parse::<u32>().ok()).is_some_and(|major|major >= 24)
    });
    pub(super) fn read(anchor: &File, path: &str) -> Option<io::Result<File>> {
        if !*SUPPORTED { return None; }
        let name = match CString::new(path) { Ok(name) => name, Err(error) => return Some(Err(error.into())) };
        let fd = unsafe { openat(anchor.as_raw_fd(),name.as_ptr(),O_NONBLOCK | O_NOFOLLOW_ANY | O_CLOEXEC) };
        Some(if fd < 0 { Err(io::Error::last_os_error()) } else { Ok(unsafe { File::from_raw_fd(fd) }) })
    }
}

#[cfg(all(target_os = "linux", target_pointer_width = "64", any(target_arch = "aarch64", target_arch = "x86_64")))]
mod fast {
    use std::{ffi::{c_long,CString},fs::File,io,os::fd::{AsRawFd,FromRawFd},sync::atomic::{AtomicBool,Ordering}};
    const SYS_OPENAT2: c_long = 437;
    const O_CLOEXEC: u64 = 0x80000;
    const RESOLVE_NO_SYMLINKS: u64 = 4;
    const RESOLVE_BENEATH: u64 = 8;
    static UNAVAILABLE: AtomicBool = AtomicBool::new(false);
    #[repr(C)]
    struct OpenHow { flags:u64, mode:u64, resolve:u64 }
    unsafe extern "C" { fn syscall(number:c_long, ...) -> c_long; }
    pub(super) fn read(anchor: &File, path: &str) -> Option<io::Result<File>> {
        if UNAVAILABLE.load(Ordering::Relaxed) { return None; }
        let name = match CString::new(path) { Ok(name) => name, Err(error) => return Some(Err(error.into())) };
        let how = OpenHow { flags:super::super::posix_open::physical_flags(false,true) as u64 | O_CLOEXEC, mode:0, resolve:RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH };
        let fd = unsafe { syscall(SYS_OPENAT2,anchor.as_raw_fd(),name.as_ptr(),&raw const how,std::mem::size_of::<OpenHow>()) };
        if fd >= 0 { return Some(Ok(unsafe { File::from_raw_fd(fd as i32) })); }
        let error = io::Error::last_os_error();
        match error.raw_os_error() {
            Some(38) => { UNAVAILABLE.store(true,Ordering::Relaxed); None }
            Some(1) => None,
            _ => Some(Err(error)),
        }
    }
}

#[cfg(not(any(target_os = "macos", all(target_os = "linux", target_pointer_width = "64", any(target_arch = "aarch64", target_arch = "x86_64")))))]
mod fast {
    pub(super) fn read(_: &std::fs::File, _: &str) -> Option<std::io::Result<std::fs::File>> { None }
}
