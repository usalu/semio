//! 📇️ Authenticates pinned build graph records and bounds their decoded bytes.

use semio_framework_hash::{hex_lower, Sha256};
use semio_framework_pack_gzip::{gzip_decode_bounded, DecodeError};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, SchemaError, ValidationControl};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::sync::LazyLock;

/// 🧬️ The exact authored pinned publication schema.
pub const MANIFEST_SCHEMA: &str = include_str!("🧬️schema/🔣️manifest.json");
/// 📏️ The exact authored snapshot-record limits and format.
pub const RECORD_POLICY: &str = include_str!("../🔣️policy.json");
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> =
    LazyLock::new(|| OwnedJsonSchemaValidator::compile(MANIFEST_SCHEMA).expect("pinned graph record schema"));
static BOUNDS: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(RECORD_POLICY).expect("pinned graph record policy"));

pub mod catalogue;
mod graph;

#[path = "📥️inputs/🦀️.rs"]
pub mod inputs;

/// 🛑️ Separates stale or unsupported records from corrupted data and cancellation.
#[derive(Debug, Eq, PartialEq)]
pub enum ReadError {
    Manifest,
    Digest,
    Record,
    Limit,
    Cancelled,
}

/// 🧾️ Describes the graph header and exact project and edge membership in publication order.
#[derive(Deserialize)]
pub struct Manifest {
    pub graph: Map<String, Value>,
    pub projects: Vec<(String, String)>,
    pub dependencies: Vec<String>,
    #[serde(rename = "externalNodes")]
    pub external_nodes: Option<Vec<String>>,
}

/// 📏️ Returns the authored upper bound for a graph snapshot.
pub fn maximum_snapshot_bytes() -> u64 {
    BOUNDS["maximumSnapshotBytes"].as_u64().unwrap()
}

fn require_digest(source: &[u8], expected: &str, cancelled: &dyn Fn() -> bool) -> Result<(), ReadError> {
    let mut sha = Sha256::new();
    for chunk in source.chunks(65536) {
        if cancelled() { return Err(ReadError::Cancelled); }
        sha.update(chunk);
    }
    if cancelled() { return Err(ReadError::Cancelled); }
    if hex_lower(&sha.finalize()) == expected { Ok(()) } else { Err(ReadError::Digest) }
}

/// 🔐️ Decodes a closed manifest only after its complete bytes match the Original's digest.
pub fn read_manifest(source: &[u8], expected: &str, cancelled: &dyn Fn() -> bool) -> Result<Manifest, ReadError> {
    if source.len() as u64 > maximum_snapshot_bytes() { return Err(ReadError::Limit); }
    require_digest(source, expected, cancelled)?;
    let text = std::str::from_utf8(source).map_err(|_| ReadError::Manifest)?;
    let control = ValidationControl::new(source.len().saturating_mul(4).clamp(65536, 16777216));
    VALIDATOR.validate_document_observing(text, &control, cancelled).map_err(|error| match error {
        SchemaError::Cancelled => ReadError::Cancelled,
        SchemaError::LimitExceeded(_) => ReadError::Limit,
        _ => ReadError::Manifest,
    })?;
    if cancelled() { return Err(ReadError::Cancelled); }
    let manifest: Manifest = serde_json::from_str(text).map_err(|_| ReadError::Manifest)?;
    if cancelled() { return Err(ReadError::Cancelled); }
    Ok(manifest)
}

/// 🔎️ Releases decoded bytes only when the compressed record matches its manifest entry.
pub fn read_record(source: &[u8], expected: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, ReadError> {
    read_record_bounded(source, expected, usize::MAX, cancelled)
}

fn read_record_bounded(source:&[u8], expected:&str, limit:usize, cancelled:&dyn Fn()->bool) -> Result<Vec<u8>,ReadError> {
    if source.len() as u64 > maximum_snapshot_bytes() { return Err(ReadError::Limit); }
    require_digest(source, expected, cancelled)?;
    let maximum = (BOUNDS["records"]["maximumRecordBytes"].as_u64().unwrap() as usize).min(limit);
    gzip_decode_bounded(source, maximum, cancelled).map_err(|error| match error {
        DecodeError::Cancelled => ReadError::Cancelled,
        DecodeError::Limit => ReadError::Limit,
        DecodeError::Invalid(_) => ReadError::Record,
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
