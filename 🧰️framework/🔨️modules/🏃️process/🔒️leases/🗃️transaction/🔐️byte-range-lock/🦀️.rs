//! 🔐️ Byte-range advisory locks on the bytes SQLite reserves for its rollback-journal locking protocol, so Rust and SQLite processes exclude each other on one lease file without linking SQLite.

use crate::{named_identity, LeaseTransactionError as Refusal};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

struct Bytes { pending: u64, reserved: u64, first: u64, size: u64, attempts: usize }

static BYTES: LazyLock<Bytes> = LazyLock::new(|| {
    let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("SQLite lock bytes schema");
    let field = |name: &str| schema["properties"][name]["const"].as_u64().expect("SQLite lock byte");
    Bytes { pending: field("pendingByte"), reserved: field("reservedByte"), first: field("sharedFirst"), size: field("sharedSize"), attempts: field("windowsPendingAttempts") as usize }
});

#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind { Read, Write }

#[cfg(all(unix, any(target_vendor = "apple", target_os = "linux"), target_pointer_width = "64"))]
mod os {
    use super::Kind;
    use std::{fs::File, io, os::fd::AsRawFd};

    #[cfg(target_vendor = "apple")]
    #[repr(C)]
    struct Flock { start: i64, len: i64, pid: i32, kind: i16, whence: i16 }
    #[cfg(not(target_vendor = "apple"))]
    #[repr(C)]
    struct Flock { kind: i16, whence: i16, start: i64, len: i64, pid: i32 }

    #[cfg(target_vendor = "apple")]
    const CODES: (i16, i16, i16, i32) = (1, 3, 2, 8);
    #[cfg(not(target_vendor = "apple"))]
    const CODES: (i16, i16, i16, i32) = (0, 1, 2, 6);

    unsafe extern "C" { fn fcntl(descriptor: i32, command: i32, ...) -> i32; }

    pub const PENDING_SHARED: Kind = Kind::Read;

    fn apply(file: &File, start: u64, len: u64, kind: i16) -> io::Result<bool> {
        let mut lock = Flock { kind, whence: 0, start: start as i64, len: len as i64, pid: 0 };
        loop {
            if unsafe { fcntl(file.as_raw_fd(), CODES.3, &raw mut lock) } == 0 { return Ok(true); }
            let error = io::Error::last_os_error();
            match error.kind() {
                io::ErrorKind::Interrupted => continue,
                io::ErrorKind::WouldBlock | io::ErrorKind::PermissionDenied => return Ok(false),
                _ => return Err(error),
            }
        }
    }

    pub fn lock(file: &File, start: u64, len: u64, kind: Kind) -> io::Result<bool> {
        apply(file, start, len, if kind == Kind::Read { CODES.0 } else { CODES.1 })
    }

    pub fn unlock(file: &File, start: u64, len: u64) -> io::Result<()> {
        apply(file, start, len, CODES.2).map(|_| ())
    }

    pub fn release_all(file: &File) {
        let _ = unlock(file, 0, 0);
    }
}

#[cfg(windows)]
mod os {
    use super::{Kind, BYTES};
    use std::{ffi::c_void, fs::File, io, os::windows::io::AsRawHandle};

    #[repr(C)]
    struct Overlapped { internal: usize, internal_high: usize, offset: u32, offset_high: u32, event: *mut c_void }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LockFileEx(file: *mut c_void, flags: u32, reserved: u32, low: u32, high: u32, overlapped: *mut Overlapped) -> i32;
        fn UnlockFileEx(file: *mut c_void, reserved: u32, low: u32, high: u32, overlapped: *mut Overlapped) -> i32;
    }

    pub const PENDING_SHARED: Kind = Kind::Write;

    fn overlapped(start: u64) -> Overlapped {
        Overlapped { internal: 0, internal_high: 0, offset: start as u32, offset_high: (start >> 32) as u32, event: std::ptr::null_mut() }
    }

    pub fn lock(file: &File, start: u64, len: u64, kind: Kind) -> io::Result<bool> {
        let mut region = overlapped(start);
        let flags = 1 | if kind == Kind::Write { 2 } else { 0 };
        if unsafe { LockFileEx(file.as_raw_handle(), flags, 0, len as u32, (len >> 32) as u32, &raw mut region) } != 0 { return Ok(true); }
        let error = io::Error::last_os_error();
        match error.raw_os_error() {
            Some(32 | 33) => Ok(false),
            _ => Err(error),
        }
    }

    pub fn unlock(file: &File, start: u64, len: u64) -> io::Result<()> {
        let mut region = overlapped(start);
        if unsafe { UnlockFileEx(file.as_raw_handle(), 0, len as u32, (len >> 32) as u32, &raw mut region) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    pub fn release_all(file: &File) {
        let _ = unlock(file, BYTES.pending, 1);
        let _ = unlock(file, BYTES.reserved, 1);
        let _ = unlock(file, BYTES.first, BYTES.size);
    }
}

#[cfg(not(any(windows, all(unix, any(target_vendor = "apple", target_os = "linux"), target_pointer_width = "64"))))]
compile_error!("SQLite byte-range locking is defined for 64-bit macOS, 64-bit Linux and Windows");

fn pending(file: &File, kind: Kind) -> io::Result<bool> {
    let attempts = if cfg!(windows) { BYTES.attempts } else { 1 };
    for attempt in 0..attempts {
        if os::lock(file, BYTES.pending, 1, kind)? { return Ok(true); }
        if attempt + 1 < attempts { std::thread::sleep(std::time::Duration::from_millis(1)); }
    }
    Ok(false)
}

fn shared(file: &File) -> io::Result<bool> {
    if !pending(file, os::PENDING_SHARED)? { return Ok(false); }
    let held = os::lock(file, BYTES.first, BYTES.size, Kind::Read);
    let freed = os::unlock(file, BYTES.pending, 1);
    let held = held?;
    freed?;
    Ok(held)
}

fn exclusive(file: &File) -> io::Result<bool> {
    if !shared(file)? { return Ok(false); }
    let taken = (|| -> io::Result<bool> {
        if !os::lock(file, BYTES.reserved, 1, Kind::Write)? || !pending(file, Kind::Write)? { return Ok(false); }
        if cfg!(windows) { os::unlock(file, BYTES.first, BYTES.size)?; }
        os::lock(file, BYTES.first, BYTES.size, Kind::Write)
    })();
    if !matches!(taken, Ok(true)) { os::release_all(file); }
    taken
}

struct Entry { file: Arc<File>, shared: usize, exclusive: bool }

static REGISTRY: LazyLock<Mutex<HashMap<(u64, u64), Entry>>> = LazyLock::new(Mutex::default);

fn registry() -> MutexGuard<'static, HashMap<(u64, u64), Entry>> {
    REGISTRY.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn open(path: &Path, writable: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(writable);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_vendor = "apple")]
        const NOFOLLOW: i32 = 0x0100;
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        const NOFOLLOW: i32 = 0x8000;
        #[cfg(all(target_os = "linux", not(target_arch = "aarch64")))]
        const NOFOLLOW: i32 = 0x20000;
        options.custom_flags(NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    options.open(path)
}

