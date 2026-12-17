//! 🏪️ Observes the physical identity of a mounted repository cache store.

use semio_framework_filesystem_workspace::{EntryFacts, Error, ErrorKind, Workspace};
use std::path::Path;

/// 🗂️ The observed mount root and backing object for an admitted cache image.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StoreIdentity {
    root: (u64, u64),
    backing: (u64, u64),
    backing_bytes: u64,
}

/// 🚧️ The outcome of an unsuccessful physical image check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StoreIdentityError { Unavailable, Changed, Cancelled }

/// 🔎️ Classifies a filesystem observation failure as a store identity failure.
pub fn observation_error(error: Error) -> StoreIdentityError {
    match error.kind {
        ErrorKind::Cancelled => StoreIdentityError::Cancelled,
        _ => StoreIdentityError::Unavailable,
    }
}

/// 🏷️ Observes the named entry of a path through its parent without following the final component.
pub fn named_entry(path: &Path, cancelled: &dyn Fn() -> bool) -> Result<EntryFacts, StoreIdentityError> {
    if cancelled() { return Err(StoreIdentityError::Cancelled); }
    let parent = path.parent().ok_or(StoreIdentityError::Unavailable)?;
    let name = path.file_name().and_then(|part| part.to_str()).ok_or(StoreIdentityError::Unavailable)?;
    let directory = Workspace::new(parent).map_err(observation_error)?;
    directory.entry_facts(name, cancelled).map_err(observation_error)?.ok_or(StoreIdentityError::Unavailable)
}

impl StoreIdentity {
    /// 🧱️ The physical identity of the observed mount root.
    pub fn physical_root(&self) -> (u64, u64) { self.root }

    /// 📸️ Observes the two named objects without traversing either final component as a link.
    pub fn observe(root: &Path, backing: &Path, cancelled: &dyn Fn() -> bool) -> Result<Self, StoreIdentityError> {
        let root = named_entry(root, cancelled)?;
        let backing = named_entry(backing, cancelled)?;
        if !root.directory || backing.directory { return Err(StoreIdentityError::Unavailable); }
        Ok(Self { root: root.physical_identity(), backing: backing.physical_identity(), backing_bytes: backing.byte_length() })
    }

    /// 🔒️ Verifies the two original physical identities and the length of the backing file.
    pub fn recheck(&self, root: &Path, backing: &Path, cancelled: &dyn Fn() -> bool) -> Result<(), StoreIdentityError> {
        if Self::observe(root, backing, cancelled)? == *self { Ok(()) } else { Err(StoreIdentityError::Changed) }
    }
}

#[path = "📇️format/🦀️.rs"]
mod format;
pub use format::{GraphFormatPlan, GraphMarker};

#[path = "🎟️reservation/🦀️.rs"]
mod reservation;
pub use reservation::{mapping_resource_prefix, read as read_charge_record, storage_definitions, Charge, GraphReservation, GraphReservationError, UnavailableCheck};

#[path = "📁️directory/🦀️.rs"]
mod directory;
pub use directory::{DirectoryAttachment, DirectoryAttachmentError};

#[cfg(any(test, target_os = "macos"))]
#[path = "🍎️mounted/🦀️.rs"]
mod mounted;
#[cfg(target_os = "macos")]
pub use mounted::{MountedGraphAttachment, inventory_deadline};

#[cfg(test)]
#[path = "🧪️tests/🆔️identity/🦀️.rs"]
mod tests;

