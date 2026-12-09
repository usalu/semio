//! 👁️ The repository-visible paths of a work tree: tracked, or untracked and not git-ignored. Ignored build output, caches and installed trees are never authored package content.
//! Outside a git work tree (or when git is unavailable) every path is visible, like the TypeScript `repositoryVisibility`.
//! @see 🔭️repository-scan/🟦️.ts

use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Stdio};

/// 👁️ Membership of repository-relative paths, or everything when the root is not a git work tree.
#[derive(Debug, Default)]
pub struct Visibility {
    listing: Option<(HashSet<String>, HashSet<String>)>,
}

fn git(root: &Path, arguments: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git").args(["-c", "core.quotepath=false", "-c", "core.fsmonitor=false"]).args(arguments).current_dir(root).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    output.status.success().then_some(output.stdout)
}

impl Visibility {
    /// 🔎️ Lists the visible files and their ancestor directories with one `git ls-files`.
    pub fn load(root: &Path) -> Self {
        let Ok(real) = std::fs::canonicalize(root) else { return Self::default() };
        let top = git(root, &["rev-parse", "--show-toplevel"]).and_then(|bytes| String::from_utf8(bytes).ok()).and_then(|text| std::fs::canonicalize(text.trim()).ok());
        if top.as_deref() != Some(real.as_path()) { return Self::default(); }
        let Some(listing) = git(root, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"]) else { return Self::default() };
        let (mut files, mut directories) = (HashSet::new(), HashSet::new());
        for path in listing.split(|byte| *byte == 0).filter(|path| !path.is_empty()).filter_map(|path| std::str::from_utf8(path).ok()) {
            files.insert(path.to_owned());
            let mut end = path.len();
            while let Some(cut) = path[..end].rfind('/') {
                if cut == 0 || !directories.insert(path[..cut].to_owned()) { break; }
                end = cut;
            }
        }
        Self { listing: Some((files, directories)) }
    }

    /// ✅️ Whether the repository-relative `path` is a visible directory or file.
    pub fn visible(&self, path: &str, directory: bool) -> bool {
        self.listing.as_ref().map_or(true, |(files, directories)| if directory { directories.contains(path) } else { files.contains(path) })
    }
}
