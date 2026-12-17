//! 🧱️ Process3D document and machine records.

extern crate semio_os_kernel as protocol;

pub use semio_s_artifact_process_process3d_document_records as document_records;
#[path = "../🪚️machines-and-catalogs/🦀️.rs"]
pub mod machines_and_catalogs;

/// 🧩️ Paths required by the closed machine-catalog dispatch.
pub mod snapshot {
    pub use crate::machines_and_catalogs::ContributedMachineCatalog;
}
