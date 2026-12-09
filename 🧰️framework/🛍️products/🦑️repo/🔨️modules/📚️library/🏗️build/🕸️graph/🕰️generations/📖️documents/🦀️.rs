//! 📌️ Resolves the locally published current graph catalogue under original graph-store custody.

use semio_framework_hash::{hex_lower,Sha256};
use semio_framework_io_base64::base64_standard_decode;
pub use semio_framework_repo_cache_custody::GraphGenerationFiles;
use semio_framework_repo_cache_custody::GraphReservationError;
pub use semio_framework_schema_validator::JsonValue;
use semio_framework_schema_validator::{parse_bounded_buffer,JsonBufferBounds,OwnedJsonSchemaValidator,SchemaError,ValidationControl};
use std::sync::LazyLock;
use std::time::Duration;

/// 🚧️ Separates local selection from restore, integrity failure and interruption.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadError { NoLocalGeneration, Corrupt, Incomplete, Unsupported, Changed, Cancelled }

thread_local! { static REASON: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }

/// 🧾️ Declines a read as `Unsupported` and records the exact reason code of this decline for the caller that reports it.
pub(crate) fn unsupported(reason:impl Into<String>) -> HeadError {
    REASON.with(|slot|*slot.borrow_mut()=reason.into());
    HeadError::Unsupported
}

/// 🔎️ Whether the latest `Unsupported` decline of this thread recorded exactly this reason code.
pub fn unsupported_reason_is(code:&str) -> bool { REASON.with(|slot|*slot.borrow()==code) }

/// 🧾️ Takes the reason code recorded by the latest `Unsupported` decline of this thread.
pub fn take_unsupported_reason() -> String { REASON.with(|slot|std::mem::take(&mut *slot.borrow_mut())) }

/// 📇️ The manifest and implementation freshness of a fully witnessed local catalogue.
pub struct CatalogueHead {
    pub digest: String,
    pub document: JsonValue,
    pub stale: bool,
}

struct Policy {
    pointer: String,
    manifests: String,
    fragments: String,
    maximum_manifest: u64,
    text_maximum: usize,
    reason_maximum: usize,
    tag_maximum: usize,
}

static SCHEMA: LazyLock<JsonValue> = LazyLock::new(|| {
    let source = include_str!("../🧬️schema/🗜️runtime/🔣️.json");
    parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false)
        .expect("generation schema")
});

fn validator(definition: &str) -> OwnedJsonSchemaValidator {
    let mut schema = SCHEMA.clone();
    schema.as_object_mut().unwrap().remove("sha256");
    schema.as_object_mut().unwrap().insert("$ref", JsonValue::from(format!("#/definitions/{definition}")));
    OwnedJsonSchemaValidator::compile_value(&schema).expect("generation document schema")
}

static POINTER: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Pointer"));
static MANIFEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| validator("Manifest"));

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let p = &SCHEMA["definitions"]["Policy"]["const"];
    Policy {pointer:p["pointer"].as_str().unwrap().into(), manifests:p["manifests"].as_str().unwrap().into(),
        fragments:p["fragments"].as_str().unwrap().into(), maximum_manifest:p["maximumManifestBytes"].as_u64().unwrap(),
        text_maximum:p["textMaximumCharacters"].as_u64().unwrap() as usize,
        reason_maximum:p["reasonMaximumCharacters"].as_u64().unwrap() as usize,
        tag_maximum:SCHEMA["definitions"]["OwnerRow"]["properties"]["tag"]["maxLength"].as_u64().unwrap() as usize}
});

fn document(bytes: &[u8], schema: &OwnedJsonSchemaValidator, cancelled: &dyn Fn()->bool) -> Result<JsonValue, HeadError> {
    let text = std::str::from_utf8(bytes).map_err(|_|HeadError::Corrupt)?;
    let control = ValidationControl::new(bytes.len().saturating_mul(4).clamp(65536,16777216));
    schema.validate_document_observing(text,&control,cancelled).map(|(value,_)|value).map_err(|error|match error {
        SchemaError::Cancelled => HeadError::Cancelled,
        SchemaError::LimitExceeded(_) => unsupported("schema-limit"),
        _ => HeadError::Corrupt,
    })
}

