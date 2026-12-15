//! 🔒️ The conflict log of a worktree (`.cache/f/conflicts/events.jsonl`): `conflict-detected` and `conflict-resolved` events, the held conflicts of an opted-in worktree and the queued resolutions. Twin of `🔁️replica/📣️conflicts/🔒️holds/🟦️.ts`.
//! @see ../../📣️conflicts/🔒️holds/🟦️.ts

use std::{collections::BTreeMap, fs, io::Write, path::{Path, PathBuf}};
use serde_json::{json, Value};

/// 🔒️ Whether this worktree opted in to hold conflicts (`.cache/f/conflicts/hold` exists); off by default.
pub fn holds_conflicts(worktree: &Path) -> bool { worktree.join(".cache").join("f").join("conflicts").join("hold").exists() }

fn log_of(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f").join("conflicts").join("events.jsonl") }

/// 🧾️ One `conflict-detected` or `conflict-resolved` event; same field names and order as the TS `ConflictEventV1`.
pub fn append_conflict_event(worktree: &Path, event: &str, path: &str, hlc: &str, sha256: &str, base: Option<&str>, local: Option<&str>, reason: &str, held: bool, lost: Option<&str>, choice: Option<&str>, at_ms: u64) -> std::io::Result<()> {
    let file = log_of(worktree);
    if let Some(parent) = file.parent() { fs::create_dir_all(parent)?; }
    let mut row = json!({"event": event, "path": path, "hlc": hlc, "sha256": sha256, "base": base, "local": local, "reason": reason, "held": held, "atMs": at_ms});
    if let Some(lost) = lost { row["lost"] = json!(lost); }
    if let Some(choice) = choice { row["choice"] = json!(choice); }
    let mut handle = fs::OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(handle, "{row}")
}

/// 📚️ The open conflicts by path: the newest `conflict-detected` that no later `conflict-resolved` of the same incoming hlc closed.
pub fn open_conflicts(worktree: &Path) -> BTreeMap<String, Value> {
    let mut open = BTreeMap::new();
    let Ok(text) = fs::read_to_string(log_of(worktree)) else { return open };
    for line in text.lines().filter(|line| !line.is_empty()) {
        let Ok(row) = serde_json::from_str::<Value>(line) else { continue };
        let path = row["path"].as_str().unwrap_or_default().to_owned();
        match row["event"].as_str() {
            Some("conflict-detected") => { open.insert(path, row); }
            Some("conflict-resolved") => { if open.get(&path).is_some_and(|held| held["hlc"] == row["hlc"]) { open.remove(&path); } }
            _ => {}
        }
    }
    open
}

/// 🔒️ Whether `path` has a held conflict: its local file is not published until resolved. Used by the publish scan (twin of `conflictedV1`).
pub fn conflicted(worktree: &Path, path: &str) -> bool { open_conflicts(worktree).get(path).is_some_and(|row| row["held"] == json!(true)) }


/// 📥️ Queues a resolution command (`conflicts --resolve <path> --keep-local|--take-theirs|--merge`) for the next follow turn; twin of `queueResolutionV1`.
pub fn queue_resolution(worktree: &Path, path: &str, choice: &str, now: u64) -> std::io::Result<()> {
    let dir = worktree.join(".cache").join("f").join("conflicts").join("resolve");
    fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{now}-{}.json", std::process::id()));
    let staged = file.with_extension("tmp");
    fs::write(&staged, json!({"version": 1, "path": path, "choice": choice}).to_string())?;
    fs::rename(staged, file)
}

/// 📥️ Takes and removes the queued resolutions, oldest first; twin of `takeResolutionsV1`.
pub fn take_resolutions(worktree: &Path) -> Vec<(String, String)> {
    let dir = worktree.join(".cache").join("f").join("conflicts").join("resolve");
    let Ok(listing) = fs::read_dir(&dir) else { return Vec::new() };
    let mut names: Vec<PathBuf> = listing.filter_map(|entry| entry.ok().map(|entry| entry.path())).filter(|path| path.extension().is_some_and(|extension| extension == "json")).collect();
    names.sort();
    let mut rows = Vec::new();
    for file in names {
        if let Ok(text) = fs::read_to_string(&file) {
            if let Ok(row) = serde_json::from_str::<Value>(&text) {
                if let (Some(path), Some(choice @ ("keep-local" | "take-theirs" | "merge"))) = (row["path"].as_str(), row["choice"].as_str()) { rows.push((path.to_owned(), choice.to_owned())); }
            }
        }
        let _ = fs::remove_file(file);
    }
    rows
}
