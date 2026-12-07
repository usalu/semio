//! 📋 Cancellable, cursor-aware source path inventory.

use super::*;
use semio_framework_repo_workspace::{Pattern, PatternSet};
use std::fs::DirEntry;

#[path = "parallel.rs"]
mod parallel;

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

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Visibility { All, GitIgnore, Considered }

pub(super) struct Walk<'a> {
    pub codebase: &'a Codebase,
    pub rules: &'a Rules,
    pub extensions: &'a BTreeSet<String>,
    pub visibility: Visibility,
    pub files: bool,
    pub folders: bool,
    pub after: &'a Path,
    pub folder_epoch: Option<u64>,
}

impl Walk<'_> {
    fn ignored_directory(&self, relative: &str, name: &str) -> bool {
        name.starts_with('.') || self.rules.excludes(relative, true)
            || self.visibility == Visibility::Considered && (self.codebase.is_repo_excluded_path(&format!("{relative}/_"))
                || self.codebase.compiled_gitignore().is_some_and(|ignore| ignore.ignores_subtree(relative)))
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
        self.directory(&relative, check, &mut |path, _| visit(path))
    }

    pub(super) fn tree_scope(&self, scope: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        let mut directory = String::new();
        if !scope.is_empty() {
            let mut parts = scope.split('/').peekable();
            while let Some(part) = parts.next() {
                if !check() { return false; }
                if matches!(part, "" | "." | "..") || part.contains(['\\', '\0']) { return true; }
                let Ok(entries) = std::fs::read_dir(self.codebase.root_dir.join(&directory)) else { return true; };
                let mut selected = None;
                for entry in entries.flatten() {
                    if !check() { return false; }
                    if entry.file_name() == std::ffi::OsStr::new(part) {
                        selected = physical(&entry);
                        break;
                    }
                }
                let Some(is_dir) = selected else { return true; };
                if !directory.is_empty() { directory.push('/'); }
                directory.push_str(part);
                if !is_dir {
                    if !self.files || parts.peek().is_some() || !self.included_file(&directory) { return true; }
                    return check() && visit(&directory, false);
                }
                if self.ignored_directory(&directory, part) { return true; }
            }
        }
        self.directory(&directory, check, visit)
    }

    fn included_file(&self, path: &str) -> bool {
        let extension = Path::new(path).extension().and_then(|value| value.to_str()).unwrap_or_default();
        (self.extensions.is_empty() || self.extensions.contains(extension)
            || extension.bytes().any(|byte| byte.is_ascii_uppercase()) && self.extensions.contains(&extension.to_ascii_lowercase()))
            && !self.rules.excludes(path, false)
            && match self.visibility {
                Visibility::All => true,
                Visibility::GitIgnore => !self.codebase.compiled_gitignore().is_some_and(|ignore| ignore.matches_path(path)),
                Visibility::Considered => !self.codebase.is_repo_excluded_path(path) && !self.codebase.is_gitignored(path),
            }
    }

    fn read_directory(&self, directory: &str, check: &mut impl FnMut() -> bool) -> Option<(Vec<Entry>, bool)> {
        if !check() { return None; }
        let absolute = self.codebase.root_dir.join(directory);
        let Ok(entries) = std::fs::read_dir(&absolute) else { return Some((Vec::new(), false)); };
        let mut children = Vec::new();
        let mut contains_file = false;
        let mut markers = artifact_ids::FolderMarkers::default();
        let mut complete = true;
        for entry in entries {
            if !check() { return None; }
            let Ok(entry) = entry else { complete = false; continue; };
            let name = entry.file_name();
            let Some(spelling) = name.to_str() else { continue; };
            let kind = physical(&entry);
            if self.folder_epoch.is_some() {
                markers.observe(&absolute, spelling, kind);
            }
            let Some(is_dir) = kind else { continue; };
            if !is_dir && !self.files && contains_file { continue; }
            let path = if directory.is_empty() { spelling.to_string() } else { format!("{directory}/{spelling}") };
            let relative = Path::new(&path);
            if is_dir {
                if relative < self.after && !self.after.starts_with(relative) || self.ignored_directory(&path, spelling) { continue; }
            } else {
                if !self.folders && relative <= self.after { continue; }
                if !self.included_file(&path) { continue; }
                contains_file = true;
                if !self.files { continue; }
            }
            children.push(Entry { path, directory: is_dir });
        }
        if let Some(epoch) = self.folder_epoch.filter(|_| complete && !directory.is_empty()) {
            let kind = if markers.required(&absolute) { FolderKind::Required } else { FolderKind::Organization };
            self.codebase.remember_folder_kind(directory, kind, epoch);
        }
        Some((children, contains_file))
    }

    fn directory(&self, directory: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        let Some((mut children, contains_file)) = self.read_directory(directory, check) else { return false; };
        if self.folders && contains_file && !directory.is_empty() && Path::new(directory) > self.after && !visit(directory, true) { return false; }
        children.sort_unstable_by(|a,b| a.path.cmp(&b.path));
        for child in children {
            if !check() { return false; }
            if child.directory {
                if !self.directory(&child.path, check, visit) { return false; }
            } else if !visit(&child.path, false) { return false; }
        }
        true
    }
}
