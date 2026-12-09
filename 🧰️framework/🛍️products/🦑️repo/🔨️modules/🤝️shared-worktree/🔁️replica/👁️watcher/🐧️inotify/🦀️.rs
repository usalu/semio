//! 🐧️ The Linux backend: one inotify descriptor with a watch per watched directory, found by walking the planned trees and extended whenever a directory appears.
//! @see https://man7.org/linux/man-pages/man7/inotify.7.html

use super::{Backend, Kind, Message};
use semio_framework_watch_policy::roots::Layout;
use std::{collections::HashMap, ffi::CString, fs, io, os::unix::ffi::OsStrExt, path::{Path, PathBuf}};

unsafe extern "C" {
    fn inotify_init1(flags: i32) -> i32;
    fn inotify_add_watch(fd: i32, path: *const std::ffi::c_char, mask: u32) -> i32;
    fn read(fd: i32, buffer: *mut std::ffi::c_void, count: usize) -> isize;
    fn close(fd: i32) -> i32;
}

const NONBLOCK: i32 = 0o4000;
const CLOEXEC: i32 = 0o2_000_000;
const MODIFY: u32 = 0x2;
const ATTRIB: u32 = 0x4;
const CLOSE_WRITE: u32 = 0x8;
const MOVED_FROM: u32 = 0x40;
const MOVED_TO: u32 = 0x80;
const CREATE: u32 = 0x100;
const DELETE: u32 = 0x200;
const DELETE_SELF: u32 = 0x400;
const MOVE_SELF: u32 = 0x800;
const OVERFLOW: u32 = 0x4000;
const IGNORED: u32 = 0x8000;
const ONLYDIR: u32 = 0x0100_0000;
const DONT_FOLLOW: u32 = 0x0200_0000;
const ISDIR: u32 = 0x4000_0000;
const MASK: u32 = MODIFY | ATTRIB | CLOSE_WRITE | MOVED_FROM | MOVED_TO | CREATE | DELETE | DELETE_SELF | MOVE_SELF | ONLYDIR | DONT_FOLLOW;
const NO_SPACE: i32 = 28;

/// 🐧️ The inotify backend.
pub struct Inotify { fd: i32, root: PathBuf, layout: Layout, directories: HashMap<i32, String> }

impl Inotify {
    fn add(&mut self, relative: &str) -> Result<(), String> {
        let path = if relative.is_empty() { self.root.clone() } else { super_path(&self.root, relative) };
        let name = CString::new(path.as_os_str().as_bytes()).map_err(|error| error.to_string())?;
        let wd = unsafe { inotify_add_watch(self.fd, name.as_ptr(), MASK) };
        if wd < 0 {
            let error = io::Error::last_os_error();
            return if error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(20) { Ok(()) } else if error.raw_os_error() == Some(NO_SPACE) { Err("the limit of inotify watches is reached".to_owned()) } else { Err(error.to_string()) };
        }
        self.directories.insert(wd, relative.to_owned());
        Ok(())
    }

    fn tree(&mut self, relative: &str, found: &mut Vec<String>) -> Result<(), String> {
        self.add(relative)?;
        let directory = if relative.is_empty() { self.root.clone() } else { super_path(&self.root, relative) };
        let Ok(entries) = fs::read_dir(&directory) else { return Ok(()) };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if relative.is_empty() { name } else { format!("{relative}/{name}") };
            if !self.layout.accepts(&path) { continue; }
            found.push(path.clone());
            let Ok(meta) = fs::symlink_metadata(entry.path()) else { continue };
            if meta.is_dir() && self.layout.accepts(&format!("{path}/x")) { self.tree(&path, found)?; }
        }
        Ok(())
    }
}

fn super_path(root: &Path, relative: &str) -> PathBuf { relative.split('/').fold(root.to_owned(), |base, part| base.join(part)) }

/// 🔓️ Opens the descriptor and watches every directory of the planned trees.
pub fn open(root: &Path, layout: &Layout) -> Result<Inotify, String> {
    let fd = unsafe { inotify_init1(NONBLOCK | CLOEXEC) };
    if fd < 0 { return Err(io::Error::last_os_error().to_string()); }
    let mut watcher = Inotify { fd, root: root.to_owned(), layout: layout.clone(), directories: HashMap::new() };
    let mut found = Vec::new();
    watcher.tree("", &mut found)?;
    Ok(watcher)
}

impl Backend for Inotify {
    fn name(&self) -> &'static str { "inotify" }
    fn drain(&mut self) -> Vec<Message> {
        let mut out = Vec::new();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let count = unsafe { read(self.fd, buffer.as_mut_ptr().cast(), buffer.len()) };
            if count <= 0 { break; }
            let mut offset = 0usize;
            while offset + 16 <= count as usize {
                let word = |at: usize| u32::from_ne_bytes(buffer[offset + at..offset + at + 4].try_into().expect("four bytes"));
                let (wd, mask, length) = (word(0) as i32, word(4), word(12) as usize);
                let name = buffer[offset + 16..offset + 16 + length].split(|byte| *byte == 0).next().map(|bytes| String::from_utf8_lossy(bytes).into_owned()).unwrap_or_default();
                offset += 16 + length;
                if mask & OVERFLOW != 0 { out.push(Message::Overflow); continue; }
                if mask & IGNORED != 0 { self.directories.remove(&wd); continue; }
                let Some(directory) = self.directories.get(&wd).cloned() else { continue };
                if name.is_empty() { continue; }
                let path = if directory.is_empty() { name } else { format!("{directory}/{name}") };
                if !self.layout.accepts(&path) { continue; }
                let kind = if mask & (MOVED_FROM | MOVED_TO | CREATE | DELETE) != 0 { Kind::Rename } else { Kind::Change };
                out.push(Message::Event { kind, path: path.clone() });
                if mask & ISDIR != 0 && mask & (CREATE | MOVED_TO) != 0 && self.layout.accepts(&format!("{path}/x")) {
                    let mut found = Vec::new();
                    match self.tree(&path, &mut found) { Ok(()) => out.extend(found.into_iter().map(|path| Message::Event { kind: Kind::Rename, path })), Err(_) => out.push(Message::Overflow) }
                }
            }
        }
        out
    }
}

impl Drop for Inotify { fn drop(&mut self) { unsafe { close(self.fd); } } }
