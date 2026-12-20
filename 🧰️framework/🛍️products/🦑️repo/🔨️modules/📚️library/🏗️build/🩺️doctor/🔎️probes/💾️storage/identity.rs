//! 🪪️ Observes a partition backing through its physical directory handle.

use semio_framework_filesystem_workspace::Workspace;
use semio_framework_schema_validator::{JsonBufferBounds, parse_bounded_buffer};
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

/// 🧾️ Matches the held backing to the receipt without observing the mounted filesystem.
pub(super) fn matches_image_receipt(directory: &Path, backing: &str, receipt: &str) -> bool {
    const MAX_RECEIPT_BYTES: usize = 4096;
    let Ok(workspace) = Workspace::new(directory) else { return false };
    let Ok((volume, _)) = workspace.root_identity() else { return false };
    if !directory.is_absolute() || std::fs::canonicalize(directory).ok().as_deref() != Some(directory) { return false; }
    let ancestors: Option<Vec<u64>> = directory.ancestors().skip(1).map(|path| Workspace::new(path).ok()?.root_identity().ok().map(|(_, inode)| inode)).collect();
    let Some(ancestors) = ancestors.filter(|rows| !rows.is_empty() && rows.len() <= 64) else { return false };
    let cancelled = || false;
    workspace.with_indexed_entry(backing, u64::MAX, &cancelled, |file| {
        let (device, index) = file.physical_identity();
        if device != volume {
            return false;
        }
        let mut bytes = Vec::new();
        if !matches!(workspace.observe_owned_file_bytes(receipt, MAX_RECEIPT_BYTES as u64, Some(volume), &cancelled, &mut |chunk| bytes.extend_from_slice(chunk)), Ok(Some(_))) {
            return false;
        }
        let Some(record) = std::str::from_utf8(&bytes).ok().and_then(|text|
            parse_bounded_buffer(text, JsonBufferBounds::for_bytes(MAX_RECEIPT_BYTES), &cancelled).ok())
        else { return false };
        let Some(published_device) = record["dev"].as_u64() else { return false };
        let Some(published_ancestors) = record["ancestry"].as_array() else { return false };
        record["version"].as_u64() == Some(1)
            && record["mountDirectory"]["dev"].as_str() == Some(published_device.to_string().as_str())
            && record["ino"].as_u64() == Some(index)
            && record["size"].as_u64() == Some(file.byte_length())
            && published_ancestors.len() == ancestors.len()
            && published_ancestors.iter().zip(&ancestors).all(|(value, inode)| value.as_str().and_then(|value| value.parse::<u64>().ok()) == Some(*inode))
    }).unwrap_or(false)
}
