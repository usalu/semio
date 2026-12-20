//! 🐧️ Restricts POSIX generations to the effective user and uses held directory descriptors.

use super::{check_path, leaf, physical, refused};
#[cfg(target_os = "linux")]
use super::publication;
use std::ffi::{c_char, CString, OsStr};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::{ffi::OsStrExt, fs::{MetadataExt, OpenOptionsExt}};
use std::path::{Component, Path, PathBuf};

unsafe extern "C" {
    fn geteuid() -> u32;
    fn flock(file: i32, operation: i32) -> i32;
    fn mkdirat(parent: i32, name: *const c_char, mode: u32) -> i32;
    fn openat(parent: i32, name: *const c_char, flags: i32, ...) -> i32;
    fn unlinkat(parent: i32, name: *const c_char, flags: i32) -> i32;
    fn renameat(parent: i32, source: *const c_char, target_parent: i32, target: *const c_char) -> i32;
    #[cfg(target_os = "macos")]
    fn renameatx_np(parent: i32, source: *const c_char, target_parent: i32, target: *const c_char, flags: u32) -> i32;
}

#[cfg(target_os = "macos")]
const CREATE_EXCLUSIVE: i32 = 0x0a00;
#[cfg(target_os = "linux")]
const CREATE_EXCLUSIVE: i32 = 0x00c0;
#[cfg(target_os = "macos")]
const CLOSE_ON_EXEC: i32 = 0x01000000;
#[cfg(target_os = "linux")]
const CLOSE_ON_EXEC: i32 = 0x00080000;

