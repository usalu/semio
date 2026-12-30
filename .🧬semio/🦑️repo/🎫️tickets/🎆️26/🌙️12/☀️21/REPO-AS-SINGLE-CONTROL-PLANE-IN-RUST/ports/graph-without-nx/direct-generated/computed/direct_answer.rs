//! 🔏️ Reads the sealer's answer for one script task: one small file and one stat per file it names.
//! @see ../🕸️graph/🎲️computed-imports/🔏️answers/🟦️.ts

use serde_json::Value;
use std::{path::Path, sync::LazyLock, time::UNIX_EPOCH};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🕸️graph/🎲️computed-imports/🧬️schema/🔣️.json")).expect("computed import contract")["$defs"]["Policy"]["const"].take());

/// ⚖️ What a sealed answer says about one script.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Verdict { Free, Generated, Unanswered, Stale }

/// 📍️ The answer file of one task.
pub(crate) fn path(task: &str) -> String {
    format!("{}/{}.json", POLICY["directory"].as_str().unwrap_or_default(), semio_framework_hash::sha256_hex(task.as_bytes()))
}

fn unchanged(root: &Path, row: &Value) -> bool {
    let (Some(name), Some(size), Some(at), Some(digest)) = (row[0].as_str(), row[1].as_u64(), row[2].as_str(), row[3].as_str()) else { return false };
    let file = root.join(name);
    let Ok(facts) = std::fs::metadata(&file) else { return false };
    if facts.len() != size { return false; }
    let modified = facts.modified().ok().and_then(|time| time.duration_since(UNIX_EPOCH).ok()).map(|time| time.as_nanos().to_string());
    modified.as_deref() == Some(at) || std::fs::read(&file).is_ok_and(|bytes| semio_framework_hash::sha256_hex(&bytes) == digest)
}

/// 🔎️ Judges the answer of `task` for exactly these words in this directory against the live files.
pub(crate) fn verdict(root: &Path, task: &str, argv: &[String], cwd: &str) -> Verdict {
    let file = root.join(path(task));
    let limit = POLICY["maximumBytes"].as_u64().unwrap_or_default();
    if !std::fs::metadata(&file).is_ok_and(|facts| facts.is_file() && facts.len() <= limit) { return Verdict::Unanswered; }
    let Some(answer) = std::fs::read(&file).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok()) else { return Verdict::Unanswered };
    let (Some(files), Some(absent), Some(free)) = (answer["files"].as_array(), answer["absent"].as_array(), answer["free"].as_bool()) else { return Verdict::Unanswered };
    let asked = answer["version"] == 1 && answer["task"] == task && answer["cwd"] == cwd
        && answer["argv"].as_array().is_some_and(|words| words.iter().map(Value::as_str).eq(argv.iter().map(|word| Some(word.as_str()))));
    if !asked || !files.iter().all(|row| unchanged(root, row)) || !absent.iter().all(|name| name.as_str().is_some_and(|name| !root.join(name).exists())) { return Verdict::Stale; }
    if free { Verdict::Free } else { Verdict::Generated }
}

#[cfg(test)]
#[path = "🧪️tests/direct-answer.rs"]
mod tests;
