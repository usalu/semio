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

fn observation_error(error: Error) -> StoreIdentityError {
    match error.kind {
        ErrorKind::Cancelled => StoreIdentityError::Cancelled,
        _ => StoreIdentityError::Unavailable,
    }
}

fn named_entry(path: &Path, cancelled: &dyn Fn() -> bool) -> Result<EntryFacts, StoreIdentityError> {
    if cancelled() { return Err(StoreIdentityError::Cancelled); }
    let parent = path.parent().ok_or(StoreIdentityError::Unavailable)?;
    let name = path.file_name().and_then(|part| part.to_str()).ok_or(StoreIdentityError::Unavailable)?;
    let directory = Workspace::new(parent).map_err(observation_error)?;
    directory.entry_facts(name, cancelled).map_err(observation_error)?.ok_or(StoreIdentityError::Unavailable)
}

impl StoreIdentity {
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
pub use reservation::{GraphReservation, GraphReservationError};

#[path = "📁️directory/🦀️.rs"]
mod directory;
pub use directory::{DirectoryAttachment, DirectoryAttachmentError};

#[cfg(test)]
#[path = "🧪️tests/🆔️identity/🦀️.rs"]
mod tests;

#[path = "🔒️custody/🦀️.rs"]
mod custody;
pub use custody::{GraphAttachment, GraphGenerationFiles, GraphInputInventory, GraphStoreRead, GraphImageReadLeases, GraphStoreLeaseKeys};

#[path = "🍎️mounted/🦀️.rs"]
mod mounted;
pub use mounted::MountedGraphRoster;

#[cfg(target_os = "macos")]
pub use mounted::MountedGraphAttachment;

#[path = "🔒️custody/request.rs"]
mod request;
pub use request::{ GraphStoreBackend, GraphStoreRequest, LeaseNamespaceRequest};

#[path = "🔒️custody/compiler_telemetry.rs"]
mod compiler_telemetry;
pub use compiler_telemetry::{compiler_peak_worker,compiler_registry_holds,observe_repository_compiler_peak};

#[path = "🔒️custody/budget.rs"]
mod budget;
pub use budget::{ProductsObservation, observe_existing_repository_products, observe_settled_repository_products, read_existing_repository_graph, read_settled_repository_graph};

#[path = "🔒️custody/boot.rs"]
mod boot;

#[cfg(target_os = "macos")]
#[path = "🔒️custody/borrowed_writer.rs"]
mod borrowed_writer;
#[cfg(target_os = "macos")]
#[path = "🔒️custody/products_retirement.rs"]
mod products_retirement;
#[cfg(target_os = "macos")]
pub use products_retirement::retire_products_files;

#[cfg(unix)]
#[path = "🔒️custody/report.rs"]
mod report;
#[cfg(unix)]
pub use report::{publish_existing_report,publish_existing_report_guarded,report_name,report_wait_notice,ReportFailure};
