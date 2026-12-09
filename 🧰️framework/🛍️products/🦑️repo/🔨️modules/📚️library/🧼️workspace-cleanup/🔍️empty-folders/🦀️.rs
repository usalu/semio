//! 📭️ Directories whose list of entries is empty, deepest first.
//!
//! @see ../🛡️protection/🦀️.rs

use crate::discovery::{Scan, Visit};
use crate::protection::*;
use crate::tools::Stop;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub fn skip_walk_dir(name: &str) -> bool {
    name == "node_modules" || name == ".git" || name == CACHE || name == MAP || name == HUB || name == SPACE || is_build_artifact_dir_name(name)
}

/// 📭 True when `directory` is an existing real directory with no entries.
pub fn directory_is_empty(directory: &Path) -> bool {
    is_real_directory(directory) && std::fs::read_dir(directory).is_ok_and(|mut entries| entries.next().is_none())
}

pub(crate) fn sort_deepest_first(paths: BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let mut sorted: Vec<PathBuf> = paths.into_iter().collect();
    sorted.sort_by(|left, right| text(right).encode_utf16().count().cmp(&text(left).encode_utf16().count()).then_with(|| text(left).cmp(&text(right))));
    sorted
}

/// 🧹 Collects every directory whose immediate children list is empty, deepest paths first.
pub fn collect_empty_folder_removals(scan: &Scan<'_>, prefixes: &[PathBuf]) -> Result<Vec<Removal>, Stop> {
    let mut candidates = BTreeSet::new();
    scan.walk_dirs(scan.root, &mut |path, name| {
        if skip_walk_dir(name) || is_protected(path, prefixes) { return Ok(Visit::Skip); }
        if directory_is_empty(path) { candidates.insert(path.to_path_buf()); }
        Ok(Visit::Enter)
    })?;
    Ok(sort_deepest_first(candidates).into_iter().map(|path| Removal { kind: Kind::EmptyFolder, path: relative(scan.root, &path).map(|local| text(&local)).filter(|local| !local.is_empty()).unwrap_or_else(|| ".".to_owned()), bytes: path_bytes(&path) }).collect())
}
