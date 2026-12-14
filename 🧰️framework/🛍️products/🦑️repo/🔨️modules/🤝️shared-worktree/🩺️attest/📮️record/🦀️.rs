//! 📮️ The attestation and retirement records of an origin in the store: written through tmp + fsync + rename after the schema check, read back only when closed and of the origin that owns the directory. Twin of `writeAttestationV1`, `readAttestationV1`, `writeRetirementV1` and `readRetirementV1` of `../🟦️.ts`.
//! @see ../🧬️schema/🔣️.json

use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_replica_journal::{hlc::require_origin, read::through_replacement, store::{ensure_directory, list_origins, replace_origin_file, store_paths}, Error};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::{Read, Write}, path::{Path, PathBuf}, sync::{LazyLock, OnceLock}};

pub(crate) const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("attest schema")["definitions"].clone());
static ATTESTATION: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Attestation"));
static ACTIVITY: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Activity"));
static RESTART: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("RestartDirective"));
static RETIREMENT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Retirement"));
static AUDIT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("RetirementAudit"));

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut schema: Value = serde_json::from_str(SCHEMA).expect("attest schema");
    schema["$ref"] = json!(format!("#/definitions/{definition}"));
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("attest definition")
}

/// 🙈️ The latency report of an origin that measures nothing.
pub fn silent_latency() -> Value { DEFINITIONS["UnobservedLatency"]["const"].clone() }

/// 📍️ The path of the attestation of an origin.
pub fn attest_path(store: &Path, origin: &str) -> PathBuf { store_paths(store).origins.join(origin).join("attest.json") }

/// 📍️ The path of the retirement record of an origin.
pub fn retired_path(store: &Path, origin: &str) -> PathBuf { store_paths(store).origins.join(origin).join("retired.json") }

/// 📍️ The path of the activity record of an origin.
pub fn activity_path(store: &Path, origin: &str) -> PathBuf { store_paths(store).origins.join(origin).join("activity.json") }

/// ✍️ Replaces the activity record of the own origin (schema `Activity`); a value that is not closed is refused. It is a file of its own, never a field of the attestation.
pub fn write_activity(store: &Path, activity: &Value) -> Result<(), Error> {
    if let Err(error) = ACTIVITY.validate_json(&activity.to_string()) { return Err(Error::Refused("fleet activity", format!("{error:?}"))); }
    replace_origin_file(store, activity["originId"].as_str().unwrap_or(""), "activity.json", &activity.to_string())
}

/// 👀️ Reads the activity record of one origin; `None` when there is none, it is torn or invalid.
pub fn read_activity(store: &Path, origin: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(&read_text(&activity_path(store, origin))?).ok()?;
    (ACTIVITY.validate_json(&value.to_string()).is_ok() && value["originId"] == origin).then_some(value)
}

/// 🛡️ Whether a value is a closed attestation.
pub fn valid_attestation(value: &Value) -> bool { ATTESTATION.validate_json(&value.to_string()).is_ok() }

/// ✍️ Replaces the attestation of the own origin; a value that is not closed is refused.
pub fn write_attestation(store: &Path, attestation: &Value) -> Result<(), Error> {
    if let Err(error) = ATTESTATION.validate_json(&attestation.to_string()) { return Err(Error::Refused("fleet attestation", format!("{error:?}"))); }
    replace_origin_file(store, attestation["originId"].as_str().unwrap_or(""), "attest.json", &attestation.to_string())
}

fn read_text(file: &Path) -> Option<String> { through_replacement(|| fs::read_to_string(file)).ok().flatten() }

/// 👀️ Reads the attestation of one origin; `None` when there is none, it is torn or invalid. An attestation of code that predates the guards reads as present with unknown guards and is marked `legacy`.
pub fn read_attestation(store: &Path, origin: &str) -> Option<Value> {
    let mut value: Value = serde_json::from_str(&read_text(&attest_path(store, origin))?).ok()?;
    let legacy = value["version"] == 1 && value.is_object() && value.get("guards").is_none();
    if legacy { value["guards"] = Value::Null; if value.get("latency").is_none() { value["latency"] = silent_latency(); } }
    if !valid_attestation(&value) || value["originId"] != origin { return None; }
    if legacy { value["legacy"] = json!(true); }
    Some(value)
}

