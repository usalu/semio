//! 🔐️ Streams a file through SHA-256 like `hashFileV1`: the plain read returns the digest and the final stability check; the checked read reports progress per chunk, polls cancellation between chunks and returns `None` as soon as the opened file or its path changes.
//! @see ../🧪️tests/🧫️fixtures/🔣️.json

use semio_framework_hash::{hex_lower, Sha256};
use std::{fs::{self, File, Metadata}, io::{self, Read}, path::Path};

/// 📏️ The bytes read between two progress reports.
pub const CHUNK_BYTES: u64 = 1 << 20;
/// 📏️ The bytes between two identity checks of a checked read.
pub const IDENTITY_BYTES: u64 = 8 * CHUNK_BYTES;

/// 🔐️ The digest of a file, its length and whether it stayed unchanged while read.
#[derive(Debug, PartialEq, Eq)]
pub struct Hashed { pub sha256: String, pub bytes: u64, pub stable: bool }

/// 🛑️ Why a checked read stopped without a verdict.
#[derive(Debug)]
pub enum HashError { Io(io::Error), Cancelled }

impl From<io::Error> for HashError { fn from(error: io::Error) -> Self { HashError::Io(error) } }

#[derive(PartialEq, Eq)]
struct Stamp { device: u64, inode: u64, size: u64, modified: (i64, i64), changed: (i64, i64), file: bool }

fn stamp(meta: &Metadata) -> Stamp {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Stamp { device: meta.dev(), inode: meta.ino(), size: meta.size(), modified: (meta.mtime(), meta.mtime_nsec()), changed: (meta.ctime(), meta.ctime_nsec()), file: meta.is_file() }
    }
    #[cfg(not(unix))]
    {
        let modified = meta.modified().ok().and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map_or((0, 0), |span| (span.as_secs() as i64, span.subsec_nanos() as i64));
        Stamp { device: 0, inode: 0, size: meta.len(), modified, changed: (0, 0), file: meta.is_file() }
    }
}

/// 🔐️ Streams a file through SHA-256 and reports a stable read when the size and the modification time did not change.
pub fn hash_file(path: &Path) -> io::Result<Hashed> {
    let before = fs::metadata(path)?;
    let (mut hash, mut buffer, mut bytes) = (Sha256::new(), vec![0u8; CHUNK_BYTES as usize], 0u64);
    let mut input = File::open(path)?;
    loop {
        let count = input.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
        bytes += count as u64;
    }
    let after = fs::metadata(path)?;
    let stable = before.len() == after.len() && before.modified()? == after.modified()? && bytes == after.len();
    Ok(Hashed { sha256: hex_lower(&hash.finalize()), bytes, stable })
}

/// 🔐️ The checked read: `Ok(Some((digest, bytes)))` for a file that stayed unchanged, `Ok(None)` when it changed, was replaced or is no regular file.
pub fn hash_file_checked(path: &Path, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64)) -> Result<Option<(String, u64)>, HashError> {
    let gate = || if cancelled() { Err(HashError::Cancelled) } else { Ok(()) };
    gate()?;
    let before = fs::symlink_metadata(path)?;
    gate()?;
    if !before.is_file() { return Ok(None); }
    let mut input = File::open(path)?;
    let (reference, total) = (stamp(&before), before.len());
    let unchanged = |input: &File| -> Result<bool, HashError> {
        let named = match fs::symlink_metadata(path) { Ok(meta) => Some(meta), Err(error) if matches!(error.kind(), io::ErrorKind::NotFound) || error.raw_os_error() == Some(20) => None, Err(error) => return Err(error.into()) };
        let matched = named.is_some_and(|meta| stamp(&meta) == reference) && input.metadata().is_ok_and(|meta| stamp(&meta) == reference);
        gate()?;
        Ok(matched)
    };
    if !unchanged(&input)? { return Ok(None); }
    let (mut hash, mut buffer, mut bytes, mut next) = (Sha256::new(), vec![0u8; CHUNK_BYTES as usize], 0u64, IDENTITY_BYTES);
    while bytes < total {
        gate()?;
        let want = CHUNK_BYTES.min(total - bytes).min(next - bytes) as usize;
        let count = input.read(&mut buffer[..want])?;
        gate()?;
        if count == 0 { return Ok(None); }
        hash.update(&buffer[..count]);
        bytes += count as u64;
        progress(bytes, total);
        gate()?;
        if bytes >= next && bytes < total {
            if !unchanged(&input)? { return Ok(None); }
            next += IDENTITY_BYTES;
        }
    }
    Ok(unchanged(&input)?.then(|| (hex_lower(&hash.finalize()), bytes)))
}
