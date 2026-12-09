//! 🎟️ Admits the exact singleton owner quote of native storage without issuing storage custody, and selects the only matching durable owner allocation, retaining every ambiguous or changed charge.
//! @see 🔣️schema.json

use semio_framework_native_storage_journal::Allocation;
use serde::{Deserialize, Serialize};

/// 🎟️ The quote an owner presents: who, which kind, how many bytes, and optionally the allocation it expects to hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request { pub version: u8, pub owner: String, pub kind: String, pub bytes: u64, #[serde(default, skip_serializing_if = "Option::is_none")] pub expected_allocation: Option<String> }

/// 👓️ Reads a closed quote: version 1, a 1 to 256 character owner, a declared kind, 1 to 2^53-1 bytes.
pub fn read(value: &serde_json::Value) -> Result<Request, String> {
    let request: Request = serde_json::from_value(value.clone()).map_err(|_| "storage.closed-native-storage-owner-quote-required".to_owned())?;
    let kinds = ["compiler-workspace", "compiler-state", "persistent-state", "artifact-publication", "artifact-restore"];
    let owner = request.owner.chars().count();
    if request.version != 1 || !(1..=256).contains(&owner) || !kinds.contains(&request.kind.as_str()) || request.bytes < 1 || request.bytes > 9_007_199_254_740_991 || request.expected_allocation.as_ref().is_some_and(String::is_empty) { return Err("storage.closed-native-storage-owner-quote-required".to_owned()); }
    Ok(request)
}

/// 🧮️ Selects the one durable owner allocation, `None` when the owner holds nothing; ambiguity or any disagreement with the quote is refused.
pub fn allocation<'a>(allocations: &'a [Allocation], request: &Request) -> Result<Option<&'a Allocation>, String> {
    let mut rows = allocations.iter().filter(|row| row.owner == request.owner);
    let row = rows.next();
    if rows.next().is_some() { return Err("storage.original-native-owner-allocation-is-ambiguous".to_owned()); }
    let wrong_id = request.expected_allocation.as_ref().is_some_and(|expected| row.map(|row| &row.id) != Some(expected));
    if wrong_id || row.is_some_and(|row| row.kind != request.kind || row.bytes != request.bytes || row.phase == "retiring") { return Err("storage.original-native-owner-allocation-disagrees-with-quote".to_owned()); }
    Ok(row)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
