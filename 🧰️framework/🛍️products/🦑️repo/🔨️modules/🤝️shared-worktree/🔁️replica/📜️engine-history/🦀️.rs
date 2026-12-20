//! 📜️ What the store and the reassert queue say of the history of a path: whether an event of any origin put exact bytes, which paths and hashes the journals carry, whether a put republishes old bytes blind, and the intents of the quarantine that wait for a publish pass.
//! @see ../⚙️engine/🧬️schema/🔣️.json

use semio_framework_replica_journal::event::{Event, Operation};
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, fs, path::Path};

/// 📣️ Takes the republish intents of `.cache/f/reassert-queue.jsonl` for the scanned `paths` (rows `{path,sha256,base}` queued by the quarantine for a replica that held a stale put back and still holds the correct bytes): rows of other paths go back into the queue at once, the rows of the scanned paths are the answer and return through `keep_reassertions` unless they were published.
pub fn take_reassertions(worktree: &Path, paths: &[String]) -> HashMap<String, (String, String)> {
    let directory = worktree.join(".cache").join("f");
    let (file, taking) = (directory.join("reassert-queue.jsonl"), directory.join(format!("reassert-queue.jsonl.{}.taking", std::process::id())));
    if fs::rename(&file, &taking).is_err() { return HashMap::new(); }
    let scanned: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let (mut rows, mut rest) = (HashMap::new(), String::new());
    for line in fs::read_to_string(&taking).unwrap_or_default().lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else { continue };
        let (Some(path), Some(sha), Some(base)) = (row["path"].as_str(), row["sha256"].as_str(), row["base"].as_str()) else { continue };
        if scanned.contains(path) { rows.insert(path.to_owned(), (sha.to_owned(), base.to_owned())); } else { rest.push_str(line); rest.push('\n'); }
    }
    append_reassertions(worktree, &rest);
    let _ = fs::remove_file(&taking);
    rows
}


/// 📣️ Puts the intents of the paths that were held back for a later pass (`retry`) into the queue again.
pub fn keep_reassertions(worktree: &Path, rows: &HashMap<String, (String, String)>, retry: &[String]) {
    let text: String = retry.iter().filter_map(|path| rows.get(path).map(|(sha, base)| format!("{}\n", serde_json::json!({"version": 1, "path": path, "sha256": sha, "base": base})))).collect();
    append_reassertions(worktree, &text);
}

fn append_reassertions(worktree: &Path, text: &str) {
    if text.is_empty() { return; }
    use std::io::Write;
    if let Ok(mut handle) = fs::OpenOptions::new().append(true).create(true).open(worktree.join(".cache").join("f").join("reassert-queue.jsonl")) { let _ = handle.write_all(text.as_bytes()); }
}

/// 🕳️ Whether a put of `sha256` on no base is a blind republish: the newest event any origin journalled for `path` is a put of other content and an older event of the path carried exactly these bytes. A writer without a register row cannot know what it replaces and a deliberate revert always names the head as its base, so such a put re-asserts old bytes over newer work (a replica that was behind or rebaselining and published its leftover tree). The history of the store is read once per publish turn, into `index`.
pub fn blind_republish(store: &Path, index: &mut Option<HashMap<String, Vec<(String, Option<String>)>>>, path: &str, sha256: &str) -> bool {
    let history = index.get_or_insert_with(|| {
        let mut found: HashMap<String, Vec<(String, Option<String>)>> = HashMap::new();
        let Ok(origins) = fs::read_dir(store.join("v1").join("origins")) else { return found };
        for segment in origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten()) {
            let Ok(text) = fs::read_to_string(segment.path()) else { continue };
            for line in text.lines().filter(|line| !line.contains("\"path\":\".git/") && !line.contains("\"path\":\".cache/")) {
                let Some(event) = serde_json::from_str::<Value>(line).ok().and_then(|value| Event::from_value(&value).ok()) else { continue };
                match event.operation { Operation::Put { sha256, .. } => found.entry(event.path).or_default().push((event.hlc, Some(sha256))), Operation::Delete => found.entry(event.path).or_default().push((event.hlc, None)), Operation::Link { .. } => {} }
            }
        }
        found
    });
    let Some(events) = history.get(path) else { return false };
    let Some((newest, Some(head))) = events.iter().max_by(|left, right| left.0.cmp(&right.0)) else { return false };
    head != sha256 && events.iter().any(|(hlc, held)| hlc < newest && held.as_deref() == Some(sha256))
}

/// 📜️ Whether an event of any origin in the store put exactly these bytes at `path`: a blob alone proves nothing, because a daemon killed between staging and publishing leaves its own unpublished bytes there.
pub fn history_holds(store: &Path, path: &str, sha256: &str) -> bool {
    let Ok(origins) = fs::read_dir(store.join("v1").join("origins")) else { return false };
    origins.flatten().any(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().any(|segment| fs::read_to_string(segment.path()).is_ok_and(|text| text.lines().filter(|line| line.contains(sha256)).filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).any(|event| event.path == path && matches!(&event.operation, Operation::Put { sha256: held, .. } if held == sha256)))))
}

/// 🗂️ Every path some event of any origin in the store put or linked: a restart keeps only the manifest rows that still wait to be applied, so a row the replica applied or published before is told from a phantom by the store, not by the manifest.
pub fn stored_put_paths(store: &Path) -> HashSet<String> {
    let Ok(origins) = fs::read_dir(store.join("v1").join("origins")) else { return HashSet::new() };
    origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().collect::<Vec<_>>()).filter_map(|segment| fs::read_to_string(segment.path()).ok()).flat_map(|text| text.lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).filter(|event| matches!(event.operation, Operation::Put { .. } | Operation::Link { .. })).map(|event| event.path).collect::<Vec<_>>()).collect()
}

/// 🧬️ The content hash of every put some event of any origin in the store carries: blobs without an event are the unpublished bytes of a daemon that died between staging and publishing, not content of others.
pub fn stored_shas(store: &Path) -> HashSet<String> {
    let Ok(origins) = fs::read_dir(store.join("v1").join("origins")) else { return HashSet::new() };
    origins.flatten().flat_map(|origin| fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten().collect::<Vec<_>>()).filter_map(|segment| fs::read_to_string(segment.path()).ok()).flat_map(|text| text.lines().filter_map(|line| Event::from_value(&serde_json::from_str(line).ok()?).ok()).filter_map(|event| match event.operation { Operation::Put { sha256, .. } => Some(sha256), _ => None }).collect::<Vec<_>>()).collect()
}
