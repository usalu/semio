//! 🍎️ Observes APFS directory entries through Darwin's bounded bulk attribute read.

use super::{Entry, Identity, Kind};
use std::fs::OpenOptions;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

const NAME: u32 = 0x0000_0001;
const TYPE: u32 = 0x0000_0008;
const MODIFIED: u32 = 0x0000_0400;
const MODE: u32 = 0x0002_0000;
const FILE_ID: u32 = 0x0200_0000;
const RETURNED: u32 = 0x8000_0000;
const LENGTH: u32 = 0x0000_0200;
const DIRECTORY: i32 = 0x0010_0000;

#[repr(C)]
struct AttrList {
    bitmap_count: u16,
    reserved: u16,
    common: u32,
    volume: u32,
    directory: u32,
    file: u32,
    fork: u32,
}

unsafe extern "C" {
    fn getattrlistbulk(directory: i32, attributes: *mut AttrList, buffer: *mut u8, size: usize, options: u64) -> i32;
}

fn unsigned<const LENGTH: usize>(record: &[u8], offset: usize) -> Option<[u8; LENGTH]> {
    record.get(offset..offset + LENGTH)?.try_into().ok()
}

fn parse(record: &[u8]) -> Option<(&str, Kind, Option<Identity>)> {
    let common = u32::from_ne_bytes(unsigned(record, 4)?);
    let file = u32::from_ne_bytes(unsigned(record, 16)?);
    let wanted = NAME | TYPE | MODIFIED | FILE_ID;
    if common & wanted != wanted { return None; }
    let type_value = u32::from_ne_bytes(unsigned(record, 32)?);
    let kind = match type_value { 1 => Kind::File, 2 => Kind::Directory, _ => Kind::Other };
    let name_offset = 24usize.checked_add_signed(i32::from_ne_bytes(unsigned(record, 24)?) as isize)?;
    let name_length = u32::from_ne_bytes(unsigned(record, 28)?) as usize;
    let bytes = record.get(name_offset..name_offset.checked_add(name_length)?)?.strip_suffix(&[0])?;
    let name = std::str::from_utf8(bytes).ok()?;
    let identity = if kind == Kind::File && common & MODE != 0 && file & LENGTH != 0 {
        let seconds = i64::from_ne_bytes(unsigned(record, 36)?);
        let nanos = i64::from_ne_bytes(unsigned(record, 44)?);
        let mode = u32::from_ne_bytes(unsigned(record, 52)?);
        let inode = u64::from_ne_bytes(unsigned(record, 56)?);
        let size = u64::from_ne_bytes(unsigned(record, 64)?);
        Some((size, i128::from(seconds) * 1_000_000_000 + i128::from(nanos), inode, mode & 0o111 != 0))
    } else { None };
    Some((name, kind, identity))
}

pub(super) fn visit(directory: &Path, buffer: &mut [u8], mut emit: impl FnMut(Entry<'_>) -> Result<(), i32>) -> Result<bool, i32> {
    let Ok(handle) = OpenOptions::new().read(true).custom_flags(DIRECTORY).open(directory) else { return Ok(false); };
    let mut attributes = AttrList { bitmap_count: 5, reserved: 0, common: RETURNED | NAME | TYPE | MODIFIED | MODE | FILE_ID,
        volume: 0, directory: 0, file: LENGTH, fork: 0 };
    let mut yielded = false;
    loop {
        let count = unsafe { getattrlistbulk(handle.as_raw_fd(), &mut attributes, buffer.as_mut_ptr(), buffer.len(), 0) };
        if count == 0 { return Ok(true); }
        if count < 0 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted { continue; }
            return if yielded { Err(75) } else { Ok(false) };
        }
        let unavailable = |yielded| if yielded { Err(75) } else { Ok(false) };
        let mut offset = 0;
        for _ in 0..count {
            let Some(length) = unsigned(buffer, offset).map(u32::from_ne_bytes).map(|size| size as usize) else { return unavailable(yielded); };
            let Some(record) = buffer.get(offset..offset + length) else { return unavailable(yielded); };
            offset += length;
            let Some((name, kind, identity)) = parse(record) else { return unavailable(yielded); };
            emit(Entry { name, kind, source: None, fast: identity })?;
            yielded = true;
        }
    }
}
