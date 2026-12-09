//! 📊️ The promotion state of the sealed implementation as `repo capacity status` shows it: the sealed snapshot, the last promotion attempt with its typed reason and the live files that differ from the sealed tree, read from the pointers, the receipts and the verification record of the store and never from a walk of the tree.
//!
//! The manager files a receipt stamps are named by the receipt tree itself, so the drift request carries no extra stamped files.
//!
//! @see ./🟦️.ts the TypeScript twin and oracle, ./🧬️schema/🔣️.json the contract and the texts, ./🧪️tests/🔣️.json the shared vectors

use semio_framework_hash::sha256_hex;
use semio_framework_repo_dashboard_fleet::store::read_parallel;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, LazyLock};
use std::time::Duration;

#[path = "../🌳️drift/🦀️.rs"]
mod drift;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("sealed status schema"));
static SEALED: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("sealed policy"));

fn policy(key: &str) -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"][key] }
fn texts(language: &str) -> &'static Value { &SCHEMA["definitions"]["Texts"]["const"][language] }
fn count(value: &Value) -> bool { value.is_u64() }
fn hex(value: &Value) -> bool { value.as_str().is_some_and(|text| text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))) }
fn utf16(text: &str) -> Vec<u16> { text.encode_utf16().collect() }

fn parse(path: &Path) -> Option<Value> { serde_json::from_slice(&fs::read(path).ok()?).ok() }

fn closed(value: &Value, keys: &[&str]) -> bool {
    value.as_object().is_some_and(|object| object.len() == keys.len() && keys.iter().all(|key| object.contains_key(*key)))
}

fn pointer_admitted(value: &Value) -> bool {
    closed(value, &["version", "entry", "digest", "loader", "bytes", "files", "promotedAtMs", "previous"])
        && value["version"] == 1 && value["entry"].as_str().is_some_and(|text| !text.is_empty()) && hex(&value["digest"]) && hex(&value["loader"])
        && value["bytes"].as_u64().is_some_and(|bytes| bytes > 0) && value["files"].as_u64().is_some_and(|files| files > 0) && count(&value["promotedAtMs"])
        && value["previous"].as_array().is_some_and(|rows| rows.len() <= 8 && rows.iter().all(hex))
}

fn tree_admitted(tree: &Value) -> bool {
    closed(tree, &["files", "directories", "listings", "absent"]) && ["files", "directories", "listings", "absent"].iter().all(|key| tree[*key].is_array())
}

