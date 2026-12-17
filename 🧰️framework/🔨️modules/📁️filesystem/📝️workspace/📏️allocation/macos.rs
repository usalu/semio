//! 🍎️ Observes entry allocation through the held Darwin directory descriptor.

use super::Facts;
use std::ffi::{CString, c_char, c_int};
use std::fs::File;
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;

const AT_SYMLINK_NOFOLLOW: c_int = 0x20;

#[derive(Clone, Copy)]
#[repr(C)]
struct Timespec { seconds: i64, nanos: i64 }

#[repr(C)]
struct Stat {
    device: i32,
    mode: u16,
    links: u16,
    inode: u64,
    uid: u32,
    gid: u32,
    special_device: i32,
    accessed: Timespec,
    modified: Timespec,
    changed: Timespec,
    created: Timespec,
    size: i64,
    blocks: i64,
    block_size: i32,
    flags: u32,
    generation: u32,
    spare: i32,
    reserved: [i64; 2],
}

unsafe extern "C" {
    #[cfg_attr(target_arch = "x86_64", link_name = "fstatat$INODE64")]
    fn fstatat(directory: c_int, name: *const c_char, output: *mut Stat, flags: c_int) -> c_int;
}

pub(super) fn facts(directory: &File, name: &str) -> io::Result<Facts> {
    let name = CString::new(name)?;
    let mut buffer = MaybeUninit::<Stat>::zeroed();
    if unsafe { fstatat(directory.as_raw_fd(), name.as_ptr(), buffer.as_mut_ptr(), AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let row = unsafe { buffer.assume_init() };
    let bytes = u64::try_from(row.blocks).ok().and_then(|blocks| blocks.checked_mul(512)).ok_or(io::ErrorKind::InvalidData)?;
    let kind = row.mode & 0o170000;
    Ok(Facts {
        identity: (row.device as u64, row.inode, row.modified.seconds, row.modified.nanos, row.changed.seconds, row.changed.nanos),
        key: (row.device as u64, row.inode),
        bytes,
        links: u64::from(row.links),
        regular: kind == 0o100000,
        directory: kind == 0o040000,
    })
}

#[cfg(test)]
#[test]
fn darwin_allocation_stat_layout() {
    use std::mem::{offset_of, size_of};
    assert_eq!(size_of::<Stat>(), 144);
    assert_eq!(offset_of!(Stat, inode), 8);
    assert_eq!(offset_of!(Stat, modified), 48);
    assert_eq!(offset_of!(Stat, changed), 64);
    assert_eq!(offset_of!(Stat, blocks), 104);
}
