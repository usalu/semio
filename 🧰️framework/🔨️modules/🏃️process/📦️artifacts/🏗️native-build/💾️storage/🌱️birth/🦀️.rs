//! 🌱️ The finite birth order of funded child storage as DATA, never issuing storage or cleanup ownership: the stage protocol every parent and child obligation must follow, the pure cleanup decisions for an unborn and an entered child, the funded charge (requested backing plus accepted metadata, never a caller total) and the naming of the reserved funded-child rows of a directory that was never born.
//! @see 🧬️schema/🔣️.json
//! @see 🧪️tests/🔣️.json

use semio_framework_native_storage_journal::State;
use serde::Deserialize;
use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("birth schema"));

fn protocol() -> &'static Value { &SCHEMA["definitions"]["Protocol"]["const"] }

/// 📋️ The birth order projection: the last accepted stage and how many were accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Birth { pub stage: Option<String>, pub accepted: usize }

/// 🌱️ No physical effect or ownership is implied by the empty projection.
pub fn birth() -> Birth { Birth { stage: None, accepted: 0 } }

/// 🔗️ Every obligation must follow its exact prior protocol stage.
pub fn next(value: &Birth, stage: &str) -> Result<Birth, String> {
    let maximum = protocol()["maximumStages"].as_u64().unwrap_or_default() as usize;
    let follows = protocol()["paths"].as_array().is_some_and(|paths| paths.iter().any(|path| {
        let path: Vec<&str> = path.as_array().map_or_else(Vec::new, |row| row.iter().filter_map(Value::as_str).collect());
        let prior = if value.accepted == 0 { value.stage.is_none() } else { path.get(value.accepted - 1).is_some_and(|row| Some(*row) == value.stage.as_deref()) };
        prior && path.get(value.accepted) == Some(&stage)
    }));
    if value.accepted >= maximum || !follows { return Err("Exact finite Native birth order required".to_owned()); }
    Ok(Birth { stage: Some(stage.to_owned()), accepted: value.accepted + 1 })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Unborn { version: u8, known: bool, entered: bool, ordinary_joined: bool, phase: Phase }

#[derive(Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Phase { Body, Cleanup }

/// 🍼️ Whether cleanup of an unborn child is owed; never establishes that the child was unborn or that cleanup is funded.
pub fn unborn_cleanup(value: &Value) -> Result<bool, String> {
    let row: Unborn = serde_json::from_value(value.clone()).map_err(|_| "Closed unborn funding cleanup evidence required".to_owned())?;
    if row.version != 1 { return Err("Closed unborn funding cleanup evidence required".to_owned()); }
    Ok(row.known && !row.entered && row.ordinary_joined && row.phase == Phase::Cleanup)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entered { version: u8, known: bool, entered: bool, ordinary_joined: bool, failed: bool, physical_retired: bool, phase: Phase, claim_retired: bool }

/// 🧩️ Whether cleanup of an entered, failed child is complete; private backend authentication must establish physical retirement separately.
pub fn entered_cleanup(value: &Value) -> Result<bool, String> {
    let row: Entered = serde_json::from_value(value.clone()).map_err(|_| "storage.closed-entered-funding-cleanup-evidence-required".to_owned())?;
    if row.version != 1 { return Err("storage.closed-entered-funding-cleanup-evidence-required".to_owned()); }
    Ok(row.known && row.entered && row.ordinary_joined && row.failed && row.physical_retired && row.claim_retired && row.phase == Phase::Cleanup)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Charge { version: u8, maximum_physical_bytes: u64, metadata_bytes: u64 }

/// 🧮️ The actual requested backing plus accepted metadata; caller totals are never consumed.
pub fn funded_child_charge(value: &Value) -> Result<u64, String> {
    let refuse = || "Closed finite funded child charge required".to_owned();
    let row: Charge = serde_json::from_value(value.clone()).map_err(|_| refuse())?;
    let (low, high) = (protocol_funded("minimumMetadataBytes"), protocol_funded("maximumMetadataBytes"));
    if row.version != 1 || row.maximum_physical_bytes < 1 || row.maximum_physical_bytes > 9_007_199_254_740_991 || row.metadata_bytes < low || row.metadata_bytes > high { return Err(refuse()); }
    let bytes = row.maximum_physical_bytes.checked_add(row.metadata_bytes).filter(|bytes| *bytes <= 9_007_199_254_740_991).ok_or("Funded child charge overflow")?;
    Ok(bytes)
}

fn protocol_funded(key: &str) -> u64 { SCHEMA["definitions"]["FundedFactoryProtocol"]["const"][key].as_u64().unwrap_or_default() }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Unreserved { version: u8, state: State, directory: String, child_present: bool }

/// 🧟️ Names the reserved funded-child rows of a directory that was never born: no physical child, so their reserver died before any physical effect; callers must hold the exclusive child resource lease.
pub fn unborn_reservations(value: &Value) -> Result<Vec<String>, String> {
    let refuse = || "Closed unborn reservation evidence required".to_owned();
    let row: Unreserved = serde_json::from_value(value.clone()).map_err(|_| refuse())?;
    if row.version != 1 || row.directory.is_empty() || row.directory.chars().count() > 256 { return Err(refuse()); }
    if row.child_present { return Ok(Vec::new()); }
    Ok(row.state.allocations.iter().filter(|allocation| allocation.phase == "reserved" && allocation.kind == "compiler-state" && allocation.funding.is_none() && allocation.child.as_ref().is_some_and(|child| child.directory == row.directory && child.allocation == allocation.id)).map(|allocation| allocation.id.clone()).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
