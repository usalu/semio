//! 📥️ glTF 2.0 byte reader of `stdio.gltf`: `.gltf` JSON text and the `.glb` binary container parsed into the typed
//! snapshot through the first-party [`pack::json`] codec, with every `data:` buffer resolved. Depends on the model only.

use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfBuffer, GltfDocument, GltfSourceForm};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use crate::standards::v2_0::subsets::any::schema::snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA;
use crate::standards::v2_0::subsets::any::io::{CHUNK_TYPE_BIN, CHUNK_TYPE_JSON, GLB_MAGIC, GLB_VERSION, data_uri, decode_data_uri, encode_data_uri, validate_document};

//#region 🔖️DocumentCodec
/// 🧭️ Borrows a buffer's asset address without allocating or resolving its contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BufferSource<'a> {
    GlbBin,
    DataUri(&'a str),
    External(&'a str),
    Missing,
}

impl<'a> BufferSource<'a> {
    /// 🔗️ Only a URI-free first buffer can take bytes from the GLB BIN chunk.
    pub fn for_buffer(buffer: &'a GltfBuffer, ordinal: usize) -> Self {
        match buffer.uri.as_deref() {
            Some(uri) if data_uri::has_scheme(uri) => Self::DataUri(uri),
            Some(uri) => Self::External(uri),
            None if ordinal == 0 => Self::GlbBin,
            None => Self::Missing,
        }
    }
}

/// 📦️ Resolves every `document.buffers[i]` to raw bytes, index-aligned with the JSON array.
/// `embedded_bin` is the `.glb` BIN chunk (if any) -- per spec, ONLY `buffers[0]` may omit `uri`
/// and be sourced from it. Buffers with a `data:` uri are decoded; buffers with an external
/// (file-path) uri are left as an empty `Vec` -- this artifact has no filesystem/network access,
/// so those bytes are simply unresolved (not fabricated); the uri string itself stays verbatim in
/// `document`, so nothing is lost, and any attempt to `decode_accessor` through them surfaces a
/// typed error rather than silently returning garbage.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn resolve_document_buffers(document: &GltfDocument, embedded_bin: Option<&[u8]>) -> Vec<Vec<u8>> {
    document
        .buffers
        .iter()
        .enumerate()
        .map(|(ordinal, buffer)| match BufferSource::for_buffer(buffer, ordinal) {
            BufferSource::DataUri(uri) => decode_data_uri(uri).unwrap_or_default(),
            BufferSource::GlbBin => embedded_bin.map(|bytes| bytes.to_vec()).unwrap_or_default(),
            BufferSource::External(_) | BufferSource::Missing => Vec::new(),
        })
        .collect()
}
/// 📥️ Parses `.gltf` JSON text bytes into a typed snapshot (lenient: no POSITION/mesh
/// precondition, only `asset.version`) via `pack::from_json_str::<GltfDocument>` -- every spec
/// top-level field lands in its typed slot; `extras`/`extensions` decode into this module's own
/// [`GltfJson`] (never `serde_json::Value`/`pack::JsonValue`), so nothing real on disk is dropped.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_gltf_document(bytes: &[u8]) -> Result<GltfSnapshot, String> {
    let document = read_gltf_document(bytes)?;
    let buffers = resolve_document_buffers(&document, None);
    Ok(GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document, buffers, source_form: GltfSourceForm::Json, omitted_opaque_glb_chunks: false })
}

/// 🔖️ Decodes and validates the typed JSON document before allocating its resolved buffer owners.
pub fn read_gltf_document(bytes: &[u8]) -> Result<GltfDocument, String> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|e| format!("gltf json is not valid utf-8: {e}"))?;
    let document: GltfDocument = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| format!("gltf json parse error: {e}"))?;
    validate_document(&document)?;
    Ok(document)
}
/// 📎️ One companion file named by its normalized path relative to the glTF document.
#[derive(Clone, Copy)]
pub struct GltfCompanionFile<'a> {
    pub path: &'a str,
    pub bytes: &'a [u8],
}

