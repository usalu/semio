//! 📤️ Writes one checked export in bounded parts beside its final native destination.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(1);

struct StagedPath {
    path: PathBuf,
    destination: PathBuf,
    committed: bool,
}

impl StagedPath {
    fn abort(&mut self) -> io::Result<()> {
        match fs::remove_file(&self.path) {
            Ok(()) => {},
            Err(error) if error.kind() == io::ErrorKind::NotFound => {},
            Err(error) => return Err(error),
        }
        self.committed = true;
        Ok(())
    }
}

fn cleanup_error(primary: io::Error, cleanup: io::Result<()>) -> io::Error {
    match cleanup { Ok(()) => primary, Err(error) => io::Error::other(format!("{primary}; staging cleanup failed: {error}")) }
}

impl Drop for StagedPath {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

pub struct NativeDownloadSink {
    file: File,
    staged: StagedPath,
    maximum: u64,
    exact: bool,
    written: u64,
    failed: bool,
}

pub struct PreparedNativeDownload {
    staged: StagedPath,
}

impl NativeDownloadSink {
    /// 🧳️ Opens an exclusive sibling staging file under the selected save destination.
    pub fn create(destination: &Path, expected: u64) -> io::Result<Self> {
        Self::open(destination, expected, true)
    }

    /// 📦️ Stages a stream whose complete length is known only after its verified writer finishes.
    pub fn create_bounded(destination: &Path, maximum: u64) -> io::Result<Self> {
        Self::open(destination, maximum, false)
    }

    fn open(destination: &Path, maximum: u64, exact: bool) -> io::Result<Self> {
        let parent = destination.parent().filter(|value| !value.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        if destination.file_name().is_none() { return Err(io::ErrorKind::InvalidInput.into()); }
        for _ in 0..32 {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".semio-save-{}-{id:016x}", std::process::id()));
            if destination.file_name().zip(path.file_name()).is_some_and(|(a,b)| a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())) { continue; }
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok(Self { file, staged: StagedPath { path, destination: destination.to_path_buf(), committed: false }, maximum, exact, written: 0, failed: false }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    /// 📦️ Rejects bytes beyond the admitted total before modifying the staged file.
    pub fn write_page(&mut self, bytes: &[u8]) -> io::Result<()> {
        let count = u64::try_from(bytes.len()).map_err(|_| io::ErrorKind::InvalidData)?;
        if self.failed { return Err(io::ErrorKind::BrokenPipe.into()); }
        let Some(end) = self.written.checked_add(count).filter(|value| *value <= self.maximum) else {
            self.failed = true;
            return Err(io::ErrorKind::InvalidData.into());
        };
        if let Err(error) = self.file.write_all(bytes) {
            self.failed = true;
            return Err(error);
        }
        self.written = end;
        Ok(())
    }

    /// 🧹️ Retires the staged file and reports any cleanup failure.
    pub fn abort(self) -> io::Result<()> {
        let Self { file, mut staged, .. } = self;
        drop(file);
        staged.abort()
    }

    /// 🔒️ Prepares the staged file, reporting a cleanup failure alongside a preparation refusal.
    pub fn prepare_checked(self) -> io::Result<PreparedNativeDownload> {
        let Self { file, mut staged, maximum, exact, written, failed } = self;
        let checked = (|| {
            if failed { return Err(io::ErrorKind::BrokenPipe.into()); }
            if (exact && written != maximum) || file.metadata()?.len() != written { return Err(io::ErrorKind::UnexpectedEof.into()); }
            file.sync_all()
        })();
        drop(file);
        if let Err(error) = checked { return Err(cleanup_error(error, staged.abort())); }
        Ok(PreparedNativeDownload { staged })
    }

    /// 🔒️ Settles the whole exact file before the caller rechecks the live document authority.
    pub fn prepare(self) -> io::Result<PreparedNativeDownload> {
        if self.failed { return Err(io::ErrorKind::BrokenPipe.into()); }
        if (self.exact && self.written != self.maximum) || self.file.metadata()?.len() != self.written { return Err(io::ErrorKind::UnexpectedEof.into()); }
        self.file.sync_all()?;
        drop(self.file);
        Ok(PreparedNativeDownload { staged: self.staged })
    }
}

pub(super) struct NativeMemorySink {
    bytes: Vec<u8>,
    expected: usize,
    failed: bool,
}

impl NativeMemorySink {
    pub(super) fn new(expected: usize, maximum: usize) -> io::Result<Self> {
        if expected > maximum { return Err(io::ErrorKind::InvalidData.into()); }
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(expected).map_err(|_| io::ErrorKind::OutOfMemory)?;
        Ok(Self { bytes, expected, failed: false })
    }

