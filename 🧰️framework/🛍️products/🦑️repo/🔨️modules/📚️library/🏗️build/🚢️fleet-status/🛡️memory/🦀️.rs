//! 🛡️ Reads closed Warden mirrors from the admitted shared fleet store.
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_dashboard_fleet::{readiness::limit, store::read_parallel};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Map, Value};
use std::io;
use std::path::Path;
use std::sync::{atomic::AtomicBool, mpsc, LazyLock};
use std::time::Instant;

static MIRROR: LazyLock<Result<OwnedJsonSchemaValidator, String>> = LazyLock::new(|| {
    let source: Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json")).map_err(|error| error.to_string())?;
    let mut definitions = Map::new();
    follow_references(&json!({"$ref":"#/definitions/Mirror"}), &source, &mut definitions);
    let schema = json!({"$ref":"#/definitions/Mirror","definitions":definitions});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).map_err(|error| error.to_string())
});

fn follow_references(value: &Value, source: &Value, definitions: &mut Map<String, Value>) {
    match value {
        Value::Array(values) => values.iter().for_each(|value| follow_references(value, source, definitions)),
        Value::Object(fields) => {
            if let Some(name) = fields.get("$ref").and_then(Value::as_str).and_then(|path| path.strip_prefix("#/definitions/")) {
                if !definitions.contains_key(name) {
                    if let Some(target) = source["definitions"].get(name) {
                        definitions.insert(name.into(),target.clone());
                        follow_references(target,source,definitions);
                    }
                }
            }
            fields.values().for_each(|value| follow_references(value, source, definitions));
        }
        _ => {}
    }
}

fn select(source: &Value, fields: &[&str]) -> Map<String, Value> {
    fields.iter().map(|&field| (field.into(), source[field].clone())).collect()
}

fn project(origin: &str, now: u64, mirror: &Value) -> Value {
    let age = ((now as f64 - mirror["atMs"].as_f64().expect("validated Warden clock")) / 1000.0).floor() as u64;
    let absent = mirror["absent"] == true;
    let host = &mirror["host"];
    let mut memory = select(mirror, &["mode", "level", "hold", "guardMegabytes", "dangerMegabytes"]);
    memory.extend(select(host, &["availableMegabytes", "totalMegabytes", "swapUsedMegabytes",
        "swapOutMegabytesPerSecond", "compressedMegabytes", "pressure"]));
    let alarm = mirror["lastAlarms"].as_array().into_iter().flatten().max_by(|a,b| {
        a["atMs"].as_f64().partial_cmp(&b["atMs"].as_f64()).expect("validated Warden alarm clock")
    });
    let alarm = alarm.map(|alarm|select(alarm, &["atMs", "action", "kind", "pid", "owner", "megabytes", "text"]));
    memory.extend([
        ("origin".into(), json!(origin)), ("ageSeconds".into(), json!(age)), ("absent".into(), json!(absent)),
        ("subjects".into(), mirror["subjects"]["count"].clone()),
        ("subjectMegabytes".into(), mirror["subjects"]["megabytes"].clone()),
        ("suspended".into(), json!(mirror["suspended"].as_array().map(Vec::len))),
        ("counters".into(), if absent { Value::Null } else { json!(select(&mirror["counters"], &["suspended", "resumed", "cancelled"])) }),
        ("lastAlarm".into(), json!(alarm)),
        ("overhead".into(), if absent { Value::Null } else { json!(select(&mirror["overhead"], &["tickMillisecondsP95", "cpuBasisPoints", "residentMegabytes"])) }),
    ]);
    Value::Object(memory)
}

fn valid_origin(name: &str) -> bool {
    name.len() <= 64 && name.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn read(workspace: &Workspace, schema: &OwnedJsonSchemaValidator, origin: &str, now: u64, maximum: u64, deadline: Instant) -> Option<Value> {
    let mut bytes = Vec::new();
    let path = format!("v1/origins/{origin}/memory.json");
    if !workspace.observe_optional_bytes(&path, maximum, &|| Instant::now() >= deadline, &mut |part| bytes.extend_from_slice(part)).ok()? {
        return None;
    }
    let body = std::str::from_utf8(&bytes).ok()?;
    schema.validate_json(body).ok()?;
    Some(project(origin, now, &serde_json::from_slice(&bytes).ok()?))
}

/// 📡️ Streams the inventory and the visible Warden mirrors, leaving the local Warden to its active owner.
pub fn collect(store: &Path, now: u64, origin: Option<String>, local: Option<String>, maximum: u64, deadline: Instant, output: mpsc::Sender<Value>) -> io::Result<()> {
    let schema = MIRROR.as_ref().map_err(|error|io::Error::other(error.clone()))?;
    let workspace = Workspace::new(store).map_err(io::Error::other)?;
    let names = match workspace.list("v1/origins", &AtomicBool::new(false), &mut |_| {}) {
        Ok(entries) if entries.len() <= limit("maximumEntries") => entries,
        Err(_) if std::fs::symlink_metadata(store.join("v1/origins")).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) => Vec::new(),
        _ => return Err(io::Error::other("Incomplete physical fleet memory inventory")),
    };
    let mut names: Vec<_> = names.into_iter().filter(|row| row.directory && valid_origin(&row.name)
        && origin.as_ref().is_none_or(|selected| selected == &row.name)).map(|row|row.name).collect();
    if names.len() > limit("maximumOrigins") || Instant::now() >= deadline {
        return Err(io::Error::other("Incomplete physical fleet memory inventory"));
    }
    names.sort_unstable();
    if output.send(json!({"type":"origins","origins":names})).is_err() { return Ok(()); }
    names.retain(|name|local.as_ref() != Some(name));
    for frame in read_parallel(names,limit("parallelism"),move |origin| {
        read(&workspace,schema,origin,now,maximum,deadline).map(|memory| json!({"type":"memory","origin":origin,"memory":memory}))
    }).into_iter().flatten() {
        if output.send(frame).is_err() { return Ok(()); }
    }
    let _ = output.send(json!({"type":"complete","complete":Instant::now() < deadline}));
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
