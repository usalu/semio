//! 📄️ Reads one bounded native image retirement file through a pinned, no-follow descriptor and returns its bytes with its identity stamp. The storage core and both retirement backends read receipts and claim sidecars through it, so it sits below all of them. A record that changed while it was read is read again after each pause declared by the descriptor protocol (class `immutable`); only a record that keeps changing is refused as a concurrent edit. The file system is a port so the growth, shrink and bound cases replay without a racing writer.
//! @see ../../../../../📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🧷️descriptor.json
//! @see 🔣️.json

use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

static DESCRIPTOR: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🧷️descriptor.json")).expect("descriptor schema"));

/// 🪪️ The identity facts of one file observation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stat { pub dev: u64, pub ino: u64, pub nlink: u64, pub size: u64, pub mtime_ns: i128, pub ctime_ns: i128, pub file: bool, pub directory: bool, pub symlink: bool }

impl Stat {
    fn stamp(&self) -> String { format!("{}:{}:{}:{}:{}:{}", self.dev, self.ino, self.nlink, self.size, self.mtime_ns, self.ctime_ns) }
}

/// 🔌️ One opened descriptor.
pub trait Handle { fn stat(&mut self) -> std::io::Result<Stat>; fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize>; }

/// 🔌️ The file system the record is read from.
pub trait Fs { fn lstat(&self, path: &Path) -> std::io::Result<Stat>; fn open(&self, path: &Path) -> std::io::Result<Box<dyn Handle + '_>>; }

/// 📖️ A record and its identity stamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record { pub bytes: Vec<u8>, pub stamp: String }

/// 🚫️ Why a read failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error { Changed, Concurrent(String), Terminal, Refused(String) }

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::Changed => formatter.write_str("storage.original-image-retirement-record-changed"), Self::Concurrent(path) => write!(formatter, "Image retirement record changed while it was open: {path}"), Self::Terminal => formatter.write_str("storage.original-native-terminal-record-changed"), Self::Refused(text) => formatter.write_str(text) }
    }
}

/// ⏳️ The pauses between rereads.
pub fn pauses() -> Vec<u64> { DESCRIPTOR["definitions"]["Protocol"]["const"]["pausesMilliseconds"].as_array().map_or_else(Vec::new, |rows| rows.iter().filter_map(Value::as_u64).collect()) }

fn convert(meta: &std::fs::Metadata) -> Stat {
    #[cfg(unix)]
    { use std::os::unix::fs::MetadataExt; Stat { dev: meta.dev(), ino: meta.ino(), nlink: meta.nlink(), size: meta.size(), mtime_ns: i128::from(meta.mtime()) * 1_000_000_000 + i128::from(meta.mtime_nsec()), ctime_ns: i128::from(meta.ctime()) * 1_000_000_000 + i128::from(meta.ctime_nsec()), file: meta.is_file(), directory: meta.is_dir(), symlink: meta.file_type().is_symlink() } }
    #[cfg(not(unix))]
    { let time = |value: std::io::Result<std::time::SystemTime>| value.ok().and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |span| span.as_nanos() as i128); Stat { dev: 0, ino: 0, nlink: 1, size: meta.len(), mtime_ns: time(meta.modified()), ctime_ns: time(meta.created()), file: meta.is_file(), directory: meta.is_dir(), symlink: meta.file_type().is_symlink() } }
}

struct File(std::fs::File);

impl Handle for File {
    fn stat(&mut self) -> std::io::Result<Stat> { self.0.metadata().map(|meta| convert(&meta)) }
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> { std::io::Read::read(&mut self.0, buffer) }
}

/// 🖥️ The real file system.
pub struct Os;

impl Fs for Os {
    fn lstat(&self, path: &Path) -> std::io::Result<Stat> { std::fs::symlink_metadata(path).map(|meta| convert(&meta)) }
    fn open(&self, path: &Path) -> std::io::Result<Box<dyn Handle + '_>> {
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        { use std::os::unix::fs::OpenOptionsExt; options.custom_flags(libc_nofollow()); }
        options.open(path).map(|file| Box::new(File(file)) as Box<dyn Handle>)
    }
}

