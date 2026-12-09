//! 📏️ The modification times of the named child folders of a folder, in as few system calls as the platform offers: one `getattrlistbulk` batch on macOS, `statx` relative to the folder's descriptor on Linux, one `FindFirstFileEx` enumeration with large fetch on Windows, a `metadata` call per child elsewhere. A child that is not a plain folder (a file, a link, missing) answers `None`, so the caller asks the file system itself.
//!
//! @see https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/getattrlistbulk.2.html
//! @see https://man7.org/linux/man-pages/man2/statx.2.html
//! @see https://learn.microsoft.com/windows/win32/api/fileapi/nf-fileapi-findfirstfileexw

use std::path::Path;

/// 📏️ Nanoseconds since the epoch of the modification time of every `names` child that is a folder of `folder`, aligned with `names`.
pub fn child_mtimes(folder: &Path, names: &[&str]) -> Vec<Option<u64>> {
    native::child_mtimes(folder, names).unwrap_or_else(|| portable(folder, names))
}

fn portable(folder: &Path, names: &[&str]) -> Vec<Option<u64>> {
    names.iter().map(|name| std::fs::symlink_metadata(folder.join(name)).ok().filter(|metadata| metadata.is_dir()).and_then(|metadata| metadata.modified().ok()).and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|span| span.as_nanos() as u64)).collect()
}

#[cfg(target_os = "macos")]
mod native {
    use std::collections::HashMap;
    use std::ffi::{c_int, c_void};
    use std::os::fd::AsRawFd;
    use std::path::Path;

    #[repr(C)]
    struct AttrList { count: u16, reserved: u16, common: u32, volume: u32, directory: u32, file: u32, fork: u32 }

    unsafe extern "C" {
        fn getattrlistbulk(directory: c_int, list: *mut AttrList, buffer: *mut c_void, size: usize, options: u64) -> c_int;
    }

    const RETURNED: u32 = 0x8000_0000;
    const NAME: u32 = 0x1;
    const OBJECT_TYPE: u32 = 0x8;
    const MODIFIED: u32 = 0x400;
    const DIRECTORY: u32 = 2;
    const HEADER: usize = 4 + 20;

    fn word(bytes: &[u8], at: usize) -> Option<u32> { Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?)) }

    fn entry(bytes: &[u8]) -> Option<(String, u64)> {
        let wanted = NAME | OBJECT_TYPE | MODIFIED;
        if word(bytes, 4)? & wanted != wanted || word(bytes, HEADER + 8)? != DIRECTORY { return None; }
        let (offset, length) = (word(bytes, HEADER)? as i32 as isize, word(bytes, HEADER + 4)? as usize);
        let start = (HEADER as isize + offset) as usize;
        let name = std::str::from_utf8(bytes.get(start..start + length.checked_sub(1)?)?).ok()?.to_string();
        let at = HEADER + 12;
        let seconds = i64::from_le_bytes(bytes.get(at..at + 8)?.try_into().ok()?);
        let nanoseconds = i64::from_le_bytes(bytes.get(at + 8..at + 16)?.try_into().ok()?);
        u64::try_from(seconds).ok()?.checked_mul(1_000_000_000)?.checked_add(u64::try_from(nanoseconds).ok()?).map(|time| (name, time))
    }

    pub(super) fn child_mtimes(folder: &Path, names: &[&str]) -> Option<Vec<Option<u64>>> {
        let directory = std::fs::File::open(folder).ok()?;
        let mut list = AttrList { count: 5, reserved: 0, common: RETURNED | NAME | OBJECT_TYPE | MODIFIED, volume: 0, directory: 0, file: 0, fork: 0 };
        let mut buffer = vec![0u8; 1 << 16];
        let mut found: HashMap<String, u64> = HashMap::new();
        loop {
            let count = unsafe { getattrlistbulk(directory.as_raw_fd(), &mut list, buffer.as_mut_ptr().cast(), buffer.len(), 0) };
            if count < 0 { return None; }
            if count == 0 { break; }
            let mut at = 0;
            for _ in 0..count {
                let length = word(&buffer, at)? as usize;
                if length == 0 { return None; }
                if let Some((name, time)) = entry(buffer.get(at..at + length)?) { found.insert(name, time); }
                at += length;
            }
        }
        Some(names.iter().map(|name| found.get(*name).copied()).collect())
    }
}

