//! 📖️ No-follow policy source access: directories, ancestry checks, filtered listings and the repository file walk. A symlink or an
//! unreadable ancestor is evidence that fails closed, never something to follow.
//! @see 📖️source-access/🟦️.ts

use crate::collation::byte_cmp;
use crate::taxonomy::Taxonomy;
use crate::Stop;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// 🙈️ Directory names the policy walks never enter.
pub const POLICY_SKIP_DIRS: [&str; 18] = ["compose", "node_modules", ".git", ".🧬semio", "target", "dist", "build", "coverage", "🤖️generated", ".claude", "vendor", ".venv", ".turbo", ".nx", ".cache", ".r", ".storybook", "storybook-static"];

/// 📄️ One directory entry classified without following links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub is_file: bool,
    pub is_directory: bool,
    pub is_symlink: bool,
}

/// 🧭️ What a no-follow directory read found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directory {
    Present(Vec<Entry>),
    Missing,
    Unreadable,
    Symlink,
    NotDirectory,
}

impl Directory {
    /// 🏷️ The state word the TypeScript errors print.
    pub fn state(&self) -> &'static str {
        match self { Directory::Present(_) => "directory", Directory::Missing => "missing", Directory::Unreadable => "unreadable", Directory::Symlink => "symlink", Directory::NotDirectory => "not-directory" }
    }
}

fn unavailable(error: &std::io::Error) -> Directory { if error.kind() == ErrorKind::NotFound { Directory::Missing } else { Directory::Unreadable } }

fn ancestry(root: &Path, rel: &str) -> Option<Directory> {
    let segments: Vec<&str> = rel.split('/').filter(|part| !part.is_empty()).collect();
    if segments.is_empty() { return None; }
    let mut path = root.to_path_buf();
    for index in 0..segments.len() {
        match std::fs::symlink_metadata(&path) {
            Err(error) => return Some(unavailable(&error)),
            Ok(meta) if meta.file_type().is_symlink() => return Some(Directory::Symlink),
            Ok(meta) if !meta.is_dir() => return Some(Directory::NotDirectory),
            Ok(_) => {}
        }
        if index + 1 < segments.len() { path.push(segments[index]); }
    }
    None
}

/// 📂️ Reads a repository-relative directory without following links.
pub fn source_directory(root: &Path, rel: &str) -> Directory {
    if let Some(blocked) = ancestry(root, rel) { return blocked; }
    let path = root.join(rel);
    match std::fs::symlink_metadata(&path) {
        Err(error) => return unavailable(&error),
        Ok(meta) if meta.file_type().is_symlink() => return Directory::Symlink,
        Ok(meta) if !meta.is_dir() => return Directory::NotDirectory,
        Ok(_) => {}
    }
    let Ok(reader) = std::fs::read_dir(&path) else { return Directory::Unreadable };
    let mut entries = Vec::new();
    for entry in reader {
        let Ok(entry) = entry else { return Directory::Unreadable };
        let Ok(kind) = entry.file_type() else { return Directory::Unreadable };
        entries.push(Entry { name: entry.file_name().to_string_lossy().into_owned(), is_file: kind.is_file(), is_directory: kind.is_dir(), is_symlink: kind.is_symlink() });
    }
    entries.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    Directory::Present(entries)
}

/// 📜️ Lists a directory minus the skipped names; a missing directory is empty and any other unavailable state fails.
pub fn readdir_safe(root: &Path, rel: &str) -> Result<Vec<(String, bool)>, Stop> {
    match source_directory(root, rel) {
        Directory::Missing => Ok(Vec::new()),
        Directory::Present(entries) => Ok(entries.into_iter().filter(|entry| !POLICY_SKIP_DIRS.contains(&entry.name.as_str())).map(|entry| (entry.name, entry.is_directory)).collect()),
        other => Err(Stop::Failed(format!("Policy source directory {} is {}.", root.join(rel).display(), other.state()))),
    }
}