fn status(result: i32) -> io::Result<()> {
    if result == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

fn open_relative(parent: &File, name: &OsStr, flags: i32) -> io::Result<File> {
    let name = CString::new(name.as_bytes())?;
    let fd = unsafe { openat(parent.as_raw_fd(), name.as_ptr(), CLOSE_ON_EXEC | flags, 0o600i32) };
    if fd < 0 { return Err(io::Error::last_os_error()); }
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn walk(path: &Path) -> io::Result<File> {
    check_path(path)?;
    let flags = physical::physical_flags(true, false);
    let mut directory = OpenOptions::new().read(true).custom_flags(flags).open("/")?;
    for component in path.components() {
        match component {
            Component::RootDir => (),
            Component::Normal(name) => directory = open_relative(&directory, name, flags)?,
            _ => return Err(refused()),
        }
    }
    Ok(directory)
}

fn owned(mode: u32, owner: u32, current: u32) -> bool {
    owner == current && mode & 0o077 == 0 && mode & 0o700 == 0o700
}

#[cfg(target_os = "macos")]
fn empty_acl(file: &File) -> io::Result<bool> {
    use std::{ffi::c_void, ptr::null_mut};
    unsafe extern "C" {
        fn acl_get_fd_np(file: i32, kind: u32) -> *mut c_void;
        fn acl_get_entry(acl: *mut c_void, selection: i32, entry: *mut *mut c_void) -> i32;
        fn acl_free(acl: *mut c_void) -> i32;
    }
    let acl = unsafe { acl_get_fd_np(file.as_raw_fd(), 0x100) };
    if acl.is_null() {
        let error = io::Error::last_os_error();
        return if error.kind() == io::ErrorKind::NotFound { Ok(true) } else { Err(error) };
    }
    let mut entry = null_mut();
    let result = unsafe { acl_get_entry(acl, 0, &mut entry) };
    let error = io::Error::last_os_error();
    unsafe { acl_free(acl) };
    if result == 0 { Ok(false) }
    else if error.kind() == io::ErrorKind::InvalidInput { Ok(true) }
    else { Err(error) }
}

#[cfg(target_os = "linux")]
fn empty_acl(_: &File) -> io::Result<bool> { Ok(true) }

fn admit(file: &File) -> io::Result<()> { admit_as(file, unsafe { geteuid() }) }

fn admit_as(file: &File, uid: u32) -> io::Result<()> {
    let metadata = file.metadata()?;
    if owned(metadata.mode(), metadata.uid(), uid) && empty_acl(file)? { Ok(()) }
    else { Err(refused()) }
}

fn create(parent: &File, name: &str) -> io::Result<File> {
    leaf(name)?;
    let name = CString::new(name)?;
    status(unsafe { mkdirat(parent.as_raw_fd(), name.as_ptr(), 0o700) })?;
    let file = open_relative(parent, OsStr::from_bytes(name.as_bytes()), physical::physical_flags(true, false))?;
    admit(&file)?;
    parent.sync_all()?;
    Ok(file)
}

fn provision(path: &Path) -> io::Result<File> {
    match walk(path) {
        Ok(file) => return Ok(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => return Err(error),
    }
    let parent = provision(path.parent().ok_or_else(refused)?)?;
    let metadata = parent.metadata()?;
    if metadata.uid() != unsafe { geteuid() } || metadata.mode() & 0o022 != 0 || !empty_acl(&parent)? {
        return Err(refused());
    }
    match create(&parent, path.file_name().and_then(OsStr::to_str).ok_or_else(refused)?) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => walk(path),
        result => result,
    }
}

pub(super) fn ensure_private_root(path: &Path) -> io::Result<()> {
    admit(&provision(path)?)
}

fn mutation_lock(parent: &File) -> io::Result<File> {
    let lock = open_relative(parent, OsStr::new("."), physical::physical_flags(true, false))?;
    const LOCK_EXCLUSIVE: i32 = 2;
    const LOCK_NONBLOCKING: i32 = 4;
    status(unsafe { flock(lock.as_raw_fd(), LOCK_EXCLUSIVE | LOCK_NONBLOCKING) })?;
    Ok(lock)
}

pub(super) fn retire_generation(path: &Path, destination: &str, verify: impl FnOnce(&Directory) -> io::Result<()>) -> io::Result<()> {
    let name = path.file_name().and_then(OsStr::to_str).ok_or_else(refused)?;
    leaf(name)?;
    leaf(destination)?;
    let parent = Directory::open(path.parent().ok_or_else(refused)?)?;
    let _lock = mutation_lock(&parent.file)?;
    let held = Directory::open(path)?;
    verify(&held)?;
    held.verify()?;
    parent.publish(name, destination, false)?;
    let retired = open_relative(&parent.file, OsStr::new(destination), physical::physical_flags(true, false))?.metadata()?;
    let identity = held.file.metadata()?;
    if (retired.dev(), retired.ino()) != (identity.dev(), identity.ino()) { return Err(refused()); }
    parent.sync()
}

pub(in super::super) struct Directory { path: PathBuf, file: File }

impl Directory {
    pub(in super::super) fn open(path: &Path) -> io::Result<Self> {
        let file = walk(path)?;
        admit(&file)?;
        Ok(Self { path: path.into(), file })
    }

    fn verify(&self) -> io::Result<()> {
        let found = walk(&self.path)?;
        admit(&found)?;
        let current = found.metadata()?;
        let held = self.file.metadata()?;
        if (held.dev(), held.ino()) == (current.dev(), current.ino()) { Ok(()) } else { Err(refused()) }
    }

    pub(in super::super) fn create(&self, name: &str) -> io::Result<Self> {
        let _lock = mutation_lock(&self.file)?;
        self.verify()?;
        let path = self.path.join(name);
        check_path(&path)?;
        let file = create(&self.file, name)?;
        Ok(Self { path, file })
    }

    pub(in super::super) fn file(&self, name: &str) -> io::Result<File> {
        leaf(name)?;
        check_path(&self.path.join(name))?;
        self.verify()?;
        open_relative(&self.file, OsStr::new(name), 1 | CREATE_EXCLUSIVE | physical::physical_flags(false, false))
    }

    pub(in super::super) fn open_read(&self, name: &str) -> io::Result<File> {
        leaf(name)?;
        check_path(&self.path.join(name))?;
        self.verify()?;
        let file = open_relative(&self.file, OsStr::new(name), physical::physical_flags(false, true))?;
        let metadata = file.metadata()?;
        if metadata.is_file() && metadata.nlink() == 1
            && metadata.uid() == unsafe { geteuid() } && metadata.mode() & 0o077 == 0 && empty_acl(&file)? {
            Ok(file)
        } else {
            Err(refused())
        }
    }

    pub(in super::super) fn publish(&self, source: &str, target: &str, replace: bool) -> io::Result<()> {
        leaf(source)?;
        leaf(target)?;
        check_path(&self.path.join(target))?;
        self.verify()?;
        let (source, target) = (CString::new(source)?, CString::new(target)?);
        let fd = self.file.as_raw_fd();
        if replace { return status(unsafe { renameat(fd, source.as_ptr(), fd, target.as_ptr()) }); }
        #[cfg(target_os = "macos")]
        return status(unsafe { renameatx_np(fd, source.as_ptr(), fd, target.as_ptr(), 4) });
        #[cfg(target_os = "linux")]
        return status(publication::rename_at(fd, &source, fd, &target, 1));
    }

    pub(in super::super) fn remove(&self, name: &str) -> io::Result<()> {
        leaf(name)?;
        let name = CString::new(name)?;
        status(unsafe { unlinkat(self.file.as_raw_fd(), name.as_ptr(), 0) })
    }

    pub(in super::super) fn sync(&self) -> io::Result<()> { self.file.sync_all() }
}

#[cfg(test)]
pub(in super::super::super) fn fixture_directory(path: &Path) -> io::Result<()> {
    let parent = walk(path.parent().ok_or_else(refused)?)?;
    create(&parent, path.file_name().and_then(OsStr::to_str).ok_or_else(refused)?)?;
    Ok(())
}

#[cfg(test)]
pub(super) fn foreign_refused(path: &Path) -> bool {
    walk(path).and_then(|file| admit_as(&file, unsafe { geteuid() }.wrapping_add(1)))
        .is_err_and(|error| error.kind() == io::ErrorKind::PermissionDenied)
}
