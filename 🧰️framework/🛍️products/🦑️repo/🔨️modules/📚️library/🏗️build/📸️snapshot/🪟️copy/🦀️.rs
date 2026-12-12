//! 🪟️ Clones a physical snapshot directory using the platform's copy-on-write file operation.

use std::path::PathBuf;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { source: PathBuf, target: PathBuf }

pub fn run(cancelled: &(dyn Fn() -> bool + Sync)) -> i32 {
    let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("directory clone protocol");
    let policy = &schema["definitions"]["Protocol"]["const"];
    let bytes = match super::snapshot_request_bytes(policy["maximumRequestBytes"].as_u64().unwrap(), policy["maximumMilliseconds"].as_u64().unwrap(), cancelled) {
        Ok(bytes) => bytes,
        Err(75) => return 2,
        Err(status) => return status,
    };
    let Ok(request) = serde_json::from_slice::<Request>(&bytes) else { return 2; };
    if !request.source.is_absolute() || !request.target.is_absolute() { return 2; }
    if cancelled() { return 130; }
    #[cfg(target_os = "macos")]
    let cloned = darwin::clone_tree(&request.source, &request.target, cancelled).is_ok();
    #[cfg(not(target_os = "macos"))]
    let cloned = false;
    if cancelled() { return 130; }
    println!("{{\"cloned\":{cloned}}}");
    0
}

#[cfg(target_os = "macos")]
mod darwin {
    use std::{ffi::{CString, c_char}, fs, io, os::unix::{ffi::OsStrExt, fs::{DirBuilderExt, MetadataExt, PermissionsExt}}, path::{Path, PathBuf}, sync::{Mutex, atomic::{AtomicBool, Ordering}, mpsc}, thread};

    unsafe extern "C" {
        fn clonefile(src: *const c_char, dst: *const c_char, flags: u32) -> i32;
        fn listxattr(path: *const c_char, names: *mut c_char, size: usize, options: i32) -> isize;
        fn copyfile(src: *const c_char, dst: *const c_char, state: *mut std::ffi::c_void, flags: u32) -> i32;
        fn renamex_np(src: *const c_char, dst: *const c_char, flags: u32) -> i32;
        fn geteuid() -> u32;
    }

    fn cpath(path: &Path) -> io::Result<CString> { Ok(CString::new(path.as_os_str().as_bytes())?) }

    fn check(status: i32) -> io::Result<()> {
        if status == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }

