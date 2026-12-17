//! 🔐️ Retains a physical file under the host's whole-file lock until the owner releases it.

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::sync::Mutex;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PhysicalLockMode { Shared, Exclusive }

pub struct PhysicalLock {
    file: File,
    path: PathBuf,
    owner: Mutex<Option<(u32, PhysicalLockMode)>>,
}

impl PhysicalLock {
    /// 📂️ Opens or publishes the persistent lock file without following its final component.
    pub fn open(path: &Path) -> io::Result<Self> {
        Self::open_file(path, true)
    }

    /// 📁 Retains an already published lock without creating a missing successor.
    pub fn open_existing(path: &Path) -> io::Result<Self> {
        Self::open_file(path, false)
    }

    fn open_file(path: &Path, create: bool) -> io::Result<Self> {
        if !path.is_absolute() || path.to_str().is_none_or(|value| value.encode_utf16().count() > 256) {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(create).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            #[cfg(target_os = "macos")]
            const NOFOLLOW: i32 = 0x0100;
            #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
            const NOFOLLOW: i32 = 0x8000;
            #[cfg(not(any(target_os = "macos", all(target_os = "linux", target_arch = "aarch64"))))]
            const NOFOLLOW: i32 = 0x20000;
            options.mode(0o600).custom_flags(NOFOLLOW);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x0020_0000);
        }
        let lock = Self { file: options.open(path)?, path: path.to_owned(), owner: Mutex::new(None) };
        lock.verify()?;
        Ok(lock)
    }

    /// 🚦️ Reports contention without taking over a live owner's lock.
    pub fn try_take(&self, mode: PhysicalLockMode) -> io::Result<bool> {
        let pid = std::process::id();
        let mut owner = self.owner.lock().map_err(|_| io::Error::other("Physical lock owner poisoned"))?;
        if let Some((held_pid, held_mode)) = *owner {
            if held_pid != pid { return Ok(false); }
            if held_mode != mode { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Physical lock mode conversion refused")); }
            return self.verify().map(|()| true);
        }
        match match mode { PhysicalLockMode::Shared => self.file.try_lock_shared(), PhysicalLockMode::Exclusive => self.file.try_lock() } {
            Ok(()) => {
                *owner = Some((pid, mode));
                self.verify().map(|()| true)
            }
            Err(TryLockError::WouldBlock) => Ok(false),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// 🧷️ Checks that the locked descriptor still names the published file.
    pub fn verify(&self) -> io::Result<()> {
        let named = self.path.symlink_metadata()?;
        if !named.is_file() || !self.file.metadata()?.is_file() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Original physical lock file required"));
        }
        if !same_file(&self.file, &self.path)? {
            return Err(io::Error::new(io::ErrorKind::InvalidData, Replaced));
        }
        Ok(())
    }

    /// 🔁️ Tells whether the named path now designates another file than this retained descriptor, which a holder may answer by reopening and verifying the successor; hard links and foreign file types stay refusals.
    pub fn is_replaced(error: &io::Error) -> bool {
        error.kind() == io::ErrorKind::InvalidData && error.get_ref().is_some_and(|inner| inner.is::<Replaced>())
    }
}

#[derive(Debug)]
struct Replaced;

impl std::fmt::Display for Replaced {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Original physical lock file required: the named file was replaced")
    }
}

impl std::error::Error for Replaced {}

impl Drop for PhysicalLock {
    fn drop(&mut self) {
        if self.owner.get_mut().ok().and_then(|owner| *owner).is_some_and(|(pid, _)| pid == std::process::id()) {
            let _ = self.file.unlock();
        }
    }
}

#[cfg(unix)]
fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let opened = file.metadata()?;
    let named = path.symlink_metadata()?;
    if !named.is_file() { return Err(io::Error::new(io::ErrorKind::InvalidData, "Original physical lock file required")); }
    if opened.dev() != named.dev() || opened.ino() != named.ino() { return Ok(false); }
    if opened.nlink() != 1 { return Err(io::Error::new(io::ErrorKind::InvalidData, "Original physical lock file required")); }
    Ok(true)
}

#[cfg(windows)]
pub fn verify_existing(path: &Path) -> io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let file = OpenOptions::new().access_mode(0x80).custom_flags(0x0020_0000).open(path)?;
    if same_file(&file, path)? {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, "Original physical file required"))
    }
}

