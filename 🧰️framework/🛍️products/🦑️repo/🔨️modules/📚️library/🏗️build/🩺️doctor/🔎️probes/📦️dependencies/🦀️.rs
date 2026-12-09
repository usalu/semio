//! 📦️ Samples dependency generations from a leased physical image.

use semio_framework_filesystem_workspace::{self as filesystem, Entry, EntryFacts, Workspace};
use semio_framework_hash::sha256_hex;
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use serde_json::{json, Value};
use std::{collections::BTreeSet, ffi::OsString, io::{self, Write}, path::Path, sync::{atomic::{AtomicBool, Ordering}, LazyLock}, time::UNIX_EPOCH};

const WIRE: &str = include_str!("🧬️schema/🔣️.json");
const POINTER: &str = include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧬️schema/🔣️.json");
const COLLECTION: &str = include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🧬️schema/🔣️.json");
const DOCTOR: &str = include_str!("../../🧬️schema/🔣️.json");
const MANAGERS: &str = include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🔣️policy.json");
const BUN: &str = include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🍞️bun/🔣️.json");
const NPM: &str = include_str!("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📦️npm/🔣️.json");
const MAXIMUM_SAFE_INTEGER: u128 = (1_u128 << 53) - 1;
static WIRE_VALUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(WIRE).expect("dependency observation schema"));
static POINTER_VALUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(POINTER).expect("dependency pointer schema"));
static COLLECTION_VALUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(COLLECTION).expect("dependency collection schema"));
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(WIRE).expect("dependency observation validator"));
static PUBLISHED: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator(&POINTER_VALUE, "$defs", "Pointer"));
static RESPONSE: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator(&serde_json::from_str(DOCTOR).expect("doctor facts schema"), "definitions", "DependenciesFacts"));

fn validator(document: &Value, scope: &str, name: &str) -> OwnedJsonSchemaValidator {
    let contract = json!({scope: document[scope], "$ref": format!("#/{scope}/{name}")});
    OwnedJsonSchemaValidator::compile(&contract.to_string()).expect("dependency facts validator")
}

fn protocol() -> &'static Value { &WIRE_VALUE["definitions"]["Protocol"]["const"] }
fn pointer() -> &'static Value { &POINTER_VALUE["$defs"]["Protocol"]["const"]["pointer"] }
fn collection() -> &'static Value { &COLLECTION_VALUE["$defs"]["Policy"]["const"] }
fn checked_count(value: &Value, key: &str) -> usize { value[key].as_u64().expect("authored dependency bound") as usize }
fn checkpoint(cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    if cancelled() { Err("Dependency observation cancelled".into()) } else { Ok(()) }
}

fn metadata(workspace: &Workspace, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<EntryFacts>, String> {
    workspace.entry_facts(path, cancelled).map_err(|error| error.to_string())
}

fn names(workspace: &Workspace, directory: &str, stamp: &Option<EntryFacts>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Entry>, String> {
    if stamp.is_none() { return Ok(Vec::new()); }
    if !stamp.as_ref().is_some_and(|entry| entry.directory) { return Err("Physical dependency observation directory required".into()); }
    let stop = AtomicBool::new(cancelled());
    workspace.list(directory, &stop, &mut |_| stop.store(cancelled(), Ordering::Release)).map_err(|error| error.to_string())
}

fn observation_scope(scope: &str) -> bool { scope == "." || filesystem::validate_relative(scope).is_ok() }

fn pointer_value(
    workspace: &Workspace, entry: &Entry, suffix: &str, cancelled: &dyn Fn() -> bool,
) -> Result<Value, String> {
    let mut bytes = Vec::new();
    workspace.observe_bytes(&entry.path, checked_count(pointer(), "maximumBytes") as u64, cancelled, &mut |chunk| bytes.extend_from_slice(chunk))
        .map_err(|error| error.to_string())?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    PUBLISHED.validate_document_observing(text, &ValidationControl::default(), cancelled)
        .map_err(|_| "Closed dependency-generation pointer required".to_owned())?;
    let mut row: Value = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let scope = row["scope"].as_str().ok_or("Dependency pointer scope required")?;
    let scope_key = sha256_hex(scope.as_bytes());
    if !observation_scope(scope)
        || entry.name.strip_suffix(suffix) != Some(&scope_key[..checked_count(pointer(), "scopeKeyUnits")])
    {
        return Err("Scoped dependency-generation pointer required".into());
    }
    let seal = row.as_object_mut().and_then(|object| object.remove("sha256")).ok_or("Dependency pointer seal required")?;
    let row = sorted(row);
    if seal != sha256_hex(row.to_string().as_bytes()) { return Err("Sealed dependency-generation pointer required".into()); }
    Ok(row)
}

fn sorted(value: Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(sorted).collect()),
        Value::Object(object) => {
            let sorted: std::collections::BTreeMap<_, _> = object.into_iter().map(|(key,value)| (key,sorted(value))).collect();
            Value::Object(sorted.into_iter().collect())
        }
        other => other,
    }
}

