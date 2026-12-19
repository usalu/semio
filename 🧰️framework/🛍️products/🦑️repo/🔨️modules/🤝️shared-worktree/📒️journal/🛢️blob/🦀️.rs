//! 🛢️ The immutable blobs of a store: the single-pass hashed copy, the verified copy, `store_blob`, `write_blob` and `repair_blob`, twins of `copyHashedV1`, `copyVerifiedV1`, `storeBlobV1`, `writeBlobV1` and `repairBlobV1`. A blob is named by the sha256 of the bytes that were written, so name and content cannot differ; every long copy reports progress and polls cancellation between chunks.
//! @see ../🟦️.ts

use super::{clone::try_clone, check, hlc::require_origin, store::{ensure_directory, rename_with_retry, stage, store_paths}, Cancelled, Error};
use semio_framework_hash::{hex_lower, Sha256};
use std::{collections::HashSet, fs, io::{self, Read, Write}, path::{Path, PathBuf}, sync::Mutex, time::SystemTime};

pub use super::clone::LARGE_BLOB_BYTES;

/// 📏️ The bytes of one copy chunk.
pub const COPY_CHUNK: usize = 1 << 20;
/// 🚰️ How many bytes an upload writes before it flushes them to the store.
pub const STORE_FLUSH_BYTES: u64 = 32 * 1024 * 1024;
const VERIFIED_LIMIT: usize = 100_000;

static VERIFIED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);
static ENSURED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);

fn verified<R>(work: impl FnOnce(&mut HashSet<PathBuf>) -> R) -> R { work(VERIFIED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashSet::new)) }

fn note_verified(target: &Path) { verified(|set| { if set.len() >= VERIFIED_LIMIT { set.clear(); } set.insert(target.to_owned()); }); }

/// 🧱️ The blob file of a content hash.
pub fn blob_path(store: &Path, sha256: &str) -> Result<PathBuf, Error> {
    if !super::event::is_sha(sha256) { return Err(Error::Refused("sha256", sha256.to_owned())); }
    Ok(store_paths(store).blobs.join(&sha256[..2]).join(sha256))
}

/// 🔏️ Whether to fsync a copy: always, never, or decided from the sha256 of the copied bytes (a copy that is going to be dropped is not synced). `Data` hands the bytes to the device with the plain `fsync` (on Apple systems `sync_all` is a full drive-cache flush that costs about 7 ms a file and does not run in parallel) and leaves the drive-cache barrier to one `barrier` call that ends the whole batch.
pub enum Sync<'a> { No, Yes, Data, Decide(&'a mut dyn FnMut(&str) -> bool) }

/// 🧱️ Hands the written bytes of `file` to the device: the plain `fsync` where `sync_all` would flush the whole drive cache (Apple), else `sync_all`.
/// @see https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fsync.2.html
#[cfg(target_vendor = "apple")]
pub fn flush_data(file: &fs::File) -> io::Result<()> {
    unsafe extern "C" { fn fsync(descriptor: i32) -> i32; }
    use std::os::fd::AsRawFd;
    match unsafe { fsync(file.as_raw_fd()) } { 0 => Ok(()), _ => Err(io::Error::last_os_error()) }
}

/// 🧱️ Hands the written bytes of `file` to the device (`sync_all` on this platform).
#[cfg(not(target_vendor = "apple"))]
pub fn flush_data(file: &fs::File) -> io::Result<()> { file.sync_all() }

/// 🚧️ The drive-cache barrier that ends a batch of `Sync::Data` copies in `directory`: one full flush instead of one per file.
#[cfg(unix)]
pub fn barrier(directory: &Path) -> io::Result<()> { fs::File::open(directory)?.sync_all() }

/// 🚧️ No barrier is left to take where every `Sync::Data` copy already flushed the whole file buffer of the volume (`sync_all` of Windows).
#[cfg(not(unix))]
pub fn barrier(_directory: &Path) -> io::Result<()> { Ok(()) }

/// 🪛️ The options of one copy.
pub struct CopyOptions<'a> {
    pub cancelled: Cancelled<'a>,
    pub progress: Option<&'a mut dyn FnMut(u64, u64)>,
    pub sync: Sync<'a>,
    pub mode: u32,
    pub clone: bool,
    pub flush_bytes: Option<u64>,
}