/// 📏️ Bounds the document and companions (including path bytes), and resolved buffers and encoded images.
#[derive(Clone, Copy)]
pub struct GltfFileSetLimits {
    pub maximum_files: usize,
    pub maximum_total_bytes: usize,
    pub maximum_resolved_bytes: usize,
}

/// 🧺️ Parses a bounded glTF file set, resolves external buffers and embeds external images.
pub fn parse_gltf_file_set(bytes: &[u8], files: &[GltfCompanionFile<'_>], limits: GltfFileSetLimits) -> Result<GltfSnapshot, String> {
    use crate::standards::v2_0::subsets::any::io::{is_literal_resource_path, resolve_relative_uri};
    if files.len().checked_add(1).is_none_or(|count| count > limits.maximum_files) {
        return Err("glTF file set exceeds the file count limit".into());
    }
    let mut total = bytes.len();
    let mut names = std::collections::HashSet::new();
    for file in files {
        total = total.checked_add(file.path.len()).and_then(|n| n.checked_add(file.bytes.len())).ok_or("glTF file set byte count overflow")?;
        if total > limits.maximum_total_bytes { return Err("glTF file set exceeds the byte limit".into()); }
        if !is_literal_resource_path(file.path) || !names.insert(file.path) {
            return Err(format!("glTF file set has an invalid or duplicate path: {}", file.path));
        }
    }
    if total > limits.maximum_total_bytes { return Err("glTF file set exceeds the byte limit".into()); }
    let mut snapshot = parse_gltf_document(bytes)?;
    let mut resolved = 0usize;
    let mut sources = Vec::with_capacity(snapshot.document.buffers.len());
    for (index, buffer) in snapshot.document.buffers.iter().enumerate() {
        if crate::standards::v2_0::subsets::any::io::export::is_absent_required_meshopt_fallback(&snapshot, index) {
            sources.push(None);
            continue;
        }
        let source = match BufferSource::for_buffer(buffer, index) {
            BufferSource::External(uri) => {
                let path = resolve_relative_uri(uri)?;
                Some(files.iter().find(|file| file.path == path).ok_or_else(|| format!("glTF buffer {uri:?} is missing"))?.bytes)
            }
            BufferSource::DataUri(_) => None,
            BufferSource::GlbBin | BufferSource::Missing => return Err(format!("glTF buffer {index} has no URI")),
        };
        let length = source.map_or(snapshot.buffers[index].len(), |bytes| bytes.len());
        if length < buffer.byte_length { return Err(format!("glTF buffer {index} is shorter than its declared length")); }
        resolved = resolved.checked_add(length).ok_or("glTF resolved byte count overflow")?;
        if resolved > limits.maximum_resolved_bytes { return Err("glTF file set exceeds the resolved byte limit".into()); }
        sources.push(source);
    }
    let mut images = Vec::new();
    for (index, image) in snapshot.document.images.iter().enumerate() {
        let Some(uri) = image.uri.as_deref().filter(|uri| !data_uri::has_scheme(uri)) else { continue };
        let path = resolve_relative_uri(uri)?;
        let file = files.iter().find(|file| file.path == path).ok_or_else(|| format!("glTF image {uri:?} is missing"))?;
        let lower = path.to_ascii_lowercase();
        let mime = match image.mime_type.as_deref() {
            Some("image/png") => "image/png",
            Some("image/jpeg") => "image/jpeg",
            None if lower.ends_with(".png") => "image/png",
            None if lower.ends_with(".jpg") || lower.ends_with(".jpeg") => "image/jpeg",
            _ => return Err(format!("glTF image {uri:?} has an unsupported media type")),
        };
        let matching_encoding = match mime {
            "image/png" => file.bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            "image/jpeg" => matches!(file.bytes, [0xff, 0xd8, 0xff, _, ..]),
            _ => false,
        };
        if !matching_encoding { return Err(format!("glTF image {uri:?} does not match {mime}")); }
        let length = file.bytes.len().div_ceil(3).checked_mul(4).and_then(|length| length.checked_add(mime.len() + 13)).ok_or("glTF image byte count overflow")?;
        resolved = resolved.checked_add(length).ok_or("glTF resolved byte count overflow")?;
        if resolved > limits.maximum_resolved_bytes { return Err("glTF file set exceeds the resolved byte limit".into()); }
        images.push((index, mime, file.bytes));
    }
    for (index, source) in sources.into_iter().enumerate() {
        if let Some(source) = source {
            snapshot.buffers[index] = source.to_vec();
            snapshot.document.buffers[index].uri = None;
        }
    }
    for (index, mime, bytes) in images {
        snapshot.document.images[index].uri = Some(encode_data_uri(mime, bytes));
    }
    Ok(snapshot)
}

/// 📦️ Resolves only supplied companions and encodes the resulting document as a bounded GLB.
pub fn encode_gltf_file_set(bytes: &[u8], files: &[GltfCompanionFile<'_>], limits: GltfFileSetLimits, maximum_output_bytes: usize) -> Result<Vec<u8>, String> {
    let snapshot = parse_gltf_file_set(bytes, files, limits)?;
    let glb = crate::standards::v2_0::subsets::any::io::export::encode_glb(&snapshot)?;
    if glb.len() > maximum_output_bytes { return Err("the normalized part exceeds the size limit".into()); }
    Ok(glb)
}

//#endregion 🔖️DocumentCodec
//#region 🔖️GlbContainer
#[path = "📏️glb-layout/🦀️.rs"]
mod glb_layout;
pub use glb_layout::{GlbChunkCursor, GlbChunkError, GlbChunkRanges, GlbLayoutCursor};

/// 📥️ Decodes a `.glb` binary container into a typed snapshot and skips unknown chunk types.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_glb(bytes: &[u8]) -> Result<GltfSnapshot, String> {
    let GlbDocument { document, bin, omitted_opaque_glb_chunks } = read_glb_document(bytes)?;
    let buffers = resolve_document_buffers(&document, bin);
    Ok(GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document, buffers, source_form: GltfSourceForm::Glb, omitted_opaque_glb_chunks })
}

