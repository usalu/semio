//! 🔒️ Binds the graph image and mapping reads to the original resource queue.

use crate::StoreIdentityError;
use semio_framework_process_lease_transaction::QueuedRead;
use std::path::{Component, Path, PathBuf};

#[path = "read.rs"]
mod read;
pub use read::{GraphAttachment, GraphGenerationFiles, GraphInputInventory, GraphStoreRead};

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
            mapping: format!("{}:{}", crate::reservation::mapping_resource_prefix(), semio_framework_hash::sha256_hex(root.as_bytes())),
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
