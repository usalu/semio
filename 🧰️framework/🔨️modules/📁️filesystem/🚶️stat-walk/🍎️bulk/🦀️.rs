//! 🍎️ One system call per batch of a directory: names, kinds and stamps together.
//!
//! @see https://keith.github.io/xcode-man-pages/getattrlistbulk.2.html

use std::ffi::{c_void, OsString};
use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use super::{Kind, Listed, Stamp};

#[repr(C)]
struct AttributeList {
    bitmap_count: u16,
    reserved: u16,
    common: u32,
    volume: u32,
    directory: u32,
    file: u32,
    fork: u32,
}

extern "C" {
    fn getattrlistbulk(directory: i32, attributes: *const AttributeList, buffer: *mut c_void, size: usize, options: u64) -> i32;
}

const NAME: u32 = 0x0000_0001;
const OBJECT_TYPE: u32 = 0x0000_0008;
const MODIFIED: u32 = 0x0000_0400;
const CHANGED: u32 = 0x0000_0800;
const ACCESS_MASK: u32 = 0x0002_0000;
const FILE_ID: u32 = 0x0200_0000;
const ERROR: u32 = 0x2000_0000;
const RETURNED: u32 = 0x8000_0000;
const DATA_LENGTH: u32 = 0x0000_0200;

/// 🔢️ Reads the packed values of one entry in the order of their attribute bits.
struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let value = self.bytes.get(self.at..self.at + N).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
        self.at += N;
        Ok(value.try_into().expect("width"))
    }
    fn word(&mut self) -> io::Result<u32> {
        Ok(u32::from_ne_bytes(self.take()?))
    }
    fn long(&mut self) -> io::Result<u64> {
        Ok(u64::from_ne_bytes(self.take()?))
    }
    fn time(&mut self) -> io::Result<i64> {
        Ok(self.long()? as i64 * 1_000_000_000 + self.long()? as i64)
    }
}

fn entry_of(bytes: &[u8]) -> io::Result<Listed> {
    let mut cursor = Cursor { bytes, at: 4 };
    let (common, _, _, file, _) = (cursor.word()?, cursor.word()?, cursor.word()?, cursor.word()?, cursor.word()?);
    if common & ERROR != 0 {
        let code = cursor.word()?;
        if code != 0 {
            return Err(io::Error::from_raw_os_error(code as i32));
        }
    }
    let (mut name, mut kind, mut type_bits, mut stamp) = (OsString::new(), Kind::Other, 0u32, Stamp::default());
    if common & NAME != 0 {
        let start = cursor.at;
        let offset = cursor.word()? as i32;
        let length = cursor.word()? as usize;
        let from = start.checked_add_signed(offset as isize).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
        let raw = bytes.get(from..from + length.saturating_sub(1)).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
        name = OsString::from_vec(raw.to_vec());
    }
    if common & OBJECT_TYPE != 0 {
        (kind, type_bits) = match cursor.word()? {
            1 => (Kind::File, 0o100000),
            2 => (Kind::Directory, 0o040000),
            5 => (Kind::Link, 0o120000),
            _ => (Kind::Other, 0),
        };
    }
    if common & MODIFIED != 0 {
        stamp.mtime = cursor.time()?;
    }
    if common & CHANGED != 0 {
        stamp.ctime = cursor.time()?;
    }
    if common & ACCESS_MASK != 0 {
        stamp.mode = type_bits | cursor.word()? & 0o7777;
    }
    if common & FILE_ID != 0 {
        stamp.inode = cursor.long()?;
    }
    if file & DATA_LENGTH != 0 {
        stamp.size = cursor.long()?;
    }
    Ok((name, kind, stamp))
}

pub(super) fn list(directory: &Path) -> io::Result<Vec<Listed>> {
    let handle = File::open(directory)?;
    let wanted = AttributeList { bitmap_count: 5, reserved: 0, common: RETURNED | ERROR | NAME | OBJECT_TYPE | MODIFIED | CHANGED | ACCESS_MASK | FILE_ID, volume: 0, directory: 0, file: DATA_LENGTH, fork: 0 };
    let (mut buffer, mut entries) = (vec![0u8; 128 * 1024], Vec::new());
    loop {
        let count = unsafe { getattrlistbulk(handle.as_raw_fd(), &wanted, buffer.as_mut_ptr().cast(), buffer.len(), 0) };
        if count < 0 {
            return Err(io::Error::last_os_error());
        }
        if count == 0 {
            return Ok(entries);
        }
        let mut at = 0;
        for _ in 0..count {
            let length = Cursor { bytes: &buffer, at }.word()? as usize;
            let bytes = buffer.get(at..at + length).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))?;
            match entry_of(bytes) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                entry => entries.push(entry?),
            }
            at += length;
        }
    }
}
