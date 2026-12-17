//! 💽️ Observes free space on the actual machine-state filesystem and tests capabilities using private scratch directories.

use super::{policy, Case, Exchange, Facts};
use std::{fs, io, path::Path};

#[cfg(unix)]
#[path = "🧱️unix/🦀️.rs"]
mod unix;

#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod windows;

/// 🌐️ Maps the running process to the platform names in the authored manifest.
pub fn platform() -> &'static str {
    match std::env::consts::OS { "macos" => "darwin", "windows" => "win32", other => other }
}

fn architecture() -> &'static str {
    match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", "x86" => "ia32", other => other }
}

fn nearest_existing(directory: &Path) -> &Path {
    directory.ancestors().find(|ancestor| fs::metadata(ancestor).is_ok()).unwrap_or(directory)
}

/// 📊️ Total, globally free and caller-available bytes on one filesystem.
#[derive(Clone, Copy, Debug)]
pub struct Volume {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub available_bytes: u64,
}

/// 💽️ Reads volume facts at the given physical path.
pub fn volume(path: &Path) -> io::Result<Volume> {
    #[cfg(unix)]
    return unix::volume(path);
    #[cfg(windows)]
    return windows::volume(path);
    #[cfg(not(any(unix, windows)))]
    Err(io::Error::new(io::ErrorKind::Unsupported, "filesystem observation does not know this platform"))
}

/// 📏️ Reads the statfs byte geometry of an exact mounted APFS volume through its held directory.
#[cfg(target_os = "macos")]
pub fn apfs_mount_space(mount: &Path) -> io::Result<Option<Volume>> {
    unix::apfs_mount_space(mount)
}

/// 🍎️ Reads allocated bytes for an exact mounted APFS volume through its held directory.
#[cfg(target_os = "macos")]
pub fn apfs_volume_used_bytes(mount: &Path) -> io::Result<Option<u64>> {
    unix::apfs_volume_used_bytes(mount)
}

/// 📏️ Reads the host's available bytes for the nearest existing owner of `directory`.
pub fn available_bytes(directory: &Path) -> io::Result<u64> {
    Ok(volume(nearest_existing(directory))?.available_bytes)
}

/// 🧭️ Measures the host before acquiring any managed-tool scope.
pub fn observe(directory: &Path, mut check: impl FnMut(&str) -> io::Result<()>) -> io::Result<Facts> {
    let host = nearest_existing(directory);
    let platform = platform();
    let required = policy().platform(platform).ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, platform))?;
    check("space")?;
    let available_bytes = available_bytes(host)?;
    let (exchange, case_sensitive) = if required.requires_exchange() {
        check("exchange")?;
        #[cfg(target_os = "linux")]
        unix::exchange(host)?;
        #[cfg(not(target_os = "linux"))]
        return Err(io::Error::new(io::ErrorKind::Unsupported, "preflight directory exchange requires its journaled Windows owner"));
        #[cfg(target_os = "linux")]
        {
            check("case")?;
            (Exchange::Supported, if unix::case_sensitive(host)? { Case::Yes } else { Case::No })
        }
    } else { (Exchange::Unprobed, Case::Unprobed) };
    check("complete")?;
    Ok(Facts { platform: platform.into(), architecture: architecture().into(), available_bytes, tools: Vec::new(), exchange, case_sensitive })
}
