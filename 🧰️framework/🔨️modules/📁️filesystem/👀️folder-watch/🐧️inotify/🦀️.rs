//! 🐧️ Linux: one inotify instance per subject watching every folder down to the subject's depth, woken for shutdown through a pipe.

use super::{limit, Sink, Subject};
use std::any::Any;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_ulong, c_void, CString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

#[repr(C)]
struct PollFd { fd: c_int, events: i16, revents: i16 }

unsafe extern "C" {
    fn inotify_init1(flags: c_int) -> c_int;
    fn inotify_add_watch(descriptor: c_int, path: *const c_char, mask: u32) -> c_int;
    fn pipe2(descriptors: *mut c_int, flags: c_int) -> c_int;
    fn poll(descriptors: *mut PollFd, count: c_ulong, timeout: c_int) -> c_int;
    fn read(descriptor: c_int, buffer: *mut c_void, count: usize) -> isize;
    fn write(descriptor: c_int, buffer: *const c_void, count: usize) -> isize;
    fn close(descriptor: c_int) -> c_int;
}

const CLOEXEC: c_int = 0x80000;
const POLLIN: i16 = 1;
const MODIFY: u32 = 0x2;
const CLOSE_WRITE: u32 = 0x8;
const MOVED_FROM: u32 = 0x40;
const MOVED_TO: u32 = 0x80;
const CREATE: u32 = 0x100;
const DELETE: u32 = 0x200;
const DELETE_SELF: u32 = 0x400;
const MOVE_SELF: u32 = 0x800;
const OVERFLOW: u32 = 0x4000;
const IGNORED: u32 = 0x8000;
const ONLY_FOLDERS: u32 = 0x0100_0000;
const FOLDER: u32 = 0x4000_0000;
const MASK: u32 = MODIFY | CLOSE_WRITE | MOVED_FROM | MOVED_TO | CREATE | DELETE | DELETE_SELF | MOVE_SELF | ONLY_FOLDERS;
const HEADER: usize = 16;

struct Watches { descriptor: c_int, folders: HashMap<c_int, (PathBuf, usize)>, cap: usize, skipped: Option<super::Skip> }

impl Watches {
    fn add(&mut self, folder: &Path, remaining: usize) -> bool {
        if self.skipped.as_ref().is_some_and(|skip| skip(folder)) { return true; }
        if self.folders.len() >= self.cap { return false; }
        let Ok(path) = CString::new(folder.as_os_str().as_bytes()) else { return false };
        let watch = unsafe { inotify_add_watch(self.descriptor, path.as_ptr(), MASK) };
        if watch < 0 { return false; }
        self.folders.insert(watch, (folder.to_path_buf(), remaining));
        remaining == 0 || std::fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .all(|entry| self.add(&entry.path(), remaining - 1))
    }
}

struct Inotify { wake: c_int, thread: Option<JoinHandle<()>> }

impl Drop for Inotify {
    fn drop(&mut self) {
        unsafe { write(self.wake, [1u8].as_ptr().cast(), 1) };
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
        unsafe { close(self.wake) };
    }
}

fn run(mut watches: Watches, sleeper: c_int, sink: &Sink) {
    let mut buffer = vec![0u64; 8192];
    loop {
        let mut descriptors = [PollFd { fd: watches.descriptor, events: POLLIN, revents: 0 }, PollFd { fd: sleeper, events: POLLIN, revents: 0 }];
        if unsafe { poll(descriptors.as_mut_ptr(), 2, -1) } < 0 { if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted { continue; } return; }
        if descriptors[1].revents != 0 { return; }
        let length = unsafe { read(watches.descriptor, buffer.as_mut_ptr().cast(), buffer.len() * 8) };
        if length <= 0 { continue; }
        let bytes = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), length as usize) };
        let mut offset = 0;
        while offset + HEADER <= bytes.len() {
            let word = |at: usize| u32::from_ne_bytes([bytes[offset + at], bytes[offset + at + 1], bytes[offset + at + 2], bytes[offset + at + 3]]);
            let (watch, mask, size) = (word(0) as c_int, word(4), word(12) as usize);
            let name = &bytes[(offset + HEADER).min(bytes.len())..(offset + HEADER + size).min(bytes.len())];
            offset += HEADER + size;
            if mask & OVERFLOW != 0 { sink.everything(); continue; }
            if mask & IGNORED != 0 { watches.folders.remove(&watch); continue; }
            let Some((folder, remaining)) = watches.folders.get(&watch).cloned() else { continue };
            let name = name.split(|byte| *byte == 0).next().unwrap_or_default();
            let path = if name.is_empty() { folder } else { folder.join(std::ffi::OsString::from_vec(name.to_vec())) };
            if mask & FOLDER != 0 && mask & (CREATE | MOVED_TO) != 0 && remaining > 0 { watches.add(&path, remaining - 1); }
            sink.event(&path, mask & FOLDER != 0, mask & (CREATE | MOVED_TO) != 0, mask & (DELETE | MOVED_FROM | DELETE_SELF) != 0);
        }
    }
}

pub(crate) fn start(subject: &Subject, sink: &Sink) -> Option<Box<dyn Any + Send>> {
    if !subject.path.is_dir() { return None; }
    let descriptor = unsafe { inotify_init1(CLOEXEC) };
    if descriptor < 0 { return None; }
    let cap = if sink.recorded() { usize::MAX } else { limit("maximumNativeDirectories") as usize };
    let skipped = sink.recorded().then(|| sink.skip_fn()).flatten();
    let mut watches = Watches { descriptor, folders: HashMap::new(), cap, skipped };
    let mut pipe = [0 as c_int; 2];
    if !watches.add(&subject.path, subject.depth) || unsafe { pipe2(pipe.as_mut_ptr(), CLOEXEC) } != 0 {
        unsafe { close(descriptor) };
        return None;
    }
    let (sleeper, wake, sink) = (pipe[0], pipe[1], sink.clone());
    let thread = std::thread::Builder::new().name("folder watch inotify".into()).spawn(move || {
        run(watches, sleeper, &sink);
        unsafe { close(descriptor); close(sleeper) };
    }).ok();
    if thread.is_none() { unsafe { close(descriptor); close(sleeper); close(wake) }; return None; }
    Some(Box::new(Inotify { wake, thread }))
}
