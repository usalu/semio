//! 🪟️ The Windows backend: one ReadDirectoryChangesW loop on the root handle in its own thread that fills a queue the daemon drains; the layout filters what the system delivers for every tree.
//! @see https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw

use super::{Backend, Kind, Message};
use semio_framework_watch_policy::roots::Layout;
use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, thread::JoinHandle};

type Handle = *mut c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, creation: u32, flags: u32, template: Handle) -> Handle;
    fn ReadDirectoryChangesW(handle: Handle, buffer: *mut c_void, length: u32, subtree: i32, filter: u32, returned: *mut u32, overlapped: *mut c_void, completion: *const c_void) -> i32;
    fn CancelIoEx(handle: Handle, overlapped: *const c_void) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
}

const LIST_DIRECTORY: u32 = 1;
const SHARE_ALL: u32 = 7;
const OPEN_EXISTING: u32 = 3;
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
const FILTER: u32 = 0x5F;
const ADDED: u32 = 1;
const REMOVED: u32 = 2;
const RENAMED_OLD: u32 = 4;
const RENAMED_NEW: u32 = 5;
const INVALID: isize = -1;

struct SendHandle(Handle);
unsafe impl Send for SendHandle {}

/// 🪟️ The ReadDirectoryChangesW backend.
pub struct Windows { handle: Handle, queue: Arc<Mutex<Vec<Message>>>, stop: Arc<AtomicBool>, thread: Option<JoinHandle<()>> }

unsafe impl Send for Windows {}

/// 🔓️ Opens the root and starts its reader thread.
pub fn open(root: &Path, layout: &Layout) -> Result<Windows, String> {
    let name: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    let handle = unsafe { CreateFileW(name.as_ptr(), LIST_DIRECTORY, SHARE_ALL, std::ptr::null(), OPEN_EXISTING, BACKUP_SEMANTICS, std::ptr::null_mut()) };
    if handle as isize == INVALID { return Err(std::io::Error::last_os_error().to_string()); }
    let (queue, stop, layout) = (Arc::new(Mutex::new(Vec::new())), Arc::new(AtomicBool::new(false)), layout.clone());
    let (shared, flag, reader) = (queue.clone(), stop.clone(), SendHandle(handle));
    let thread = std::thread::spawn(move || {
        let reader = reader;
        let mut buffer = vec![0u8; 256 * 1024];
        while !flag.load(Ordering::Relaxed) {
            let mut returned = 0u32;
            let ok = unsafe { ReadDirectoryChangesW(reader.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, 1, FILTER, &mut returned, std::ptr::null_mut(), std::ptr::null()) };
            if flag.load(Ordering::Relaxed) { break; }
            let mut out = Vec::new();
            if ok == 0 { out.push(Message::Failed(std::io::Error::last_os_error().to_string())); if let Ok(mut queue) = shared.lock() { queue.extend(out); } break; }
            if returned == 0 { out.push(Message::Overflow); }
            let mut offset = 0usize;
            while returned > 0 {
                let word = |at: usize| u32::from_le_bytes(buffer[offset + at..offset + at + 4].try_into().expect("four bytes"));
                let (next, action, bytes) = (word(0) as usize, word(4), word(8) as usize);
                let units: Vec<u16> = buffer[offset + 12..offset + 12 + bytes].chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
                let path = String::from_utf16_lossy(&units).replace('\\', "/");
                if layout.accepts(&path) { out.push(Message::Event { kind: if matches!(action, ADDED | REMOVED | RENAMED_OLD | RENAMED_NEW) { Kind::Rename } else { Kind::Change }, path }); }
                if next == 0 { break; }
                offset += next;
            }
            if let Ok(mut queue) = shared.lock() { queue.extend(out); }
        }
    });
    Ok(Windows { handle, queue, stop, thread: Some(thread) })
}

impl Backend for Windows {
    fn name(&self) -> &'static str { "windows" }
    fn drain(&mut self) -> Vec<Message> { self.queue.lock().map(|mut queue| std::mem::take(&mut *queue)).unwrap_or_default() }
}

impl Drop for Windows {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        unsafe { CancelIoEx(self.handle, std::ptr::null()); }
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
        unsafe { CloseHandle(self.handle); }
    }
}
