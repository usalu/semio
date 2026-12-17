//! 🍎️ Reads the Darwin format capability of the original directory descriptor.

use super::DirectoryAttachmentError;

const REPLY_BYTES: usize = 36;
const FORMAT_CAPABILITIES: usize = 4;
const FORMAT_VALID: usize = 20;
const CASE_SENSITIVE: u32 = 0x100;

fn decode(bytes: &[u8]) -> Result<bool, DirectoryAttachmentError> {
    use DirectoryAttachmentError::{Invalid, Unsupported};
    let word = |offset| bytes.get(offset..offset + 4)
        .and_then(|part| part.try_into().ok()).map(u32::from_ne_bytes).ok_or(Invalid);
    if bytes.len() != REPLY_BYTES || word(0)? as usize != REPLY_BYTES { return Err(Invalid); }
    if word(FORMAT_VALID)? & CASE_SENSITIVE == 0 { return Err(Unsupported); }
    Ok(word(FORMAT_CAPABILITIES)? & CASE_SENSITIVE != 0)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Placement {
    directory: (u64, u64),
    mounted: (u64, u64),
    parent: (u64, u64),
}

fn require_placement(apfs: bool, device: u64, placement: Placement) -> Result<Placement, DirectoryAttachmentError> {
    if !apfs { return Err(DirectoryAttachmentError::Unsupported); }
    if placement.directory != placement.mounted || placement.directory.0 != device || placement.parent.0 == device {
        return Err(DirectoryAttachmentError::Changed);
    }
    Ok(placement)
}

#[cfg(target_os = "macos")]
fn capture_placement(held: &std::fs::File, mount: &std::path::Path, device: u64) -> Result<Placement, DirectoryAttachmentError> {
    use DirectoryAttachmentError::{Changed, Invalid, Unavailable};
    use std::{ffi::{CStr, OsStr}, mem::MaybeUninit, os::{fd::AsRawFd, unix::{ffi::OsStrExt, fs::MetadataExt}}, path::Path};

    fn field(value: &[libc::c_char]) -> Result<&[u8], DirectoryAttachmentError> {
        let value = unsafe { std::slice::from_raw_parts(value.as_ptr().cast(), value.len()) };
        CStr::from_bytes_until_nul(value).map(CStr::to_bytes).map_err(|_| Invalid)
    }

    fn directory(path: &Path) -> Result<(u64, u64), DirectoryAttachmentError> {
        let row = std::fs::symlink_metadata(path).map_err(|_| Unavailable)?;
        if !row.is_dir() { return Err(Changed); }
        Ok((row.dev(), row.ino()))
    }

    let mut volume = MaybeUninit::<libc::statfs>::uninit();
    if unsafe { libc::fstatfs(held.as_raw_fd(), volume.as_mut_ptr()) } != 0 { return Err(Unavailable); }
    let volume = unsafe { volume.assume_init() };
    let kernel_mount = Path::new(OsStr::from_bytes(field(&volume.f_mntonname)?));
    if !kernel_mount.is_absolute() { return Err(Invalid); }
    let placement = Placement {
        directory: directory(mount)?,
        mounted: directory(kernel_mount)?,
        parent: directory(mount.parent().ok_or(Invalid)?)?,
    };
    require_placement(field(&volume.f_fstypename)? == b"apfs", device, placement)
}

#[cfg(target_os = "macos")]
pub(crate) fn observe(root: &std::path::Path, expected: (u64, u64), dedicated_mount: Option<&std::path::Path>) -> Result<bool, DirectoryAttachmentError> {
    use DirectoryAttachmentError::{Changed, Unavailable, Unsupported};
    use std::{fs::OpenOptions, os::{fd::AsRawFd, unix::fs::{MetadataExt, OpenOptionsExt}}};
    let held = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY)
        .open(root).map_err(|_| Unavailable)?;
    let before = held.metadata().map_err(|_| Unavailable)?;
    if !before.is_dir() || (before.dev(), before.ino()) != expected { return Err(Changed); }
    let placement = dedicated_mount.map(|mount| capture_placement(&held, mount, expected.0)).transpose()?;
    let mut attributes = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT, reserved: 0, commonattr: 0,
        volattr: libc::ATTR_VOL_INFO | libc::ATTR_VOL_CAPABILITIES, dirattr: 0, fileattr: 0, forkattr: 0,
    };
    let mut bytes = [0; REPLY_BYTES];
    if unsafe { libc::fgetattrlist(held.as_raw_fd(), (&raw mut attributes).cast(), bytes.as_mut_ptr().cast(), bytes.len(), 0) } != 0 {
        return Err(Unsupported);
    }
    let named = std::fs::symlink_metadata(root).map_err(|_| Changed)?;
    if !named.is_dir() || (named.dev(), named.ino()) != expected { return Err(Changed); }
    if let Some(mount) = dedicated_mount {
        if Some(capture_placement(&held, mount, expected.0)?) != placement { return Err(Changed); }
    }
    decode(&bytes)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
