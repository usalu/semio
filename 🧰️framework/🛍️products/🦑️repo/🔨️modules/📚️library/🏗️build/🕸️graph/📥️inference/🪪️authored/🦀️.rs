//! 🪪️ Derives a finite set of authored script owner facts from observed original source.

use semio_framework_schema_validator::{JsonBufferBounds, OwnedJsonSchemaValidator, parse_bounded_buffer};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::Write;
use std::sync::LazyLock;
use std::time::Duration;

#[path = "imports.rs"]
mod imports;

const SCHEMA: &str = include_str!("🔣️.json");
static WIRE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("authored owner transport"));
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(SCHEMA).expect("authored owner request"));

#[derive(Deserialize)]
struct Request {
    owner: String,
    root: String,
    targets: Vec<String>,
    declaration: String,
    package: Option<String>,
    script: String,
}

#[derive(Serialize)]
struct Response {
    version: u8,
    facts: Facts,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Facts {
    declaration: String,
    targets: Vec<String>,
    packages: BTreeSet<String>,
    imports: Vec<String>,
    runtime_imports: Vec<String>,
}

fn policy() -> &'static Value { &WIRE["definitions"]["Protocol"]["const"] }

pub(super) fn configure(command: &mut std::process::Command) {
    command.env(policy()["environment"].as_str().unwrap(), "1");
}

pub(super) fn try_run(argument: &OsStr, cancelled: &dyn Fn() -> bool) -> Option<i32> {
    let policy = policy();
    if argument != policy["argument"].as_str().unwrap() { return None; }
    let limit = policy["maximumBytes"].as_u64().unwrap();
    let unavailable = policy["unavailable"].as_i64().unwrap() as i32;
    let duration = Duration::from_millis(policy["maximumMilliseconds"].as_u64().unwrap());
    let code = (|| {
        let bytes = semio_framework_process_stdio::read_stdin_prefix(limit + 1, duration, cancelled).ok()?;
        if bytes.len() as u64 > limit { return None; }
        let source = std::str::from_utf8(&bytes).ok()?;
        VALIDATOR.validate_document_observing(source, &Default::default(), cancelled).ok()?;
        let request = serde_json::from_str(source).ok()?;
        let answer = infer(request, cancelled)?;
        let mut bytes = serde_json::to_vec(&answer).ok()?;
        if bytes.len() as u64 >= limit { return None; }
        bytes.push(b'\n');
        Some(semio_framework_process_stdio::WorkerOutput::stdout(cancelled)
            .and_then(|mut output| output.write_all(&bytes)).map_or(1, |_| 0))
    })();
    Some(if cancelled() { 130 } else { code.unwrap_or(unavailable) })
}

fn infer(request: Request, cancelled: &dyn Fn() -> bool) -> Option<Response> {
    let root = request.root.as_str();
    if root.contains([':', '\\']) || root.split('/').any(|part| matches!(part, "" | "." | "..")) { return None; }
    let declaration = parse_bounded_buffer(&request.declaration, JsonBufferBounds::for_bytes(request.declaration.len()), cancelled).ok()?;
    if declaration["name"].as_str()? != request.owner || declaration["metadata"]["nativeRoot"].as_str().is_some() { return None; }
    for name in &request.targets {
        if cancelled() { return None; }
        let target = &declaration["targets"][name.as_str()];
        let options = &target["options"];
        let tail = options["command"].as_str()?.strip_prefix("repo ./📜️script.ts")?;
        if target["executor"].as_str()? != "repo:script" || target["defaultConfiguration"].as_str().is_some()
            || target["configurations"].as_object().is_some_and(|rows| !rows.is_empty())
            || options["cwd"].as_str().is_some_and(|directory| directory != root)
            || !(tail.is_empty() || tail.starts_with(' ') && tail.bytes().all(|byte| byte.is_ascii_alphanumeric() || b" _-./=:,".contains(&byte)))
        { return None; }
    }
    let mut packages = BTreeSet::new();
    if let Some(text) = &request.package {
        let document = parse_bounded_buffer(text, JsonBufferBounds::for_bytes(text.len()), cancelled).ok()?;
        for field in ["dependencies", "peerDependencies", "optionalDependencies"] {
            let Some(entries) = document.as_object()?.get(field) else { continue; };
            for (name, value) in entries.as_object()? {
                if cancelled() || name.is_empty() || name.len() > 256 || value.as_str().is_none() { return None; }
                packages.insert(name.to_owned());
            }
        }
    }
    let (all, runtime) = imports::authored_script_imports(&request.script, cancelled)?;
    if packages.len() > 128 || all.len() > 128 { return None; }
    Some(Response { version: 1, facts: Facts {
        declaration: request.declaration,
        targets: request.targets,
        packages,
        imports: all.into_iter().map(str::to_owned).collect(),
        runtime_imports: runtime.into_iter().map(str::to_owned).collect(),
    }})
}

#[cfg(test)]
#[test]
fn authored_fact_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut request = fixture["base"].as_object().unwrap().clone();
        request.extend(row["request"].as_object().unwrap().clone());
        let checked = serde_json::to_string(&request).unwrap();
        VALIDATOR.validate_document_observing(&checked, &Default::default(), &|| false).unwrap();
        let request: Request = serde_json::from_str(&checked).unwrap();
        let value = infer(request, &|| row["cancelled"].as_bool().unwrap_or(false));
        if row["facts"].is_null() { assert!(value.is_none(), "{}",row["id"]); }
        else {
            let actual: Value = serde_json::from_slice(&serde_json::to_vec(&value.unwrap()).unwrap()).unwrap();
            assert_eq!(actual["facts"], row["facts"], "{}",row["id"]);
        }
    }
}