impl<'a> CopyOptions<'a> {
    /// 🪛️ Plain options: no progress, no sync, mode 0644, no clone, never cancelled.
    pub fn plain(cancelled: Cancelled<'a>) -> Self { Self { cancelled, progress: None, sync: Sync::No, mode: 0o644, clone: false, flush_bytes: None } }
}

/// 🔣️ What one pass saw: the sha256 of the bytes that were copied, their count, and whether the source stayed unchanged.
#[derive(Debug, PartialEq, Eq)]
pub struct Copied { pub sha256: String, pub bytes: u64, pub stable: bool }

fn tick(options: &mut CopyOptions<'_>, done: u64, total: u64) { if let Some(progress) = options.progress.as_mut() { progress(done, total); } }

#[cfg(unix)]
fn set_mode(file: &fs::File, mode: u32) -> io::Result<()> { use std::os::unix::fs::PermissionsExt; file.set_permissions(fs::Permissions::from_mode(mode)) }

#[cfg(not(unix))]
fn set_mode(_: &fs::File, _: u32) -> io::Result<()> { Ok(()) }

/// 🔏️ Applies `mode` to `path` only when it is a regular file and not a link: a directory that took a file mode would lose its search bit and fail every child with `EACCES`, and a link would carry the mode to its target. Returns whether the mode was applied.
/// @see ../../🔏️file-mode/🧬️vectors.json the shared vectors of the TypeScript twin
pub fn chmod_file_only(path: &Path, mode: u32) -> bool {
    if !fs::symlink_metadata(path).map(|info| info.file_type().is_file()).unwrap_or(false) { return false; }
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; fs::set_permissions(path, fs::Permissions::from_mode(mode)).is_ok() }
    #[cfg(not(unix))]
    { let _ = mode; true }
}

fn chmod(path: &Path, mode: u32) -> io::Result<()> {
    if chmod_file_only(path, mode) { Ok(()) } else { Err(io::Error::new(io::ErrorKind::InvalidInput, "mode refused: not a regular file")) }
}

fn create_new(target: &Path, mode: u32) -> io::Result<fs::File> {
    let mut open = fs::OpenOptions::new();
    open.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, mode);
    #[cfg(not(unix))]
    let _ = mode;
    open.open(target)
}

fn pass(source: &Path, target: &Path, options: &mut CopyOptions<'_>, input: &mut fs::File, before: &fs::Metadata) -> Result<(String, u64), Error> {
    check(options.cancelled)?;
    let (mut hash, mut buffer, mut bytes, size) = (Sha256::new(), vec![0u8; COPY_CHUNK], 0u64, before.len());
    let mut cloned = None;
    if options.clone && try_clone(source, target, size)? {
        chmod(target, 0o600)?;
        let mut copy = fs::OpenOptions::new().read(true).write(true).open(target)?;
        loop {
            check(options.cancelled)?;
            let count = copy.read(&mut buffer)?;
            if count == 0 { break; }
            hash.update(&buffer[..count]);
            bytes += count as u64;
            tick(options, bytes, size);
        }
        set_mode(&copy, options.mode)?;
        cloned = Some(copy);
    }
    let was_cloned = cloned.is_some();
    let output = match cloned {
        Some(copy) => copy,
        None => {
            let mut output = create_new(target, options.mode)?;
            let mut unflushed = 0u64;
            loop {
                check(options.cancelled)?;
                let count = input.read(&mut buffer)?;
                if count == 0 { break; }
                hash.update(&buffer[..count]);
                output.write_all(&buffer[..count])?;
                bytes += count as u64;
                unflushed += count as u64;
                tick(options, bytes, size);
                if options.flush_bytes.is_some_and(|limit| unflushed >= limit) { output.sync_data()?; unflushed = 0; tick(options, bytes, size); }
            }
            set_mode(&output, options.mode)?;
            output
        }
    };
    let digest = hex_lower(&hash.finalize());
    let wanted = match &mut options.sync { Sync::No => false, Sync::Yes | Sync::Data => true, Sync::Decide(decide) => decide(&digest) };
    if wanted { if matches!(options.sync, Sync::Data) { flush_data(&output)?; } else { output.sync_all()?; } }
    if was_cloned { let _ = output.set_modified(SystemTime::now()); }
    Ok((digest, bytes))
}

/// 🧫️ Copies `source` to the new file `target` in one pass (read once in 1 MiB chunks, hashed while written) and answers the sha256 of exactly what was written with the stability verdict; a failed, cancelled or unstable copy removes the target; a missing source is an `Io` error of kind `NotFound`.
pub fn copy_hashed(source: &Path, target: &Path, options: &mut CopyOptions<'_>) -> Result<Copied, Error> {
    let mut input = fs::File::open(source)?;
    let before = input.metadata()?;
    let (sha256, bytes) = match pass(source, target, options, &mut input, &before) { Ok(done) => done, Err(error) => { if !matches!(&error, Error::Io(io) if io.kind() == io::ErrorKind::AlreadyExists) { let _ = fs::remove_file(target); } return Err(error); } };
    let after = input.metadata()?;
    let stable = before.len() == after.len() && before.modified()? == after.modified()? && bytes == after.len();
    if !stable { let _ = fs::remove_file(target); }
    Ok(Copied { sha256, bytes, stable })
}

