//! 🔬️ The state of the content compare of a receive-only restart: where it stands, its checkpoint below the boot directory of the worktree and which rows it looks at.
//! @see ../⚙️engine/🧬️schema/🔣️.json

use semio_framework_replica_engine_base::{absolute, Known, Settings};
use semio_framework_replica_journal::event::Operation;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};

/// 🔬️ Where the content compare of a receive-only restart stands (`Replica::compare_step`).
pub struct CompareState { pub marker: String, pub cursor: Option<String>, pub checked: u64, pub total: u64, pub queued: u64, pub rows: bool, pub done: bool, pub sweep: Option<Sweep>, pub proof_started: bool, pub proof_ms: u64, pub proved: bool }

/// 🧹️ The second phase of the content compare: the walk over the local tree for files the mesh head does not know (`Replica::compare_step`).
#[derive(Default)]
pub struct Sweep { pub walker: semio_framework_replica_boundary::scan::Walker, pub paths: Option<Vec<String>>, pub cursor: usize, pub lost: Option<String> }

/// 🔬️ The checkpoint of the content compare, below the boot directory of the worktree.
pub const COMPARE_FILE: &str = ".cache/f/boot/content-compare.json";

/// 🔬️ Whether a row is looked at by the compare: a put or a delete outside the stores of the tool.
pub fn eligible(path: &str, known: &Known) -> bool { matches!(known.entry.operation, Operation::Put { .. } | Operation::Delete) && !path.starts_with(".git/") && !path.starts_with(".cache/f/") }

/// 🔬️ Reads the checkpoint of the compare marked by `marker`, or starts a compare over the eligible rows of `files`.
pub fn load(settings: &Settings, files: &BTreeMap<String, Known>, current: &mut Option<CompareState>, marker: String) {
    if current.as_ref().is_some_and(|state| state.marker == marker) { return; }
    let saved = fs::read_to_string(absolute(&settings.worktree, COMPARE_FILE)).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).filter(|value| value["marker"] == marker.as_str());
    *current = Some(match saved {
        Some(value) => CompareState { marker, cursor: value["cursor"].as_str().map(str::to_owned), checked: value["checked"].as_u64().unwrap_or(0), total: value["total"].as_u64().unwrap_or(0), queued: value["queued"].as_u64().unwrap_or(0), rows: value["rows"].as_bool().or(value["done"].as_bool()).unwrap_or(false), done: value["done"].as_bool().unwrap_or(false), sweep: None, proof_started: false, proof_ms: 0, proved: false },
        None => CompareState { marker, cursor: None, checked: 0, total: files.iter().filter(|(path, known)| eligible(path, known)).count() as u64, queued: 0, rows: false, done: false, sweep: None, proof_started: false, proof_ms: 0, proved: false },
    });
}

/// 🔬️ Writes the checkpoint of the compare.
pub fn save(settings: &Settings, state: &CompareState) {
    let file = absolute(&settings.worktree, COMPARE_FILE);
    let temp = file.with_extension("json.tmp");
    let value = json!({"version": 1, "marker": state.marker, "cursor": state.cursor, "checked": state.checked, "total": state.total, "queued": state.queued, "rows": state.rows, "done": state.done});
    if file.parent().is_some_and(|parent| fs::create_dir_all(parent).is_ok()) && fs::write(&temp, value.to_string()).is_ok() { let _ = fs::rename(&temp, &file); }
}
