//! 🔒️ Owns a token in the shared writer directory for a host capacity transaction.

use super::{bounded, invalid, new_file, private_directory, require_directory, temporary, LAYOUT};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) struct Writer {
    directory: PathBuf,
    owner: String,
}

impl Writer {
    pub(super) fn try_acquire(root: &Path) -> io::Result<Option<Self>> {
        let directory = root.join(&LAYOUT.lock);
        let prior = directory.join(&LAYOUT.owner);
        match prior.symlink_metadata() {
            Ok(_) => {
                return match Self::reclaim_dead(&directory, &prior) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                    observed => observed.map(|()| None),
                };
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if directory.symlink_metadata().ok().filter(|facts| facts.is_dir())
                    .and_then(|facts| facts.modified().ok())
                    .and_then(|modified| modified.elapsed().ok()).is_some_and(|age| age >= LAYOUT.owner_grace)
                {
                    Self::remove_empty(&directory)?;
                }
            }
            Err(error) => return Err(error),
        }
        let stage = temporary(root);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(io::Error::other)?;
        let owner = format!("{}:{}:{:024x}", std::process::id(), now.as_millis(), now.as_nanos());
        private_directory(&stage)?;
        let result = (|| {
            new_file(&stage.join(&LAYOUT.owner))?.write_all(owner.as_bytes())?;
            super::publication::publish(&stage, &directory, false)
        })();
        if let Err(error) = result {
            fs::remove_dir_all(&stage)?;
            return if error.kind() == io::ErrorKind::AlreadyExists { Ok(None) } else { Err(error) };
        }
        let writer = Self { directory, owner };
        writer.verify()?;
        Ok(Some(writer))
    }

    fn reclaim_dead(directory: &Path, path: &Path) -> io::Result<()> {
        let lock = match super::physical::PhysicalLock::open_existing(path) {
            Ok(lock) => lock,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) if super::physical::PhysicalLock::is_replaced(&error) => return Ok(()),
            Err(error) => return Err(error),
        };
        Self::reclaim_opened(directory, path, &lock)
    }

    /// 🔁️ Judges an owner file held open; a successor that replaced it meanwhile is contention for the next attempt, never a failure.
    pub(super) fn reclaim_opened(directory: &Path, path: &Path, lock: &super::physical::PhysicalLock) -> io::Result<()> {
        let mut bytes = String::new();
        File::open(path)?.take(128).read_to_string(&mut bytes)?;
        let mut parts = bytes.split(':');
        let pid = parts.next().and_then(|value| value.parse::<u64>().ok());
        if parts.next().and_then(|value| value.parse::<u64>().ok()).is_none()
            || !parts.next().is_some_and(|nonce| (8..=32).contains(&nonce.len())
                && nonce.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')))
            || parts.next().is_some()
        {
            let publishing = path.symlink_metadata().ok().and_then(|facts| facts.modified().ok())
                .and_then(|modified| modified.elapsed().ok()).is_none_or(|age| age < LAYOUT.owner_grace);
            return if publishing { Ok(()) } else { Err(super::refusal(
                "The capacity ledger lock names no valid owner and stayed that way past its grace; remove the lock directory when no repo process runs",
                "Die Sperre des Kapazitätsregisters nennt keinen gültigen Besitzer und blieb über die Schonfrist so; das Sperrverzeichnis entfernen, wenn kein repo-Prozess läuft")) };
        }
        if pid.is_some_and(semio_framework_process_identity::process_is_absent) && lock.try_take(super::physical::PhysicalLockMode::Exclusive)? {
            match lock.verify() {
                Err(error) if super::physical::PhysicalLock::is_replaced(&error) => return Ok(()),
                verified => verified?,
            }
            fs::remove_file(path)?;
            Self::remove_empty(directory)?;
        }
        Ok(())
    }

    fn remove_empty(directory: &Path) -> io::Result<()> {
        match fs::remove_dir(directory) {
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty | io::ErrorKind::AlreadyExists) => Ok(()),
            result => result,
        }
    }

    pub(super) fn verify(&self) -> io::Result<()> {
        require_directory(&self.directory)?;
        let path = self.directory.join(&LAYOUT.owner);
        bounded(&path)?;
        if !path.symlink_metadata()?.is_file() { return Err(invalid()); }
        let mut bytes = Vec::new();
        File::open(path)?.take(self.owner.len() as u64 + 1).read_to_end(&mut bytes)?;
        if bytes != self.owner.as_bytes() { return Err(invalid()); }
        Ok(())
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        if self.verify().is_ok() && fs::remove_file(self.directory.join(&LAYOUT.owner)).is_ok() {
            let _ = fs::remove_dir(&self.directory);
        }
    }
}