/// 🔏️ Copies like `copy_hashed` and compares the sha256 with `expected` in the same pass: `false` (the copy is removed) when they differ.
pub fn copy_verified(source: &Path, target: &Path, expected: &str, options: &mut CopyOptions<'_>) -> Result<bool, Error> {
    let copied = copy_hashed(source, target, options)?;
    if copied.sha256 == expected { return Ok(true); }
    let _ = fs::remove_file(target);
    Ok(false)
}

fn exists(path: &Path) -> io::Result<bool> { match fs::metadata(path) { Ok(_) => Ok(true), Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false), Err(error) => Err(error) } }

fn intact(target: &Path, sha256: &str, alive: Option<&dyn Fn()>, cancelled: Cancelled<'_>) -> Result<bool, Error> {
    if verified(|set| set.contains(target)) { return Ok(true); }
    let mut input = match fs::File::open(target) { Ok(input) => input, Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false), Err(error) => return Err(error.into()) };
    let (mut hash, mut buffer) = (Sha256::new(), vec![0u8; COPY_CHUNK]);
    loop {
        check(cancelled)?;
        let count = input.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
        if let Some(alive) = alive { alive(); }
    }
    if hex_lower(&hash.finalize()) != sha256 { return Ok(false); }
    note_verified(target);
    Ok(true)
}

/// 🤚️ Marks an existing blob as in use by setting its modification time to now and tells whether it was still there.
pub fn touch_blob(target: &Path) -> bool {
    let opened = fs::OpenOptions::new().write(true).open(target).or_else(|_| fs::File::open(target));
    match opened {
        Ok(file) => { let _ = file.set_modified(SystemTime::now()); true }
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    }
}

fn in_directory<T>(store: &Path, directory: &Path, mut work: impl FnMut() -> Result<T, Error>) -> Result<T, Error> {
    let known = ENSURED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashSet::new).contains(directory);
    if !known {
        ensure_directory(store, directory)?;
        let mut set = ENSURED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let set = set.get_or_insert_with(HashSet::new);
        if set.len() >= 4096 { set.clear(); }
        set.insert(directory.to_owned());
    }
    match work() {
        Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
            ENSURED.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get_or_insert_with(HashSet::new).remove(directory);
            ensure_directory(store, directory)?;
            work()
        }
        other => other,
    }
}

/// 🛢️ What `store_blob` did.
#[derive(Debug, PartialEq, Eq)]
pub struct Stored { pub sha256: String, pub bytes: u64, pub stable: bool, pub created: bool }

/// 🛢️ The caller's knowledge and hooks for one store.
pub struct StoreOptions<'a> { pub known: Option<(String, u64)>, pub cancelled: Cancelled<'a>, pub progress: Option<&'a mut dyn FnMut(u64, u64)>, pub alive: Option<&'a dyn Fn()> }