/// 📑️ A typed GLB document and its original BIN payload with import provenance.
pub struct GlbDocument<'a> {
    pub document: GltfDocument,
    pub bin: Option<&'a [u8]>,
    pub omitted_opaque_glb_chunks: bool,
}

/// 🧾️ Decodes the typed GLB document with a borrowed view of the declared BIN payload.
pub fn read_glb_document(bytes: &[u8]) -> Result<GlbDocument<'_>, String> {
    let mut cursor = GlbChunkCursor::start(bytes).map_err(|error| error.to_string())?;
    while !cursor.advance(bytes).map_err(|error| error.to_string())? {}
    let ranges = cursor.finish().map_err(|error| error.to_string())?;
    let json_chunk = &bytes[ranges.json];
    let json_text = std::str::from_utf8(json_chunk).map_err(|e| format!("glb: JSON chunk is not valid utf-8: {e}"))?;
    let document: GltfDocument = semio_framework_pack_json::from_json_str(json_text.trim_end_matches(['\0', ' ', '\t', '\n', '\r']), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| format!("glb: JSON chunk parse error: {e}"))?;
    validate_document(&document)?;

    let length = glb_bin_payload_length(&document, ranges.bin.as_ref().map(|range| range.len()))?;
    let bin_content = ranges.bin.zip(length).map(|(range, length)| &bytes[range.start..range.start + length]);

    Ok(GlbDocument { document, bin: bin_content, omitted_opaque_glb_chunks: ranges.opaque_count != 0 })
}

/// 📐️ Validates the first buffer against its BIN chunk and returns the unpadded payload length.
pub fn glb_bin_payload_length(document: &GltfDocument, chunk_length: Option<usize>) -> Result<Option<usize>, &'static str> {
    let Some(buffer) = document.buffers.first().filter(|buffer| buffer.uri.is_none()) else { return Ok(chunk_length); };
    let length = chunk_length.ok_or("glb: the first buffer has no URI and the BIN chunk is missing")?;
    let padding = length.checked_sub(buffer.byte_length)
        .ok_or("glb: BIN chunk is shorter than the first buffer's declared byteLength")?;
    if padding > 3 {
        return Err("glb: BIN chunk exceeds the first buffer's declared byteLength by more than three padding bytes");
    }
    Ok(Some(buffer.byte_length))
}
//#endregion 🔖️GlbContainer



