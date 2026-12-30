
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

const LATCH: &[u8] = br#"{"version":1,"held":true}"#;

/// 📁 The durable local latch below the replica state directory.
pub struct FileFence {
    path: PathBuf,
}

impl FileFence {
    /// 📍 Selects the latch used by the owner-held worktree and launcher.
    pub fn new(worktree: &Path) -> Self {
        Self { path: worktree.join(".cache").join("f").join("publication-hold-fence.json") }
    }

    fn parent(&self) -> io::Result<&Path> {
        let parent = self.path.parent().ok_or_else(|| io::Error::other("missing fence parent"))?;
        if !std::fs::symlink_metadata(parent)?.is_dir() {
            return Err(io::Error::other("fence parent is not a directory"));
        }
        Ok(parent)
    }

    fn read_latch(&self) -> io::Result<Option<File>> {
        self.parent()?;
        let before = match std::fs::symlink_metadata(&self.path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !before.is_file() || before.len() != LATCH.len() as u64 {
            return Err(io::Error::other("invalid publication fence file"));
        }
        let mut file = File::open(&self.path)?;
        let mut data = Vec::new();
        (&mut file).take(LATCH.len() as u64 + 1).read_to_end(&mut data)?;
        if data != LATCH {
            return Err(io::Error::other("invalid publication fence record"));
        }
        Ok(Some(file))
    }
}

impl FenceStorage for FileFence {
    fn latched(&self) -> io::Result<bool> {
        Ok(self.read_latch()?.is_some())
    }

    fn latch_durably(&mut self) -> io::Result<()> {
        let parent = self.parent()?;
        let file = match OpenOptions::new().write(true).create_new(true).open(&self.path) {
            Ok(mut file) => {
                file.write_all(LATCH)?;
                file
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                self.read_latch()?.ok_or_else(|| io::Error::other("publication fence disappeared"))?;
                OpenOptions::new().write(true).open(&self.path)?
            }
            Err(error) => return Err(error),
        };
        file.sync_all()?;
        sync_directory(parent)
    }
}

/// 💾 Flushes the latch directory using the coordinator durability convention.
#[cfg(unix)]
fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

/// 🪟 Flushes a writable Windows directory handle.
#[cfg(windows)]
fn sync_directory(path: &Path) -> io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    OpenOptions::new().write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(path)?.sync_all()
}

#[cfg(test)]
mod storage_tests {
    use super::*;

    #[test]
    fn file_fence_is_create_only_and_survives_reopen() {
        let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("fence-check-{}-{time}", std::process::id()));
        std::fs::create_dir_all(root.join(".cache").join("f")).unwrap();
        let mut fence = FileFence::new(&root);
        assert_eq!(at_drained_boundary(&mut fence, Marker::Held).unwrap(), Decision::Acknowledged);
        let mut reopened = FileFence::new(&root);
        assert_eq!(at_drained_boundary(&mut reopened, Marker::Missing).unwrap(), Decision::Held);
        assert_eq!(at_drained_boundary(&mut reopened, Marker::Off).unwrap(), Decision::Held);
        std::fs::write(&reopened.path, b"interrupted latch").unwrap();
        assert!(reopened.latch_durably().is_err());
        assert_eq!(std::fs::read(&reopened.path).unwrap(), b"interrupted latch");
        std::fs::remove_dir_all(root).unwrap();
    }
}
