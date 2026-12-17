//! 📥️ Publishes a verified tools-partition runtime to the per-user Windows cache.
use semio_framework_repo_launcher_workspaces::{allowed_path, bounded_file, hex, same_file};

#[path = "🎒️fleet-archive/🦀️.rs"]
pub mod fleet_archive;

#[path = "🌐️download/🦀️.rs"]
pub mod download;
use semio_framework_hash::{Sha256, hex_lower};
use serde_json::Value;
use std::collections::hash_map::RandomState;
use std::fs::{self, File, OpenOptions};
use std::hash::BuildHasher;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const RECEIPT: &str = ".toolchain.json";

struct VerifiedReceipt {
    data: Vec<u8>,
    digest: String,
    size: u64,
}

fn invalid() -> io::Error { io::ErrorKind::InvalidData.into() }

fn cancellation(cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    if cancelled() { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn receipt(directory: &Path, archive: &str) -> io::Result<VerifiedReceipt> {
    let data = bounded_file(&directory.join(RECEIPT), 8192).ok_or_else(invalid)?;
    let document: Value = serde_json::from_slice(&data)?;
    let digest = document["executable"].as_str().filter(|digest| hex(digest, 64)).ok_or_else(invalid)?;
    let size = match document.get("bytes") {
        None | Some(Value::Null) => 0,
        Some(value) => value.as_u64().ok_or_else(invalid)?,
    };
    if document["archive"] != archive { return Err(invalid()); }
    Ok(VerifiedReceipt { data, digest: digest.into(), size })
}

fn copy_checked(source: &Path, mut output: impl Write, proof: &VerifiedReceipt, maximum: u64,
    cancelled: &mut impl FnMut() -> bool) -> io::Result<fs::Permissions> {
    let before = fs::symlink_metadata(source)?;
    if !before.is_file() || before.len() == 0 || before.len() > maximum
        || (proof.size != 0 && before.len() != proof.size) { return Err(invalid()); }
    let mut input = File::open(source)?;
    let opened = input.metadata()?;
    if !same_file(&before, &opened) || opened.len() != before.len() { return Err(invalid()); }

    let mut digest = Sha256::new();
    let mut count = 0u64;
    let mut buffer = vec![0; 128 << 10];
    loop {
        cancellation(cancelled)?;
        let read = input.read(&mut buffer)?;
        if read == 0 { break; }
        count += read as u64;
        if count > before.len() { return Err(invalid()); }
        digest.update(&buffer[..read]);
        output.write_all(&buffer[..read])?;
    }
    let after = fs::symlink_metadata(source)?;
    if count != before.len() || !same_file(&opened, &after) || after.len() != count
        || opened.modified()? != after.modified()? || hex_lower(&digest.finalize()) != proof.digest
    { return Err(invalid()); }
    Ok(before.permissions())
}

fn verify_peer(dest: &Path, executable: &str, archive: &str, maximum: u64,
    cancelled: &mut impl FnMut() -> bool) -> io::Result<PathBuf> {
    if !dest.symlink_metadata()?.is_dir() || dest.read_link().is_ok() { return Err(invalid()); }
    let path = dest.join(executable);
    copy_checked(&path, io::sink(), &receipt(dest, archive)?, maximum, cancelled)?;
    Ok(path)
}

/// 🧲 Owns runtime provisioning or the executable already installed by a peer.
pub enum DownloadLease {
    Owned(Lock),
    Installed(PathBuf),
}

/// 🏷 Retains the physical provisioning claim until its owner finishes.
pub struct Lock { path: PathBuf, file: File }

/// 🗝️ Identifies the expected executable in the managed runtime cache.
pub struct Installation<'a> {
    pub directory: &'a Path,
    pub executable: &'a str,
    pub digest: &'a str,
}

impl Drop for Lock {
    fn drop(&mut self) {
        if let (Ok(before), Ok(current)) = (self.file.metadata(), self.path.symlink_metadata()) {
            if same_file(&before, &current) { let _ = fs::remove_file(&self.path); }
        }
    }
}

/// ⏳ Claims runtime provisioning or waits for the current peer.
pub fn download_lease(
    pin: &Installation<'_>, maximum: u64,
    cancelled: &mut impl FnMut() -> bool, waiting: impl FnOnce(),
) -> io::Result<DownloadLease> {
    use std::time::{Duration, Instant};
    if !hex(pin.digest, 64) { return Err(invalid()); }
    let parent = pin.directory.parent().ok_or_else(invalid)?;
    let path = parent.join(format!(".lock-{}", &pin.digest[..16]));
    if !allowed_path(&path) { return Err(invalid()); }
    fs::create_dir_all(parent)?;
    let mut waiting = Some(waiting);
    let deadline = Instant::now() + Duration::from_secs(1800);
    loop {
        cancellation(cancelled)?;
        if let Ok(path) = verify_peer(pin.directory, pin.executable, pin.digest, maximum, cancelled) {
            return Ok(DownloadLease::Installed(path));
        }
        let mut open = OpenOptions::new();
        open.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            open.mode(0o600);
        }
        match open.open(&path) {
            Ok(file) => {
                let mut lock = Lock { path, file };
                write!(lock.file, "{}", std::process::id())?;
                return Ok(DownloadLease::Owned(lock));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        if let Ok(facts) = path.symlink_metadata() {
            if !facts.is_file() { return Err(invalid()); }
            if facts.modified().ok().and_then(|time| time.elapsed().ok()).is_some_and(|age| age > Duration::from_secs(1200))
                && path.symlink_metadata().is_ok_and(|current| same_file(&facts, &current) && facts.modified().ok() == current.modified().ok())
            {
                let _ = fs::remove_file(&path);
            }
        }
        if let Some(waiting) = waiting.take() { waiting(); }
        if Instant::now() >= deadline { return Err(io::ErrorKind::TimedOut.into()); }
        std::thread::sleep(Duration::from_millis(100));
    }
}

struct Staging(PathBuf);

impl Drop for Staging {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

impl Staging {
    fn create(parent: &Path) -> io::Result<Self> {
        fs::create_dir_all(parent)?;
        let random = RandomState::new();
        for attempt in 0..8 {
            let path = parent.join(format!(".prepare-{:016x}", random.hash_one(attempt)));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }
}

/// 🔏️ Copies the verified bundled runtime and its receipt into the managed user namespace in one publication.
#[cfg(any(windows, test))]
pub fn adopt(tools: &Path, dest: &Path, executable: &str, archive: &str, maximum: u64,
    mut cancelled: impl FnMut() -> bool) -> io::Result<PathBuf> {
    cancellation(&mut cancelled)?;
    let parent = dest.parent().ok_or_else(invalid)?;
    let source = tools.join(executable);
    let output = dest.join(executable);
    let staged_name = parent.join(".prepare-0123456789abcdef");
    if !tools.is_absolute() || !dest.is_absolute() || !hex(archive, 64)
        || Path::new(executable).file_name().is_none_or(|name| name != executable)
        || [&source, &output, &staged_name.join(executable), &staged_name.join(RECEIPT)]
            .iter().any(|path| !allowed_path(path))
    { return Err(invalid()); }
    if fs::symlink_metadata(dest).is_ok() { return verify_peer(dest, executable, archive, maximum, &mut cancelled); }
    let proof = receipt(tools, archive)?;
    let staging = Staging::create(parent)?;
    let mut staged_executable = OpenOptions::new().write(true).create_new(true).open(staging.0.join(executable))?;
    let permissions = copy_checked(&source, &mut staged_executable, &proof, maximum, &mut cancelled)?;
    #[cfg(unix)]
    staged_executable.set_permissions(permissions)?;
    #[cfg(windows)]
    let _ = permissions;
    staged_executable.sync_all()?;
    drop(staged_executable);
    write_receipt(&staging.0, &proof.data)?;
    publish(staging, dest, output, executable, archive, maximum, &mut cancelled)
}

fn write_receipt(directory: &Path, data: &[u8]) -> io::Result<()> {
    let mut receipt = OpenOptions::new().write(true).create_new(true).open(directory.join(RECEIPT))?;
    receipt.write_all(data)?;
    receipt.sync_all()
}

fn publish(staging: Staging, dest: &Path, output: PathBuf, executable: &str, archive: &str, maximum: u64,
    cancelled: &mut impl FnMut() -> bool) -> io::Result<PathBuf> {
    let mut delay = 10;
    loop {
        cancellation(cancelled)?;
        match fs::rename(&staging.0, dest) {
            Ok(()) => return Ok(output),
            Err(error) => match verify_peer(dest, executable, archive, maximum, cancelled) {
                Ok(path) => return Ok(path),
                Err(peer) if peer.kind() == io::ErrorKind::Interrupted => return Err(peer),
                Err(_) if cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32))
                    && !dest.exists() && delay <= 1280 => {
                    let until = std::time::Instant::now() + std::time::Duration::from_millis(delay);
                    while let Some(left) = until.checked_duration_since(std::time::Instant::now()) {
                        cancellation(cancelled)?;
                        std::thread::sleep(left.min(std::time::Duration::from_millis(100)));
                    }
                    delay *= 2;
                }
                Err(_) => return Err(error),
            },
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
