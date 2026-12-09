//! 🪟️ Windows: the NTFS change journal (USN journal) of the volume, read from the cursor `(volume serial and journal id, next USN)`. Records name a file and the file reference of its parent, so every parent is resolved to a path once per replay; a parent that no longer exists cannot be resolved and makes the replay answer `everything`.
//!
//! @see https://learn.microsoft.com/windows/win32/api/winioctl/ni-winioctl-fsctl_read_usn_journal
//! @see https://learn.microsoft.com/windows/win32/api/winioctl/ns-winioctl-usn_record_v2

use super::{Change, Cursor, Replay};
use std::collections::HashMap;
use std::ffi::c_void;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

type Handle = usize;

#[repr(C)]
struct JournalData { id: u64, first: i64, next: i64, lowest: i64, max: i64, maximum_size: u64, allocation_delta: u64 }

#[repr(C)]
struct ReadData { start: i64, reasons: u32, only_on_close: u32, timeout: u64, bytes_to_wait: u64, id: u64 }

#[repr(C)]
struct FileId { size: u32, kind: u32, id: [u64; 2] }

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, disposition: u32, flags: u32, template: Handle) -> Handle;
    fn DeviceIoControl(device: Handle, code: u32, input: *const c_void, input_length: u32, output: *mut c_void, output_length: u32, returned: *mut u32, overlapped: *mut c_void) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn OpenFileById(hint: Handle, id: *const FileId, access: u32, share: u32, security: *const c_void, flags: u32) -> Handle;
    fn GetFinalPathNameByHandleW(file: Handle, path: *mut u16, length: u32, flags: u32) -> u32;
    fn GetVolumeInformationByHandleW(file: Handle, name: *mut u16, name_length: u32, serial: *mut u32, component: *mut u32, flags: *mut u32, system: *mut u16, system_length: u32) -> i32;
}

const GENERIC_READ: u32 = 0x8000_0000;
const SHARE_ALL: u32 = 7;
const OPEN_EXISTING: u32 = 3;
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const INVALID: Handle = usize::MAX;
const QUERY_JOURNAL: u32 = 0x0009_00F4;
const READ_JOURNAL: u32 = 0x0009_00BB;
const CREATE: u32 = 0x100;
const DELETE: u32 = 0x200;
const RENAME_NEW: u32 = 0x2000;
const ANY_REASON: u32 = 0xFFFF_FFFF;
const DIRECTORY: u32 = 0x10;
const BUFFER: usize = 1 << 16;

struct Volume(Handle);

impl Drop for Volume {
    fn drop(&mut self) { unsafe { CloseHandle(self.0) }; }
}

fn wide(text: &std::ffi::OsStr) -> Vec<u16> { text.encode_wide().chain(Some(0)).collect() }

