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
static HEADS: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Heads"));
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

/// 📍️ The path of the record of the heads of an origin (`HeadsPolicy.fileName` of the tiers).
pub fn heads_path(store: &Path, origin: &str) -> PathBuf { store_paths(store).origins.join(origin).join("heads.json") }

/// ✍️ Replaces the heads record of the own origin (schema `Heads`, built by `semio_framework_replica_tiers::heads::record`); a value that is not closed is refused. It is a file of its own, never a field of the attestation.
pub fn write_heads(store: &Path, heads: &Value) -> Result<(), Error> {
    if let Err(error) = HEADS.validate_json(&heads.to_string()) { return Err(Error::Refused("fleet heads", format!("{error:?}"))); }
    replace_origin_file(store, heads["originId"].as_str().unwrap_or(""), "heads.json", &heads.to_string())
}

/// 👀️ Reads the heads record of one origin; `None` when there is none, it is torn, invalid or of another origin.
pub fn read_heads(store: &Path, origin: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(&read_text(&heads_path(store, origin))?).ok()?;
    (HEADS.validate_json(&value.to_string()).is_ok() && value["originId"] == origin).then_some(value)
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
pub fn write_retirement(store: &Path, retirement: &Value) -> Result<(), Error> { write_retirement_with(store, retirement, &|| writer_code().to_owned()) }

/// 🔌️ {@link write_retirement} with the port that answers the code digest of the audit row (the digest of the running binary by default): a test that does not exercise the digest passes a fixed one.
pub fn write_retirement_with(store: &Path, retirement: &Value, code: &dyn Fn() -> String) -> Result<(), Error> {
    if let Err(error) = RETIREMENT.validate_json(&retirement.to_string()) { return Err(Error::Refused("fleet retirement", format!("{error:?}"))); }
    if retirement["retired"] == false && retirement.get("probation").is_none() { return Err(Error::Refused("fleet retirement", "a lifted retirement needs a probation: no origin is re-admitted without every receiver watching its puts".to_owned())); }
    let origin = require_origin(retirement["originId"].as_str().unwrap_or(""))?;
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    let row = json!({"version": 1, "kind": retirement_audit_kind(retirement), "atMs": at, "code": code(), "record": retirement});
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

/// 🪪️ Whether a reader honours a retirement record (schema `RetirementAuthorityCase`, twin of `retirementHonoredV1`): not the breach of probation that a retired origin wrote about another origin.
pub fn retirement_honored(record: &Value, author_retired: bool) -> bool {
    !(record["retired"] == true && record["by"] != record["originId"] && record["reason"].as_str().is_some_and(|reason| reason.starts_with("probation:")) && author_retired)
}

/// 👀️ Reads the retirement record of one origin; `None` when there is none or it is invalid. A breach record of a retired author is replaced by the newest audited record of the origin (`retirement_honored`).
pub fn read_retirement(store: &Path, origin: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(&read_text(&retired_path(store, origin))?).ok()?;
    if !(RETIREMENT.validate_json(&value.to_string()).is_ok() && value["originId"] == origin) { return None; }
    let author = value["by"].as_str().unwrap_or("");
    let author_retired = value["retired"] == true && author != origin && read_text(&retired_path(store, author)).and_then(|text| serde_json::from_str::<Value>(&text).ok()).is_some_and(|found| found["originId"] == author && found["retired"] == true);
    if retirement_honored(&value, author_retired) { return Some(value); }
    let earlier = read_retirement_audit(store, origin).into_iter().rev().map(|row| row["record"].clone()).find(|record| record["hlc"] != value["hlc"] && record["by"] != value["by"]);
    Some(earlier.unwrap_or(value))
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
