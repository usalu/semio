//! 🔑️ Bounded calculation of Semio content-addressed cache keys.

use semio_framework_hash::{hex_lower, Sha256};
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};
use std::io::{BufRead, Read, Write};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("action key schema"));

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Frame {
    Key {
        version: Value,
        task: String,
        execution: String,
        args: Vec<String>,
        outputs: String,
        files: Vec<(String, String)>,
        environment: Vec<(String, String)>,
        dependencies: Vec<(String, String)>,
    },
    Finish { version: Value },
}

fn hash_frame(frame: Frame, cancelled: &dyn Fn() -> bool) -> Result<Option<String>, i32> {
    let (version, task, execution, args, outputs, mut files, mut environment, mut dependencies) = match frame {
        Frame::Finish { version } => return if version.as_f64() == Some(1.0) { Ok(None) } else { Err(2) },
        Frame::Key { version, task, execution, args, outputs, files, environment, dependencies } =>
            (version, task, execution, args, outputs, files, environment, dependencies),
    };
    if version.as_f64() != Some(1.0) || serde_json::from_str::<&RawValue>(&execution).is_err() || serde_json::from_str::<&RawValue>(&outputs).is_err() { return Err(2); }
    let mut sha = Sha256::new();
    sha.update(br#"{"args":"#);
    sha.update(serde_json::to_string(&args).map_err(|_| 2)?.as_bytes());
    sha.update(br#","dependencies":"#);
    rows(&mut sha, &mut dependencies, cancelled)?;
    sha.update(br#","environment":"#);
    rows(&mut sha, &mut environment, cancelled)?;
    sha.update(br#","execution":"#);
    sha.update(execution.as_bytes());
    sha.update(br#","files":"#);
    rows(&mut sha, &mut files, cancelled)?;
    sha.update(br#","outputs":"#);
    sha.update(outputs.as_bytes());
    sha.update(br#","task":"#);
    sha.update(serde_json::to_string(&task).map_err(|_| 2)?.as_bytes());
    sha.update(br#","v":1}"#);
    Ok(Some(hex_lower(&sha.finalize())))
}

fn rows(sha: &mut Sha256, rows: &mut [(String, String)], cancelled: &dyn Fn() -> bool) -> Result<(), i32> {
    if cancelled() { return Err(130); }
    rows.sort_unstable_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()).then_with(|| a.1.encode_utf16().cmp(b.1.encode_utf16())));
    sha.update(b"[");
    let mut encoded = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if cancelled() { return Err(130); }
        if index != 0 { sha.update(b","); }
        encoded.clear();
        serde_json::to_writer(&mut encoded, row).map_err(|_| 2)?;
        sha.update(&encoded);
    }
    sha.update(b"]");
    Ok(())
}

pub(crate) fn configure(command: &mut std::process::Command) {
    command.env(SCHEMA["definitions"]["Port"]["const"]["environment"].as_str().expect("action key environment"), "1");
}

/// 📨️ Serves a finite sequence of already observed cache facts and never opens their paths.
pub(crate) fn try_run(argument: &std::ffi::OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    let port = &SCHEMA["definitions"]["Port"]["const"];
    if argument != port["argument"].as_str().expect("action key argument") { return None; }
    let mut input = std::io::stdin().lock();
    let mut output = std::io::stdout().lock();
    let maximum = port["maximumRequestBytes"].as_u64().expect("action key bound");
    let frames = port["maximumFrames"].as_u64().expect("action key frames");
    if writeln!(output, "{}", port["ready"].as_str().expect("action key handshake")).and_then(|_| output.flush()).is_err() { return Some(1); }
    let mut line = Vec::new();
    for index in 0..=frames {
        if cancelled() { return Some(130); }
        line.clear();
        let count = match input.by_ref().take(maximum + 1).read_until(b'\n', &mut line) { Ok(n) => n, Err(_) => return Some(2) };
        if count == 0 || count as u64 > maximum || line.last() != Some(&b'\n') { return Some(2); }
        let frame = match serde_json::from_slice(&line) { Ok(frame) => frame, Err(_) => return Some(2) };
        if index == frames && matches!(frame, Frame::Key { .. }) { return Some(2); }
        let key = match hash_frame(frame, cancelled) { Ok(Some(key)) => key, Ok(None) => return Some(0), Err(code) => return Some(code) };
        if cancelled() { return Some(130); }
        if writeln!(output, "{}", json!({"version":1,"key":key})).and_then(|_| output.flush()).is_err() { return Some(1); }
    }
    Some(2)
}

#[cfg(test)]
#[test]
fn cache_keys_equal_independent_shared_vectors_and_cancel() {
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut frame = row["parts"].clone();
        frame["version"] = json!(1);
        frame["kind"] = json!("key");
        frame["execution"] = row["executionCanonical"].clone();
        frame["outputs"] = row["outputsCanonical"].clone();
        let input = |value: &Value| serde_json::from_value(value.clone()).unwrap();
        assert_eq!(hash_frame(input(&frame), &|| false).unwrap().as_deref(), row["key"].as_str());
        assert_eq!(hash_frame(input(&frame), &|| true), Err(130));
        frame["execution"] = json!("{incomplete");
        assert_eq!(hash_frame(input(&frame), &|| false), Err(2));
    }
}
