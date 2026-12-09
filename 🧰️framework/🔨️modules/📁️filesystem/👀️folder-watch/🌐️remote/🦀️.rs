//! 🌐️ Whether a path lives on a network filesystem, whose changes the operating system never reports.

use std::path::Path;

fn existing(path: &Path) -> &Path { path.ancestors().find(|ancestor| ancestor.exists()).unwrap_or(path) }

/// 🌐️ True when the nearest existing folder of `path` is mounted from another machine.
pub fn is_remote(path: &Path) -> bool { platform(existing(path)) }

#[cfg(target_os = "macos")]
fn platform(path: &Path) -> bool {
    use super::policy;
    use std::ffi::{c_char, c_int, CString};
    use std::os::unix::ffi::OsStrExt;
    #[repr(C)]
    struct Statfs { head: [u8; 72], kind: [u8; 16], tail: [u8; 2080] }
    unsafe extern "C" {
        #[cfg_attr(target_arch = "x86_64", link_name = "statfs$INODE64")]
        fn statfs(path: *const c_char, buffer: *mut Statfs) -> c_int;
    }
    let Ok(path) = CString::new(path.as_os_str().as_bytes()) else { return false };
    let mut buffer = Statfs { head: [0; 72], kind: [0; 16], tail: [0; 2080] };
    if unsafe { statfs(path.as_ptr(), &mut buffer) } != 0 { return false; }
    let length = buffer.kind.iter().position(|byte| *byte == 0).unwrap_or(buffer.kind.len());
    let kind = String::from_utf8_lossy(&buffer.kind[..length]);
    policy()["remoteFilesystems"]["darwin"].as_array().into_iter().flatten().any(|name| name.as_str() == Some(&*kind))
}

#[cfg(target_os = "linux")]
fn platform(path: &Path) -> bool {
    use super::policy;
    use std::ffi::{c_char, c_int, c_long, CString};
    use std::os::unix::ffi::OsStrExt;
    unsafe extern "C" { fn statfs(path: *const c_char, buffer: *mut c_long) -> c_int; }
    let Ok(path) = CString::new(path.as_os_str().as_bytes()) else { return false };
    let mut buffer = [0 as c_long; 32];
    if unsafe { statfs(path.as_ptr(), buffer.as_mut_ptr()) } != 0 { return false; }
    let kind = u64::from(buffer[0] as u32);
    policy()["remoteFilesystems"]["linux"].as_array().into_iter().flatten().any(|magic| magic.as_u64() == Some(kind))
}

#[cfg(windows)]
fn platform(path: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetDriveTypeW(root: *const u16) -> u32; }
    const REMOTE: u32 = 4;
    let text = path.to_string_lossy();
    if text.starts_with(r"\\") && !text.starts_with(r"\\?\") || text.starts_with(r"\\?\UNC\") { return true; }
    let Some(drive) = path.components().next() else { return false };
    let mut root: Vec<u16> = drive.as_os_str().encode_wide().collect();
    if root.last() != Some(&(b'\\' as u16)) { root.push(b'\\' as u16); }
    root.push(0);
    unsafe { GetDriveTypeW(root.as_ptr()) == REMOTE }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn platform(_: &Path) -> bool { false }
