//! 📇️ Projects the exact sealed catalogue supplied by the owning graph reader.

use semio_framework_hash::{hex_lower,Sha256};
use semio_framework_schema_validator::{JsonValue,OwnedJsonSchemaValidator,SchemaError,ValidationControl};
use serde_json::{Value,json};
use std::sync::LazyLock;

static SCHEMA:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||{
    let mut schema:Value=serde_json::from_str(include_str!("../../🕰️generations/🧬️schema/🔣️.json")).unwrap();
    schema["$ref"]="#/definitions/Manifest".into();
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("sealed catalogue manifest schema")
});

pub(super) fn validated_document(schema: &OwnedJsonSchemaValidator, source: &str, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, i32> {
    let control = ValidationControl::new(source.len().saturating_mul(4).clamp(65_536, 16_777_216));
    schema.validate_document_observing(source, &control, cancelled).map(|(document, _)| document).map_err(|error| match error {
        SchemaError::LimitExceeded(_) => 75,
        SchemaError::Cancelled => 130,
        _ => 2,
    })
}

pub(super) fn verify(document: &str, digest: &str, identity: &str, generation: u64, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, i32> {
    let mut hash = Sha256::new();
    for block in document.as_bytes().chunks(65536) {
        if cancelled() { return Err(130); }
        hash.update(block);
    }
    if hex_lower(&hash.finalize()) != digest { return Err(2); }
    let manifest = validated_document(&SCHEMA, document, cancelled)?;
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
    let notices=manifest.get("catalogueUnavailable").ok_or(75)?;
    let projects=manifest["owners"].as_object().ok_or(2)?.iter().filter(|(_,row)|row["kind"]=="project");
    let names=if request["subject"]=="projects"{
        super::catalogue_names(projects.map(|(name,_)|name),cancelled)
    }else{
        super::catalogue_names(projects.flat_map(|(_,row)|row["targets"].as_array().into_iter().flatten().filter_map(JsonValue::as_str)),cancelled)
    }.ok_or(130)?;
    let unavailable: Value = serde_json::from_str(&notices.to_string()).map_err(|_| 2)?;
    if cancelled() { return Err(130); }
    Ok(match request["presentation"].as_str() {
        Some("text") => json!({"document":names.join("\n"),"unavailable":unavailable}),
        Some("json") => json!({"document":serde_json::to_string_pretty(&names).map_err(|_| 2)?,"unavailable":unavailable}),
        _ => json!({"names":names,"unavailable":unavailable}),
    })
}

#[cfg(test)]
#[test]
fn cancel_during_manifest_schema_validation() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let document = &fixture["sealed"]["document"];
    let case = &fixture["sealed"]["cancelValidation"];
    let source = document.to_string();
    let mut hash = Sha256::new();
    hash.update(source.as_bytes());
    let digest = hex_lower(&hash.finalize());
    let checks = std::cell::Cell::new(0);
    let cancel_at = source.len().div_ceil(65_536) + case["afterChecks"].as_u64().unwrap() as usize;
    let cancelled = || { checks.set(checks.get() + 1); checks.get() >= cancel_at };
    let result = verify(&source, &digest, document["identity"].as_str().unwrap(), document["generation"].as_u64().unwrap(), &cancelled);
    assert_eq!(result.err(), Some(case["exitCode"].as_i64().unwrap() as i32));
}