/// 🔑️ One held SQLite-compatible shared or exclusive lock whose descriptor stays open until the last in-process holder releases it.
pub(crate) struct RangeLock {
    file: Arc<File>,
    key: (u64, u64),
    exclusive: bool,
}

impl RangeLock {
    /// 🚦️ Takes the lock without waiting; contention, in or beyond this process, is `Busy`.
    pub(crate) fn acquire(path: &Path, exclusive_mode: bool) -> Result<Self, Refusal> {
        let key = named_identity(path)?;
        let mut held = registry();
        if let Some(entry) = held.get_mut(&key) {
            if entry.exclusive || exclusive_mode { return Err(Refusal::Busy); }
            entry.shared += 1;
            return Ok(Self { file: entry.file.clone(), key, exclusive: false });
        }
        let file = match open(path, true) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied && !exclusive_mode => open(path, false).map_err(|_| Refusal::Unavailable)?,
            Err(_) => return Err(Refusal::Unavailable),
        };
        let handle = semio_framework_filesystem_workspace::EntryFacts::from_handle(&file, "resource lease").map_err(|_| Refusal::Unavailable)?;
        if handle.directory || handle.physical_identity() != key { return Err(Refusal::Invalid); }
        let acquired = if exclusive_mode { exclusive(&file) } else { shared(&file) }.map_err(|_| Refusal::Unavailable)?;
        if !acquired { return Err(Refusal::Busy); }
        let file = Arc::new(file);
        held.insert(key, Entry { file: file.clone(), shared: usize::from(!exclusive_mode), exclusive: exclusive_mode });
        Ok(Self { file, key, exclusive: exclusive_mode })
    }

    /// 🕰️ Sets the modification time to now through the held descriptor when it is older than `resolution_ms`.
    pub(crate) fn touch(&self, path: &Path, resolution_ms: u64) {
        let now = std::time::SystemTime::now();
        let Ok(stale) = path.symlink_metadata().and_then(|facts| facts.modified()).map(|at| now.duration_since(at).map_or(false, |age| age.as_millis() as u64 >= resolution_ms)) else { return };
        if stale { let _ = self.file.set_modified(now); }
    }

    /// 📏️ Reports the current byte length of the locked file.
    pub(crate) fn len(&self) -> io::Result<u64> {
        self.file.metadata().map(|facts| facts.len())
    }

    /// 📖️ Fills `buffer` from `offset` through the locked descriptor.
    pub(crate) fn read_exact_at(&self, buffer: &mut [u8], offset: u64) -> io::Result<()> {
        let mut done = 0;
        while done < buffer.len() {
            #[cfg(unix)]
            let count = std::os::unix::fs::FileExt::read_at(&*self.file, &mut buffer[done..], offset + done as u64)?;
            #[cfg(windows)]
            let count = std::os::windows::fs::FileExt::seek_read(&*self.file, &mut buffer[done..], offset + done as u64)?;
            if count == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
            done += count;
        }
        Ok(())
    }

    /// 💾️ Writes the whole image at offset zero and makes it durable; only an exclusive lock may write.
    pub(crate) fn write_image(&self, image: &[u8]) -> io::Result<()> {
        if !self.exclusive { return Err(io::ErrorKind::PermissionDenied.into()); }
        let mut done = 0;
        while done < image.len() {
            #[cfg(unix)]
            let count = std::os::unix::fs::FileExt::write_at(&*self.file, &image[done..], done as u64)?;
            #[cfg(windows)]
            let count = std::os::windows::fs::FileExt::seek_write(&*self.file, &image[done..], done as u64)?;
            done += count;
        }
        self.file.sync_all()
    }
}

impl Drop for RangeLock {
    fn drop(&mut self) {
        let mut held = registry();
        let Some(entry) = held.get_mut(&self.key) else { return };
        if self.exclusive { entry.exclusive = false } else { entry.shared -= 1 }
        if entry.shared == 0 && !entry.exclusive {
            os::release_all(&self.file);
            held.remove(&self.key);
        }
    }
}
