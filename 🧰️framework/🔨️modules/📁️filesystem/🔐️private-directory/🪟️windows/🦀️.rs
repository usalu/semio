//! 🪟️ Pins Windows paths and creates directory and file storage for the current account.

#[path = "../../🛡️durability/🔀️rename/📌️publication/🦀️.rs"]
mod publication;
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::{ffi::{OsStrExt, OsStringExt}, fs::{MetadataExt, OpenOptionsExt}, io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle}};
use std::path::{Component, Path, PathBuf};
use std::ptr::{null_mut};

type Pointer = *mut c_void;
const REPARSE: u32 = 0x400;
const DELETE: u32 = 0x10000;
const READ_CONTROL: u32 = 0x20000;
const READ_ATTRIBUTES: u32 = 0x80;
const APPEND_DATA: u32 = 4;
const GENERIC_WRITE: u32 = 0x40000000;
const OPEN_REPARSE: u32 = 0x00200000;
const OWNER_AND_DACL: u32 = 0x5;
const FULL_FILE_ACCESS: u32 = 0x1f01ff;

#[repr(C)]
struct SecurityAttributes {
    size: u32,
    descriptor: Pointer,
    inherit: i32,
}

#[repr(C)]
struct Acl {
    revision: u8,
    reserved: u8,
    size: u16,
    count: u16,
    unused: u16,
}

#[repr(C)]
struct AccessAce {
    kind: u8,
    flags: u8,
    size: u16,
    rights: u32,
    sid: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> RawHandle;
    fn LocalFree(pointer: Pointer) -> Pointer;
    fn CreateDirectoryW(path: *const u16, attributes: *const SecurityAttributes) -> i32;
    fn CreateFileW(path: *const u16, access: u32, sharing: u32, attributes: *const SecurityAttributes,
        disposition: u32, flags: u32, template: RawHandle) -> RawHandle;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(process: RawHandle, access: u32, token: *mut RawHandle) -> i32;
    fn GetTokenInformation(token: RawHandle, class: u32, buffer: Pointer, size: u32, needed: *mut u32) -> i32;
    fn EqualSid(first: Pointer, second: Pointer) -> i32;
    fn GetSecurityInfo(object: RawHandle, kind: u32, security: u32, owner: *mut Pointer, group: *mut Pointer,
        dacl: *mut *mut Acl, sacl: *mut Pointer, descriptor: *mut Pointer) -> u32;
    fn GetSecurityDescriptorControl(descriptor: Pointer, control: *mut u16, revision: *mut u32) -> i32;
    fn GetAce(acl: *mut Acl, index: u32, ace: *mut *mut AccessAce) -> i32;
    fn ConvertSidToStringSidW(sid: Pointer, text: *mut *mut u16) -> i32;
    fn ConvertStringSecurityDescriptorToSecurityDescriptorW(text: *const u16, revision: u32, descriptor: *mut Pointer, size: *mut u32) -> i32;
}

struct Local(Pointer);

impl Drop for Local {
    fn drop(&mut self) { unsafe { LocalFree(self.0) }; }
}

