//! 🧠️ Remembers the Cargo planning answer of one request: the compilation graph and the resolved metadata, served only while every physical input Cargo derived them from still answers the same.
//! @see ../🧬️schema/memo.json
//! @see ../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🧠️memo/🟦️.ts

use semio_framework_hash::sha256_hex;
use semio_framework_toml_syntax::Value as Toml;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/memo.json")).expect("memo schema"));

static VALIDATOR: LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator> = LazyLock::new(|| semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&SCHEMA.to_string()).expect("memo validator"));

fn valid(record: &Value) -> bool { VALIDATOR.is_valid_json(&record.to_string()) }

fn protocol() -> &'static Value { &SCHEMA["definitions"]["Protocol"]["const"] }

fn strings(value: &Value) -> Vec<&str> { value.as_array().map(|rows| rows.iter().filter_map(Value::as_str).collect()).unwrap_or_default() }

/// 🔑️ Everything Cargo reads for a plan that is not a file below a package.
pub struct Material<'a> { pub program: &'a str, pub prefix: &'a [String], pub args: &'a [String], pub cwd: &'a str, pub workspace_root: &'a str, pub configuration_digest: &'a str, pub compiler: &'a str, pub cargo: &'a str, pub environment: &'a BTreeMap<String, String> }

fn utf16_order(left: &str, right: &str) -> std::cmp::Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

/// 🔑️ Keys one planning request by its material; equal to the key of the TypeScript memo for the same material.
pub fn key(material: &Material<'_>) -> String {
    let rule = &protocol()["environment"];
    let (names, prefixes, excluded) = (strings(&rule["names"]), strings(&rule["prefixes"]), strings(&rule["excludedNames"]));
    let mut environment: Vec<(&String, &String)> = material.environment.iter().filter(|(name, _)| (names.contains(&name.as_str()) || prefixes.iter().any(|prefix| name.starts_with(prefix))) && !excluded.contains(&name.as_str())).collect();
    environment.sort_by(|left, right| utf16_order(left.0, right.0));
    let rows: Vec<Value> = environment.iter().map(|(name, value)| json!([name, value])).collect();
    sha256_hex(json!([1, material.program, material.prefix, material.args, material.cwd, material.workspace_root, material.configuration_digest, material.compiler, material.cargo, rows]).to_string().as_bytes())
}

/// 🧬️ The digest of the Cargo configuration files a command in `cwd` reads: the `.cargo/config(.toml)` of every ancestor and of `CARGO_HOME`.
pub fn configuration_digest(cwd: &Path) -> String {
    let mut homes: Vec<PathBuf> = cwd.ancestors().map(|directory| directory.join(".cargo")).collect();
    if let Some(home) = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo"))) { homes.push(home); }
    let rows: Vec<Value> = homes.iter().flat_map(|home| ["config", "config.toml"].map(|name| home.join(name))).filter_map(|path| std::fs::read(&path).ok().map(|bytes| json!([path.to_string_lossy(), sha256_hex(&bytes)]))).collect();
    sha256_hex(Value::Array(rows).to_string().as_bytes())
}

type Question = (&'static str, PathBuf);

fn text(path: PathBuf) -> Question { ("text", path) }

fn glob_member(manifest: &Path) -> Option<bool> {
    let document = semio_framework_toml_syntax::parse(&std::fs::read_to_string(manifest).ok()?, &|| false).ok()?;
    let glob = strings(&protocol()["memberGlob"]);
    let workspace = document.get("workspace");
    Some(["members", "default-members"].iter().any(|name| workspace.get(name).items().iter().any(|member: &Toml| member.text().is_none_or(|member| glob.iter().any(|mark| member.contains(mark))))))
}

/// 🗺️ Names every physical question Cargo answered the metadata from; `None` when the workspace manifest cannot be read or expands its members from a glob, because a new member then moves no recorded text.
pub fn questions(metadata: &Value) -> Option<Vec<(&'static str, PathBuf)>> {
    let workspace = PathBuf::from(metadata.get("workspace_root")?.as_str()?);
    let packages = metadata.get("packages")?.as_array()?;
    let (manifest, lock) = (protocol()["manifest"].as_str()?, protocol()["lock"].as_str()?);
    if glob_member(&workspace.join(manifest)).unwrap_or(true) { return None; }
    let discovery = &protocol()["discovery"];
    let mut rows: BTreeMap<(String, PathBuf), Question> = BTreeMap::new();
    let mut ask = |question: Question| { rows.insert((question.0.to_owned(), question.1.clone()), question); };
    ask(text(workspace.join(manifest)));
    ask(text(workspace.join(lock)));
    for package in packages.iter().filter(|package| package["source"].is_null()) {
        let Some(path) = package["manifest_path"].as_str().map(PathBuf::from) else { continue };
        let Some(root) = path.parent().map(Path::to_path_buf) else { continue };
        ask(text(path));
        for file in strings(&discovery["files"]) { ask(("presence", root.join(file))); }
        for directory in strings(&discovery["directories"]) {
            let folder = root.join(directory);
            ask(("list", folder.clone()));
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())) { ask(("presence", entry.path().join(discovery["nested"].as_str().unwrap_or("main.rs")))); }
        }
        if root != workspace {
            let member = root.starts_with(&workspace);
            for current in root.ancestors().skip(1) {
                if member && current == workspace { break; }
                ask(text(current.join(manifest)));
            }
        }
    }
    Some(rows.into_values().collect())
}