    /// 🩹️ Opens a source directory for the walk; one that lacks owner read or search is healed once with `chmod u+rx` when this process owns it, otherwise the error names its mode and owner. Mirrors `healDirectoryAccessV1` of the churn snapshot walk.
    pub(super) fn open_directory(path: &Path) -> io::Result<fs::ReadDir> {
        let metadata = fs::symlink_metadata(path)?;
        let mode = metadata.mode() & 0o7777;
        if metadata.is_dir() && mode & 0o500 != 0o500 {
            let user = unsafe { geteuid() };
            if metadata.uid() != user {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, format!("directory {} has mode {mode:o}, owner {}; this process runs as {user}", path.display(), metadata.uid())));
            }
            fs::set_permissions(path, fs::Permissions::from_mode(mode | 0o500))?;
        }
        fs::read_dir(path)
    }

    struct Stage(PathBuf);

    impl Drop for Stage {
        fn drop(&mut self) {
            if fs::remove_dir_all(&self.0).is_ok() { return; }
            let mut pending = vec![self.0.clone()];
            while let Some(path) = pending.pop() {
                if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_dir()) { continue; }
                if fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).is_err() { continue; }
                if let Ok(entries) = fs::read_dir(path) {
                    pending.extend(entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).map(|entry| entry.path()));
                }
            }
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        include!("🧪️tests/🦀️.rs");
    }

    fn stage(parent: &Path) -> io::Result<Stage> {
        for sequence in 0..64 {
            let path = parent.join(format!(".repo-clone-{}-{sequence}", std::process::id()));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Stage(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    fn clone_leaf(source: &Path, target: &Path) -> io::Result<()> {
        let (source, target) = (cpath(source)?, cpath(target)?);
        const CLONE_NOFOLLOW: u32 = 1;
        check(unsafe { clonefile(source.as_ptr(), target.as_ptr(), CLONE_NOFOLLOW) })
    }

    fn directory_metadata(source: &Path, target: &Path, allowed: u32) -> io::Result<()> {
        let from = cpath(source)?;
        const XATTR_NOFOLLOW: i32 = 1;
        let attributes = unsafe { listxattr(from.as_ptr(), std::ptr::null_mut(), 0, XATTR_NOFOLLOW) };
        if attributes < 0 { return Err(io::Error::last_os_error()); }
        if attributes > 0 {
            const XATTRS_NOFOLLOW: u32 = (1 << 2) | (1 << 18) | (1 << 19);
            check(unsafe { copyfile(from.as_ptr(), cpath(target)?.as_ptr(), std::ptr::null_mut(), XATTRS_NOFOLLOW) })?;
        }
        let mode = fs::symlink_metadata(source)?.mode() & (0o7000 | allowed);
        fs::set_permissions(target,fs::Permissions::from_mode(mode))
    }

    fn copy_branch(source: &Path, target: &Path, kind: fs::FileType, allowed: u32, stopped: &dyn Fn() -> bool) -> io::Result<()> {
        if stopped() { return Err(io::ErrorKind::Interrupted.into()); }
        if kind.is_file() || kind.is_symlink() { return clone_leaf(source, target); }
        if !kind.is_dir() { return Err(io::ErrorKind::Unsupported.into()); }
        fs::DirBuilder::new().mode(0o700).create(target)?;
        for entry in open_directory(source)? {
            let entry = entry?;
            copy_branch(&entry.path(), &target.join(entry.file_name()), entry.file_type()?, allowed, stopped)?;
        }
        directory_metadata(source, target, allowed)
    }

    fn populate(source: &Path, root: &Path, allowed: u32, cancelled: &(dyn Fn() -> bool + Sync)) -> io::Result<()> {
        let failed = AtomicBool::new(false);
        let stopped = || cancelled() || failed.load(Ordering::Relaxed);
        let mut directories = Vec::new();
        let (send, receive) = mpsc::sync_channel::<(PathBuf, PathBuf, fs::FileType)>(32);
        let receive = Mutex::new(receive);
        thread::scope(|scope| -> io::Result<()> {
            let mut workers = Vec::new();
            for _ in 0..4 {
                let receive = &receive;
                let failed = &failed;
                workers.push(thread::Builder::new().spawn_scoped(scope, move || {
                    loop {
                        let item = receive.lock().unwrap_or_else(std::sync::PoisonError::into_inner).recv();
                        let Ok((from,to,kind)) = item else { break };
                        if !stopped() && copy_branch(&from,&to,kind,allowed,&stopped).is_err() { failed.store(true, Ordering::Relaxed); }
                    }
                })?);
            }
            let mut pending = vec![(source.to_owned(), root.to_owned(), 0)];
            while let Some((from,to,depth)) = pending.pop() {
                if stopped() { break; }
                fs::DirBuilder::new().mode(0o700).create(&to)?;
                for entry in open_directory(&from)? {
                    if stopped() { break; }
                    let entry = entry?;
                    let target = to.join(entry.file_name());
                    let kind = entry.file_type()?;
                    if kind.is_dir() && depth < 2 { pending.push((entry.path(), target, depth + 1)); }
                    else { send.send((entry.path(),target,kind)).map_err(|_| io::ErrorKind::BrokenPipe)?; }
                }
                directories.push((from,to));
            }
            drop(send);
            for worker in workers { worker.join().map_err(|_| io::Error::other("clone worker stopped"))?; }
            Ok(())
        })?;
        for (from,to) in directories.iter().rev() {
            if stopped() { return Err(io::ErrorKind::Interrupted.into()); }
            directory_metadata(from,to,allowed)?;
        }
        if stopped() { return Err(io::ErrorKind::Interrupted.into()); }
        Ok(())
    }

    pub(super) fn clone_tree(source: &Path, target: &Path, cancelled: &(dyn Fn() -> bool + Sync)) -> io::Result<()> {
        if !fs::symlink_metadata(source)?.is_dir() || fs::symlink_metadata(target).is_ok() { return Err(io::ErrorKind::InvalidInput.into()); }
        let source = fs::canonicalize(source)?;
        let parent = fs::canonicalize(target.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        let target = parent.join(target.file_name().ok_or(io::ErrorKind::InvalidInput)?);
        if target.starts_with(&source) || source.starts_with(&target) { return Err(io::ErrorKind::InvalidInput.into()); }
        let origin = fs::metadata(&source)?;
        if origin.dev() != fs::metadata(&parent)?.dev() { return Err(io::ErrorKind::Unsupported.into()); }
        for ancestor in parent.ancestors() {
            let metadata = fs::metadata(ancestor)?;
            if (origin.dev(), origin.ino()) == (metadata.dev(), metadata.ino()) { return Err(io::ErrorKind::InvalidInput.into()); }
        }
        let stage = stage(&parent)?;
        let tree = stage.0.join("tree");
        let probe = stage.0.join("mode");
        fs::DirBuilder::new().mode(0o777).create(&probe)?;
        let allowed = fs::metadata(&probe)?.mode() & 0o777;
        fs::remove_dir(&probe)?;
        populate(&source,&tree,allowed,cancelled)?;
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        const RENAME_EXCL: u32 = 4;
        check(unsafe { renamex_np(cpath(&tree)?.as_ptr(), cpath(&target)?.as_ptr(), RENAME_EXCL) })
    }
}
