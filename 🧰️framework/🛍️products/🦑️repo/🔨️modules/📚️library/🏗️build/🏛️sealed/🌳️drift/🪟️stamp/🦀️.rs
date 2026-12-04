//! 🪟️ Reads the NT metadata used by the sealed receipt's stat stamp.

use super::{Metadata, Path, Stamp};
use std::fs::OpenOptions;
use std::mem::{MaybeUninit, size_of};
use std::os::windows::{fs::OpenOptionsExt, io::{AsRawHandle, RawHandle}};

#[repr(C)]
struct FileInformation {
    attributes: u32,
    created: [u32; 2],
    accessed: [u32; 2],
    written: [u32; 2],
    volume: u32,
    size_high: u32,
    size_low: u32,
    links: u32,
    index_high: u32,
    index_low: u32,
}

#[repr(C)]
struct BasicInformation {
    created: i64,
    accessed: i64,
    written: i64,
    changed: i64,
    attributes: u32,
}

#[link(name = "Kernel32")]
unsafe extern "system" {
    fn GetFileInformationByHandle(file: RawHandle, info: *mut FileInformation) -> i32;
    fn GetFileInformationByHandleEx(file: RawHandle, class: u32, info: *mut BasicInformation, size: u32) -> i32;
}

pub(super) fn stamp(path: &Path, _: &Metadata) -> Option<Stamp> {
    let file = OpenOptions::new().access_mode(0x80).share_mode(7).custom_flags(0x02200000).open(path).ok()?;
    let mut info = MaybeUninit::uninit();
    let mut basic = MaybeUninit::uninit();
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0
        || unsafe { GetFileInformationByHandleEx(file.as_raw_handle(), 0, basic.as_mut_ptr(), size_of::<BasicInformation>() as u32) } == 0 {
        return None;
    }
    let (info, basic) = unsafe { (info.assume_init(), basic.assume_init()) };
    if info.attributes & 0x400 != 0 { return None; }
    let join = |high, low| (u64::from(high) << 32) | u64::from(low);
    let nanos = |time| (i128::from(time) - 116_444_736_000_000_000) * 100;
    Some(Stamp {
        dev: u64::from(info.volume), ino: join(info.index_high, info.index_low), size: join(info.size_high, info.size_low),
        links: u64::from(info.links), modified: nanos(basic.written), changed: nanos(basic.changed),
    })
}
