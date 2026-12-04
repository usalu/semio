//! 🪟️ Publishes a native NTFS junction without replacing an occupied destination.
use super::{Metadata, Plan, check, fs, recheck, resolver_root, same_file};
use std::collections::hash_map::RandomState;
use std::ffi::c_void;
use std::hash::BuildHasher;
use std::io;
use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::{AsRawHandle, RawHandle}};
use std::path::{Path, PathBuf};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn DeviceIoControl(handle: RawHandle, code: u32, input: *const c_void, input_len: u32,
        output: *mut c_void, output_len: u32, returned: *mut u32, overlapped: *mut c_void) -> i32;
    fn MoveFileW(source: *const u16, destination: *const u16) -> i32;
}

struct Stage { path: PathBuf, owner: Metadata }

impl Drop for Stage {
    fn drop(&mut self) {
        if self.path.symlink_metadata().is_ok_and(|facts| same_file(&facts, &self.owner)) {
            let _ = fs::remove_dir(&self.path);
        }
    }
}

fn junction_data(source: &Path) -> io::Result<Vec<u8>> {
    let source = super::super::windows_spelling(source).ok_or(io::ErrorKind::InvalidInput)?;
    let source = source.to_str().ok_or(io::ErrorKind::InvalidInput)?.replace('/', "\\");
    let substitute = if let Some(unc) = source.strip_prefix(r"\\") { format!(r"\??\UNC\{unc}") }
        else { format!(r"\??\{source}") };
    let first: Vec<_> = substitute.encode_utf16().collect();
    let last: Vec<_> = source.encode_utf16().collect();
    let mut buffer = Vec::with_capacity(20 + 2 * (first.len() + last.len()));
    buffer.extend(0xa000_0003u32.to_le_bytes());
    for units in [12 + 2 * (first.len() + last.len()), 0, 0, first.len() * 2, (first.len() + 1) * 2, last.len() * 2] {
        buffer.extend(u16::try_from(units).map_err(io::Error::other)?.to_le_bytes());
    }
    for unit in first.into_iter().chain([0]).chain(last).chain([0]) { buffer.extend(unit.to_le_bytes()); }
    Ok(buffer)
}

pub(super) fn create_link(real_root: &Path, parent: &Path, parent_facts: &Metadata, plan: &Plan,
    cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    let nonce = RandomState::new().hash_one(&plan.destination) & 0x0000_ffff_ffff_ffff;
    let path = parent.join(format!(".repo-link-{nonce:012x}"));
    let endpoint = resolver_root(parent)?;
    let lease = |directory| fs::OpenOptions::new().read(true).share_mode(3).custom_flags(0x0200_0000).open(directory);
    let _endpoint = lease(endpoint)?;
    let parent_owner = lease(parent)?;
    recheck(real_root, parent, parent_facts, plan)?;
    if !same_file(parent_facts, &parent_owner.metadata()?) { return Err(io::ErrorKind::InvalidData.into()); }
    fs::create_dir(&path)?;
    let stage = Stage { owner: path.symlink_metadata()?, path };
    let handle = fs::OpenOptions::new().write(true).custom_flags(0x0220_0000).open(&stage.path)?;
    if !same_file(&stage.owner, &handle.metadata()?) { return Err(io::ErrorKind::InvalidData.into()); }
    let data = junction_data(&plan.source)?;
    let mut returned = 0;
    let null = std::ptr::null_mut();
    let success = unsafe { DeviceIoControl(handle.as_raw_handle(), 0x0009_00a4, data.as_ptr().cast(), data.len() as u32, null, 0, &mut returned, null) };
    if success == 0 { return Err(io::Error::last_os_error()); }
    drop(handle);
    check(cancelled)?;
    recheck(real_root, parent, parent_facts, plan)?;
    let source: Vec<_> = stage.path.as_os_str().encode_wide().chain([0]).collect();
    let destination: Vec<_> = plan.destination.as_os_str().encode_wide().chain([0]).collect();
    if unsafe { MoveFileW(source.as_ptr(), destination.as_ptr()) } == 0 { Err(io::Error::last_os_error()) }
    else { Ok(()) }
}
