//! ✍️ Holds the exclusive SQLite-compatible lock of one ordinary resource.

use super::{database_path, lease_file, named_identity, LeaseReadTransaction, RangeLock, POLICY, SCHEMA};
use super::LeaseTransactionError::{self, Busy, Cancelled, Invalid, Unavailable};
use std::path::{Path, PathBuf};

/// 🔑️ Retains the same exclusive lock as the retained ordinary resource writer.
pub struct LeaseWriteTransaction {
    lock: RangeLock,
    path: PathBuf,
    identity: (u64,u64),
}

impl LeaseWriteTransaction {
    /// 📥️ Opens or initializes an ordinary resource under the existing shared directory admission.
    pub fn try_acquire(directory:&Path, resource:&str, cancelled:&dyn Fn()->bool) -> Result<Self,LeaseTransactionError> {
        if cancelled() { return Err(Cancelled); }
        let rules = &SCHEMA["definitions"];
        let catalog = &rules["ClaimRetentionPolicy"]["properties"]["resource"]["const"];
        if resource==POLICY.admission || catalog==resource { return Err(Invalid); }
        ensure(directory, &POLICY.admission, cancelled)?;
        let admission = LeaseReadTransaction::open(directory, &POLICY.admission, cancelled)?;
        let result = Self::create(directory, resource, cancelled)?;
        drop(admission);
        Ok(result)
    }

    /// 🪪️ Creates the named resource image when absent and holds its exclusive lock, without any admission.
    pub(crate) fn create(directory:&Path, resource:&str, cancelled:&dyn Fn()->bool) -> Result<Self,LeaseTransactionError> {
        let rules = &SCHEMA["definitions"];
        let path = database_path(directory,resource)?;
        let created = match path.symlink_metadata() {
            Ok(_) => false,
            Err(error) if error.kind()==std::io::ErrorKind::NotFound => {
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
                match options.open(&path) {
                    Ok(file) => { if !file.metadata().map_err(|_|Unavailable)?.is_file() { return Err(Invalid); } },
                    Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists => return Err(Busy),
                    Err(_) => return Err(Unavailable),
                }
                true
            }
            Err(_) => return Err(Unavailable),
        };
        let identity = named_identity(&path)?;
        let lock = RangeLock::acquire(&path, true)?;
        if named_identity(&path)?!=identity { return Err(Invalid); }
        if lock.len().map_err(|_|Unavailable)?==0 {
            let sql = rules["RetirementPolicy"]["properties"]["tableSql"]["const"].as_str().ok_or(Invalid)?;
            lock.write_image(&lease_file::image(resource, POLICY.application as u32, sql)?).map_err(|_|Unavailable)?;
            if created { sync_directory(directory); }
            if cancelled() { return Err(Cancelled); }
        }
        let header = lease_file::header(&lock)?;
        if !header.rollback || i64::from(header.application)!=POLICY.application { return Err(Invalid); }
        let (version,name) = lease_file::identity(&lock,&header)?;
        let result=Self { lock,path,identity };
        if version!=1 || name!=resource || !result.original() { return Err(Invalid); }
        if cancelled() { return Err(Cancelled); }
        Ok(result)
    }

    /// 🕰️ Stamps the idle clock of the held resource through its own descriptor once the use resolution has passed.
    pub(crate) fn touch(&self, resolution_ms:u64) { self.lock.touch(&self.path, resolution_ms); }

    /// 🧷️ Checks that the exclusive lock still covers the initial named resource.
    pub fn original(&self) -> bool {
        self.lock.len().is_ok() && named_identity(&self.path)==Ok(self.identity)
    }
}

/// 🌱️ Creates the named resource image when it does not exist yet or was left empty by an interrupted creator, then releases it.
pub(crate) fn ensure(directory:&Path, resource:&str, cancelled:&dyn Fn()->bool) -> Result<(),LeaseTransactionError> {
    match database_path(directory,resource)?.symlink_metadata() {
        Ok(facts) if facts.len()>0 || !facts.is_file() => Ok(()),
        Ok(_) => initialize(directory,resource,cancelled),
        Err(error) if error.kind()==std::io::ErrorKind::NotFound => initialize(directory,resource,cancelled),
        Err(_) => Err(Unavailable),
    }
}

fn initialize(directory:&Path, resource:&str, cancelled:&dyn Fn()->bool) -> Result<(),LeaseTransactionError> {
    match LeaseWriteTransaction::create(directory,resource,cancelled) {
        Ok(_) | Err(Busy) => Ok(()),
        Err(error) => Err(error),
    }
}

fn sync_directory(directory: &Path) {
    #[cfg(unix)]
    if let Ok(handle) = std::fs::File::open(directory) { let _ = handle.sync_all(); }
    #[cfg(not(unix))]
    let _ = directory;
}