fn checked(result: i32) -> io::Result<()> {
    if result == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

struct Account(Vec<usize>);

impl Account {
    fn current() -> io::Result<Self> {
        let mut token = null_mut();
        checked(unsafe { OpenProcessToken(GetCurrentProcess(), 8, &mut token) })?;
        let token = unsafe { OwnedHandle::from_raw_handle(token) };
        let mut size = 0;
        unsafe { GetTokenInformation(token.as_raw_handle(), 1, null_mut(), 0, &mut size) };
        if !(std::mem::size_of::<usize>() as u32..=4096).contains(&size) { return Err(refused()); }
        let mut data = vec![0usize; (size as usize).div_ceil(std::mem::size_of::<usize>())];
        checked(unsafe { GetTokenInformation(token.as_raw_handle(), 1, data.as_mut_ptr().cast(), size, &mut size) })?;
        Ok(Self(data))
    }

    fn sid(&self) -> Pointer { self.0[0] as Pointer }

    fn matches(&self, sid: Pointer) -> bool {
        !sid.is_null() && unsafe { EqualSid(self.sid(), sid) } != 0
    }

    fn text(&self) -> io::Result<String> {
        let mut data = null_mut();
        checked(unsafe { ConvertSidToStringSidW(self.sid(), &mut data) })?;
        let _owned = Local(data.cast());
        let length = (0..256).find(|&index| unsafe { *data.add(index) } == 0).ok_or_else(refused)?;
        String::from_utf16(unsafe { std::slice::from_raw_parts(data, length) }).map_err(io::Error::other)
    }
}

fn check_path(path: &Path) -> io::Result<()> {
    let count = path.as_os_str().encode_wide().count();
    if !path.is_absolute() || count > 256 || path.as_os_str().encode_wide().any(|unit| unit == 0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Bounded absolute private path required"));
    }
    Ok(())
}

pub(crate) fn leaf(name: &str) -> io::Result<()> {
    if matches!(Path::new(name).components().next(), Some(Component::Normal(part)) if part == name)
        && !name.contains(['/', '\\', ':', '\0']) && !name.ends_with(['.', ' ']) {
        return Ok(());
    }
    Err(io::Error::new(io::ErrorKind::InvalidInput, "Physical private filename required"))
}

fn refused() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "Private storage owned by the current account required")
}

fn wide(path: &Path) -> io::Result<Vec<u16>> {
    use std::path::Prefix;
    check_path(path)?;
    let Some(Component::Prefix(prefix)) = path.components().next() else { return Err(refused()); };
    let path: Vec<u16> = path.as_os_str().encode_wide().collect();
    let mut extended: Vec<u16> = match prefix.kind() {
        Prefix::Disk(_) => "\\\\?\\".encode_utf16().chain(path).collect(),
        Prefix::UNC(_, _) => "\\\\?\\UNC\\".encode_utf16().chain(path.into_iter().skip(2)).collect(),
        Prefix::VerbatimDisk(_) | Prefix::VerbatimUNC(_, _) => path,
        _ => return Err(refused()),
    };
    extended.push(0);
    Ok(extended)
}

fn physical(attributes: u32) -> bool { attributes & REPARSE == 0 }

fn pin_one(path: &Path) -> io::Result<File> { pin_directory(path, 0) }

fn pin_directory(path: &Path, extra_access: u32) -> io::Result<File> {
    let file = OpenOptions::new().access_mode(READ_CONTROL | READ_ATTRIBUTES | extra_access)
        .share_mode(3).custom_flags(0x02200000).open(path)?;
    let metadata = file.metadata()?;
    if metadata.is_dir() && physical(metadata.file_attributes()) { Ok(file) } else { Err(refused()) }
}

fn walk(path: &Path) -> io::Result<Vec<File>> {
    check_path(path)?;
    let mut components = path.components();
    let (Some(Component::Prefix(prefix)), Some(Component::RootDir)) = (components.next(), components.next()) else {
        return Err(refused());
    };
    let mut root = prefix.as_os_str().to_os_string();
    root.push("\\");
    let mut partial = PathBuf::from(root);
    let mut held = vec![pin_one(&partial)?];
    for component in components {
        let Component::Normal(name) = component else { return Err(refused()); };
        partial.push(name);
        held.push(pin_one(&partial)?);
    }
    Ok(held)
}

