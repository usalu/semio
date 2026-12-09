//! 🧿️ Remembers on this machine, for the running boot, that a settled kernel image inventory proved one exact observed mount, so repeated reads re-observe the mount with system calls instead of spawning the image tools again.

use std::ffi::c_int;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const RETAINED: usize = 32;

fn directory() -> Option<PathBuf> {
    let base = std::env::home_dir()?.join("Library").join("Caches");
    base.is_absolute().then(|| base.join("semio").join("graph-mount-witness"))
}

fn name(backing: &str) -> String {
    let hash = backing.bytes().fold(0xcbf29ce484222325u64, |state, byte| (state ^ u64::from(byte)).wrapping_mul(0x100000001b3));
    format!("{hash:016x}")
}

/// 🌅️ The identity of the running boot session named by the authored storage protocol.
fn boot_session() -> Option<String> {
    let name = crate::storage_definitions()["ImageProtocol"]["const"]["bootSession"]["arguments"][1].as_str()?;
    let key = std::ffi::CString::new(name).ok()?;
    let mut bytes = [0u8; 128];
    let mut length = bytes.len();
    let status = unsafe { libc::sysctlbyname(key.as_ptr(), bytes.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
    if status != 0 || length < 2 || length > bytes.len() { return None; }
    String::from_utf8(bytes[..length - 1].to_vec()).ok()
}

/// 🔑️ The record naming exactly one observation of one mount under the running boot; the volume creation time separates two images that were given the same device.
pub(super) struct Witness { path: PathBuf, text: String }

impl Witness {
    pub(super) fn of(root: &Path, backing: &Path, observation: &str) -> Option<Self> {
        let created = std::fs::metadata(root).ok()?.created().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        let text = format!("{}\n{}\n{}\n{created}\n{observation}", boot_session()?, root.to_str()?, backing.to_str()?);
        Some(Self { path: directory()?.join(name(backing.to_str()?)), text })
    }

    /// ✅️ Whether the same observation was proven by a complete inventory during this boot.
    pub(super) fn holds(&self) -> bool { std::fs::read_to_string(&self.path).is_ok_and(|text| text == self.text) }

    /// 📝️ Records a proof and forgets the oldest witnesses of other mounts.
    pub(super) fn record(&self) {
        let Some(directory) = self.path.parent() else { return; };
        if std::fs::create_dir_all(directory).is_err() { return; }
        let temporary = self.path.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&temporary, &self.text).and_then(|_| std::fs::rename(&temporary, &self.path)).is_err() {
            let _ = std::fs::remove_file(&temporary);
            return;
        }
        let Ok(entries) = std::fs::read_dir(directory) else { return; };
        let mut rows: Vec<_> = entries.filter_map(Result::ok).filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path()))).collect();
        rows.sort();
        let excess = rows.len().saturating_sub(RETAINED);
        for (_, old) in rows.into_iter().take(excess) { let _ = std::fs::remove_file(old); }
    }
}

/// 🌳️ Whether the kernel mount table lists any mount below the root; `None` when the table cannot be read completely.
pub(super) fn nested_mounts(root: &Path) -> Option<bool> {
    let prefix = format!("{}/", root.to_str()?);
    let count = unsafe { libc::getfsstat(std::ptr::null_mut(), 0, libc::MNT_NOWAIT) };
    if count < 0 { return None; }
    let mut rows: Vec<libc::statfs> = Vec::with_capacity(count as usize + 16);
    let bytes = rows.capacity().checked_mul(std::mem::size_of::<libc::statfs>())?;
    let filled = unsafe { libc::getfsstat(rows.as_mut_ptr(), c_int::try_from(bytes).ok()?, libc::MNT_NOWAIT) };
    if filled < 0 || filled as usize >= rows.capacity() { return None; }
    unsafe { rows.set_len(filled as usize) };
    Some(rows.iter().any(|row| {
        let end = row.f_mntonname.iter().position(|byte| *byte == 0).unwrap_or(row.f_mntonname.len());
        let text: Vec<u8> = row.f_mntonname[..end].iter().map(|byte| *byte as u8).collect();
        text.starts_with(prefix.as_bytes())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_bind_the_backing_and_the_witness_needs_the_exact_observation() {
        assert_ne!(name("/a/fixed.dmg"), name("/b/fixed.dmg"));
        assert_eq!(name("/a/fixed.dmg").len(), 16);
        let root = std::env::temp_dir();
        let witness = Witness::of(&root, Path::new("/a/fixed.dmg"), "one").unwrap();
        let other = Witness::of(&root, Path::new("/a/fixed.dmg"), "two").unwrap();
        assert_ne!(witness.text, other.text);
    }

    #[test]
    fn the_kernel_mount_table_lists_the_root_but_no_descendant_of_a_temporary_directory() {
        assert_eq!(nested_mounts(&std::env::temp_dir().join("semio-no-such-mount")), Some(false));
        assert_eq!(nested_mounts(Path::new("/System")), Some(true));
    }
}