fn milliseconds(entry: &EntryFacts) -> Option<u64> {
    let duration = entry.modified?.duration_since(UNIX_EPOCH).ok()?;
    duration.as_millis().try_into().ok()
}

fn generation_key(value: &str) -> bool {
    value.len() == 20 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn ready(workspace: &Workspace, directory: &str, cancelled: &dyn Fn() -> bool) -> Result<bool, String> {
    let name = collection()["readyMarker"].as_str().expect("dependency generation marker");
    Ok(metadata(workspace, &format!("{directory}/{name}"), cancelled)?.is_some_and(|entry| !entry.directory))
}

fn input_names(selected: Option<&str>) -> Result<Vec<String>, String> {
    let policy: Value = serde_json::from_str(MANAGERS).expect("package manager selection");
    let manager = match selected.or_else(|| policy["selection"]["javascript"].as_str()) {
        Some("bun") => BUN,
        Some("npm") => NPM,
        _ => return Err("Registered JavaScript package manager required".into()),
    };
    let descriptor: Value = serde_json::from_str(manager).expect("package manager descriptor");
    let primary = descriptor["locks"].as_array().expect("package manager locks").iter()
        .find(|row| row["role"] == "primary").expect("primary package manager lock");
    let input = |key| descriptor[key].as_array().expect("package manager input names").iter();
    Ok(input("manifests").chain([&primary["name"]])
        .chain(descriptor["configurations"]["scope"].as_array().expect("package manager scope configuration"))
        .map(|name| name.as_str().expect("package manager input name").to_owned()).collect())
}

/// 🔭️ Observes the dependency generations of a leased physical image.
pub fn observe(request: &Value, cancelled: &dyn Fn() -> bool) -> Result<Value, String> {
    checkpoint(cancelled)?;
    let checkout = Path::new(request["checkout"].as_str().ok_or("Checkout required")?);
    let mount = Path::new(request["mount"].as_str().ok_or("Dependency mount required")?);
    if !checkout.is_absolute() || !mount.is_absolute() { return Err("Absolute dependency observation roots required".into()); }
    let root = Workspace::new(checkout).map_err(|error| error.to_string())?;
    let image = Workspace::new(mount).map_err(|error| error.to_string())?;
    let identity = image.root_identity().map_err(|error| error.to_string())?;
    let now = request["now"].as_u64().ok_or("Observation clock required")?;
    let pointers = pointer()["directory"].as_str().expect("dependency pointer path");
    let suffix = pointer()["suffix"].as_str().expect("dependency pointer suffix");
    let generations = collection()["generationDirectory"].as_str().expect("dependency generation path");
    let pointer_stamp = metadata(&image, pointers, cancelled)?;
    let generation_stamp = metadata(&image, generations, cancelled)?;
    let mut references = BTreeSet::new();
    let mut scopes = Vec::new();
    let mut total_bytes = 0u128;
    let pointer_entries: Vec<_> = names(&image, pointers, &pointer_stamp, cancelled)?.into_iter().filter(|entry| entry.name.ends_with(suffix)).collect();
    let inputs = if pointer_entries.is_empty() { Vec::new() } else { input_names(request["manager"].as_str())? };
    for entry in pointer_entries {
        checkpoint(cancelled)?;
        let row = pointer_value(&image, &entry, suffix, cancelled)?;
        let scope = row["scope"].as_str().ok_or("Dependency pointer scope required")?;
        let digest = row["generation"].as_str().ok_or("Dependency generation required")?;
        let directory = format!("{generations}/{}", &digest[..20]);
        references.insert(digest[..20].to_owned());
        for retired in row["retired"].as_array().ok_or("Dependency retirements required")? {
            let previous = retired["generation"].as_str().ok_or("Retired dependency generation required")?;
            references.insert(previous[..20].to_owned());
        }
        total_bytes += u128::from(row["bytes"].as_u64().ok_or("Dependency generation bytes required")?);
        let published = row["publishedAtMs"].as_u64().ok_or("Dependency publication clock required")?;
        let recent = published.saturating_add(checked_count(protocol(), "recentInputToleranceMilliseconds") as u64);
        let mut newer = None;
        for file in &inputs {
            let relative = if scope == "." { file.clone() } else { format!("{scope}/{file}") };
            if metadata(&root, &relative, cancelled)?.as_ref().filter(|entry| !entry.directory)
                .and_then(milliseconds).is_some_and(|changed| changed > recent)
            {
                newer = Some(relative);
                break;
            }
        }
        let state = match metadata(&image, &directory, cancelled)? {
            None => "missing",
            Some(entry) if entry.directory && ready(&image, &directory, cancelled)? => "ready",
            Some(_) => "unready",
        };
        scopes.push(json!({"scope": scope, "generation": digest, "directory": state, "inputsNewer": newer}));
    }
    let (mut orphans, mut unready, mut oldest) = (0u128, 0usize, None);
    for entry in names(&image, generations, &generation_stamp, cancelled)?
        .into_iter().filter(|entry| entry.directory && generation_key(&entry.name) && !references.contains(&entry.name))
    {
        checkpoint(cancelled)?;
        if ready(&image, &entry.path, cancelled)? { orphans += 1; }
        else if let Some(changed) = metadata(&image, &entry.path, cancelled)?.as_ref().and_then(milliseconds) {
            unready += 1;
            let age = now.saturating_sub(changed) / 1000;
            oldest = Some(oldest.map_or(age, |seconds: u64| seconds.max(age)));
        }
    }
    let estimate = orphans * if scopes.is_empty() { 0 } else { (total_bytes + scopes.len() as u128 / 2) / scopes.len() as u128 };
    if estimate > MAXIMUM_SAFE_INTEGER { return Err("Bounded dependency size estimate required".into()); }
    if image.root_identity().map_err(|error| error.to_string())? != identity
        || Workspace::new(mount).and_then(|current| current.root_identity()).map_err(|error| error.to_string())? != identity
        || metadata(&image, pointers, cancelled)? != pointer_stamp || metadata(&image, generations, cancelled)? != generation_stamp
    {
        return Err("Dependency image changed during observation".into());
    }
    checkpoint(cancelled)?;
    let state = if scopes.is_empty() { "absent" } else { "present" };
    Ok(json!({"pointers": state, "scopes": scopes, "orphans": orphans as u64,
        "orphanEstimatedBytes": estimate as u64, "unready": unready, "unreadyOldestSeconds": oldest}))
}

/// 📬️ Accepts one bounded request from the image-lease owner and transfers its closed facts.
pub fn try_run(args: &[OsString], cancelled: &dyn Fn() -> bool) -> Option<i32> {
    if args.first()?.to_str()? != protocol()["argument"].as_str().expect("dependency observation selector") { return None; }
    let result = (|| -> Result<(), String> {
        let maximum = checked_count(protocol(), "maximumRequestBytes");
        let frame = args.get(1).filter(|_| args.len() == 2).and_then(|frame| frame.to_str())
            .filter(|frame| frame.len() <= maximum).ok_or("Bounded dependency observation request required")?;
        REQUEST.validate_document_observing(frame, &ValidationControl::default(), cancelled).map_err(|error| error.to_string())?;
        let request = serde_json::from_str(frame).map_err(|error| error.to_string())?;
        let report = observe(&request, cancelled)?.to_string();
        if report.len() > checked_count(protocol(), "maximumResultBytes") { return Err("Bounded dependency observation result required".into()); }
        RESPONSE.validate_document_observing(&report, &ValidationControl::default(), cancelled).map_err(|error| error.to_string())?;
        checkpoint(cancelled)?;
        writeln!(io::stdout().lock(), "{report}").map_err(|error| error.to_string())
    })();
    Some(match result {
        Ok(()) => 0,
        Err(_) if cancelled() => 130,
        Err(error) => { eprintln!("{error}"); 2 }
    })
}