fn admit(file: &File, account: &Account, directory: bool) -> io::Result<()> {
    let (mut owner, mut acl, mut descriptor) = (null_mut(), null_mut(), null_mut());
    let result = unsafe { GetSecurityInfo(file.as_raw_handle(), 1, OWNER_AND_DACL, &mut owner, null_mut(), &mut acl, null_mut(), &mut descriptor) };
    if result != 0 { return Err(io::Error::from_raw_os_error(result as i32)); }
    let _owned = Local(descriptor);
    let (mut control, mut revision) = (0, 0);
    checked(unsafe { GetSecurityDescriptorControl(descriptor, &mut control, &mut revision) })?;
    if !account.matches(owner) || (directory && control & 0x1000 == 0) || acl.is_null() || unsafe { (*acl).count } != 1 {
        return Err(refused());
    }
    let mut ace = null_mut();
    checked(unsafe { GetAce(acl, 0, &mut ace) })?;
    let ace = unsafe { &*ace };
    let allowed_flags = if directory { ace.flags == 3 } else { ace.flags & !0x10 == 0 };
    if ace.kind != 0 || !allowed_flags || ace.rights != FULL_FILE_ACCESS ||
        (ace.size as usize) < std::mem::size_of::<AccessAce>() ||
        !account.matches((&ace.sid as *const u32).cast_mut().cast()) {
        return Err(refused());
    }
    Ok(())
}

fn secure(account: &Account, inherit: bool, use_descriptor: impl FnOnce(&SecurityAttributes) -> io::Result<File>) -> io::Result<File> {
    let sid = account.text()?;
    let flags = if inherit { "OICI" } else { "" };
    let sddl: Vec<u16> = format!("O:{sid}D:P(A;{flags};FA;;;{sid})").encode_utf16().chain([0]).collect();
    let mut descriptor = null_mut();
    checked(unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), 1, &mut descriptor, null_mut()) })?;
    let _owned = Local(descriptor);
    let attributes = SecurityAttributes { size: std::mem::size_of::<SecurityAttributes>() as u32, descriptor, inherit: 0 };
    use_descriptor(&attributes)
}

fn create(path: &Path, account: &Account) -> io::Result<File> {
    let path_wide = wide(path)?;
    secure(account, true, |attributes| {
        checked(unsafe { CreateDirectoryW(path_wide.as_ptr(), attributes) })?;
        pin_one(path)
    }).and_then(|file| {
        admit(&file, account, true)?;
        Ok(file)
    })
}

fn provision(path: &Path, account: &Account) -> io::Result<Vec<File>> {
    match walk(path) {
        Ok(held) => return Ok(held),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => return Err(error),
    }
    leaf(path.file_name().and_then(std::ffi::OsStr::to_str).ok_or_else(refused)?)?;
    let mut held = provision(path.parent().ok_or_else(refused)?, account)?;
    let directory = match create(path, account) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => pin_one(path)?,
        result => result?,
    };
    admit(&directory, account, true)?;
    held.push(directory);
    Ok(held)
}

fn extended(path: &Path) -> io::Result<PathBuf> {
    let path = wide(path)?;
    Ok(std::ffi::OsString::from_wide(&path[..path.len() - 1]).into())
}

pub(crate) struct Directory { path: PathBuf, held: Vec<File> }

impl Directory {
    pub(crate) fn ensure_private_root(path: &Path) -> io::Result<()> {
        let account = Account::current()?;
        let held = provision(path, &account)?;
        admit(held.last().ok_or_else(refused)?, &account, true)
    }

    pub(crate) fn retire_at(path: &Path, destination: &str,
        verify: impl FnOnce(&Self) -> io::Result<()>) -> io::Result<()> {
        leaf(path.file_name().and_then(std::ffi::OsStr::to_str).ok_or_else(refused)?)?;
        let parent = Self::open(path.parent().ok_or_else(refused)?)?;
        let target = extended(&parent.file_path(destination)?)?;
        let account = Account::current()?;
        let source = pin_directory(path, DELETE)?;
        admit(&source, &account, true)?;
        let mut held = parent.held;
        held.push(source);
        let source = Self { path: path.into(), held };
        verify(&source)?;
        let handle = source.held.last().ok_or_else(refused)?;
        admit(handle, &account, true)?;
        publication::rename_by_handle(handle, &target, false)
    }

