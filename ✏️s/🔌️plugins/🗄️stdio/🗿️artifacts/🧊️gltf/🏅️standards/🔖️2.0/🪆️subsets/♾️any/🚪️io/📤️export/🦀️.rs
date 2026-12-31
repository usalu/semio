//! 📤️ glTF 2.0 byte writer of `stdio.gltf`: the typed snapshot serialized to `.gltf` JSON text (buffers inlined as
//! `data:` URIs) and to the `.glb` binary container. Depends on the model only; its round-trip laws read back through
//! the sibling `import` module.

use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfBuffer, GltfDocument, GltfJson, GltfSourceForm};
#[cfg(test)]
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessor, GltfAccessorType, GltfBufferView, GltfComponentType, GltfMesh, GltfPrimitive, GltfSparseAccessor, GltfSparseIndices, GltfSparseValues};
#[cfg(test)]
use crate::standards::v2_0::subsets::any::schema::snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA;
#[cfg(test)]
use crate::standards::v2_0::subsets::any::io::{b64_decode, decode_accessor, decode_data_uri, normalize_components};
#[cfg(test)]
use crate::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use crate::standards::v2_0::subsets::any::io::{CHUNK_TYPE_BIN, CHUNK_TYPE_JSON, GLB_MAGIC, GLB_VERSION, append_base64, data_uri_encoded_len, encode_data_uri, validate_document};
#[path = "🔗️buffer-references.rs"]
pub mod buffer_references;
#[path = "🧩️buffer-view.rs"]
pub mod retained_buffer_view;
#[path = "🧩️document-root.rs"]
pub mod retained_document_root;
use buffer_references::{BufferReferences, buffer_references};

//#region 🔖️DocumentCodec
/// 🔤️ `serde_json::to_vec_pretty` analog over [`dsl::ToValue`] instead of `Serialize` -- layers
/// `pack`'s generic `DslValue`/`JsonValue` bridge with `pack::json_to_string_pretty`'s 2-space
/// indented layout, matching `serde_json::to_string_pretty`'s own (verified byte-identical for
/// floats, see the ticket's float-format-parity research note). `pack::to_json_string` (compact)
/// is used directly at other call sites in this file; this is the one spot needing the pretty
/// variant, so it stays local rather than growing `pack`'s own public surface.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn to_json_string_pretty<T: semio_framework_value::ToValue>(value: &T) -> String {
    semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&value.to_value()))
}
/// 📤️ Serializes a snapshot to `.gltf` JSON text bytes via `pack::json`/[`to_json_string_pretty`]
/// (never `serde_json`). Any buffer that has no `uri` in `document` (i.e. sourced from a `.glb`
/// BIN chunk, `source_form == Glb`) is embedded as a `data:application/octet-stream;base64,…` uri
/// in the emitted copy -- plain `.gltf` JSON has no binary chunk to hold it, so this is the only
/// lossless way to carry those bytes through. Buffers that already declare a `uri` (data or
/// external) are left untouched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn serialize_gltf_document(snapshot: &GltfSnapshot) -> Vec<u8> {
    serialize_json_document(snapshot.document.clone(), &snapshot.buffers)
}

const MESHOPT: &str = "EXT_meshopt_compression";
fn meshopt_required(name: &str) -> bool { name == MESHOPT }
fn meshopt_candidate(buffer: &GltfBuffer, bytes: &[u8], required: bool) -> bool { required && bytes.is_empty() && buffer.uri.is_none() }
fn meshopt_extension(name: &str, value: &GltfJson) -> bool { meshopt_required(name) && matches!(value, GltfJson::Object(_)) }
fn meshopt_field(name: &str, value: &GltfJson) -> bool { name == "fallback" && matches!(value, GltfJson::Bool(true)) }
fn meshopt_placeholder(buffer: &GltfBuffer, bytes: &[u8], required: bool) -> bool {
    let Some(GltfJson::Object(extensions)) = &buffer.extensions else { return false };
    meshopt_candidate(buffer, bytes, required) && extensions.iter().any(|(name, value)| {
        meshopt_extension(name, value) && matches!(value, GltfJson::Object(fields) if fields.iter().any(|(name, value)| meshopt_field(name, value)))
    })
}
#[cfg(any(test, feature = "testing"))]
#[path = "snapshot-complete.rs"]
pub mod snapshot_complete;

/// 🧩️ Identifies an intentionally absent fallback in a required meshopt document.
pub fn is_absent_required_meshopt_fallback(snapshot: &GltfSnapshot, index: usize) -> bool {
    let required = snapshot.document.extensions_required.iter().any(|name| meshopt_required(name));
    snapshot.document.buffers.get(index).zip(snapshot.buffers.get(index)).is_some_and(|(buffer, bytes)| meshopt_placeholder(buffer, bytes, required))
}