fn answer(kind: &str, path: &Path) -> Option<String> {
    let absent = |error: &std::io::Error| matches!(error.kind(), std::io::ErrorKind::NotFound) || error.raw_os_error() == Some(if cfg!(windows) { 267 } else { 20 });
    match kind {
        "presence" => match std::fs::symlink_metadata(path) { Ok(_) => Some("true".to_owned()), Err(error) if absent(&error) => Some("false".to_owned()), Err(_) => None },
        "text" => match std::fs::read(path) { Ok(bytes) => Some(sha256_hex(&bytes)), Err(error) if absent(&error) => Some("absent".to_owned()), Err(_) => None },
        _ => match std::fs::read_dir(path) { Ok(entries) => { let mut names: Vec<String> = entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect(); names.sort_by(|left, right| utf16_order(left, right)); Some(sha256_hex(serde_json::to_string(&names).ok()?.as_bytes())) } Err(error) if absent(&error) => Some("absent".to_owned()), Err(_) => None },
    }
}

fn young(path: &Path, horizon: std::time::SystemTime) -> bool {
    let mut current = Some(path);
    while let Some(place) = current {
        match std::fs::symlink_metadata(place) {
            Ok(facts) => return facts.modified().is_ok_and(|changed| changed >= horizon),
            Err(error) if matches!(error.kind(), std::io::ErrorKind::NotFound) => current = place.parent(),
            Err(_) => return true,
        }
    }
    true
}

fn answers(rows: &[(&'static str, PathBuf)], started: Option<std::time::SystemTime>) -> Option<Vec<Value>> {
    let horizon = started.map(|at| at - std::time::Duration::from_millis(protocol()["racyMilliseconds"].as_u64().unwrap_or(2000)));
    rows.iter().map(|(kind, path)| {
        if horizon.is_some_and(|limit| young(path, limit)) { return None; }
        Some(json!({"kind": kind, "path": path.to_string_lossy(), "answer": answer(kind, path)?}))
    }).collect()
}

fn file(directory: &Path, key: &str) -> PathBuf { directory.join(format!("{key}{}", protocol()["suffix"].as_str().unwrap_or(".plan.json"))) }

/// 🗂️ Recalls the remembered answer of a key `(graph, metadata)` while every recorded input answers the same.
pub fn recall(directory: &Path, key: &str) -> Option<(Value, Value)> {
    let record: Value = serde_json::from_slice(&std::fs::read(file(directory, key)).ok()?).ok()?;
    if !valid(&record) || record["key"] != key { return None; }
    let inputs = record["inputs"].as_array()?;
    let rows: Vec<(&'static str, PathBuf)> = inputs.iter().map(|row| Some((match row["kind"].as_str()? { "text" => "text", "presence" => "presence", _ => "list" }, PathBuf::from(row["path"].as_str()?)))).collect::<Option<_>>()?;
    let now = answers(&rows, None)?;
    if now.iter().zip(inputs).any(|(fresh, recorded)| fresh["answer"] != recorded["answer"]) { return None; }
    if let Ok(handle) = std::fs::File::options().write(true).open(file(directory, key)) { let _ = handle.set_modified(std::time::SystemTime::now()); }
    Some((record["graph"].clone(), record["metadata"].clone()))
}

/// 🗂️ Remembers the answer of a key; answers nothing and stores nothing when an input is younger than the racy window before `started`. Keeps the newest few records.
pub fn remember(directory: &Path, key: &str, graph: &Value, metadata: &Value, started: std::time::SystemTime) {
    let Some(rows) = questions(metadata) else { return };
    let Some(inputs) = answers(&rows, Some(started)) else { return };
    let record = json!({"version": 1, "key": key, "inputs": inputs, "metadata": metadata, "graph": graph});
    if !valid(&record) { return; }
    let Ok(bytes) = serde_json::to_vec(&record) else { return };
    if crate::publish(&file(directory, key), &bytes).is_err() { return; }
    let suffix = protocol()["suffix"].as_str().unwrap_or(".plan.json");
    let mut kept: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(directory).into_iter().flatten().flatten().filter(|entry| entry.file_name().to_string_lossy().ends_with(suffix)).filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path()))).collect();
    kept.sort_by(|left, right| right.0.cmp(&left.0));
    for (_, path) in kept.into_iter().skip(protocol()["maximumRecords"].as_u64().unwrap_or(4) as usize) { let _ = std::fs::remove_file(path); }
}