    pub(crate) fn create_at(path: &Path) -> io::Result<Self> {
        leaf(path.file_name().and_then(std::ffi::OsStr::to_str).ok_or_else(refused)?)?;
        let mut held = walk(path.parent().ok_or_else(refused)?)?;
        held.push(create(path, &Account::current()?)?);
        Ok(Self { path: path.into(), held })
    }

    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let held = walk(path)?;
        admit(held.last().unwrap(), &Account::current()?, true)?;
        Ok(Self { path: path.into(), held })
    }

    pub(crate) fn create(&self, name: &str) -> io::Result<Self> {
        leaf(name)?;
        let account = Account::current()?;
        admit(self.held.last().unwrap(), &account, true)?;
        let path = self.path.join(name);
        let mut held = self.held.iter().map(File::try_clone).collect::<io::Result<Vec<_>>>()?;
        held.push(create(&path, &account)?);
        Ok(Self { path, held })
    }

    fn file_path(&self, name: &str) -> io::Result<PathBuf> {
        leaf(name)?;
        let path = self.path.join(name);
        check_path(&path)?;
        Ok(path)
    }

    fn new_file(&self, name: &str, access: u32) -> io::Result<File> {
        let path = wide(&self.file_path(name)?)?;
        let account = Account::current()?;
        let file = secure(&account, false, |attributes| {
            let handle = unsafe { CreateFileW(path.as_ptr(), access | READ_CONTROL, 7, attributes, 1, OPEN_REPARSE, null_mut()) };
            if handle as isize == -1 { return Err(io::Error::last_os_error()); }
            Ok(unsafe { File::from_raw_handle(handle) })
        })?;
        admit(&file, &account, false)?;
        Ok(file)
    }

    fn existing_file(&self, name: &str, access: u32) -> io::Result<File> {
        let file = OpenOptions::new().access_mode(access | READ_CONTROL).share_mode(7)
            .custom_flags(OPEN_REPARSE).open(self.file_path(name)?)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || !physical(metadata.file_attributes()) { return Err(refused()); }
        admit(&file, &Account::current()?, false)?;
        Ok(file)
    }

    pub(crate) fn file(&self, name: &str) -> io::Result<File> { self.new_file(name, GENERIC_WRITE) }
    pub(crate) fn create_append(&self, name: &str) -> io::Result<File> { self.new_file(name, APPEND_DATA) }
    pub(crate) fn open_append(&self, name: &str) -> io::Result<File> {
        match self.existing_file(name, APPEND_DATA) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => self.create_append(name),
            result => result,
        }
    }

    pub(crate) fn open_read(&self, name: &str) -> io::Result<File> { self.existing_file(name, 0x80000000) }

    pub(crate) fn publish(&self, source: &str, target: &str, replace: bool) -> io::Result<()> {
        leaf(source)?;
        leaf(target)?;
        let target = self.path.join(target);
        check_path(&target)?;
        publication::publish(&extended(&self.path.join(source))?, &extended(&target)?, replace)
    }

    pub(crate) fn remove(&self, name: &str) -> io::Result<()> {
        leaf(name)?;
        std::fs::remove_file(self.path.join(name))
    }

    pub(crate) fn sync(&self) -> io::Result<()> { Ok(()) }
}

#[cfg(test)]
pub(crate) fn foreign_refused(path: &Path) -> bool {
    unsafe extern "system" { fn ConvertStringSidToSidW(text: *const u16, sid: *mut Pointer) -> i32; }
    let text: Vec<u16> = "S-1-1-0".encode_utf16().chain([0]).collect();
    let mut sid = null_mut();
    checked(unsafe { ConvertStringSidToSidW(text.as_ptr(), &mut sid) }).unwrap();
    let _owned = Local(sid);
    let account = Account(vec![sid as usize]);
    admit(walk(path).unwrap().last().unwrap(), &account, true)
        .is_err_and(|error| error.kind() == io::ErrorKind::PermissionDenied)
}

#[cfg(test)]
pub(crate) fn reparse_refused() -> bool { !physical(REPARSE) }