/// 📜️ Validates the authored manifest structure with the graph reader's cancellation and size limits.
pub fn decode_manifest(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<JsonValue, HeadError> {
    let manifest = document(bytes, &MANIFEST, cancelled)?;
    admission::manifest(&manifest, cancelled)?;
    Ok(manifest)
}

mod verdict;

fn decode_sealed_manifest(bytes: &[u8], digest: &str, cancelled: &dyn Fn() -> bool) -> Result<JsonValue, HeadError> {
    let known = verdict::path(digest);
    if known.as_deref().is_some_and(verdict::holds) {
        let text = std::str::from_utf8(bytes).map_err(|_| HeadError::Corrupt)?;
        return parse_bounded_buffer(text, JsonBufferBounds::for_bytes(bytes.len()), cancelled).map_err(|_| HeadError::Corrupt);
    }
    let manifest = decode_manifest(bytes, cancelled)?;
    if let Some(path) = known { verdict::record(&path); }
    Ok(manifest)
}

fn verified(pointer: &JsonValue) -> Result<(),HeadError> {
    if let Some(reason) = pointer["reason"].as_str() { admission::bounded(reason, POLICY.reason_maximum)?; }
    let Some(stamp) = pointer.get("verified") else { return Ok(()); };
    let count = stamp["count"].as_u64().ok_or(HeadError::Corrupt)? as usize;
    let encoded = stamp["owners"].as_str().ok_or(HeadError::Corrupt)?;
    if encoded.len() != count.div_ceil(8).div_ceil(3)*4 { return Err(HeadError::Corrupt); }
    let bitmap = base64_standard_decode(encoded).map_err(|_|HeadError::Corrupt)?;
    if bitmap.len()!=count.div_ceil(8) || count%8!=0 && bitmap.last().is_some_and(|byte| byte>>(count%8)!=0) {
        return Err(HeadError::Corrupt);
    }
    Ok(())
}

type Visit<'a> = dyn FnMut(&str,u64,&mut dyn FnMut(&[u8]))->Result<bool,HeadError> + 'a;

fn fragment(visit: &mut Visit<'_>, digest: &str, maximum:u64, mismatch: HeadError, retain:&mut dyn FnMut(&[u8])) -> Result<(),HeadError> {
    let mut hash = Sha256::new();
    if !visit(&format!("{}/{digest}.json.br",POLICY.fragments),maximum,&mut |chunk|{
        hash.update(chunk);
        retain(chunk);
    })? {
        return Err(HeadError::Incomplete);
    }
    if hex_lower(&hash.finalize())!=digest { return Err(mismatch); }
    Ok(())
}

fn read_head(identity:&str, implementation:&str, cancelled:&dyn Fn()->bool, visit:&mut Visit<'_>) -> Result<CatalogueHead,HeadError> {
    for attempt in 0..8 {
        if cancelled() { return Err(HeadError::Cancelled); }
        let mut bytes=Vec::new();
        if !visit(&POLICY.pointer,1_048_576,&mut |chunk|bytes.extend_from_slice(chunk))? { return Err(HeadError::NoLocalGeneration); }
        let pointer = document(&bytes,&POINTER,cancelled)?;
        verified(&pointer)?;
        let digest = pointer["manifest"].as_str().ok_or(HeadError::NoLocalGeneration)?;
        bytes.clear();
        let mut hash = Sha256::new();
        let found = visit(&format!("{}/{digest}.json",POLICY.manifests),POLICY.maximum_manifest,&mut |chunk|{
            hash.update(chunk);
            bytes.extend_from_slice(chunk);
        })?;
        if !found {
            if attempt < 7 { std::thread::sleep(Duration::from_millis(5*(attempt+1))); }
            continue;
        }
        if hex_lower(&hash.finalize())!=digest { return Err(HeadError::Corrupt); }
        let manifest = decode_sealed_manifest(&bytes,digest,cancelled).map_err(|error|match error {
            HeadError::Corrupt => HeadError::NoLocalGeneration,
            other => other,
        })?;
        if manifest["generation"] != pointer["generation"] { return Err(HeadError::Corrupt); }
        if manifest["identity"] != identity { return Err(HeadError::NoLocalGeneration); }
        return Ok(CatalogueHead {digest:digest.into(),stale:manifest["implementation"]!=implementation,document:manifest});
    }
    Err(HeadError::NoLocalGeneration)
}

fn read_with(identity:&str, implementation:&str, cancelled:&dyn Fn()->bool, visit:&mut Visit<'_>) -> Result<CatalogueHead,HeadError> {
    let head=read_head(identity,implementation,cancelled,visit)?;
    let manifest=&head.document;
    if manifest.get("catalogueUnavailable").is_none() { return Err(unsupported("catalogue-unavailable-absent")); }
    fragment(visit,manifest["global"].as_str().ok_or(HeadError::Corrupt)?,u64::MAX,HeadError::Incomplete,&mut |_|())?;
    for (_,row) in manifest["owners"].as_object().ok_or(HeadError::Corrupt)?.iter() {
        if cancelled() { return Err(HeadError::Cancelled); }
        if row["kind"]=="unavailable" { fragment(visit,row["fragment"].as_str().ok_or(HeadError::Corrupt)?,u64::MAX,HeadError::Corrupt,&mut |_|())?; }
    }
    if cancelled() { return Err(HeadError::Cancelled); }
    Ok(head)
}

fn read_error(error:GraphReservationError) -> HeadError {
    match error {
        GraphReservationError::Cancelled => HeadError::Cancelled,
        GraphReservationError::Changed => HeadError::Changed,
        other => unsupported(other.reason()),
    }
}

fn reserved_visit<'a>(files:&'a GraphGenerationFiles<'_>) -> impl FnMut(&str,u64,&mut dyn FnMut(&[u8]))->Result<bool,HeadError>+'a {
    |path,maximum,visitor|files.visit(path,maximum,visitor).map_err(read_error)
}

/// 🔎️ Reads one complete pointer-selected local catalogue with its global and unavailable-owner fragments.
pub fn current_catalogue(files:&GraphGenerationFiles<'_>, identity:&str, implementation:&str, cancelled:&dyn Fn()->bool) -> Result<CatalogueHead,HeadError> {
    read_with(identity,implementation,cancelled,&mut reserved_visit(files))
}

mod project;
mod inventory;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "📡️worker/🦀️.rs"]
pub mod worker;

pub mod catalogue;
mod admission;

mod implementation;
pub use implementation::WorkspaceImplementation;
mod classification;

pub mod public_catalogue;
pub mod current_assembly;

mod reset;
pub use reset::project_reset;