/// 📚️ Reads the attestations of all origins of a store.
pub fn read_attestations(store: &Path) -> BTreeMap<String, Value> { list_origins(store).unwrap_or_default().into_iter().filter_map(|origin| read_attestation(store, &origin).map(|found| (origin, found))).collect() }

/// 📍️ The path of the audit log of the retirement records of an origin.
pub fn retired_audit_path(store: &Path, origin: &str) -> PathBuf { store_paths(store).origins.join(origin).join("retired.audit.jsonl") }

/// 🏷️ What a retirement record does: `retire` (in force), `arm` (in force with `autoLift`), `lift` (undone) or `probation` (undone with a probation); twin of `retirementAuditKindV1`.
pub fn retirement_audit_kind(retirement: &Value) -> &'static str {
    if retirement["retired"] == true { if retirement["autoLift"] == true { "arm" } else { "retire" } } else if retirement.get("probation").is_some() { "probation" } else { "lift" }
}

fn writer_code() -> &'static str {
    static CODE: OnceLock<String> = OnceLock::new();
    CODE.get_or_init(|| {
        let mut hash = Sha256::new();
        if let Ok(mut file) = std::env::current_exe().and_then(fs::File::open) { let mut buffer = vec![0u8; 1 << 20]; while let Ok(count) = file.read(&mut buffer) { if count == 0 { break; } hash.update(&buffer[..count]); } }
        hex_lower(&hash.finalize())
    })
}

/// ✍️ Appends one audit row (who, when, why, digest of the code of the writing binary), then replaces the retirement record of an origin (a machine retires or re-admits another origin, because that origin is silent): no record is ever in force without its row.
pub fn write_retirement(store: &Path, retirement: &Value) -> Result<(), Error> {
    if let Err(error) = RETIREMENT.validate_json(&retirement.to_string()) { return Err(Error::Refused("fleet retirement", format!("{error:?}"))); }
    let origin = require_origin(retirement["originId"].as_str().unwrap_or(""))?;
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    let row = json!({"version": 1, "kind": retirement_audit_kind(retirement), "atMs": at, "code": writer_code(), "record": retirement});
    if let Err(error) = AUDIT.validate_json(&row.to_string()) { return Err(Error::Refused("fleet retirement audit", format!("{error:?}"))); }
    let directory = store_paths(store).origins.join(origin);
    ensure_directory(store, &directory)?;
    let mut log = fs::OpenOptions::new().create(true).append(true).open(directory.join("retired.audit.jsonl"))?;
    log.write_all(format!("{row}\n").as_bytes())?;
    log.sync_all()?;
    replace_origin_file(store, origin, "retired.json", &retirement.to_string())
}

/// 📜️ Reads the audit log of an origin, oldest first; a torn or foreign row is skipped.
pub fn read_retirement_audit(store: &Path, origin: &str) -> Vec<Value> {
    let text = read_text(&retired_audit_path(store, origin)).unwrap_or_default();
    text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).filter(|row| AUDIT.validate_json(&row.to_string()).is_ok() && row["record"]["originId"] == origin).collect()
}

/// 👀️ Reads the retirement record of one origin; `None` when there is none or it is invalid.
pub fn read_retirement(store: &Path, origin: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(&read_text(&retired_path(store, origin))?).ok()?;
    (RETIREMENT.validate_json(&value.to_string()).is_ok() && value["originId"] == origin).then_some(value)
}

/// ✍️ Replaces the restart directive of an origin (schema `RestartDirective`).
pub fn write_restart(store: &Path, directive: &Value) -> Result<(), Error> {
    if let Err(error) = RESTART.validate_json(&directive.to_string()) { return Err(Error::Refused("restart directive", format!("{error:?}"))); }
    replace_origin_file(store, directive["originId"].as_str().unwrap_or(""), "restart.json", &directive.to_string())
}

/// 👀️ Reads the restart directive of one origin with one file read; `None` when there is none or it is invalid.
pub fn read_restart(store: &Path, origin: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(&read_text(&store_paths(store).origins.join(origin).join("restart.json"))?).ok()?;
    (RESTART.validate_json(&value.to_string()).is_ok() && value["originId"] == origin).then_some(value)
}

/// 📚️ Reads the retirement records of all origins of a store, undone ones included.
pub fn read_retirements(store: &Path) -> BTreeMap<String, Value> { list_origins(store).unwrap_or_default().into_iter().filter_map(|origin| read_retirement(store, &origin).map(|found| (origin, found))).collect() }
