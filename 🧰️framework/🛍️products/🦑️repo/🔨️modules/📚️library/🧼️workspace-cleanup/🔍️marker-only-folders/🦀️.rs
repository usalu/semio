//! 📌️ Topmost directories whose whole tree is only zero-byte taxonomy marker files.
//!
//! @see ../🔍️empty-folders/🦀️.rs

use crate::discovery::{Scan, Visit};
use crate::empty_folders::{skip_walk_dir, sort_deepest_first};
use crate::protection::*;
use crate::tools::Stop;
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

const DIFF_FACET: &str = "\u{1F53A}\u{FE0F}diff";
const TICKET_IMPORTANT_LEAF: &str = "\u{1F4DD}\u{FE0F}.md";
const TAXONOMY: &str = "\u{1F9F0}\u{FE0F}framework/\u{1F6CD}\u{FE0F}products/\u{1F991}\u{FE0F}repo/\u{1F528}\u{FE0F}modules/\u{1F4DA}\u{FE0F}library/\u{1F523}\u{FE0F}taxonomy.json";

/// 🏷️ The zero-byte marker filenames declared by the taxonomy plus the ticket lifecycle leaf.
pub fn marker_filenames(taxonomy: &Value) -> Result<HashSet<String>, Stop> {
    let mut names = HashSet::from([TICKET_IMPORTANT_LEAF.to_owned()]);
    for (id, kind) in taxonomy["fileKinds"].as_object().into_iter().flatten() {
        if kind["role"] != "marker" { continue; }
        let chains = kind["extensionChains"].as_array().map(Vec::as_slice).unwrap_or_default();
        if chains.len() != 1 { return Err(Stop::Failed(format!("File kind {id:?} must have exactly one extension chain, got {}.", chains.len()))); }
        names.insert(format!("{}{}", kind["emoji"].as_str().unwrap_or_default(), chains[0].as_str().unwrap_or_default()));
    }
    Ok(names)
}

pub fn load_marker_filenames(root: &Path) -> Result<HashSet<String>, Stop> {
    let path = root.join(TAXONOMY);
    let text = std::fs::read_to_string(&path).map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))?;
    marker_filenames(&serde_json::from_str(&text).map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))?)
}

fn is_empty_marker_file(path: &Path, names: &HashSet<String>) -> bool {
    kind_of(path) == NodeKind::File && std::fs::symlink_metadata(path).is_ok_and(|state| state.len() == 0) && names.contains(&file_name(path))
}

/// 🌲 True when every file in `directory` and its descendants is an empty marker and `directory` is not a diff facet root.
pub fn tree_is_only_empty_markers(directory: &Path, names: &HashSet<String>) -> bool {
    if file_name(directory) == DIFF_FACET { return false; }
    let mut saw_file = false;
    let mut stack = vec![directory.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Some(entries) = std::fs::read_dir(&current).ok() else { return false };
        for entry in entries.flatten() {
            let path = entry.path();
            match kind_of(&path) {
                NodeKind::Directory => {
                    if entry.file_name().to_string_lossy() == DIFF_FACET { return false; }
                    stack.push(path);
                }
                NodeKind::File => {
                    saw_file = true;
                    if !is_empty_marker_file(&path, names) { return false; }
                }
                _ => return false,
            }
        }
    }
    saw_file
}

/// 🧹 Collects topmost directories whose entire tree is only empty marker files (diff facets excluded).
pub fn collect_marker_only_folder_removals(scan: &Scan<'_>, prefixes: &[PathBuf], names: &HashSet<String>) -> Result<Vec<Removal>, Stop> {
    let mut only = BTreeSet::new();
    scan.walk_dirs(scan.root, &mut |path, name| {
        if skip_walk_dir(name) || is_protected(path, prefixes) { return Ok(Visit::Skip); }
        if tree_is_only_empty_markers(path, names) { only.insert(path.to_path_buf()); }
        Ok(Visit::Enter)
    })?;
    let roots: BTreeSet<PathBuf> = only.iter().filter(|path| !path.parent().is_some_and(|parent| only.contains(parent))).cloned().collect();
    Ok(sort_deepest_first(roots).into_iter().map(|path| Removal { kind: Kind::MarkerOnlyFolder, path: relative(scan.root, &path).map(|local| text(&local)).filter(|local| !local.is_empty()).unwrap_or_else(|| ".".to_owned()), bytes: path_bytes(&path) }).collect())
}
