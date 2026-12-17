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