#[cfg(target_os = "linux")]
mod native {
    use std::ffi::{c_char, c_int, CString};
    use std::os::fd::AsRawFd;
    use std::path::Path;

    #[repr(C)]
    struct Timestamp { seconds: i64, nanoseconds: u32, reserved: i32 }

    #[repr(C)]
    struct Statx { mask: u32, block: u32, attributes: u64, links: u32, user: u32, group: u32, mode: u16, spare: u16, inode: u64, size: u64, blocks: u64, attributes_mask: u64, accessed: Timestamp, born: Timestamp, changed: Timestamp, modified: Timestamp, tail: [u8; 128] }

    unsafe extern "C" {
        fn statx(directory: c_int, path: *const c_char, flags: c_int, mask: u32, buffer: *mut Statx) -> c_int;
    }

    const MODIFIED: u32 = 0x40;
    const KIND: u32 = 0x1;
    const FOLDER: u16 = 0o040000;
    const KIND_MASK: u16 = 0o170000;
    const NO_FOLLOW: c_int = 0x100;

    pub(super) fn child_mtimes(folder: &Path, names: &[&str]) -> Option<Vec<Option<u64>>> {
        let directory = std::fs::File::open(folder).ok()?;
        Some(names.iter().map(|name| {
            let path = CString::new(*name).ok()?;
            let mut buffer = std::mem::MaybeUninit::<Statx>::zeroed();
            if unsafe { statx(directory.as_raw_fd(), path.as_ptr(), NO_FOLLOW, MODIFIED | KIND, buffer.as_mut_ptr()) } != 0 { return None; }
            let buffer = unsafe { buffer.assume_init() };
            if buffer.mode & KIND_MASK != FOLDER { return None; }
            u64::try_from(buffer.modified.seconds).ok()?.checked_mul(1_000_000_000)?.checked_add(u64::from(buffer.modified.nanoseconds))
        }).collect())
    }
}

#[cfg(windows)]
mod native {
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::Path;

    #[repr(C)]
    struct FindData { attributes: u32, created: [u32; 2], accessed: [u32; 2], written: [u32; 2], size_high: u32, size_low: u32, reserved0: u32, reserved1: u32, name: [u16; 260], alternate: [u16; 14] }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FindFirstFileExW(name: *const u16, level: i32, data: *mut FindData, search: i32, filter: *const c_void, flags: u32) -> *mut c_void;
        fn FindNextFileW(handle: *mut c_void, data: *mut FindData) -> i32;
        fn FindClose(handle: *mut c_void) -> i32;
    }

    const INFO_BASIC: i32 = 1;
    const LARGE_FETCH: u32 = 2;
    const DIRECTORY: u32 = 0x10;
    const REPARSE: u32 = 0x400;
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;

    fn entry(data: &FindData) -> Option<(String, u64)> {
        if data.attributes & DIRECTORY == 0 || data.attributes & REPARSE != 0 { return None; }
        let length = data.name.iter().position(|unit| *unit == 0).unwrap_or(data.name.len());
        let name = std::ffi::OsString::from_wide(&data.name[..length]).into_string().ok()?;
        let ticks = (u64::from(data.written[1]) << 32) | u64::from(data.written[0]);
        ticks.checked_sub(UNIX_EPOCH_TICKS).and_then(|ticks| ticks.checked_mul(100)).map(|time| (name, time))
    }

    pub(super) fn child_mtimes(folder: &Path, names: &[&str]) -> Option<Vec<Option<u64>>> {
        let pattern: Vec<u16> = folder.join("*").as_os_str().encode_wide().chain(Some(0)).collect();
        let mut data = std::mem::MaybeUninit::<FindData>::zeroed();
        let handle = unsafe { FindFirstFileExW(pattern.as_ptr(), INFO_BASIC, data.as_mut_ptr(), 0, std::ptr::null(), LARGE_FETCH) };
        if handle.is_null() || handle as isize == -1 { return None; }
        let mut found: HashMap<String, u64> = HashMap::new();
        loop {
            if let Some((name, time)) = entry(unsafe { &*data.as_ptr() }) { found.insert(name, time); }
            if unsafe { FindNextFileW(handle, data.as_mut_ptr()) } == 0 { break; }
        }
        unsafe { FindClose(handle) };
        Some(names.iter().map(|name| found.get(*name).copied()).collect())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod native {
    use std::path::Path;
    pub(super) fn child_mtimes(_: &Path, _: &[&str]) -> Option<Vec<Option<u64>>> { None }
}
