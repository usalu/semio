//! 📋 Cancellable, cursor-aware source path inventory.

use super::*;
use semio_framework_repo_workspace::{Pattern, PatternSet};
use std::fs::DirEntry;

pub(super) struct Rules(PatternSet);

impl Rules {
    pub(super) fn compile(patterns: &[String]) -> Self {
        let mut compiled = PatternSet::default();
        for pattern in patterns {
            let pattern = normalize_path(pattern.trim());
            if pattern.is_empty() { continue; }
            let mut variants = vec![pattern.clone()];
            if let Some(base) = pattern.strip_suffix("/**").filter(|base| !base.is_empty()) {
                variants.push(base.into());
                variants.push(format!("{base}/"));
            }
            for value in variants {
                if let Ok(pattern) = Pattern::compile(&value) {
                    compiled.push(pattern, true);
                }
            }
        }
        Self(compiled)
    }

    fn excludes(&self, relative: &str, directory: bool) -> bool {
        let path = relative.trim();
        self.0.matches_normalized(path) || directory && self.0.matches_normalized(&format!("{path}/"))
    }
}

struct Entry { path: String, directory: bool }

fn physical(entry: &DirEntry) -> Option<bool> {
    let kind = entry.file_type().ok()?;
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if entry.metadata().ok()?.file_attributes() & 0x400 != 0 { return None; }
    }
    if kind.is_dir() { Some(true) } else if kind.is_file() { Some(false) } else { None }
}

pub(super) struct Walk<'a> {
    pub codebase: &'a Codebase,
    pub rules: &'a Rules,
    pub extensions: &'a BTreeSet<String>,
    pub considered: bool,
    pub folders: bool,
    pub after: &'a Path,
}

impl Walk<'_> {
    fn ignored_directory(&self, relative: &str, name: &str) -> bool {
        name.starts_with('.') || self.rules.excludes(relative, true)
            || self.considered && self.codebase.is_repo_excluded_path(&format!("{relative}/_"))
    }

    pub(super) fn scoped(&self, directory: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str) -> bool) -> bool {
        if !check() { return false; }
        let mut base = self.codebase.root_dir.clone();
        let mut relative = String::new();
        if !directory.is_empty() && directory != "." {
            for part in directory.split('/') {
                if part.is_empty() || part == "." || part == ".." || part.contains(['\\', ':']) { return true; }
                if !relative.is_empty() { relative.push('/'); }
                relative.push_str(part);
                if self.ignored_directory(&relative, part) { return true; }
                base.push(part);
                let Ok(metadata) = base.symlink_metadata() else { return true; };
                if !metadata.is_dir() { return true; }
                #[cfg(windows)] {
                    use std::os::windows::fs::MetadataExt;
                    if metadata.file_attributes() & 0x400 != 0 { return true; }
                }
            }
        }
        self.directory(&relative, check, visit)
    }

    fn directory(&self, directory: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str) -> bool) -> bool {
        if !check() { return false; }
        let Ok(entries) = std::fs::read_dir(self.codebase.root_dir.join(directory)) else { return true; };
        let mut children = Vec::new();
        let mut contains_file = false;
        for entry in entries.flatten() {
            if !check() { return false; }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let path = if directory.is_empty() { name.to_string() } else { format!("{directory}/{name}") };
            let relative = Path::new(&path);
            let Some(is_dir) = physical(&entry) else { continue; };
            if is_dir {
                if relative < self.after && !self.after.starts_with(relative) || self.ignored_directory(&path, &name) { continue; }
            } else {
                if !self.folders && relative <= self.after { continue; }
                let extension = relative.extension().and_then(|v| v.to_str()).unwrap_or_default();
                if (!self.extensions.is_empty() && !self.extensions.contains(&extension.to_ascii_lowercase())) || self.rules.excludes(&path, false) { continue; }
                if self.considered && (self.codebase.is_repo_excluded_path(&path) || self.codebase.is_gitignored(&path)) { continue; }
                contains_file = true;
                if self.folders { continue; }
            }
            children.push(Entry { path, directory: is_dir });
        }
        if self.folders && contains_file && !directory.is_empty() && Path::new(directory) > self.after && !visit(directory) { return false; }
        children.sort_unstable_by(|a,b| a.path.cmp(&b.path));
        for child in children {
            if !check() { return false; }
            if child.directory {
                if !self.directory(&child.path, check, visit) { return false; }
            } else if !visit(&child.path) { return false; }
        }
        true
    }
}
