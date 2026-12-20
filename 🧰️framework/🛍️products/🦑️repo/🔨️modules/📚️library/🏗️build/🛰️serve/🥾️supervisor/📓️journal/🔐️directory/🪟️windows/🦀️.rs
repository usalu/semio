//! 🪟️ Admits Windows serve generations through the shared private-directory owner.

#[allow(dead_code)]
#[path = "../../../../../../../../../../🔨️modules/📁️filesystem/🔐️private-directory/🪟️windows/🦀️.rs"]
mod private;

pub(crate) use private::Directory;

pub(super) fn ensure_private_root(path: &std::path::Path) -> std::io::Result<()> {
    Directory::ensure_private_root(path)
}

pub(super) fn retire_generation(path: &std::path::Path, destination: &str,
    verify: impl FnOnce(&Directory) -> std::io::Result<()>) -> std::io::Result<()> {
    Directory::retire_at(path, destination, verify)
}

#[cfg(test)]
pub(crate) use private::{foreign_refused, reparse_refused};

#[cfg(test)]
pub(crate) fn fixture_directory(path: &std::path::Path) -> std::io::Result<()> {
    Directory::create_at(path).map(drop)
}
