//! 🔐️ Observes the exact Original's already-held POSIX SQLite writer.

use semio_framework_repo_cache_store::StoreIdentityError;
use semio_framework_process_lease_transaction::{database_path,is_original_lease_header};
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const SQLITE_LOCK_START: i64 = 0x4000_0000;
const SQLITE_LOCK_BYTES: i64 = 512;

pub struct BorrowedWriter {
    path: PathBuf,
    file: File,
    identity: (u64, u64),
    parent: libc::pid_t,
}

impl BorrowedWriter {
    pub fn bind(namespace: &Path, resource: &str, identity: (u64, u64)) -> Result<Self, StoreIdentityError> {
        let path = database_path(namespace, resource).map_err(|_| StoreIdentityError::Unavailable)?;
        let mut file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(&path).map_err(|_| StoreIdentityError::Unavailable)?;
        let parent = unsafe { libc::getppid() };
        let writer = Self { path, file: file.try_clone().map_err(|_| StoreIdentityError::Unavailable)?, identity, parent };
        writer.check()?;
        let mut header = [0; 100];
        file.read_exact(&mut header).map_err(|_| StoreIdentityError::Changed)?;
        if !is_original_lease_header(&header) {
            return Err(StoreIdentityError::Changed);
        }
        writer.check()?;
        Ok(writer)
    }

    pub fn check(&self) -> Result<(), StoreIdentityError> {
        let named = self.path.symlink_metadata().map_err(|_| StoreIdentityError::Changed)?;
        let held = self.file.metadata().map_err(|_| StoreIdentityError::Changed)?;
        if self.parent <= 1 || unsafe { libc::getppid() } != self.parent
            || !named.is_file() || named.nlink() != 1 || held.nlink() != 1
            || self.identity != (named.dev(), named.ino()) || self.identity != (held.dev(), held.ino())
        {
            return Err(StoreIdentityError::Changed);
        }
        let mut lock: libc::flock = unsafe { std::mem::zeroed() };
        lock.l_type = libc::F_RDLCK as _;
        lock.l_whence = libc::SEEK_SET as _;
        lock.l_start = SQLITE_LOCK_START + 2;
        lock.l_len = SQLITE_LOCK_BYTES - 2;
        if unsafe { libc::fcntl(self.file.as_raw_fd(), libc::F_GETLK, &mut lock) } != 0
            || lock.l_type != libc::F_WRLCK || lock.l_pid != self.parent
            || lock.l_start != SQLITE_LOCK_START || lock.l_len != SQLITE_LOCK_BYTES
            || i32::from(lock.l_whence) != libc::SEEK_SET
        {
            return Err(StoreIdentityError::Unavailable);
        }
        Ok(())
    }
}
