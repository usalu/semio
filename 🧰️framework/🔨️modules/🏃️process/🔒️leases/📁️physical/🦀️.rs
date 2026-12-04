//! 🔐️ Retains a physical file under the host's whole-file lock until the owner releases it.

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) struct PhysicalLock {
    file: File,
    path: PathBuf,
}

impl PhysicalLock {
    /// 📂️ Opens or publishes the persistent lock file without following its final component.
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        if !path.is_absolute() || path.to_str().is_none_or(|value| value.encode_utf16().count() > 256) {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            #[cfg(target_os = "macos")]
            const NOFOLLOW: i32 = 0x0100;
            #[cfg(not(target_os = "macos"))]
            const NOFOLLOW: i32 = 0x20000;
            options.mode(0o600).custom_flags(NOFOLLOW);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x0020_0000);
        }
        let lock = Self { file: options.open(path)?, path: path.to_owned() };
        lock.verify()?;
        Ok(lock)
    }

    /// 🚦️ Reports contention without taking over a live owner's lock.
    pub(crate) fn try_take(&self) -> io::Result<bool> {
        match self.file.try_lock() {
            Ok(()) => self.verify().map(|()| true),
            Err(TryLockError::WouldBlock) => Ok(false),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// 🧷️ Checks that the locked descriptor still names the published file.
    pub(crate) fn verify(&self) -> io::Result<()> {
        let named = self.path.symlink_metadata()?;
        if !named.is_file() || !self.file.metadata()?.is_file() || !same_file(&self.file, &self.path)? {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Original physical lock file required"));
        }
        Ok(())
    }
}

#[cfg(unix)]
fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let opened = file.metadata()?;
    let named = path.symlink_metadata()?;
    Ok(named.is_file() && opened.dev() == named.dev() && opened.ino() == named.ino() && opened.nlink() == 1)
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
