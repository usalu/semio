//! 🪟️ Windows: one overlapped ReadDirectoryChangesW per subject, woken for shutdown through an event.

use super::{Sink, Subject};
use std::any::Any;
use std::ffi::{c_void, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::thread::JoinHandle;

type Handle = usize;

#[repr(C)]
struct Overlapped { internal: usize, internal_high: usize, offset: u32, offset_high: u32, event: Handle }

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, disposition: u32, flags: u32, template: Handle) -> Handle;
    fn CreateEventW(security: *const c_void, manual: i32, initial: i32, name: *const u16) -> Handle;
    fn SetEvent(event: Handle) -> i32;
    fn ResetEvent(event: Handle) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn ReadDirectoryChangesW(folder: Handle, buffer: *mut c_void, length: u32, subtree: i32, filter: u32, returned: *mut u32, overlapped: *mut Overlapped, routine: *const c_void) -> i32;
    fn GetOverlappedResult(file: Handle, overlapped: *mut Overlapped, transferred: *mut u32, wait: i32) -> i32;
    fn CancelIoEx(file: Handle, overlapped: *mut Overlapped) -> i32;
    fn WaitForMultipleObjects(count: u32, handles: *const Handle, all: i32, milliseconds: u32) -> u32;
}

const LIST_FOLDER: u32 = 1;
const SHARE_ALL: u32 = 7;
const OPEN_EXISTING: u32 = 3;
const BACKUP_SEMANTICS_OVERLAPPED: u32 = 0x0200_0000 | 0x4000_0000;
const INVALID: Handle = usize::MAX;
const CHANGES: u32 = 0x1 | 0x2 | 0x8 | 0x10 | 0x40;
const INFINITE: u32 = u32::MAX;
const BUFFER_WORDS: usize = 16384;

struct Folder { sleeper: Handle, thread: Option<JoinHandle<()>> }

impl Drop for Folder {
    fn drop(&mut self) {
        unsafe { SetEvent(self.sleeper) };
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
        unsafe { CloseHandle(self.sleeper) };
    }
}

fn run(folder: Handle, root: &Path, sleeper: Handle, done: Handle, sink: &Sink) {
    let mut buffer = vec![0u32; BUFFER_WORDS];
    loop {
        let mut overlapped = Overlapped { internal: 0, internal_high: 0, offset: 0, offset_high: 0, event: done };
        unsafe { ResetEvent(done) };
        let queued = unsafe { ReadDirectoryChangesW(folder, buffer.as_mut_ptr().cast(), (BUFFER_WORDS * 4) as u32, 1, CHANGES, std::ptr::null_mut(), &mut overlapped, std::ptr::null()) };
        if queued == 0 { return; }
        let woken = unsafe { WaitForMultipleObjects(2, [done, sleeper].as_ptr(), 0, INFINITE) };
        let mut transferred = 0u32;
        if woken != 0 {
            unsafe { CancelIoEx(folder, &mut overlapped); GetOverlappedResult(folder, &mut overlapped, &mut transferred, 1) };
            return;
        }
        if unsafe { GetOverlappedResult(folder, &mut overlapped, &mut transferred, 0) } == 0 { return; }
        if transferred == 0 { sink.everything(); continue; }
        let bytes = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), transferred as usize) };
        let mut offset = 0usize;
        loop {
            if offset + 12 > bytes.len() { break; }
            let word = |at: usize| u32::from_le_bytes([bytes[offset + at], bytes[offset + at + 1], bytes[offset + at + 2], bytes[offset + at + 3]]);
            let (next, length) = (word(0) as usize, word(8) as usize);
            let end = (offset + 12 + length).min(bytes.len());
            let name: Vec<u16> = bytes[offset + 12..end].chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
            sink.path(&root.join(OsString::from_wide(&name)));
            if next == 0 { break; }
            offset += next;
        }
    }
}

pub(crate) fn start(subject: &Subject, sink: &Sink) -> Option<Box<dyn Any + Send>> {
    if !subject.path.is_dir() { return None; }
    let name: Vec<u16> = subject.path.as_os_str().encode_wide().chain([0]).collect();
    let folder = unsafe { CreateFileW(name.as_ptr(), LIST_FOLDER, SHARE_ALL, std::ptr::null(), OPEN_EXISTING, BACKUP_SEMANTICS_OVERLAPPED, 0) };
    if folder == INVALID { return None; }
    let (sleeper, done) = unsafe { (CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()), CreateEventW(std::ptr::null(), 1, 0, std::ptr::null())) };
    if sleeper == 0 || done == 0 {
        unsafe { CloseHandle(folder); if sleeper != 0 { CloseHandle(sleeper); } if done != 0 { CloseHandle(done); } }
        return None;
    }
    let (root, sink) = (subject.path.clone(), sink.clone());
    let thread = std::thread::Builder::new().name("folder watch windows".into()).spawn(move || {
        run(folder, &root, sleeper, done, &sink);
        unsafe { CloseHandle(folder); CloseHandle(done) };
    }).ok();
    if thread.is_none() { unsafe { CloseHandle(folder); CloseHandle(sleeper); CloseHandle(done) }; return None; }
    Some(Box::new(Folder { sleeper, thread }))
}