#[cfg(target_os = "macos")]
fn libc_nofollow() -> i32 { 0x100 }

#[cfg(all(unix, not(target_os = "macos")))]
fn libc_nofollow() -> i32 { 0o400000 }

fn read_once(fs: &dyn Fs, path: &Path, maximum: f64) -> Result<Record, Error> {
    if !(maximum > 0.0 && maximum.fract() == 0.0 && maximum < 9_007_199_254_740_991.0) { return Err(Error::Refused(format!("Bounded original image retirement record required: {} (maximum {maximum} bytes)", path.display()))); }
    let maximum = maximum as u64;
    let mut ancestor = path.parent().map(Path::to_path_buf);
    while let Some(directory) = ancestor {
        let row = fs.lstat(&directory).map_err(|error| Error::Refused(error.to_string()))?;
        if !row.directory || row.symlink { return Err(Error::Refused("Original image retirement ancestry required".to_owned())); }
        ancestor = directory.parent().map(Path::to_path_buf);
    }
    let before = fs.lstat(path).map_err(|error| Error::Refused(error.to_string()))?;
    if !before.file || before.symlink || before.nlink != 1 || before.size > maximum { return Err(Error::Refused(format!("Bounded original image retirement record required: {} is {} with nlink {} and size {} (maximum {maximum})", path.display(), if before.symlink { "a symbolic link" } else if before.file { "a file" } else { "not a file" }, before.nlink, before.size))); }
    let mut handle = fs.open(path).map_err(|error| Error::Refused(error.to_string()))?;
    if handle.stat().map_err(|error| Error::Refused(error.to_string()))?.stamp() != before.stamp() { return Err(Error::Changed); }
    let mut buffer = vec![0u8; before.size as usize + 1];
    let mut length = 0;
    while length < buffer.len() {
        let count = handle.read(&mut buffer[length..]).map_err(|error| Error::Refused(error.to_string()))?;
        if count == 0 { break; }
        length += count;
    }
    buffer.truncate(length);
    let after = fs.lstat(path).map_err(|error| Error::Refused(error.to_string()))?;
    if buffer.len() as u64 != before.size || after.stamp() != before.stamp() || handle.stat().map_err(|error| Error::Refused(error.to_string()))?.stamp() != before.stamp() { return Err(Error::Changed); }
    Ok(Record { bytes: buffer, stamp: before.stamp() })
}

/// 📄️ Reads a bounded single-owner retirement record; a record that changed while it was read is read again after each declared pause.
pub fn read(fs: &dyn Fs, path: &Path, maximum: f64, sleep: &dyn Fn(Duration)) -> Result<Record, Error> {
    let pauses = pauses();
    for attempt in 0.. {
        match read_once(fs, path, maximum) {
            Err(Error::Changed) => match pauses.get(attempt) { Some(pause) => sleep(Duration::from_millis(*pause)), None => return Err(Error::Concurrent(path.display().to_string())) },
            other => return other,
        }
    }
    unreachable!()
}

/// 🔁️ How often and how long to rescan a record whose stamp moved.
#[derive(Debug, Clone, Copy)]
pub struct Rescan { pub rescans: u32, pub delay: Duration }

/// 🔁️ Re-reads a record whose metadata stamp moved under a live replicated worktree and adopts it only while its bytes stay identical to the held bytes; changed content or an unquiet record beyond the bound is refused.
pub fn rescan(fs: &dyn Fs, path: &Path, maximum: f64, held: &Record, policy: Rescan, sleep: &dyn Fn(Duration), on_rescan: &mut dyn FnMut(u32)) -> Result<Record, Error> {
    for attempt in 0..=policy.rescans {
        if attempt > 0 { on_rescan(attempt); sleep(policy.delay); }
        match read(fs, path, maximum, sleep) {
            Err(Error::Concurrent(_)) => continue,
            Err(error) => return Err(error),
            Ok(record) if record.bytes != held.bytes => return Err(Error::Terminal),
            Ok(record) => return Ok(record),
        }
    }
    Err(Error::Terminal)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
