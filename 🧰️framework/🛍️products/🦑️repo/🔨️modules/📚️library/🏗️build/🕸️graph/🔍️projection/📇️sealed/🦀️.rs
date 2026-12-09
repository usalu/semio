//! 📇️ Projects the exact sealed catalogue supplied by the owning graph reader.

use semio_framework_hash::{hex_lower,Sha256};
use semio_framework_schema_validator::{parse_bounded_buffer,JsonBufferBounds,JsonValue,OwnedJsonSchemaValidator,SchemaError,ValidationControl};
use serde_json::Value;
use std::sync::LazyLock;

pub(super) fn validated_document(schema: &OwnedJsonSchemaValidator, source: &str, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, i32> {
    let control = ValidationControl::new(source.len().saturating_mul(4).clamp(65_536, 16_777_216));
    schema.validate_document_observing(source, &control, cancelled).map(|(document, _)| document).map_err(|error| match error {
        SchemaError::LimitExceeded(_) => 75,
        SchemaError::Cancelled => 130,
        _ => 2,
    })
}

/// 🧭️ Where a document comes from: `Sealed` rows the generation reader checked against the digest of the sealed manifest (validated when the generation was sealed), or `Unsealed` input that enters without a sealed digest and is schema-validated.
#[derive(Clone, Copy)]
pub(super) enum Origin { Sealed, Unsealed }

/// 🔎️ The one door to the document of a row: schema validation only for input that enters without a sealed digest.
pub(super) fn checked_document(schema: &OwnedJsonSchemaValidator, source: &str, origin: Origin, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, i32> {
    match origin { Origin::Sealed => authenticated_document(source, cancelled), Origin::Unsealed => validated_document(schema, source, cancelled) }
}

/// 🔏️ Parses a document the generation reader has already authenticated against the sealed manifest: its digest was checked and its schema was validated when the generation was sealed, so only the bounded parse remains (the schema validation of a whole closure costs seconds).
pub(super) fn authenticated_document(source: &str, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, i32> {
    parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len().max(1)), cancelled).map_err(|_| if cancelled() { 130 } else { 2 })
}

pub(super) fn verify(document: &str, digest: &str, identity: &str, generation: u64, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, i32> {
    let mut hash = Sha256::new();
    for block in document.as_bytes().chunks(65536) {
        if cancelled() { return Err(130); }
        hash.update(block);
    }
    if hex_lower(&hash.finalize()) != digest { return Err(2); }
    use semio_framework_repo_graph_generation_reader::{decode_manifest, HeadError};
    let manifest = decode_manifest(document.as_bytes(), cancelled).map_err(|error| match error {
        HeadError::Cancelled => 130,
        HeadError::Unsupported => 75,
        _ => 2,
    })?;
    if manifest["generation"].as_u64() != Some(generation) || manifest["identity"] != identity { return Err(2); }
    Ok(manifest)
}

pub(crate) fn project(source: &str, maximum_header: usize, cancelled: &dyn Fn() -> bool) -> Result<Value, i32> {
    static HEADER: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
        let wire: Value = serde_json::from_str(include_str!("../📡️worker/🔣️.json")).unwrap();
        OwnedJsonSchemaValidator::compile(&wire["definitions"]["SealedCatalogueHeader"].to_string()).expect("sealed catalogue header schema")
    });
    let (header, document) = source.split_once('\n').ok_or(2)?;
    if header.len() > maximum_header { return Err(2); }
    let request = validated_document(&HEADER, header, cancelled)?;
    let manifest = verify(document, request["sha256"].as_str().ok_or(2)?,
        request["identity"].as_str().ok_or(2)?, request["generation"].as_u64().ok_or(2)?, cancelled)?;
    semio_framework_repo_graph_generation_reader::catalogue::project(
        &manifest, request["subject"].as_str().ok_or(2)?, request["presentation"].as_str(), cancelled)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