/// 🚶️ Walks directories for files accepted by `accept(relative path, name)`, never entering skipped, hidden or generated directories.
/// Cancellation is probed per directory; `progress` receives the visited directory count every 2000 directories. The result is
/// sorted in UTF-8 byte order like `projectionByteCompare`.
pub fn walk_rel_files(root: &Path, taxonomy: &Taxonomy, rel_roots: &[&str], accept: &dyn Fn(&str, &str) -> bool, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize)) -> Result<Vec<String>, Stop> {
    let (mut files, mut issues, mut visited) = (BTreeSet::new(), std::collections::BTreeMap::new(), 0usize);
    let mut pending: Vec<String> = rel_roots.iter().rev().map(|rel| (*rel).to_owned()).collect();
    while let Some(dir) = pending.pop() {
        if cancelled() { return Err(Stop::Cancelled); }
        visited += 1;
        if visited % 2000 == 0 { progress(visited); }
        let entries = match source_directory(root, &dir) {
            Directory::Missing => continue,
            Directory::Present(entries) => entries,
            other => { issues.insert(dir.clone(), other.state()); continue; }
        };
        let mut children = Vec::new();
        for entry in entries {
            let child = if dir.is_empty() { entry.name.clone() } else { format!("{dir}/{}", entry.name) };
            if !entry.is_file && taxonomy.is_generated_directory(&entry.name) { continue; }
            if entry.is_symlink {
                if POLICY_SKIP_DIRS.contains(&entry.name.as_str()) || entry.name.starts_with('.') { continue; }
                if std::fs::metadata(root.join(&child)).is_ok_and(|target| target.is_file()) && !accept(&child, &entry.name) { continue; }
                issues.insert(child, "symlink");
            } else if entry.is_directory {
                if !(POLICY_SKIP_DIRS.contains(&entry.name.as_str()) || entry.name.starts_with('.')) { children.push(child); }
            } else if entry.is_file && accept(&child, &entry.name) {
                files.insert(child);
            }
        }
        pending.extend(children.into_iter().rev());
    }
    if let Some((path, state)) = issues.iter().min_by(|a, b| byte_cmp(a.0, b.0)) {
        return Err(Stop::Failed(format!("Policy source path {path} is {state}.")));
    }
    let mut files: Vec<String> = files.into_iter().collect();
    files.sort_by(|a, b| byte_cmp(a, b));
    Ok(files)
}

/// 🧹️ Lexically resolves `.` and `..` components, like `path.resolve` on an already absolute path.
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut parts: Vec<Component<'_>> = Vec::new();
    for component in path.components() {
        match component {
            Component::ParentDir if matches!(parts.last(), Some(Component::Normal(_))) => { parts.pop(); }
            Component::CurDir => {}
            other => parts.push(other),
        }
    }
    parts.iter().collect()
}

/// 📃️ Names and directory flags of a directory in byte order, the order Node's `readdirSync` yields; unreadable means empty.
pub fn list_dir(path: &Path) -> Vec<(String, bool)> {
    let Ok(reader) = std::fs::read_dir(path) else { return Vec::new() };
    let mut rows: Vec<(String, bool)> = reader.flatten().filter_map(|entry| Some((entry.file_name().to_string_lossy().into_owned(), entry.file_type().ok()?.is_dir()))).collect();
    rows.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    rows
}

/// 📚️ Directory entries classified without following links, in byte order like Node's `readdirSync`; unreadable means empty.
pub fn list_entries(path: &Path) -> Vec<Entry> {
    let Ok(reader) = std::fs::read_dir(path) else { return Vec::new() };
    let mut rows: Vec<Entry> = reader.flatten().filter_map(|entry| {
        let kind = entry.file_type().ok()?;
        Some(Entry { name: entry.file_name().to_string_lossy().into_owned(), is_file: kind.is_file(), is_directory: kind.is_dir(), is_symlink: kind.is_symlink() })
    }).collect();
    rows.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    rows
}
