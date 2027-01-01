//! 📂️ Opens regular native files without waiting on swapped Unix FIFOs.

use std::{fs::{File, Metadata, OpenOptions}, io, path::Path};

fn invalid_file() -> io::Error { io::Error::new(io::ErrorKind::InvalidInput, "path is not a regular file") }

#[cfg(unix)]
fn same_file(before: &Metadata, after: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    before.dev() == after.dev() && before.ino() == after.ino()
}

#[cfg(not(unix))]
fn same_file(_: &Metadata, _: &Metadata) -> bool { true }

fn open_verified(path: &Path, before: &Metadata, _reject_links: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(any(target_arch = "mips", target_arch = "mips64", target_arch = "mips32r6", target_arch = "mips64r6"))]
        let nonblock = 0x80;
        #[cfg(any(target_arch = "sparc", target_arch = "sparc64"))]
        let nonblock = 0x4000;
        #[cfg(not(any(target_arch = "mips", target_arch = "mips64", target_arch = "mips32r6", target_arch = "mips64r6", target_arch = "sparc", target_arch = "sparc64")))]
        let nonblock = 0x800;
        options.custom_flags(nonblock);
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(4);
    }
    #[cfg(windows)]
    if _reject_links {
        use std::os::windows::fs::OpenOptionsExt;
        const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        options.custom_flags(OPEN_REPARSE_POINT);
    }
    let file = options.open(path)?;
    let after = file.metadata()?;
    #[cfg(windows)]
    if _reject_links {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x0400;
        if after.file_attributes() & REPARSE_POINT != 0 { return Err(invalid_file()); }
    }
    if !after.is_file() || !same_file(before, &after) { return Err(invalid_file()); }
    Ok(file)
}

/// 🗝️ Follows regular-file symlinks, rejecting non-files both before and after the descriptor is opened.
pub fn open_regular_read(path: &Path) -> io::Result<File> {
    let before = std::fs::metadata(path)?;
    if !before.is_file() { return Err(invalid_file()); }
    open_verified(path, &before, false)
}

/// 🧷️ Opens a managed blob file without following a final symbolic link.
pub(crate) fn open_blob_read(path: &Path) -> io::Result<File> {
    let before = std::fs::symlink_metadata(path)?;
    if !before.is_file() { return Err(invalid_file()); }
    open_verified(path, &before, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Read, sync::atomic::{AtomicU64, Ordering}};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct TestDirectory(std::path::PathBuf);
    impl Drop for TestDirectory { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    fn setup() -> (TestDirectory, serde_json::Value) {
        let fixture = serde_json::from_str(include_str!("🧪️regular-file.json")).unwrap();
        let name = format!("semio-regular-file-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let directory = root.join(name);
        std::fs::create_dir(&directory).unwrap();
        (TestDirectory(directory), fixture)
    }
    #[test]
    fn opens_regular_files_and_rejects_directories() {
        let (directory, fixture) = setup();
        let file = directory.0.join(fixture["regular"].as_str().unwrap());
        let folder = directory.0.join(fixture["directory"].as_str().unwrap());
        std::fs::write(&file, b"sample").unwrap(); std::fs::create_dir(&folder).unwrap();
        let mut bytes = Vec::new(); open_regular_read(&file).unwrap().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"sample");
        assert_eq!(open_regular_read(&file).is_ok(), fixture["expected"]["regular"].as_bool().unwrap());
        assert_eq!(open_regular_read(&folder).is_ok(), fixture["expected"]["directory"].as_bool().unwrap());
    }
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
    #[test]
    fn follows_symlinks_and_rejects_a_fifo_after_preflight() {
        use std::{ffi::CString, os::unix::{ffi::OsStrExt, fs::symlink}};
        extern "C" { fn mkfifo(path: *const std::ffi::c_char, mode: u32) -> std::ffi::c_int; }
        let (directory, fixture) = setup();
        let file = directory.0.join(fixture["regular"].as_str().unwrap());
        let alias = directory.0.join(fixture["alias"].as_str().unwrap());
        let fifo = directory.0.join(fixture["fifo"].as_str().unwrap());
        std::fs::write(&file, b"sample").unwrap(); symlink(&file, &alias).unwrap();
        assert_eq!(open_regular_read(&alias).is_ok(), fixture["expected"]["alias"].as_bool().unwrap());
        assert_eq!(open_regular_read(&alias).unwrap().metadata().unwrap().len(), 6);
        assert!(open_blob_read(&alias).is_err());
        let raw = CString::new(fifo.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { mkfifo(raw.as_ptr(), 0o600) }, 0);
        let before = std::fs::metadata(&file).unwrap();
        assert_eq!(open_regular_read(&fifo).is_ok(), fixture["expected"]["fifo"].as_bool().unwrap());
        assert!(open_verified(&fifo, &before, false).is_err());
        let replacement = directory.0.join("replacement.zip");
        std::fs::write(&replacement, b"other").unwrap();
        std::fs::rename(&replacement, &file).unwrap();
        assert!(open_verified(&file, &before, false).is_err());
    }
}
