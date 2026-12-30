//! 📇️ The considered files and folders of the whole checkout, answered from the persisted tree index instead of a walk. The index obeys no ignore file of its own: what is listed follows the rules of the walk alone, so both sources give the same set. See [`super`].

use super::*;
use semio_framework_repo_tree_index::{Index, Listing, Source};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::time::Duration;

pub use semio_framework_repo_tree_index::Mode;

#[path = "⏱️current/🦀️.rs"]
mod current;
pub use current::{Current, Found, Route};

const STORE: [&str; 5] = [".🧬semio", "🦑️repo", "⚡️cache", "codebase-index", "index"];

/// 🧲️ What the codebase asks of the tree index: the folders and names of the walk, no file contents.
struct Considered<'a> {
    codebase: &'a Codebase,
    rules: Rules,
    extensions: BTreeSet<String>,
}

impl Considered<'_> {
    fn walk<'a>(&'a self, files: bool, folders: bool, after: &'a Path) -> Walk<'a> {
        Walk { codebase: self.codebase, rules: &self.rules, extensions: &self.extensions, visibility: Visibility::Considered, files, folders, after, folder_epoch: None }
    }
}

impl Source for Considered<'_> {
    type Item = ();

    fn fingerprint(&self) -> String {
        let mut hasher = DefaultHasher::new();
        std::fs::read(self.codebase.root_dir.join(".gitignore")).ok().hash(&mut hasher);
        format!("considered-2-{:x}", hasher.finish())
    }

    fn walks(&self, folder: &str) -> bool {
        !self.walk(true, true, Path::new("")).ignored_directory(folder, folder.rsplit('/').next().unwrap_or(folder))
    }

    fn lists(&self, name: &str) -> bool {
        name != "LICENSE.md" && !name.ends_with(".Designer.cs")
            && Path::new(name).extension().and_then(|value| value.to_str()).is_some_and(|value| self.extensions.contains(&value.to_ascii_lowercase()))
    }

    fn reads(&self, _name: &str) -> bool { false }

    fn items(&self, _path: &str, _content: &[u8]) -> Vec<()> { Vec::new() }

    fn ignores_in(&self, _folder: &str) -> bool { false }
}

/// 🛑️ Why no listing exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexError {
    /// ✋️ The observer stopped it.
    Cancelled,
    /// 🚧️ The checkout root cannot be read.
    Unreadable(String),
}

impl std::fmt::Display for IndexError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndexError::Cancelled => formatter.write_str("listing cancelled / Auflistung abgebrochen"),
            IndexError::Unreadable(root) => write!(formatter, "tree index: cannot read {root} / Verzeichnisindex: {root} nicht lesbar"),
        }
    }
}

impl std::error::Error for IndexError {}

/// 📋️ One current listing of the checkout, read through the rules of the walk.
pub struct Listed<'a> {
    source: Considered<'a>,
    listing: Listing<()>,
}

impl Codebase {
    /// 📇️ The current listing from the tree index; `observe` hears every folder the index visits and stops it on `false`.
    pub fn listing(&self, observe: &(dyn Fn(&str) -> bool + Sync)) -> Result<Listed<'_>, IndexError> {
        self.listed(None, observe)
    }

    fn considered(&self) -> Considered<'_> {
        Considered { codebase: self, rules: Codebase::inventory_rules(), extensions: SOURCE_EXTENSIONS.iter().map(|value| (*value).to_owned()).collect() }
    }

    fn cached(&self, parts: &[&str]) -> PathBuf {
        parts.iter().fold(self.root_dir.clone(), |path, part| path.join(part))
    }

    fn listed(&self, patience: Option<Duration>, observe: &(dyn Fn(&str) -> bool + Sync)) -> Result<Listed<'_>, IndexError> {
        let source = self.considered();
        let mut index = Index::new(&self.root_dir, &source, self.cached(&STORE)).with_observer(observe);
        if let Some(patience) = patience { index = index.with_patience(patience); }
        let listing = index.list().map_err(|_| IndexError::Cancelled)?;
        if listing.folders.get("").is_none_or(|root| root.unread) { return Err(IndexError::Unreadable(self.root_dir.display().to_string())); }
        Ok(Listed { source, listing })
    }
}

impl Listed<'_> {
    /// 🧭️ How the index answered.
    pub fn mode(&self) -> Mode { self.listing.mode }

    /// 🔢️ How many folders the index looked at to answer.
    pub fn visited(&self) -> usize { self.listing.visited }

    /// 🚧️ What could not be read and is therefore not known.
    pub fn unchecked(&self) -> Vec<String> { self.listing.unchecked() }

    /// 📄️ Visits files, folders with direct files, or both below `directory` in the component order of the walk, after the exclusive cursor `after`.
    pub fn visit_after(&self, directory: &str, after: &str, files: bool, folders: bool, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        check() && self.directory(&self.source.walk(files, folders, Path::new(after)), if directory == "." { "" } else { directory }, check, visit)
    }

    fn directory(&self, walk: &Walk<'_>, directory: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        let Some(folder) = self.listing.folders.get(directory) else { return true; };
        let below = |name: &str| if directory.is_empty() { name.to_owned() } else { format!("{directory}/{name}") };
        let mut children: Vec<(String, bool)> = folder.files.iter().filter(|file| !file.hidden && !file.link).map(|file| below(&file.name))
            .filter(|path| (walk.folders || Path::new(path) > walk.after) && walk.included_file(path)).map(|path| (path, false)).collect();
        let contains_file = !children.is_empty();
        if !walk.files { children.clear(); }
        children.extend(folder.folders.iter().map(|name| below(name))
            .filter(|path| Path::new(path) >= walk.after || walk.after.starts_with(path)).map(|path| (path, true)));
        if walk.folders && contains_file && !directory.is_empty() && Path::new(directory) > walk.after && !visit(directory, true) { return false; }
        children.sort_unstable();
        children.iter().all(|(path, is_folder)| check() && if *is_folder { self.directory(walk, path, check, visit) } else { visit(path, false) })
    }
}

#[cfg(test)]
#[path = "../../../🧪️tests/📇️indexed-listing/🦀️.rs"]
mod tests;