#[cfg(windows)]
fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    use std::os::windows::{fs::OpenOptionsExt, io::{AsRawHandle, RawHandle}};
    #[repr(C)]
    struct Info { attributes: u32, timestamps: [u32; 6], volume: u32, size: [u32; 2], links: u32, index: [u32; 2] }
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetFileInformationByHandle(file: RawHandle, info: *mut Info) -> i32; }
    let identity = |file: &File| {
        let mut data = std::mem::MaybeUninit::uninit();
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), data.as_mut_ptr()) } == 0 { return Err(io::Error::last_os_error()); }
        let data = unsafe { data.assume_init() };
        if data.attributes & (0x10 | 0x400) != 0 || data.links != 1 { return Err(io::Error::from(io::ErrorKind::InvalidData)); }
        Ok((data.volume, data.index))
    };
    let named = OpenOptions::new().access_mode(0x80).custom_flags(0x0020_0000).open(path)?;
    Ok(identity(file)? == identity(&named)?)
}

#[cfg(test)]
#[test]
fn shared_holders_exclude_exclusive_owners() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let path = root.join(format!("lease-shared-{}", std::process::id()));
    let first = PhysicalLock::open(&path).unwrap();
    let second = PhysicalLock::open_existing(&path).unwrap();
    let writer = PhysicalLock::open_existing(&path).unwrap();
    let mut actual = vec![first.try_take(PhysicalLockMode::Shared).unwrap(), second.try_take(PhysicalLockMode::Shared).unwrap(), writer.try_take(PhysicalLockMode::Exclusive).unwrap()];
    assert!(first.try_take(PhysicalLockMode::Exclusive).is_err());
    drop(first);
    actual.push(writer.try_take(PhysicalLockMode::Exclusive).unwrap());
    drop(second);
    actual.push(writer.try_take(PhysicalLockMode::Exclusive).unwrap());
    let reader = PhysicalLock::open_existing(&path).unwrap();
    actual.push(reader.try_take(PhysicalLockMode::Shared).unwrap());
    drop(reader);
    drop(writer);
    std::fs::remove_file(path).unwrap();
    let expected: Vec<bool> = include_str!("🧪️tests/🧫️fixtures/shared-modes.json").trim_matches(|c| c == '[' || c == ']' || c == '\n').split(',').map(|value| value.trim() == "true").collect();
    assert_eq!(actual, expected);
}

#[cfg(test)]
#[test]
fn duplicated_descriptor_does_not_extend_the_original_lease() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let path = root.join(format!("lease-dup-{}", std::process::id()));
    let first = PhysicalLock::open(&path).unwrap();
    assert!(first.try_take(PhysicalLockMode::Exclusive).unwrap());
    assert!(first.try_take(PhysicalLockMode::Exclusive).unwrap());
    let inherited = first.file.try_clone().unwrap();
    let next = PhysicalLock::open_existing(&path).unwrap();
    let attempt = || if next.try_take(PhysicalLockMode::Exclusive).unwrap() { "acquired" } else { "blocked" };
    let during = attempt();
    drop(first);
    let after = attempt();
    drop(inherited);
    drop(next);
    std::fs::remove_file(path).unwrap();
    assert_eq!([during, after].as_slice(), include_str!("🧪️tests/🧫️fixtures/duplicate-descriptor.txt").lines().collect::<Vec<_>>());
}

#[cfg(all(test, unix))]
#[test]
fn a_replaced_lock_file_is_distinguished_from_a_hard_linked_one() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let path = root.join(format!("lease-replace-{}", std::process::id()));
    let spare = root.join(format!("lease-replace-spare-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let lock = PhysicalLock::open(&path).unwrap();
    lock.verify().unwrap();
    std::fs::hard_link(&path, &spare).unwrap();
    let linked = lock.verify().unwrap_err();
    std::fs::remove_file(&spare).unwrap();
    std::fs::remove_file(&path).unwrap();
    let missing = lock.verify().unwrap_err();
    std::fs::write(&path, b"successor").unwrap();
    let replaced = lock.verify().unwrap_err();
    let successor = PhysicalLock::open_existing(&path).unwrap();
    successor.verify().unwrap();
    drop(lock);
    drop(successor);
    std::fs::remove_file(&path).unwrap();
    let observed = [!PhysicalLock::is_replaced(&linked) && linked.kind() == io::ErrorKind::InvalidData, missing.kind() == io::ErrorKind::NotFound, PhysicalLock::is_replaced(&replaced)];
    assert_eq!(observed, [true; 3]);
}
