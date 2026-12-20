//! 🔐️ Holds a generation directory past the lifetime of its public pathname.

use std::{io, path::Path};
#[cfg(unix)]
use std::path::Component;

#[cfg(unix)]
#[path = "../../../../../../../../../🔨️modules/📁️filesystem/🛡️durability/📂️open/🦀️.rs"]
mod physical;

#[cfg(target_os = "linux")]
#[path = "../../../../../../../../../🔨️modules/📁️filesystem/🛡️durability/🔀️rename/📌️publication/🦀️.rs"]
mod publication;

#[cfg(unix)]
#[path = "🐧️unix/🦀️.rs"]
mod platform;

#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod platform;

pub(super) use platform::Directory;
#[cfg(test)]
pub(in super::super) use platform::fixture_directory;

/// 📂️ Provisions a private machine-local serve root or admits the existing private root.
pub(super) fn ensure_private_root(path: &Path) -> io::Result<()> {
    platform::ensure_private_root(path)
}

/// 📦️ Relocates only the held generation that the terminal verifier accepts.
pub(super) fn retire_generation(path: &Path, destination: &str, verify: impl FnOnce(&Directory) -> io::Result<()>) -> io::Result<()> {
    if !destination.starts_with(".retired-") {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Reserved serve retirement name required"));
    }
    platform::retire_generation(path, destination, verify)
}

impl Directory {
    pub(super) fn file_size(&self, name: &str) -> io::Result<u64> {
        Ok(self.open_read(name)?.metadata()?.len())
    }

    pub(super) fn read_bounded(&self, name: &str, maximum: u64) -> io::Result<Vec<u8>> {
        use std::io::Read;
        let mut bytes = Vec::new();
        self.open_read(name)?.take(maximum + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > maximum { return Err(io::ErrorKind::InvalidData.into()); }
        Ok(bytes)
    }
}

#[cfg(unix)]
fn check_path(path: &Path) -> io::Result<()> {
    if !path.is_absolute() || path.to_string_lossy().encode_utf16().count() > 256 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Bounded absolute serve directory required"));
    }
    Ok(())
}

#[cfg(unix)]
fn leaf(name: &str) -> io::Result<()> {
    if matches!(Path::new(name).components().next(), Some(Component::Normal(part)) if part == name)
        && !name.contains(['/', '\\', ':', '\0']) && !name.ends_with(['.', ' ']) {
        return Ok(());
    }
    Err(io::Error::new(io::ErrorKind::InvalidInput, "Physical serve filename required"))
}

#[cfg(unix)]
fn refused() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "Private directory owned by the current account required")
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
