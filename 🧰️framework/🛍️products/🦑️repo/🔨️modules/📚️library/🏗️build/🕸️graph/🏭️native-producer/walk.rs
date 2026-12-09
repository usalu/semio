//! 🚶️ Parallel workspace walk that lists the roster candidates, the project configuration files and the source files; a directory whose stamp is settled and unchanged is answered from the previous listing.

use super::parallel;
use super::policy::POLICY;
use super::roster::Roster;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

/// 📁️ The files of a walk that later phases consume, workspace-relative with `/` separators.
#[derive(Default)]
pub struct Walked {
    pub roster: Vec<String>,
    pub sources: Vec<String>,
    pub files: usize,
    pub directories: usize,
    pub listed: usize,
    pub learned: DirectoryStamps,
}

/// 🗂️ What one directory held: its stamp, the roster files, the sources and the children the walk descends into.
#[derive(Clone, Default, PartialEq)]
struct Listing { mtime: u128, roster: Vec<String>, sources: Vec<String>, children: Vec<String>, files: usize }

/// 🗂️ The listings of the directories of one walk, keyed by workspace-relative path.
#[derive(Default)]
pub struct DirectoryStamps { rows: HashMap<String, Listing> }

fn modified(path: &Path) -> Option<u128> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_dir() { return None; }
    Some(meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos())
}

impl DirectoryStamps {
    /// 🔢️ How many directories the cache lists.
    pub fn len(&self) -> usize { self.rows.len() }

    /// 🔢️ Whether the cache lists no directory.
    pub fn is_empty(&self) -> bool { self.rows.is_empty() }

    /// 📥️ Loads the listings; a missing, foreign or other-policy file is an empty cache.
    pub fn load(path: &Path, rules: &Roster) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default(); };
        let Ok(document) = serde_json::from_str::<Value>(&text) else { return Self::default(); };
        if document["version"] != 1 || document["rules"] != rules.fingerprint() { return Self::default(); }
        let names = |value: &Value| value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();
        let rows = document["directories"].as_object().into_iter().flatten().filter_map(|(key, row)| {
            Some((key.clone(), Listing { mtime: row["m"].as_str()?.parse().ok()?, roster: names(&row["r"]), sources: names(&row["s"]), children: names(&row["c"]), files: row["f"].as_u64()? as usize }))
        }).collect();
        Self { rows }
    }

    /// 💾️ Writes the listings atomically.
    pub fn store(&self, path: &Path, rules: &Roster) -> std::io::Result<()> {
        let rows: serde_json::Map<String, Value> = self.rows.iter().map(|(key, row)| (key.clone(), json!({"m": row.mtime.to_string(), "r": row.roster, "s": row.sources, "c": row.children, "f": row.files}))).collect();
        super::seal::write_atomic(path, &serde_json::to_vec(&json!({"version": 1, "rules": rules.fingerprint(), "directories": rows}))?)
    }
}

fn join(directory: &str, name: &str) -> String { if directory.is_empty() { name.to_owned() } else { format!("{directory}/{name}") } }

fn list(root: &Path, directory: &str, rules: &Roster, mtime: u128) -> Listing {
    let mut listing = Listing { mtime, ..Listing::default() };
    let Ok(entries) = std::fs::read_dir(if directory.is_empty() { root.to_path_buf() } else { root.join(directory) }) else { return listing; };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue; };
        if kind.is_symlink() { continue; }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue; };
        if kind.is_dir() {
            if rules.descends(&name, &join(directory, &name), directory) { listing.children.push(name); }
        } else if kind.is_file() {
            listing.files += 1;
            if POLICY.source_extensions.iter().any(|extension| name.ends_with(extension.as_str())) { listing.sources.push(name.clone()); }
            if POLICY.roster_suffixes.iter().any(|suffix| name.ends_with(suffix.as_str())) { listing.roster.push(name); }
        }
    }
    listing
}

/// 🚶️ Walks the workspace in parallel; `None` once cancelled.
pub fn walk(root: &Path, rules: &Roster, previous: &DirectoryStamps, threads: usize, cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn(usize) + Sync)) -> Option<Walked> {
    let found = Mutex::new(Walked::default());
    let files = AtomicUsize::new(0);
    parallel::expand(vec![String::new()], threads, cancelled, &|directory: String, next: &mut Vec<String>| {
        let current = modified(&if directory.is_empty() { root.to_path_buf() } else { root.join(&directory) });
        let held = previous.rows.get(&directory).filter(|row| Some(row.mtime) == current && super::stamps::settled_nanos(row.mtime));
        let (listing, reread) = match held { Some(row) => (row.clone(), false), None => (list(root, &directory, rules, current.unwrap_or(0)), true) };
        next.extend(listing.children.iter().map(|name| join(&directory, name)));
        let count = listing.files;
        let seen = files.fetch_add(count, Ordering::Relaxed) + count;
        if seen / POLICY.progress_stride != (seen - count) / POLICY.progress_stride { progress(seen); }
        let mut state = found.lock().expect("walk result");
        state.roster.extend(listing.roster.iter().map(|name| join(&directory, name)));
        state.sources.extend(listing.sources.iter().map(|name| join(&directory, name)));
        state.files += count;
        state.directories += 1;
        state.listed += usize::from(reread);
        if current.is_some() { state.learned.rows.insert(directory, listing); }
    });
    if cancelled() { return None; }
    let mut state = found.into_inner().expect("walk result");
    state.roster.sort();
    state.sources.sort();
    Some(state)
}