fn serialize_json_document(mut document: GltfDocument, buffers: &[Vec<u8>]) -> Vec<u8> {
    let required = document.extensions_required.iter().any(|name| meshopt_required(name));
    for (buf, bytes) in document.buffers.iter_mut().zip(buffers) {
        if buf.uri.is_none() && !meshopt_placeholder(buf, bytes, required) {
            buf.uri = Some(encode_data_uri("application/octet-stream", bytes));
        }
    }
    to_json_string_pretty(&document).into_bytes()
}
/// 🚦️ Moves prepared document ownership through bounded data URIs and the existing controlled JSON writer.
pub fn serialize_gltf_document_owned_controlled(mut snapshot: GltfSnapshot, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<Vec<u8>, semio_framework_value::ValueError> {
    let required = snapshot.document.extensions_required.iter().any(|name| meshopt_required(name));
    for (index, buffer) in snapshot.document.buffers.iter_mut().enumerate() {
        control.checkpoint()?;
        if buffer.uri.is_none() {
            if let Some(bytes) = snapshot.buffers.get(index) { if !meshopt_placeholder(buffer, bytes, required) { buffer.uri = Some(encode_data_uri_controlled("application/octet-stream", bytes, control)?); } }
        }
    }
    let output = semio_framework_pack_json::to_json_string_controlled(&snapshot.document, control)?;
    control.checkpoint()?;
    Ok(output.into_bytes())
}
/// 🔤️ Admits one data URI and encodes at most4095 input bytes between checkpoints.
fn encode_data_uri_controlled(mime: &str, bytes: &[u8], control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<String, semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    control.scoped_stage(|control| {
        let length = data_uri_encoded_len(mime, bytes.len()).ok_or_else(|| ValueError::new(ValueRefusalKind::OwnershipLimit, "glTF data URI size overflow"))?;
        control.begin_stage(bytes.len())?;
        control.charge(length)?;
        let mut output = String::new();
        output.try_reserve_exact(length).map_err(|_| ValueError::new(ValueRefusalKind::AllocationFailed, "glTF data URI allocation failed"))?;
        output.push_str("data:"); output.push_str(mime); output.push_str(";base64,");
        for chunk in bytes.chunks(4095) { append_base64(&mut output, chunk); control.advance(chunk.len())?; }
        Ok(output)
    })
}
/// 🎒️ Exports resolved buffer data into one file while borrowing the snapshot's original buffer storage.
pub fn export_self_contained(snapshot: &GltfSnapshot, format: GltfSourceForm) -> Result<Vec<u8>, String> {
    if matches!(format, GltfSourceForm::Glb) {
        validate_document(&snapshot.document)?;
    }
    let mut document = snapshot.document.clone();
    for (buffer, bytes) in document.buffers.iter_mut().zip(&snapshot.buffers) {
        if !bytes.is_empty() {
            buffer.uri = None;
            buffer.byte_length = bytes.len();
        }
    }
    match format {
        GltfSourceForm::Json => Ok(serialize_json_document(document, &snapshot.buffers)),
        GltfSourceForm::Glb => encode_glb_document(document, &snapshot.buffers),
    }
}
//#endregion 🔖️DocumentCodec
//#region 🔖️GlbContainer
#[path = "🧊️glb/🦀️.rs"]
mod glb;
use glb::pack_glb_bytes;

/// 📤️ Encodes a `.glb` binary container: 12-byte header (magic/version/total length) then a JSON
/// chunk (type `0x4E4F534A`, space-padded `0x20` to 4-byte alignment) and, when `buffers[0]` is
/// present and `document.buffers[0]` declares no `uri`, a BIN chunk (type `0x004E4942`,
/// zero-padded `0x00`). Fixes the prior bug: the total-length header field now includes BOTH
/// chunks' padding (it previously omitted the BIN chunk's padding bytes from the count).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_glb(snapshot: &GltfSnapshot) -> Result<Vec<u8>, String> {
    validate_document(&snapshot.document)?;
    encode_glb_document(snapshot.document.clone(), &snapshot.buffers)
}

fn encode_glb_document(mut document: GltfDocument, buffers: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    let required = document.extensions_required.iter().any(|name| meshopt_required(name));
    let mut sources: Vec<&[u8]> = buffers.iter().map(Vec::as_slice).collect();
    if document.buffers.first().zip(buffers.first()).is_some_and(|(buffer, bytes)| meshopt_placeholder(buffer, bytes, required)) {
        if document.extensions_used.iter().chain(&document.extensions_required).any(|name| buffer_references(name).is_none()) {
            return Err("cannot remap a primary meshopt fallback with unknown extension buffer references".into());
        }
        let primary = sources.iter().enumerate().skip(1).find(|(index, bytes)| !bytes.is_empty() && *index < document.buffers.len()).map(|(index, _)| index)
            .ok_or_else(|| "a primary meshopt fallback needs a real GLB buffer".to_string())?;
        for view in &mut document.buffer_views {
            view.buffer = if view.buffer == 0 { primary } else if view.buffer == primary { 0 } else { view.buffer };
            if let Some(GltfJson::Object(extensions)) = &mut view.extensions {
                for (name, value) in extensions.iter_mut() {
                    let Some(BufferReferences::BufferViewField(field)) = buffer_references(name) else { continue };
                    let GltfJson::Object(fields) = value else { return Err("invalid meshopt buffer selector".into()) };
                    let Some((_, GltfJson::Number(index))) = fields.iter_mut().find(|(name, _)| name.as_str() == field) else { return Err("invalid meshopt buffer selector".into()) };
                    if *index == 0.0 { *index = primary as f64; } else if *index == primary as f64 { *index = 0.0; }
                }
            }
        }
        document.buffers.swap(0, primary);
        sources.swap(0, primary);
    }
    for (buffer, bytes) in document.buffers.iter_mut().zip(&sources).skip(1) {
        if buffer.uri.is_none() && !meshopt_placeholder(buffer, bytes, required) {
            buffer.uri = Some(encode_data_uri("application/octet-stream", bytes));
        }
    }
    let bin = match (document.buffers.first_mut(), sources.first()) {
        (Some(buffer), Some(bytes)) if buffer.uri.is_none() => {
            buffer.byte_length = bytes.len();
            Some(*bytes)
        }
        _ => None,
    };
    let json = semio_framework_pack_json::to_json_string(&document).into_bytes();
    pack_glb_bytes(json, bin)
}
//#endregion 🔖️GlbContainer
//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
#[path="🧵️glb-pages/🦀️.rs"]
mod glb_pages;
