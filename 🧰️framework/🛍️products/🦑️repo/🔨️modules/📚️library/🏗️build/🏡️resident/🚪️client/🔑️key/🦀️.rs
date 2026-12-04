//! 🔑️ Bounded reads of the local resident authority.

#[cfg(unix)]
#[path = "../../../../../../../../🔨️modules/📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod posix_open;

use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Read},
    path::Path,
};

const LENGTH: usize = 32;

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid resident service key")
}

pub(super) fn read(path: &Path) -> io::Result<Vec<u8>> {
    let directory = path.parent().ok_or_else(invalid)?;
    let parent = fs::symlink_metadata(directory)?;
    if !parent.is_dir() || !private(&parent) { return Err(invalid()); }
    let before = fs::symlink_metadata(path)?;
    if !before.is_file() || !private(&before) || before.len() != LENGTH as u64 { return Err(invalid()); }
    let file = open(path)?;
    let opened = file.metadata()?;
    if !opened.is_file() || !private(&opened) || opened.len() != LENGTH as u64 || !same_metadata(&before, &opened) {
        return Err(invalid());
    }
    let mut bytes = Vec::with_capacity(LENGTH + 1);
    (&file).take((LENGTH + 1) as u64).read_to_end(&mut bytes)?;
    let current_parent = fs::symlink_metadata(directory)?;
    if bytes.len() != LENGTH || !same_file(&opened, &file, path)? || !current_parent.is_dir()
        || !private(&current_parent) || !same_directory(&parent, &current_parent) {
        return Err(invalid());
    }
    Ok(bytes)
}

#[cfg(unix)]
fn private(metadata: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    metadata.uid() == super::transport::user_id() && metadata.mode() & 0o077 == 0
}

#[cfg(unix)]
fn open(path: &Path) -> io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new().read(true).custom_flags(posix_open::physical_flags(false, true)).open(path)
}

#[cfg(unix)]
fn same_file(expected: &Metadata, file: &File, path: &Path) -> io::Result<bool> {
    let opened = file.metadata()?;
    let current = fs::symlink_metadata(path)?;
    Ok(private(&current) && current.is_file() && same_metadata(expected, &opened) && same_metadata(&opened, &current))
}

#[cfg(unix)]
fn same_metadata(expected: &Metadata, current: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    same_directory(expected, current) && expected.len() == current.len() &&
        expected.mtime() == current.mtime() && expected.mtime_nsec() == current.mtime_nsec()
}

#[cfg(unix)]
fn same_directory(expected: &Metadata, current: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    expected.dev() == current.dev() && expected.ino() == current.ino()
}

#[cfg(windows)]
fn same_directory(expected: &Metadata, current: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    expected.creation_time() == current.creation_time()
}

#[cfg(windows)]
fn same_metadata(expected: &Metadata, current: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    same_directory(expected, current) && expected.len() == current.len() && expected.last_write_time() == current.last_write_time()
}

#[cfg(windows)]
fn private(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
}

#[cfg(windows)]
fn open(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(path)
}

#[cfg(windows)]
fn same_file(expected: &Metadata, file: &File, path: &Path) -> io::Result<bool> {
    use std::os::windows::io::{AsRawHandle, RawHandle};

    #[repr(C)]
    struct Information {
        attributes: u32,
        creation: [u32; 2],
        access: [u32; 2],
        write: [u32; 2],
        volume: u32,
        size: [u32; 2],
        links: u32,
        index: [u32; 2],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(handle: RawHandle, information: *mut Information) -> i32;
    }

    let identity = |file: &File| {
        let mut information = std::mem::MaybeUninit::uninit();
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), information.as_mut_ptr()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let information = unsafe { information.assume_init() };
        Ok((information.volume, information.index))
    };
    let metadata = file.metadata()?;
    let current = open(path)?;
    let facts = current.metadata()?;
    Ok(private(&facts) && facts.is_file() && same_metadata(expected, &metadata)
        && same_metadata(&metadata, &facts) && identity(file)? == identity(&current)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn protected_key_matches_shared_authority_cases() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/root-key.json")).unwrap();
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root = base.join(format!("resident-root-key-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());

        for (index, row) in cases.iter().enumerate() {
            if cfg!(windows) && row["posix"] == true { continue; }
            let name = row["name"].as_str().unwrap();
            let case = root.join(index.to_string());
            let authority = case.join("authority");
            let physical = case.join("physical");
            let kind = row["kind"].as_str().unwrap_or_default();
            fs::create_dir_all(&case).unwrap();
            let folder = if kind == "symlinkDirectory" { &physical } else { &authority };
            super::super::super::session_store::private_directory(folder).unwrap();
            #[cfg(unix)]
            if let Some(mode) = row["directoryMode"].as_u64() {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(folder, fs::Permissions::from_mode(mode as u32)).unwrap();
            }
            if kind == "symlinkDirectory" && !link(&physical, &authority, true) { continue; }
            let key = authority.join("key");
            let length = row["bytes"].as_u64().unwrap_or(LENGTH as u64) as usize;
            let data = vec![90; length];
            let put = |at, mode| super::super::super::session_store::atomic(at, &data, mode).unwrap();
            match kind {
                "symlink" => {
                    let target = authority.join("target");
                    put(&target, 0o600);
                    if !link(&target, &key, false) { continue; }
                }
                "directory" => fs::create_dir(&key).unwrap(),
                "missing" => {}
                _ => put(&key, row["mode"].as_u64().unwrap_or(0o600) as u32),
            }
            if row["accepted"] == true {
                assert!(read(&key).is_ok_and(|bytes| bytes == data), "{name}");
            } else {
                assert!(read(&key).is_err(), "{name}");
            }
        }
    }

    fn link(source: &Path, target: &Path, _directory: bool) -> bool {
        #[cfg(unix)]
        return std::os::unix::fs::symlink(source, target).is_ok();
        #[cfg(windows)]
        return if _directory { std::os::windows::fs::symlink_dir(source, target) } else { std::os::windows::fs::symlink_file(source, target) }.is_ok();
    }
}
