//! 🔒️ Binds the graph image and mapping reads to the original resource queue and holds the custody of one graph, diagnostics or products store.

use semio_framework_repo_cache_store::StoreIdentityError;
use semio_framework_process_lease_transaction::QueuedRead;
use std::path::{Component, Path, PathBuf};

#[path = "read.rs"]
mod read;
pub use read::{GraphAttachment, GraphGenerationFiles, GraphInputInventory, GraphStoreRead};

#[path = "request.rs"]
mod request;
pub use request::{GraphStoreBackend, GraphStoreRequest, JournalCustody, LeaseNamespaceRequest};
#[cfg(target_os = "macos")]
pub use request::{CompilerMount, with_mounted_compiler_partition};

#[path = "serving.rs"]
mod serving;
pub use serving::{read_graph_generations, GraphServed, ServingCopy};

#[path = "compiler_telemetry.rs"]
mod compiler_telemetry;
pub use compiler_telemetry::{compiler_peak_worker, compiler_registry_holds, observe_repository_compiler_peak};

#[path = "budget.rs"]
mod budget;
pub use budget::{ProductsObservation, observe_existing_repository_products, observe_settled_repository_products, read_existing_repository_graph, read_settled_repository_graph};

#[path = "generation_writer.rs"]
mod generation_writer;
pub use generation_writer::{write_existing_repository_graph, GraphGenerationWriter, GraphLeaseHold};

#[path = "boot.rs"]
mod boot;

#[cfg(target_os = "macos")]
#[path = "borrowed_writer.rs"]
mod borrowed_writer;
#[cfg(target_os = "macos")]
#[path = "products_retirement.rs"]
mod products_retirement;
#[cfg(target_os = "macos")]
pub use products_retirement::retire_products_files;

#[cfg(unix)]
#[path = "report.rs"]
mod report;
#[cfg(unix)]
pub use report::{publish_existing_report, publish_existing_report_guarded, report_name, report_wait_notice, ReportFailure};

pub use semio_framework_repo_cache_store::{GraphMarker, GraphReservationError, UnavailableCheck};
#[cfg(target_os = "macos")]
pub use semio_framework_repo_cache_store::DirectoryAttachment;

/// 🏷️ The two original queue resource names for an image and its mounted root.
pub struct GraphStoreLeaseKeys {
    image_directory: PathBuf,
    image: String,
    mapping: String,
}

impl GraphStoreLeaseKeys {
    /// 📂️ Derives the keys from the absolute image directory in the machine partition declaration.
    pub fn for_image(directory: &Path) -> Result<Self, StoreIdentityError> {
        let normalized: PathBuf = directory.components().collect();
        if normalized.as_os_str() != directory.as_os_str() || !directory.is_absolute() || directory.file_name().is_none() ||
            directory.components().any(|part| matches!(part, Component::ParentDir)) {
            return Err(StoreIdentityError::Unavailable);
        }
        let root = directory.join("m");
        Ok(Self::from_names(directory.to_str().ok_or(StoreIdentityError::Unavailable)?,
            root.to_str().ok_or(StoreIdentityError::Unavailable)?))
    }

    fn from_names(directory: &str, root: &str) -> Self {
        Self {
            image_directory: PathBuf::from(directory),
            image: format!("native-fixed-image:{directory}"),
            mapping: format!("{}:{}", semio_framework_repo_cache_store::mapping_resource_prefix(), semio_framework_hash::sha256_hex(root.as_bytes())),
        }
    }

    /// 💽️ Returns the image resource used by the shared image opener.
    pub fn image(&self) -> &str { &self.image }

    /// 🗺️ Returns the mapping resource used around journal access.
    pub fn mapping(&self) -> &str { &self.mapping }

    /// 📥️ Verifies both independently admitted resources in the same machine lease namespace.
    pub fn bind<'a>(&'a self, directory: &'a Path, image: QueuedRead<'a>, mapping: QueuedRead<'a>) -> Result<GraphImageReadLeases<'a>, StoreIdentityError> {
        let grants = GraphImageReadLeases { keys: self, directory, image, mapping };
        grants.recheck()?;
        Ok(grants)
    }
}

/// 🔐️ Keeps both original data transactions borrowed while their protected image is being observed.
pub struct GraphImageReadLeases<'a> {
    keys: &'a GraphStoreLeaseKeys,
    directory: &'a Path,
    image: QueuedRead<'a>,
    mapping: QueuedRead<'a>,
}

impl GraphImageReadLeases<'_> {
    /// 🔎️ Rechecks both original named physical databases before accepting an observation.
    pub fn recheck(&self) -> Result<(), StoreIdentityError> {
        if self.image.covers(self.directory, self.keys.image()) && self.mapping.covers(self.directory, self.keys.mapping()) {
            Ok(())
        } else {
            Err(StoreIdentityError::Changed)
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
