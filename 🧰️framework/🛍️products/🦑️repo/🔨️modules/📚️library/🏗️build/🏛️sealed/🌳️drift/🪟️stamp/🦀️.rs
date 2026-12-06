//! 🪟️ Reads the NT metadata used by the sealed receipt's stat stamp.

use super::{Metadata, Path, Stamp};
use std::fs::OpenOptions;
use std::mem::{MaybeUninit, size_of};
use std::os::windows::{fs::{MetadataExt, OpenOptionsExt}, io::{AsRawHandle, RawHandle}};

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
    fn GetFileInformationByHandleEx(file: RawHandle, class: u32, info: *mut BasicInformation, size: u32) -> i32;
}

pub(super) fn stamp(path: &Path, _: &Metadata) -> Option<Stamp> {
    let file = OpenOptions::new().access_mode(0x80).share_mode(7).custom_flags(0x02200000).open(path).ok()?;
    let info = file.metadata().ok()?;
    if info.file_attributes() & 0x400 != 0 { return None; }
    let mut basic = MaybeUninit::uninit();
    if unsafe { GetFileInformationByHandleEx(file.as_raw_handle(), 0, basic.as_mut_ptr(), size_of::<BasicInformation>() as u32) } == 0 {
        return None;
    }
    let basic = unsafe { basic.assume_init() };
    let nanos = |time| (i128::from(time) - 116_444_736_000_000_000) * 100;
    Some(Stamp {
        dev: u64::from(info.volume_serial_number()?), ino: info.file_index()?, size: info.file_size(),
        links: u64::from(info.number_of_links()?), modified: nanos(basic.written), changed: nanos(basic.changed),
    })
}
