//! 🪟️ Admits Windows serve generations through the shared private-directory owner.

#[allow(dead_code)]
#[path = "../../../../../../../../../../🔨️modules/📁️filesystem/🔐️private-directory/🪟️windows/🦀️.rs"]
mod private;

pub(crate) use private::Directory;

#[cfg(test)]
pub(crate) use private::{foreign_refused, reparse_refused};

#[cfg(test)]
pub(crate) fn fixture_directory(path: &std::path::Path) -> std::io::Result<()> {
    Directory::create_at(path).map(drop)
}