/// 📜️ The last whole line of a record file, read from its tail only (a record grows for ever).
fn last_record_line(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let length = size.min(policy("recordTailBytes").as_u64()?);
    file.seek(SeekFrom::Start(size - length)).ok()?;
    let mut bytes = vec![0; length as usize];
    file.read_exact(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut lines = text.split('\n').filter(|line| !line.trim().is_empty());
    if length < size { lines.next(); }
    lines.last().map(str::to_owned)
}

fn store(workspace: &Path) -> PathBuf {
    let mut path = workspace.to_path_buf();
    path.extend(SEALED["cacheDirectory"].as_str().unwrap_or_default().split('/'));
    path
}

fn drifted(workspace: &Path, tree: Value, cancelled: &dyn Fn() -> bool) -> Option<Vec<String>> {
    let input = serde_json::to_vec(&json!({"trees": [tree], "stampedFiles": []})).ok()?;
    let (send, receive) = mpsc::channel();
    let root = workspace.to_path_buf();
    let worker = std::thread::spawn(move || drift::collect(root, Cursor::new(input), send));
    let mut changed = None;
    loop {
        if cancelled() { return None; }
        match receive.recv_timeout(Duration::from_millis(20)) {
            Ok(message) => if message["type"] == "drift" {
                changed = Some(message["changed"].as_array().into_iter().flatten().filter_map(|path| path.as_str().map(str::to_owned)).collect());
            },
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    worker.join().ok()?.ok()?;
    Some(changed.unwrap_or_default())
}

/// 🔭️ Reads the facts of a workspace store: every pointer, the newest attempt of the verification record and the live paths that differ from the sealed trees.
fn facts(workspace: &Path, cancelled: &dyn Fn() -> bool) -> Option<Value> {
    let directory = store(workspace);
    let mut names: Vec<_> = fs::read_dir(&directory).into_iter().flatten().filter_map(Result::ok).filter_map(|row| row.file_name().into_string().ok()).collect();
    names.sort();
    let (mut pointers, mut changed, mut attempt) = (Vec::new(), Vec::new(), Value::Null);
    for name in names {
        if cancelled() { return None; }
        let Some(pointer) = parse(&directory.join(&name).join(policy("pointerFile").as_str()?)).filter(pointer_admitted) else { continue };
        let entry = directory.join(&sha256_hex(pointer["entry"].as_str()?.as_bytes())[..16]);
        let mut door = false;
        if let Some(record) = last_record_line(&entry.join(policy("verificationFile").as_str()?)).and_then(|line| serde_json::from_str::<Value>(&line).ok()) {
            door = true;
            let newer = attempt.is_null() || record["atMs"].as_u64() > attempt["atMs"].as_u64();
            if count(&record["atMs"]) && record["digest"].is_string() && matches!(record["verdict"].as_str(), Some("commit" | "rollback")) && record["reason"].is_string() && newer {
                attempt = json!({"atMs": record["atMs"], "verdict": record["verdict"], "reason": record["reason"], "digest": record["digest"]});
            }
        }
        pointers.push(json!({"entry": pointer["entry"], "digest": pointer["digest"], "files": pointer["files"], "promotedAtMs": pointer["promotedAtMs"], "door": door}));
        let digest = pointer["digest"].as_str()?;
        let receipt = parse(&entry.join(format!("{digest}.seal.json"))).filter(|row| row["digest"] == pointer["digest"] && row["entry"] == pointer["entry"]);
        if let Some(tree) = receipt.map(|row| row["tree"].clone()).filter(tree_admitted) { changed.extend(drifted(workspace, tree, cancelled)?); }
    }
    Some(json!({"pointers": pointers, "attempt": attempt, "changed": changed}))
}

/// 🧮️ Decides the view from the facts: the snapshot of the door (the newest pointer when no door record exists), the outcome of the last attempt and the sorted distinct differing paths. Pure.
pub(crate) fn view(facts: &Value) -> Value {
    let pointers: Vec<&Value> = facts["pointers"].as_array().into_iter().flatten().collect();
    let doors: Vec<&Value> = pointers.iter().copied().filter(|row| row["door"] == true).collect();
    let pool = if doors.is_empty() { pointers } else { doors };
    let newest = pool.iter().copied().min_by(|left, right| right["promotedAtMs"].as_u64().cmp(&left["promotedAtMs"].as_u64()).then_with(|| left["entry"].as_str().cmp(&right["entry"].as_str())));
    let paths: BTreeSet<Vec<u16>> = facts["changed"].as_array().into_iter().flatten().filter_map(Value::as_str).map(utf16).collect();
    let examples: Vec<String> = paths.iter().take(policy("exampleLimit").as_u64().unwrap_or(10) as usize).map(|path| String::from_utf16_lossy(path)).collect();
    let attempt = &facts["attempt"];
    json!({
        "sealed": newest.map_or(Value::Null, |row| json!({"digest": row["digest"], "files": row["files"], "promotedAtMs": row["promotedAtMs"]})),
        "attempt": if attempt.is_null() { Value::Null } else { json!({"atMs": attempt["atMs"], "outcome": if attempt["verdict"] == "commit" { "promoted" } else { "not-promoted" }, "reason": attempt["reason"], "digest": attempt["digest"]}) },
        "drift": {"count": paths.len(), "examples": examples},
    })
}

/// 📊️ The promotion state of a workspace right now, or null when it has no sealed store.
pub fn state(workspace: &Path, cancelled: &dyn Fn() -> bool) -> Option<Value> {
    if !store(workspace).is_dir() { return Some(Value::Null); }
    Some(view(&facts(workspace, cancelled)?))
}

/// 🧩️ Fills the `{name}` placeholders of a status text template from the values; unknown placeholders stay as written.
pub fn fill(template: &Value, values: &Value) -> String {
    let mut parts = template.as_str().unwrap_or_default().split('{');
    let mut output = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        if let Some((name, rest)) = part.split_once('}') {
            if let Some(value) = values.get(name) { output.push_str(&display(value)); output.push_str(rest); continue; }
        }
        output.push('{'); output.push_str(part);
    }
    output
}

fn display(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(number) if number.is_f64() => {
            let value = number.as_f64().unwrap_or_default();
            if value == 0. { "0".into() } else { value.to_string() }
        }
        _ => value.to_string(),
    }
}

fn age(language: &str, milliseconds: i64) -> String {
    let seconds = (milliseconds / 1000).max(0);
    let words = &texts(language)["age"];
    let (key, count) = if seconds < 60 { ("second", seconds) } else if seconds < 3600 { ("minute", seconds / 60) } else if seconds < 86400 { ("hour", seconds / 3600) } else { ("day", seconds / 86400) };
    fill(&words[key], &json!({"count": count}))
}

/// 🗣️ The status lines of a view in one language: the sealed snapshot, the last attempt with its reason, the number of differing live files and their example paths. Pure.
pub fn lines(view: &Value, language: &str, now: u64) -> Vec<String> {
    let text = texts(language);
    let since = |at: &Value| age(language, now as i64 - at.as_i64().unwrap_or_default());
    let mut lines = Vec::new();
    let sealed = &view["sealed"];
    lines.push(if sealed.is_null() { text["sealedNone"].as_str().unwrap_or_default().to_owned() } else {
        let digest: String = sealed["digest"].as_str().unwrap_or_default().chars().take(policy("digestCharacters").as_u64().unwrap_or(12) as usize).collect();
        fill(&text["sealed"], &json!({"digest": digest, "files": sealed["files"], "age": since(&sealed["promotedAtMs"])}))
    });
    let attempt = &view["attempt"];
    lines.push(if attempt.is_null() { text["attemptNone"].as_str().unwrap_or_default().to_owned() } else {
        let reason = attempt["reason"].as_str().unwrap_or_default();
        let label = text["reasons"][reason].as_str().unwrap_or(reason);
        fill(&text[if attempt["outcome"] == "promoted" { "attemptPromoted" } else { "attemptNotPromoted" }], &json!({"age": since(&attempt["atMs"]), "reason": reason, "label": label}))
    });
    let drift = &view["drift"];
    let (total, examples) = (drift["count"].as_u64().unwrap_or_default(), drift["examples"].as_array().cloned().unwrap_or_default());
    if total == 0 { lines.push(text["driftNone"].as_str().unwrap_or_default().to_owned()); } else {
        lines.push(fill(&text["drift"], &json!({"count": total})));
        lines.extend(examples.iter().map(|path| fill(&text["driftExample"], &json!({"path": path}))));
        if total > examples.len() as u64 { lines.push(fill(&text["driftMore"], &json!({"more": total - examples.len() as u64}))); }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    static VECTOR: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧪️tests/🔣️.json")).expect("sealed status vector"));

    /// 📊️ Contract: the Rust twin decides the view and the lines of every shared vector exactly as the stored answer of the TypeScript oracle and the independent Python model.
    #[test]
    fn every_shared_vector_decides_the_stored_view_and_lines() {
        for item in VECTOR["cases"].as_array().expect("cases") {
            let view = view(&item["facts"]);
            assert_eq!(view, item["expect"]["view"], "{}", item["name"]);
            let now = item["nowMs"].as_u64().expect("now");
            for language in ["en", "de"] {
                let expected: Vec<String> = item["expect"][language].as_array().expect("lines").iter().map(|line| line.as_str().expect("line").to_owned()).collect();
                assert_eq!(lines(&view, language, now), expected, "{} {language}", item["name"]);
            }
        }
    }

    /// 📊️ Contract: a workspace without a store has no promotion state and an empty store has the empty view.
    #[test]
    fn a_workspace_without_a_store_has_none_and_an_empty_store_is_empty() {
        let root = std::env::temp_dir().join(format!("semio-sealed-status-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("root");
        assert_eq!(state(&root, &|| false), Some(Value::Null));
        fs::create_dir_all(store(&root)).expect("store");
        assert_eq!(state(&root, &|| false), Some(json!({"sealed": null, "attempt": null, "drift": {"count": 0, "examples": []}})));
        let _ = fs::remove_dir_all(&root);
    }

    /// 🧩️ The shared capacity formatter preserves its language-neutral vectors.
    #[test]
    fn shared_format_vectors() {
        let vectors: Value = serde_json::from_str(include_str!("🧪️tests/format.json")).unwrap();
        for row in vectors["cases"].as_array().unwrap() {
            assert_eq!(fill(&row["template"], &row["values"]), row["expected"].as_str().unwrap());
        }
    }
}
