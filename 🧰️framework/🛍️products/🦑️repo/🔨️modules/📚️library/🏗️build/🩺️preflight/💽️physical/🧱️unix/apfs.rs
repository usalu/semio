//! 🍎️ Observes allocation on a held APFS volume without querying a storage management process.

use std::{
    ffi::{CStr, OsStr},
    fs::{self, File},
    io,
    mem::MaybeUninit,
    os::{fd::AsRawFd, unix::{ffi::OsStrExt, fs::MetadataExt}},
    path::Path,
};

fn field(bytes: &[libc::c_char]) -> io::Result<&[u8]> {
    let bytes = unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast(), bytes.len()) };
    CStr::from_bytes_until_nul(bytes).map(CStr::to_bytes).map_err(io::Error::other)
}

pub(in super::super) fn apfs_volume_used_bytes(mount: &Path) -> io::Result<Option<u64>> {
    let directory = File::open(mount)?;
    let held = directory.metadata()?;
    if !held.is_dir() { return Ok(None); }
    let mut volume = MaybeUninit::uninit();
    if unsafe { libc::fstatfs(directory.as_raw_fd(), volume.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let volume = unsafe { volume.assume_init() };
    if field(&volume.f_fstypename)? != b"apfs" { return Ok(None); }
    let root = fs::metadata(Path::new(OsStr::from_bytes(field(&volume.f_mntonname)?)))?;
    if (held.dev(), held.ino()) != (root.dev(), root.ino()) { return Ok(None); }
    let mut attrs = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT, reserved: 0, commonattr: 0,
        volattr: libc::ATTR_VOL_INFO | libc::ATTR_VOL_SPACEUSED, dirattr: 0, fileattr: 0, forkattr: 0,
    };
    let mut bytes = [0u8; 12];
    if unsafe { libc::fgetattrlist(directory.as_raw_fd(), (&raw mut attrs).cast(),
        bytes.as_mut_ptr().cast(), bytes.len(), 0) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let (length, used) = bytes.split_first_chunk::<4>().unwrap();
    if u32::from_ne_bytes(*length) as usize != bytes.len() { return Ok(None); }
    let named = fs::symlink_metadata(mount)?;
    if (held.dev(), held.ino()) != (named.dev(), named.ino()) { return Ok(None); }
    Ok(Some(u64::from_ne_bytes(used.try_into().unwrap())))
}