    pub(super) fn write_page(&mut self, bytes: &[u8]) -> io::Result<()> {
        if self.failed { return Err(io::ErrorKind::BrokenPipe.into()); }
        if self.bytes.len().checked_add(bytes.len()).is_none_or(|end| end > self.expected) {
            self.failed = true;
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }

    pub(super) fn finish(self) -> io::Result<Vec<u8>> {
        if self.failed { return Err(io::ErrorKind::BrokenPipe.into()); }
        if self.bytes.len() != self.expected { return Err(io::ErrorKind::UnexpectedEof.into()); }
        Ok(self.bytes)
    }
}

impl Write for NativeDownloadSink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.write_page(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> { self.file.flush() }
}

impl PreparedNativeDownload {
    /// 🧹️ Retires the prepared file and reports any cleanup failure.
    pub fn abort(mut self) -> io::Result<()> { self.staged.abort() }

    /// 🗃️ Publishes a prepared file or reports a refused publication and cleanup failure.
    pub fn commit_checked(mut self) -> io::Result<()> {
        if let Err(error) = fs::rename(&self.staged.path, &self.staged.destination) { return Err(cleanup_error(error, self.staged.abort())); }
        self.staged.committed = true;
        Ok(())
    }

    /// 🗃️ Publishes the complete staged file after the caller's final authority check.
    pub fn commit(mut self) -> io::Result<()> {
        fs::rename(&self.staged.path, &self.staged.destination)?;
        self.staged.committed = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_abort_and_failed_commit_remove_only_staging() -> io::Result<()> {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("semio-checked-save-{}-{id}", std::process::id()));
        fs::create_dir(&folder)?;
        let result = (|| {
            let path = folder.join("existing");
            fs::write(&path, b"original")?;
            let mut first = NativeDownloadSink::create(&path, 4)?;
            first.write_page(b"part")?;
            first.abort()?;
            assert_eq!(fs::read(&path)?, b"original");
            let blocked = folder.join("directory");
            fs::create_dir(&blocked)?;
            let mut unavailable = StagedPath { path: blocked.clone(), destination: path.clone(), committed: false };
            assert!(unavailable.abort().is_err());
            let mut failed = NativeDownloadSink::create(&blocked, 4)?;
            failed.write_page(b"data")?;
            assert!(failed.prepare_checked()?.commit_checked().is_err());
            assert_eq!(fs::read_dir(&folder)?.count(), 2);
            Ok(())
        })();
        fs::remove_dir_all(&folder)?;
        result
    }

    #[test]
    fn memory_capture_requires_exact_length_and_rejects_overflow() -> io::Result<()> {
        let mut capture = NativeMemorySink::new(4, 4)?;
        capture.write_page(b"ab")?;
        capture.write_page(b"cd")?;
        assert_eq!(capture.finish()?, b"abcd");
        let mut short = NativeMemorySink::new(4, 4)?;
        short.write_page(b"abc")?;
        assert_eq!(short.finish().unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        let mut overflow = NativeMemorySink::new(4, 4)?;
        assert_eq!(overflow.write_page(b"abcde").unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert!(overflow.finish().is_err());
        assert!(NativeMemorySink::new(5, 4).is_err());
        Ok(())
    }

    #[test]
    fn bounded_save_never_publishes_an_overflow_or_replaces_existing_bytes() -> io::Result<()> {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("semio-native-export-{}-{id}", std::process::id()));
        fs::create_dir(&folder)?;
        let result = (|| {
            let path = folder.join("example.semio-archive");
            let mut first = NativeDownloadSink::create_bounded(&path, 8)?;
            first.write_all(b"first")?;
            let prepared = first.prepare()?;
            assert!(!path.exists());
            prepared.commit()?;

            let mut overflow = NativeDownloadSink::create_bounded(&path, 8)?;
            overflow.write_all(b"second")?;
            assert_eq!(overflow.write_all(b"extra").unwrap_err().kind(), io::ErrorKind::InvalidData);
            assert!(overflow.prepare().is_err());

            let mut short = NativeDownloadSink::create(&path, 8)?;
            short.write_all(b"short")?;
            assert!(short.prepare().is_err());
            assert_eq!(fs::read(&path)?, b"first");
            assert_eq!(fs::read_dir(&folder)?.count(), 1);
            Ok(())
        })();
        fs::remove_dir_all(&folder)?;
        result
    }
}