fn volume_of(root: &Path) -> Option<(Volume, PathBuf)> {
    let canonical = std::fs::canonicalize(root).ok()?;
    let text = canonical.to_string_lossy().into_owned();
    let drive = text.strip_prefix(r"\\?\").unwrap_or(&text).get(..2).filter(|drive| drive.as_bytes()[1] == b':')?.to_string();
    let handle = unsafe { CreateFileW(wide(std::ffi::OsStr::new(&format!(r"\\.\{drive}"))).as_ptr(), GENERIC_READ, SHARE_ALL, std::ptr::null(), OPEN_EXISTING, 0, 0) };
    (handle != INVALID).then_some((Volume(handle), canonical))
}

fn query(volume: &Volume) -> Option<(JournalData, String)> {
    let mut data = std::mem::MaybeUninit::<JournalData>::zeroed();
    let mut returned = 0u32;
    let queried = unsafe { DeviceIoControl(volume.0, QUERY_JOURNAL, std::ptr::null(), 0, data.as_mut_ptr().cast(), std::mem::size_of::<JournalData>() as u32, &mut returned, std::ptr::null_mut()) };
    if queried == 0 { return None; }
    let data = unsafe { data.assume_init() };
    let mut serial = 0u32;
    if unsafe { GetVolumeInformationByHandleW(volume.0, std::ptr::null_mut(), 0, &mut serial, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0) } == 0 { return None; }
    Some((JournalData { ..data }, format!("{serial:08x}:{:x}", data.id)))
}

pub(crate) fn cursor(root: &Path, _: &Path) -> Option<Cursor> {
    let (volume, _) = volume_of(root)?;
    let (data, name) = query(&volume)?;
    Some(Cursor { volume: name, id: data.next as u64 })
}

fn folder_path(volume: &Volume, reference: u64, cache: &mut HashMap<u64, Option<PathBuf>>) -> Option<PathBuf> {
    cache.entry(reference).or_insert_with(|| {
        let id = FileId { size: std::mem::size_of::<FileId>() as u32, kind: 0, id: [reference, 0] };
        let file = unsafe { OpenFileById(volume.0, &id, 0, SHARE_ALL, std::ptr::null(), BACKUP_SEMANTICS) };
        if file == INVALID { return None; }
        let mut buffer = vec![0u16; 1024];
        let length = unsafe { GetFinalPathNameByHandleW(file, buffer.as_mut_ptr(), buffer.len() as u32, 0) } as usize;
        unsafe { CloseHandle(file) };
        (length > 0 && length < buffer.len()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length])))
    }).clone()
}

pub(crate) fn replay(root: &Path, since: &Cursor, _: &Path, _: Duration) -> Option<Replay> {
    let (volume, canonical) = volume_of(root)?;
    let (data, name) = query(&volume)?;
    if name != since.volume || (since.id as i64) < data.lowest { return None; }
    let lower = canonical.to_string_lossy().to_lowercase();
    let mut found = Replay::default();
    let (mut start, mut cache) = (since.id as i64, HashMap::new());
    let mut buffer = vec![0u64; BUFFER / 8];
    loop {
        let request = ReadData { start, reasons: ANY_REASON, only_on_close: 0, timeout: 0, bytes_to_wait: 0, id: data.id };
        let mut returned = 0u32;
        let read = unsafe { DeviceIoControl(volume.0, READ_JOURNAL, (&raw const request).cast(), std::mem::size_of::<ReadData>() as u32, buffer.as_mut_ptr().cast(), BUFFER as u32, &mut returned, std::ptr::null_mut()) };
        if read == 0 || returned < 8 { return None; }
        let bytes = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), returned as usize) };
        let next = i64::from_le_bytes(bytes[..8].try_into().ok()?);
        let mut at = 8;
        while at + 60 <= bytes.len() {
            let word = |offset: usize, size: usize| u64::from_le_bytes({ let mut raw = [0u8; 8]; raw[..size].copy_from_slice(&bytes[at + offset..at + offset + size]); raw });
            let (length, major) = (word(0, 4) as usize, word(4, 2));
            if length < 60 || at + length > bytes.len() { return None; }
            if major != 2 { found.everything = true; }
            let (parent, reason, attributes, name_length, name_offset) = (word(16, 8), word(40, 4) as u32, word(52, 4) as u32, word(56, 2) as usize, word(58, 2) as usize);
            let units: Vec<u16> = bytes[at + name_offset..at + name_offset + name_length].chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
            at += length;
            let Some(folder) = folder_path(&volume, parent, &mut cache) else { found.everything = true; continue };
            let path = folder.join(std::ffi::OsString::from_wide(&units));
            if !path.to_string_lossy().to_lowercase().starts_with(&lower) { continue; }
            found.changes.push(Change { path, folder: attributes & DIRECTORY != 0, appeared: reason & (CREATE | RENAME_NEW) != 0 && reason & DELETE == 0, rescan: false });
        }
        if next == start || bytes.len() <= 8 { break; }
        start = next;
    }
    Some(found)
}
