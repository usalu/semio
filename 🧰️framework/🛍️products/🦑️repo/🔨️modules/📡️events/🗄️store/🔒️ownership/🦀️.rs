//! 🔒️ Serializes event-log histories across append, recovery and replay.

use super::{check, Interrupt, Progress, Store, StoreError};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;

use semio_framework_physical_lock as physical;
use physical::PhysicalLock;

const SUFFIX: &str = ".lock";
const WAIT_STEP: &str = "waiting";
const RETRY_DELAY: Duration = Duration::from_millis(20);

pub(super) fn acquire(
    store: &Store, allow_creation: bool, interrupt: &dyn Interrupt,
) -> Result<Option<PhysicalLock>, StoreError> {
    check(interrupt)?;
    let path = sidecar(&store.path);
    if !allow_creation
        && !exists(&store.path)?
        && !exists(&store.stage_path())?
        && !exists(&store.next_path())?
        && !exists(&path)?
    {
        return Ok(None);
    }
    if allow_creation {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
    }
    check(interrupt)?;
    let lock = PhysicalLock::open(&path)?;
    if !lock.try_take(physical::PhysicalLockMode::Exclusive)? {
        interrupt.report(Progress { current: 0, total: 0, step: WAIT_STEP.into() });
        loop {
            check(interrupt)?;
            if lock.try_take(physical::PhysicalLockMode::Exclusive)? { break; }
            std::thread::sleep(RETRY_DELAY);
        }
    }
    check(interrupt)?;
    for item in [&store.path, &store.stage_path(), &store.next_path()] {
        verify_history_path(item)?;
    }
    Ok(Some(lock))
}

fn sidecar(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(SUFFIX);
    PathBuf::from(name)
}

fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn verify_history_path(path: &Path) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() || !single_link(path, &metadata)? {
        return Err(io::Error::new(ErrorKind::InvalidData, "Original physical event log file required"));
    }
    Ok(())
}

#[cfg(unix)]
fn single_link(_path: &Path, metadata: &fs::Metadata) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    Ok(metadata.nlink() == 1)
}

#[cfg(windows)]
fn single_link(path: &Path, _metadata: &fs::Metadata) -> io::Result<bool> {
    physical::verify_existing(path).map(|()| true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_neutral_ownership_contract() {
        let contract: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🗄️store-ownership.json")).unwrap();
        assert_eq!(contract["lockSuffix"], SUFFIX);
        assert_eq!(contract["waitStep"], WAIT_STEP);
    }
}
