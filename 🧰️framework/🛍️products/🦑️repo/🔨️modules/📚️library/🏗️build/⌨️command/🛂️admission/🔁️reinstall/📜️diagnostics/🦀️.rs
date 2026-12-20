//! 📜️ Bounds the automatic install's diagnostics under the exclusive flight.

use semio_framework_filesystem_workspace::{EntryFacts, Workspace};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(super) struct Log {
    root: PathBuf,
    owner: Workspace,
    active: &'static str,
    previous: &'static str,
    maximum: u64,
    file: Option<File>,
    written: u64,
}

fn io(error: impl std::fmt::Display) -> io::Error { io::Error::other(error.to_string()) }

impl Log {
    pub(super) fn open(root: &Path, active: &'static str, previous: &'static str, maximum: u64) -> io::Result<Self> {
        if maximum == 0 || active == previous { return Err(io::Error::from(io::ErrorKind::InvalidInput)); }
        let root = root.canonicalize()?;
        let owner = Workspace::new(&root).map_err(io)?;
        let mut log = Self { root, owner, active, previous, maximum, file: None, written: 0 };
        log.next()?;
        Ok(log)
    }

    fn generation(&self, name: &str) -> io::Result<Option<EntryFacts>> {
        let facts = self.owner.entry_facts(name, &|| false).map_err(io)?;
        if facts.as_ref().is_some_and(|row| row.directory || row.link_count() != 1 || row.byte_length() > self.maximum) {
            return Err(io::Error::from(io::ErrorKind::InvalidData));
        }
        Ok(facts)
    }

    fn next(&mut self) -> io::Result<()> {
        if Workspace::new(&self.root).and_then(|owner| owner.root_identity()).map_err(io)? != self.owner.root_identity().map_err(io)? {
            return Err(io::Error::from(io::ErrorKind::InvalidData));
        }
        let active = self.generation(self.active)?;
        self.generation(self.previous)?;
        if let Some(file) = self.file.take() {
            let owned = EntryFacts::from_handle(&file, self.active).map_err(io)?;
            if active.as_ref() != Some(&owned) || owned.byte_length() != self.written {
                return Err(io::Error::from(io::ErrorKind::InvalidData));
            }
            file.sync_all()?;
            drop(file);
        }
        let path = self.root.join(self.active);
        if active.is_some() {
            replace(&path, &self.root.join(self.previous))?;
            #[cfg(unix)]
            File::open(&self.root)?.sync_all()?;
        }
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        self.file = Some(options.open(path)?);
        self.written = 0;
        Ok(())
    }

    pub(super) fn write(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            if self.written == self.maximum { self.next()?; }
            let count = (self.maximum - self.written).min(bytes.len() as u64) as usize;
            self.file.as_mut().ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?.write_all(&bytes[..count])?;
            self.written += count as u64;
            bytes = &bytes[count..];
        }
        Ok(())
    }

    pub(super) fn sync(&self) -> io::Result<()> {
        self.file.as_ref().ok_or_else(|| io::Error::from(io::ErrorKind::BrokenPipe))?.sync_all()
    }
}

#[cfg(not(windows))]
fn replace(source: &Path, destination: &Path) -> io::Result<()> { std::fs::rename(source, destination) }

#[cfg(windows)]
fn replace(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(source: *const u16, destination: *const u16, flags: u32) -> i32;
    }
    const REPLACE_EXISTING: u32 = 0x1;
    const WRITE_THROUGH: u32 = 0x8;
    let source: Vec<_> = source.as_os_str().encode_wide().chain([0]).collect();
    let destination: Vec<_> = destination.as_os_str().encode_wide().chain([0]).collect();
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), REPLACE_EXISTING | WRITE_THROUGH) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
