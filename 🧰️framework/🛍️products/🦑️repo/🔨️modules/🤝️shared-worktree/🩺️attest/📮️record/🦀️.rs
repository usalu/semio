//! 📮️ The attestation and retirement records of an origin in the store: written through tmp + fsync + rename after the schema check, read back only when closed and of the origin that owns the directory. Twin of `writeAttestationV1`, `readAttestationV1`, `writeRetirementV1` and `readRetirementV1` of `../🟦️.ts`.
//! @see ../🧬️schema/🔣️.json

use semio_framework_replica_journal::{read::through_replacement, store::{list_origins, replace_origin_file, store_paths}, Error};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, sync::LazyLock};

pub(crate) const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("attest schema")["definitions"].clone());
static ATTESTATION: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Attestation"));
static RESTART: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("RestartDirective"));
static RETIREMENT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Retirement"));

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

/// ✍️ Replaces the retirement record of an origin (a machine retires or re-admits another origin, because that origin is silent).
pub fn write_retirement(store: &Path, retirement: &Value) -> Result<(), Error> {
    if let Err(error) = RETIREMENT.validate_json(&retirement.to_string()) { return Err(Error::Refused("fleet retirement", format!("{error:?}"))); }
    replace_origin_file(store, retirement["originId"].as_str().unwrap_or(""), "retired.json", &retirement.to_string())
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