impl<'a> StoreOptions<'a> {
    /// 🛢️ No knowledge, no hooks, never cancelled.
    pub fn plain(cancelled: Cancelled<'a>) -> Self { Self { known: None, cancelled, progress: None, alive: None } }
}

fn hash_local(source: &Path, options: &mut StoreOptions<'_>) -> Result<Copied, Error> {
    let mut input = fs::File::open(source)?;
    let before = input.metadata()?;
    let (mut hash, mut buffer, mut bytes) = (Sha256::new(), vec![0u8; COPY_CHUNK], 0u64);
    loop {
        check(options.cancelled)?;
        let count = input.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
        bytes += count as u64;
        if let Some(alive) = options.alive { alive(); }
    }
    let after = input.metadata()?;
    Ok(Copied { sha256: hex_lower(&hash.finalize()), bytes, stable: before.len() == after.len() && before.modified()? == after.modified()? && bytes == after.len() })
}

/// 🛢️ Stores a file as an immutable blob in one pass and returns its sha256 (the name comes from the bytes that were written): staged in `tmp` while hashing, fsynced when new, then renamed to its name, or dropped when that blob already exists and is intact. With `known` an existing blob is not read at all, and a source whose bytes hash differently is reported unstable; a source of at least `LARGE_BLOB_BYTES` without `known` is hashed locally first, so a pack the store already holds is neither staged nor copied. `stable` false means the source changed while it was read and nothing was stored.
pub fn store_blob(store: &Path, origin: &str, source: &Path, mut options: StoreOptions<'_>) -> Result<Stored, Error> {
    require_origin(origin)?;
    let tmp = store_paths(store).tmp;
    if let Some((sha256, bytes)) = options.known.clone() {
        let target = blob_path(store, &sha256)?;
        if exists(&target)? && intact(&target, &sha256, options.alive, options.cancelled)? && touch_blob(&target) { return Ok(Stored { sha256, bytes, stable: true, created: false }); }
    } else if fs::metadata(source).is_ok_and(|info| info.is_file() && info.len() >= LARGE_BLOB_BYTES) {
        let local = hash_local(source, &mut options)?;
        if local.stable {
            let target = blob_path(store, &local.sha256)?;
            if exists(&target)? && intact(&target, &local.sha256, options.alive, options.cancelled)? && touch_blob(&target) { return Ok(Stored { sha256: local.sha256, bytes: local.bytes, stable: true, created: false }); }
        }
    }
    let temporary = stage(&tmp, origin);
    let mut run = || -> Result<Stored, Error> {
        let mut present = None::<bool>;
        let (alive, cancelled, known) = (options.alive, options.cancelled, options.known.clone());
        let mut progress = options.progress.take();
        let mut beat = |done: u64, total: u64| { if let Some(alive) = alive { alive(); } if let Some(progress) = progress.as_mut() { progress(done, total); } };
        let mut decide = |hash: &str| { present = blob_path(store, hash).ok().and_then(|path| exists(&path).ok()); present != Some(true) };
        let copied = in_directory(store, &tmp, || copy_hashed(source, &temporary, &mut CopyOptions { cancelled, progress: Some(&mut beat), sync: Sync::Decide(&mut decide), mode: 0o644, clone: true, flush_bytes: Some(STORE_FLUSH_BYTES) }))?;
        if !copied.stable || known.as_ref().is_some_and(|(sha, _)| *sha != copied.sha256) { let _ = fs::remove_file(&temporary); return Ok(Stored { sha256: copied.sha256, bytes: copied.bytes, stable: false, created: false }); }
        let target = blob_path(store, &copied.sha256)?;
        let present = match present { Some(value) => value, None => exists(&target)? };
        if present && intact(&target, &copied.sha256, alive, cancelled)? && touch_blob(&target) { let _ = fs::remove_file(&temporary); return Ok(Stored { sha256: copied.sha256, bytes: copied.bytes, stable: true, created: false }); }
        if present { fs::OpenOptions::new().write(true).open(&temporary)?.sync_all()?; }
        let parent = target.parent().unwrap_or(&tmp).to_owned();
        match in_directory(store, &parent, || Ok(fs::rename(&temporary, &target)?)) {
            Ok(()) => {}
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::AlreadyExists || exists(&target)? => { let _ = fs::remove_file(&temporary); return Ok(Stored { sha256: copied.sha256, bytes: copied.bytes, stable: true, created: false }); }
            Err(error) => return Err(error),
        }
        note_verified(&target);
        Ok(Stored { sha256: copied.sha256, bytes: copied.bytes, stable: true, created: true })
    };
    run().inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}

/// 📥️ Stores a file as an immutable blob whose hash the caller already knows, verified against the bytes of the single read; `false` means it was already there and intact, a source that hashes differently or changed while publishing is an error.
pub fn write_blob(store: &Path, origin: &str, sha256: &str, source: &Path, cancelled: Cancelled<'_>) -> Result<bool, Error> {
    let stored = store_blob(store, origin, source, StoreOptions { known: Some((sha256.to_owned(), 0)), ..StoreOptions::plain(cancelled) })?;
    if stored.stable { Ok(stored.created) } else { Err(Error::Refused("blob source (changed while publishing)", sha256.to_owned())) }
}

/// 🫗️ What `repair_blob` did.
#[derive(Debug, PartialEq, Eq)]
pub enum Repair { Intact, Repaired, Unstable }

/// 🫗️ Puts the right bytes under a blob name: the existing blob is hashed afresh and kept when intact; otherwise `source`, which must hash to `sha256` while it is copied, replaces it through a staged copy and a rename, so a reader sees the old file or the new one and never a mix.
pub fn repair_blob(store: &Path, origin: &str, sha256: &str, source: &Path, cancelled: Cancelled<'_>) -> Result<Repair, Error> {
    require_origin(origin)?;
    let (target, tmp) = (blob_path(store, sha256)?, store_paths(store).tmp);
    verified(|set| { set.remove(&target); });
    if intact(&target, sha256, None, cancelled)? { touch_blob(&target); return Ok(Repair::Intact); }
    let temporary = stage(&tmp, origin);
    let run = || -> Result<Repair, Error> {
        let copied = in_directory(store, &tmp, || copy_hashed(source, &temporary, &mut CopyOptions { sync: Sync::Yes, ..CopyOptions::plain(cancelled) }))?;
        if !copied.stable || copied.sha256 != sha256 { let _ = fs::remove_file(&temporary); return Ok(Repair::Unstable); }
        let parent = target.parent().unwrap_or(&tmp).to_owned();
        in_directory(store, &parent, || Ok(rename_with_retry(&temporary, &target)?))?;
        note_verified(&target);
        Ok(Repair::Repaired)
    };
    run().inspect_err(|_| { let _ = fs::remove_file(&temporary); })
}
