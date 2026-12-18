//! 🪪️ Observes a partition backing through its physical directory handle.

use semio_framework_filesystem_workspace::Workspace;
use std::path::{Path, PathBuf};

pub(super) fn same_volume(partition: u64, anchor: u64, root: u64) -> bool {
    partition == anchor && partition == root
}

pub(super) fn root(directory: &Path, anchor: &str, root: &str) -> Option<PathBuf> {
    let workspace = Workspace::new(directory).ok()?;
    let cancelled = || false;
    let partition_volume = workspace.root_identity().ok()?.0;
    let anchor = workspace.entry_facts(anchor, &cancelled).ok()??;
    let inner = workspace.entry_facts(root, &cancelled).ok()??;
    (!anchor.directory && inner.directory
        && same_volume(partition_volume, anchor.physical_identity().0, inner.physical_identity().0))
        .then(|| directory.join(root))
}

pub(super) fn other_volume(partition: u64, root: u64) -> bool {
    partition != root
}

/// 🏔️ Whether the data root of a partition directory is a directory on another volume than the partition, i.e. a mount that outlived its backing.
pub(super) fn root_on_other_volume(directory: &Path, root: &str) -> bool {
    let Ok(workspace) = Workspace::new(directory) else { return false };
    let Ok(partition_volume) = workspace.root_identity().map(|identity| identity.0) else { return false };
    let cancelled = || false;
    matches!(workspace.entry_facts(root, &cancelled), Ok(Some(inner)) if inner.directory && other_volume(partition_volume, inner.physical_identity().0))
}
