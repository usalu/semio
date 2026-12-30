//! 🧐️ What a plan removes, moves or rewrites, the claim that stands in its way and the token that confirms exactly that list.

use crate::{Change, Plan};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// 📄️ One file a plan touches, with the content it has now.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Affected {
    pub path: String,
    pub action: &'static str,
    pub to: Option<String>,
    pub state: String,
}

/// 🌳️ The files a plan is judged against.
pub trait Tree {
    /// 🔖️ The content mark of a file or `directory`, nothing when the path is absent.
    fn state(&self, path: &str) -> Option<String>;
    /// 📂️ Every file below a directory, nothing for a file.
    fn below(&self, path: &str) -> Vec<(String, String)>;
}

/// 🗺️ A tree given as file paths with their contents.
impl Tree for BTreeMap<String, String> {
    fn state(&self, path: &str) -> Option<String> {
        match self.get(path) {
            Some(content) => Some(semio_framework_hash::sha256_hex(content.as_bytes())),
            None => (!self.below(path).is_empty()).then(|| "directory".to_owned()),
        }
    }

    fn below(&self, path: &str) -> Vec<(String, String)> {
        let prefix = format!("{path}/");
        self.iter().filter(|(file, _)| file.starts_with(&prefix)).map(|(file, content)| (file.clone(), semio_framework_hash::sha256_hex(content.as_bytes()))).collect()
    }
}

/// 💽️ The checkout on disk, ignored files included; links are never followed.
pub struct DiskTree<'a>(pub &'a Path);

const HASHED_BYTES: u64 = 1 << 20;

fn mark(path: &Path, entry: &std::fs::Metadata) -> String {
    if entry.is_symlink() {
        return format!("link:{}", std::fs::read_link(path).map(|target| target.display().to_string()).unwrap_or_default());
    }
    if entry.len() <= HASHED_BYTES {
        if let Ok(content) = std::fs::read(path) {
            return semio_framework_hash::sha256_hex(&content);
        }
    }
    let changed = entry.modified().ok().and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |age| age.as_nanos());
    format!("size:{}:{changed}", entry.len())
}

impl Tree for DiskTree<'_> {
    fn state(&self, path: &str) -> Option<String> {
        let absolute = self.0.join(path);
        let entry = std::fs::symlink_metadata(&absolute).ok()?;
        Some(if entry.is_dir() { "directory".to_owned() } else { mark(&absolute, &entry) })
    }

    fn below(&self, path: &str) -> Vec<(String, String)> {
        let mut files = Vec::new();
        let mut folders = vec![path.to_owned()];
        while let Some(folder) = folders.pop() {
            if !std::fs::symlink_metadata(self.0.join(&folder)).is_ok_and(|entry| entry.is_dir()) {
                continue;
            }
            let Ok(entries) = std::fs::read_dir(self.0.join(&folder)) else { continue };
            for entry in entries.flatten() {
                let relative = format!("{folder}/{}", entry.file_name().to_string_lossy());
                let Ok(kind) = entry.metadata() else { continue };
                if kind.is_dir() {
                    folders.push(relative);
                } else {
                    let state = mark(&self.0.join(&relative), &kind);
                    files.push((relative, state));
                }
            }
        }
        files.sort();
        files
    }
}

/// 📋️ Every file the plan touches, ordered by path.
pub fn affected(plan: &Plan, tree: &dyn Tree) -> Vec<Affected> {
    let mut list = BTreeSet::new();
    let mut add = |path: &str, action: &'static str, to: Option<String>, state: String| {
        list.insert(Affected { path: path.to_owned(), action, to, state });
    };
    for change in &plan.changes {
        match change {
            Change::Write { path, content } => match tree.state(path) {
                Some(state) if state != semio_framework_hash::sha256_hex(content.as_bytes()) => add(path, "rewrite", None, state),
                Some(_) => {}
                None => add(path, "create", None, String::new()),
            },
            Change::CreateDirectory { path } => {
                if tree.state(path).is_none() && tree.below(path).is_empty() {
                    add(path, "create", None, String::new());
                }
            }
            Change::Delete { path } => {
                let below = tree.below(path);
                if below.is_empty() {
                    add(path, "delete", None, tree.state(path).unwrap_or_default());
                }
                for (file, state) in below {
                    add(&file, "delete", None, state);
                }
            }
            Change::Move { from, to } => {
                let below = tree.below(from);
                if below.is_empty() {
                    add(from, "move", Some(to.clone()), tree.state(from).unwrap_or_default());
                }
                for (file, state) in below {
                    let target = format!("{to}{}", &file[from.len()..]);
                    add(&file, "move", Some(target), state);
                }
            }
        }
    }
    list.into_iter().collect()
}

/// 🔏️ The token that names exactly this list: the number of entries and a digest over them.
pub fn confirmation(list: &[Affected]) -> String {
    let lines: String = list.iter().map(|row| format!("{}\t{}\t{}\t{}\n", row.action, row.path, row.to.as_deref().unwrap_or_default(), row.state)).collect();
    format!("{}:{}", list.len(), &semio_framework_hash::sha256_hex(lines.as_bytes())[..16])
}

/// 🧾️ One line per affected file.
pub fn listing(list: &[Affected]) -> Vec<String> {
    list.iter().map(|row| match &row.to {
        Some(to) => format!("{} {} → {to}", row.action, row.path),
        None => format!("{} {}", row.action, row.path),
    }).collect()
}

/// ⚖️ Whether the list must be confirmed: a folder with content goes or moves, or a bulk rewrite reaches more than one file.
pub fn needs_confirmation(plan: &Plan, list: &[Affected], tree: &dyn Tree, bulk: bool) -> bool {
    let folder = plan.changes.iter().any(|change| match change {
        Change::Delete { path } => !tree.below(path).is_empty(),
        Change::Move { from, .. } => !tree.below(from).is_empty(),
        Change::Write { .. } | Change::CreateDirectory { .. } => false,
    });
    folder || bulk && list.iter().map(|row| row.path.as_str()).collect::<BTreeSet<_>>().len() > 1
}

/// 🛣️ The paths a claim is asked about: every touched file, every target and each extra path the operation reads.
pub fn claimed_paths(list: &[Affected], also: &[&str]) -> Vec<String> {
    let mut paths: BTreeSet<String> = also.iter().filter(|path| !path.is_empty()).map(|path| (*path).to_owned()).collect();
    for row in list {
        paths.insert(row.path.clone());
        paths.extend(row.to.clone());
    }
    paths.into_iter().collect()
}

/// 🚦️ The listing of an admitted plan, or why nothing may change.
pub fn review(plan: &Plan, tree: &dyn Tree, confirm: &str, bulk: bool, also: &[&str], held: &dyn Fn(&[String]) -> Result<Option<(String, String)>, String>) -> Result<Vec<String>, String> {
    let list = affected(plan, tree);
    let lines = listing(&list);
    if let Some((path, agent)) = held(&claimed_paths(&list, also))? {
        return Err(format!("Nothing was changed: {path} is claimed by {agent} / Es wurde nichts geändert: {path} ist von {agent} beansprucht\n{}", lines.join("\n")));
    }
    let token = confirmation(&list);
    if confirm != token && (!confirm.is_empty() || needs_confirmation(plan, &list, tree, bulk)) {
        return Err(format!(
            "Nothing was changed. These files are affected; repeat with --confirm {token} / Es wurde nichts geändert. Diese Dateien sind betroffen; mit --confirm {token} wiederholen\n{}",
            lines.join("\n")
        ));
    }
    Ok(lines)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
