//! ✅️ No-follow ownership probes for exact repository-relative leaves.
//! @see 🟦️.ts

use crate::package_contracts::exact_owner_path;
use std::path::Path;

/// 🔎️ What an exact owner path resolves to without following any symbolic link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerFile { File, Absent, Invalid }

/// 🛡️ Walks every component with `lstat`: a regular file at the end of real directories is `File`, a missing component `Absent`,
/// anything else (symbolic link, wrong type, unreadable, non-exact path) `Invalid`.
pub fn exact_owner_regular_file(repo_root: &Path, path: &str) -> OwnerFile {
    if !exact_owner_path(path) { return OwnerFile::Invalid; }
    let segments: Vec<&str> = path.split('/').collect();
    let mut current = repo_root.to_path_buf();
    for (index, segment) in segments.iter().enumerate() {
        current.push(segment);
        let metadata = match std::fs::symlink_metadata(&current) {
            Ok(metadata) => metadata,
            Err(error) => return if error.kind() == std::io::ErrorKind::NotFound { OwnerFile::Absent } else { OwnerFile::Invalid },
        };
        let last = index == segments.len() - 1;
        if metadata.file_type().is_symlink() || if last { !metadata.is_file() } else { !metadata.is_dir() } { return OwnerFile::Invalid; }
    }
    OwnerFile::File
}
