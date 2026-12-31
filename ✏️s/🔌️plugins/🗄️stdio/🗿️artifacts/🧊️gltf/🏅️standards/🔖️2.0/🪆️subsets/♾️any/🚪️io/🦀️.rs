//! 🚪️ IO stdio.gltf (2.0/♾️any): the native text, binary and SQLite representations plus the format vocabulary the
//! byte reader (`import`) and writer (`export`) share — base64 `data:` URIs, typed accessor decode, the GLB chunk
//! constants and the accessor model's value/serde mapping. Registration flows through the `s.stdio.gltf`
//! `ArtifactDeclaration`.
//!
//! 🔤️ Ticket `26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS`: `.gltf`/`.glb` bytes round-trip
//! through the first-party [`pack::json`] codec and [`dsl::ToValue`]/[`dsl::FromValue`], never `serde_json`. The
//! hand-rolled `Serialize`/`Deserialize` pairs in this file (and in the sibling `📸️snapshot` module) stay
//! unconditional: the `wasm32-wasip2` component build serializes a `GltfSnapshot` through them.
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfComponentType, GltfDecodedAccessor, GltfDocument, GltfJson, GltfPrimitive};
use semio_s_artifact_stdio_gltf_draco as draco;
pub use semio_s_artifact_stdio_gltf_draco::{DracoAttribute, DracoComponent, DracoLimits, DracoMesh, DracoRefusal};
use serde::{Deserialize, Serialize};

#[path = "🔎️accessor-view/🦀️.rs"]
mod accessor_view;
pub use accessor_view::GltfFloatAccessorView;
#[path = "📡️data-uri/🦀️.rs"]
pub mod data_uri;

#[path = "asset-version.rs"]
mod asset_version;
pub use asset_version::GltfAssetVersionCheck;
//#region 🔖️Base64
/// 🔤️ Standard base64 alphabet (RFC 4648 §4) — glTF `data:` URIs never use the URL-safe variant.
const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// 🔓️ Decodes standard base64, tolerating embedded whitespace and `=` padding (real-world
/// `data:` URIs are sometimes line-wrapped by whatever authored them).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn b64_decode(data: &str) -> Result<Vec<u8>, String> {
    decode_payload(data, data_uri::DataUriEncoding::Base64, data.len() / 4 * 3 + 3)
}
/// 🔒️ Encodes standard base64 with `=` padding.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    append_base64(&mut out, data);
    out
}

/// 🔤️ Appends standard base64 bytes to an existing output buffer.
pub fn append_base64(out: &mut String, data: &[u8]) {
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((n >> 18) & 63) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { B64_TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64_TABLE[(n & 63) as usize] as char } else { '=' });
    }
}
/// 💯️ Resolves `%XX` escapes (RFC 3986 §2.1); a `%` without two hex digits is refused.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn percent_decode(text: &str) -> Result<Vec<u8>, String> {
    decode_payload(text, data_uri::DataUriEncoding::Percent, text.len())
}
fn decode_payload(text: &str, encoding: data_uri::DataUriEncoding, capacity: usize) -> Result<Vec<u8>, String> {
    let mut output = Vec::with_capacity(capacity);
    data_uri::visit_data_payload(text, encoding, |byte| output.push(byte)).map_err(|error| error.to_string())?;
    Ok(output)
}

/// 🌐️ Decodes a `data:` URI (buffer.uri/image.uri) in either form: `;base64` or percent-encoded.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_data_uri(uri: &str) -> Result<Vec<u8>, String> {
    use data_uri::DataUriEncoding;
    let (payload, encoding) = data_uri::data_uri_payload(uri).map_err(|error| error.to_string())?;
    match encoding {
        DataUriEncoding::Base64 => b64_decode(payload),
        DataUriEncoding::Percent => percent_decode(payload),
    }
}

/// 🌐️ Encodes bytes as a base64 data URI.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_data_uri(media_type: &str, bytes: &[u8]) -> String {
    try_encode_data_uri(media_type, bytes).expect("glTF data URI fits in memory")
}

/// 📦️ Encodes a data URI with checked length and fallible allocation.
pub fn try_encode_data_uri(media_type: &str, bytes: &[u8]) -> Result<String, semio_framework_value::ValueError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    let size = data_uri_encoded_len(media_type, bytes.len())
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "glTF data URI size overflow"))?;
    let mut output = String::new();
    output.try_reserve_exact(size)
        .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "glTF data URI allocation failed"))?;
    output.push_str("data:");
    output.push_str(media_type);
    output.push_str(";base64,");
    append_base64(&mut output, bytes);
    Ok(output)
}

/// 📏️ Bounds the base64 data URI length before any resource copy or encoding.
pub fn data_uri_encoded_len(media_type: &str, bytes: usize) -> Option<usize> {
    bytes.div_ceil(3).checked_mul(4)?.checked_add(media_type.len())?.checked_add(13)
}

//#endregion 🔖️Base64
//#region 🔖️Json
/// 🔎️ The member `name` of a retained JSON object.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn json_member<'a>(json: Option<&'a GltfJson>, name: &str) -> Option<&'a GltfJson> {
    match json? {
        GltfJson::Object(members) => members.iter().find(|(key, _)| key == name).map(|(_, value)| value),
        _ => None,
    }
}
/// 🔢️ A finite number.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn json_number(json: Option<&GltfJson>) -> Option<f64> {
    match json? {
        GltfJson::Number(value) if value.is_finite() => Some(*value),
        _ => None,
    }
}
/// #️⃣ A non-negative integer; fractions and negatives are not indices.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn json_index(json: Option<&GltfJson>) -> Option<usize> {
    json_number(json).filter(|value| *value >= 0.0 && value.fract() == 0.0 && *value <= 9_007_199_254_740_992.0).map(|value| value as usize)
}
/// 🔤️ A string.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn json_text(json: Option<&GltfJson>) -> Option<&str> {
    match json? {
        GltfJson::String(value) => Some(value),
        _ => None,
    }
}
//#endregion 🔖️Json
//#region 🔖️AccessorModel
impl GltfComponentType {
    fn known_code(code: u64) -> Option<Self> {
        Some(match code {
            5120 => Self::Byte,
            5121 => Self::UnsignedByte,
            5122 => Self::Short,
            5123 => Self::UnsignedShort,
            5125 => Self::UnsignedInt,
            5126 => Self::Float,
            _ => return None,
        })
    }

    pub fn from_code(code: u64) -> Result<Self, String> {
        Self::known_code(code).ok_or_else(|| format!("unsupported accessor.componentType {code}"))
    }

    pub fn code(self) -> u64 {
        match self {
            Self::Byte => 5120,
            Self::UnsignedByte => 5121,
            Self::Short => 5122,
            Self::UnsignedShort => 5123,
            Self::UnsignedInt => 5125,
            Self::Float => 5126,
        }
    }



    fn read_at(self, bytes: &[u8], offset: usize) -> Result<f64, String> {
        let size = self.byte_size();
        if offset + size > bytes.len() {
            return Err("accessor component read out of buffer bounds".into());
        }
        Ok(match self {
            Self::Byte => bytes[offset] as i8 as f64,
            Self::UnsignedByte => bytes[offset] as f64,
            Self::Short => i16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap()) as f64,
            Self::UnsignedShort => u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap()) as f64,
            Self::UnsignedInt => u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as f64,
            Self::Float => f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as f64,
        })
    }
}
impl semio_framework_value::native_decoding::owned::NativeReceiveTryMap<u64> for GltfComponentType {
    fn validate_native(code: &u64) -> Result<(), semio_framework_value::ValueError> {
        Self::known_code(*code).map(|_| ()).ok_or_else(|| {
            semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "unsupported accessor.componentType")
        })
    }

    fn from_valid_native(code: u64) -> Self {
        Self::known_code(code).expect("component type was validated")
    }
}

impl<I: semio_framework_value::native_decoding::owned::tree::NativeValueSource + ?Sized> semio_framework_value::NativeReceive<I> for GltfComponentType {
    type Receiver = semio_framework_value::native_decoding::owned::NativeTryMappedReceiver<I, u64, Self>;
    fn receiver() -> Self::Receiver { Self::Receiver::new() }
}

impl std::str::FromStr for GltfAccessorType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "SCALAR" => Self::Scalar,
            "VEC2" => Self::Vec2,
            "VEC3" => Self::Vec3,
            "VEC4" => Self::Vec4,
            "MAT2" => Self::Mat2,
            "MAT3" => Self::Mat3,
            "MAT4" => Self::Mat4,
            other => return Err(format!("unsupported accessor.type {other:?}")),
        })
    }
}
impl GltfAccessorType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Scalar => "SCALAR",
            Self::Vec2 => "VEC2",
            Self::Vec3 => "VEC3",
            Self::Vec4 => "VEC4",
            Self::Mat2 => "MAT2",
            Self::Mat3 => "MAT3",
            Self::Mat4 => "MAT4",
        }
    }


}
//#region 🔖️AccessorModelSerde
/// 🧵 `accessor.componentType` on the wire is always the raw numeric code (5120..5126) — never a
/// string -- so this hand-rolls `Serialize`/`Deserialize` around [`GltfComponentType::code`]/
/// [`GltfComponentType::from_code`] rather than deriving (a derive would emit the Rust variant
/// name, not a spec-legal wire value). Additive alongside the `ToValue`/`FromValue` pair below (the
/// REAL runtime mapping [`parse_gltf_document`]/[`serialize_gltf_document`]/[`encode_glb`]/
/// [`decode_glb`] use, via `pack::json`) — kept UNCONDITIONAL, not `#[cfg(test)]`, because the
/// sibling `📸️snapshot` module's own `GltfAccessor`/`GltfSparseIndices` etc. still derive real
/// `Serialize`/`Deserialize` for a production call site outside this file (see
/// [`GltfSnapshot`](crate::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot)'s doc comment).
impl Serialize for GltfComponentType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.code())
    }
}
impl<'de> Deserialize<'de> for GltfComponentType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = u64::deserialize(deserializer)?;
        Self::from_code(code).map_err(serde::de::Error::custom)
    }
}
/// 🧵 `accessor.type` on the wire is always the spec string (`"SCALAR"`, `"VEC3"`, …) -- hand-rolled
/// for the same reason as [`GltfComponentType`]'s impl above -- additive, kept unconditional, same reason.
impl Serialize for GltfAccessorType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GltfAccessorType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse::<Self>().map_err(serde::de::Error::custom)
    }
}
/// 🧵 `ToValue`/`FromValue` mirrors of the two hand-rolled `serde` impls just above — this is now
/// the REAL runtime mapping: [`parse_gltf_document`]/[`serialize_gltf_document`]/
/// [`encode_glb`]/[`decode_glb`] below parse/serialize `GltfDocument` through `pack::json` +
/// `ToValue`/`FromValue`, never `serde_json`, and the sibling `📸️snapshot` module's own
/// `GltfSparseIndices`/`GltfAccessor` etc. need these two leaf types to implement `ToValue`/
/// `FromValue` too, for the SAME numeric-code / spec-string wire shape (never the bare Rust
/// variant name).
impl semio_framework_value::ToValue for GltfComponentType {
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> { semio_framework_value::ToValue::to_value_controlled(&self.code(), control) }
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::ToValue::to_value(&self.code())
    }
}
impl semio_framework_value::FromValue for GltfComponentType {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let code = <u64 as semio_framework_value::FromValue>::from_value(value)?;
        Self::from_code(code).map_err(|error|semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,error))
    }
}
impl semio_framework_value::ToValue for GltfAccessorType {
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> { control.copy_text(self.as_str()).map(semio_framework_value::DslValue::String) }
    fn to_value(&self) -> semio_framework_value::DslValue {
        semio_framework_value::ToValue::to_value(&self.as_str().to_string())
    }
}
impl semio_framework_value::FromValue for GltfAccessorType {
    fn from_value(value: semio_framework_value::DslValue) -> Result<Self, semio_framework_value::ValueError> {
        let s = <String as semio_framework_value::FromValue>::from_value(value)?;
        s.parse::<Self>().map_err(|error|semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,error))
    }
}
//#endregion 🔖️AccessorModelSerde
/// 🧱️ The largest accessor without a bufferView that is materialised as zeros.
pub const MAX_ZERO_FILLED_COMPONENTS: usize = 1 << 24;
/// 📏️ The byte size of one element; matrix columns are aligned to 4 bytes (glTF 2.0 §3.6.2.4).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn element_size(component_type: GltfComponentType, accessor_type: GltfAccessorType) -> usize {
    match matrix_shape(accessor_type) {
        Some((columns, rows)) => columns * ((rows * component_type.byte_size() + 3) & !3),
        None => component_type.byte_size() * accessor_type.components(),
    }
}
fn matrix_shape(accessor_type: GltfAccessorType) -> Option<(usize, usize)> {
    match accessor_type {
        GltfAccessorType::Mat2 => Some((2, 2)),
        GltfAccessorType::Mat3 => Some((3, 3)),
        GltfAccessorType::Mat4 => Some((4, 4)),
        _ => None,
    }
}
/// 📖️ Reads `count` elements starting at `base_offset` of one bufferView; the whole extent is checked before memory is reserved.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_elements(bytes: &[u8], base_offset: usize, component_type: GltfComponentType, accessor_type: GltfAccessorType, count: usize, byte_stride: Option<usize>) -> Result<Vec<f64>, String> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let size = element_size(component_type, accessor_type);
    let stride = byte_stride.unwrap_or(size);
    if stride < size {
        return Err("accessor element is larger than its byte stride".into());
    }
    let end = (count - 1).checked_mul(stride).and_then(|at| at.checked_add(base_offset)).and_then(|at| at.checked_add(size));
    if end.is_none_or(|end| end > bytes.len()) {
        return Err("accessor reaches beyond its bufferView".into());
    }
    let nc = accessor_type.components();
    let rows = matrix_shape(accessor_type).map_or(nc, |(_, rows)| rows);
    let column = if rows == nc { 0 } else { size / (nc / rows) };
    let mut out = Vec::with_capacity(count * nc);
    for i in 0..count {
        let element = base_offset + i * stride;
        for c in 0..nc {
            out.push(component_type.read_at(bytes, element + (c / rows) * column + (c % rows) * component_type.byte_size())?);
        }
    }
    Ok(out)
}
/// 🎚️ Applies glTF 2.0 accessor normalization after dense and sparse values have been
/// assembled, preserving the exact signed lower-bound rule from §3.6.2.2.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn normalize_components(component_type: GltfComponentType, components: &mut [f64]) -> Result<(), String> {
    let (scale, signed) = match component_type {
        GltfComponentType::Byte => (127.0, true),
        GltfComponentType::UnsignedByte => (255.0, false),
        GltfComponentType::Short => (32_767.0, true),
        GltfComponentType::UnsignedShort => (65_535.0, false),
        GltfComponentType::UnsignedInt => (4_294_967_295.0, false),
        GltfComponentType::Float => return Err("normalized FLOAT accessor is invalid glTF 2.0".into()),
    };
    for value in components {
        *value = if signed { (*value / scale).max(-1.0) } else { *value / scale };
    }
    Ok(())
}
/// 🧩️ Decodes `document.accessors[accessor_index]` against `buffers` (index-aligned with
/// `document.buffers`, see [`resolve_document_buffers`]) — dense `bufferView` read or Draco unpacking, then
/// `accessor.sparse` substitution (base is zero-filled when there's no `bufferView`, per spec).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_accessor(document: &GltfDocument, buffers: &[Vec<u8>], accessor_index: usize) -> Result<GltfDecodedAccessor, String> {
    decode_accessor_with(&GltfReadContext::new(document), buffers, accessor_index)
}

/// 🧩️ Decodes an accessor under this document-bound admission.
pub fn decode_accessor_with(reader: &GltfReadContext<'_>, buffers: &[Vec<u8>], accessor_index: usize) -> Result<GltfDecodedAccessor, String> {
    let document = reader.document;
    let acc = document.accessors.get(accessor_index).ok_or_else(|| format!("accessor index {accessor_index} out of range"))?;
    let component_type = acc.component_type;
    let accessor_type = acc.kind;
    let count = acc.count;
    let normalized = acc.normalized;
    let nc = accessor_type.components();
    let length = count.checked_mul(nc).ok_or("accessor count overflows")?;

    let mut components = match acc.buffer_view {
        Some(view) => {
            let stride = document.buffer_views.get(view).and_then(|view| view.byte_stride);
            read_elements(&view_bytes_with(reader, buffers, view)?, acc.byte_offset, component_type, accessor_type, count, stride)?
        }
        None => match draco_source(document, accessor_index) {
            Some((primitive, semantic)) => draco_components(&*draco_mesh_with(reader, buffers, primitive).map_err(|refusal| refusal.to_string())?, semantic, count, nc)?,
            None if length <= MAX_ZERO_FILLED_COMPONENTS => vec![0.0f64; length],
            None => return Err(format!("accessor without a bufferView declares {count} elements, more than this reader materialises")),
        },
    };

    if let Some(sparse) = &acc.sparse {
        let sparse_count = sparse.count;
        if sparse_count > count {
            return Err(format!("sparse accessor count {sparse_count} exceeds the accessor count {count}"));
        }
        let indices_component = sparse.indices.component_type;
        if !is_index_component(indices_component) {
            return Err("sparse accessor indices must be unsigned integers".into());
        }
        let indices = read_elements(&view_bytes_with(reader, buffers, sparse.indices.buffer_view)?, sparse.indices.byte_offset, indices_component, GltfAccessorType::Scalar, sparse_count, None)?;
        let values = read_elements(&view_bytes_with(reader, buffers, sparse.values.buffer_view)?, sparse.values.byte_offset, component_type, accessor_type, sparse_count, None)?;

        for i in 0..sparse_count {
            let idx = indices[i] as usize;
            if idx >= count {
                return Err(format!("sparse accessor index {idx} out of range for count {count}"));
            }
            components[idx * nc..idx * nc + nc].copy_from_slice(&values[i * nc..i * nc + nc]);
        }
    }

    if normalized {
        normalize_components(component_type, &mut components)?;
    }

    Ok(GltfDecodedAccessor { component_type, accessor_type, count, normalized, components })
}
/// #️⃣ Whether a component type can carry indices.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn is_index_component(component_type: GltfComponentType) -> bool {
    matches!(component_type, GltfComponentType::UnsignedByte | GltfComponentType::UnsignedShort | GltfComponentType::UnsignedInt)
}
/// 🔺️ Decodes an index accessor: an unsigned, non-normalised SCALAR accessor, never a coerced float or signed value.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_indices(document: &GltfDocument, buffers: &[Vec<u8>], accessor_index: usize) -> Result<Vec<u32>, String> {
    decode_indices_with(&GltfReadContext::new(document), buffers, accessor_index)
}

/// 🔺️ Decodes indices under this document-bound admission.
pub fn decode_indices_with(reader: &GltfReadContext<'_>, buffers: &[Vec<u8>], accessor_index: usize) -> Result<Vec<u32>, String> {
    let document = reader.document;
    let acc = document.accessors.get(accessor_index).ok_or_else(|| format!("accessor index {accessor_index} out of range"))?;
    if !is_index_component(acc.component_type) || acc.kind != GltfAccessorType::Scalar || acc.normalized {
        return Err("indices must be a non-normalised unsigned SCALAR accessor".into());
    }
    Ok(decode_accessor_with(reader, buffers, accessor_index)?.components.into_iter().map(|value| value as u32).collect())
}
/// 🧱️ The most bytes all compressed bufferViews of one document may decompress to.
pub const MAX_DECODED_VIEW_BYTES: usize = 1 << 29;
/// 🪟️ The bytes of one bufferView: borrowed from its buffer, or shared with the decompression cache.
pub enum GltfViewBytes<'a> {
    Stored(&'a [u8]),
    Decoded(std::sync::Arc<[u8]>),
}
impl std::ops::Deref for GltfViewBytes<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::Stored(bytes) => bytes,
            Self::Decoded(bytes) => bytes,
        }
    }
}
/// 🧠️ One decompression, identified by its exact input.
struct Decompression {
    count: usize,
    stride: usize,
    mode: String,
    filter: String,
    source: Vec<u8>,
    result: Result<std::sync::Arc<[u8]>, String>,
}
/// 🧠️ One Draco decode, identified by its exact input.
struct DracoDecompression {
    ids: Vec<(String, u32)>,
    limits: DracoLimits,
    source: Vec<u8>,
    result: Result<std::sync::Arc<DracoMesh>, DracoRefusal>,
}
struct DecompressionCache {
    meshopt: Vec<Decompression>,
    draco: Vec<DracoDecompression>,
    retained: usize,
}

impl DecompressionCache {
    fn clear(&mut self) {
        self.meshopt.clear();
        self.draco.clear();
        self.retained = 0;
    }

    fn reserve(&mut self, size: usize) -> bool {
        if size > MAX_DECODED_VIEW_BYTES {
            return false;
        }
        if self.retained > MAX_DECODED_VIEW_BYTES - size {
            self.clear();
        }
        self.retained += size;
        true
    }
}

std::thread_local! {
    static DRACO_CURSOR: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
    static DECOMPRESSIONS: std::cell::RefCell<DecompressionCache> = const {
        std::cell::RefCell::new(DecompressionCache { meshopt: Vec::new(), draco: Vec::new(), retained: 0 })
    };
}
/// 📏️ What all compressed data of a document (`EXT_meshopt_compression` and Draco) declares to decompress to.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declared_decoded_view_bytes(document: &GltfDocument) -> usize {
    document.buffer_views.iter().filter_map(|view| json_member(view.extensions.as_ref(), "EXT_meshopt_compression")).fold(0usize, |total, extension| {
        let field = |name| json_index(json_member(Some(extension), name)).unwrap_or(0);
        total.saturating_add(field("count").saturating_mul(field("byteStride")))
    })
    .saturating_add(declared_draco_bytes(document))
}
/// 📚️ Document-bound admission shared by reads in one operation.
pub struct GltfReadContext<'a> {
    document: &'a GltfDocument,
    decoded_bytes: std::cell::OnceCell<usize>,
    #[cfg(test)]
    calculations: std::cell::Cell<usize>,
}

impl<'a> GltfReadContext<'a> {
    /// 🧭️ Binds admission to the immutable document being read.
    pub fn new(document: &'a GltfDocument) -> Self { Self { document, decoded_bytes: std::cell::OnceCell::new(), #[cfg(test)] calculations: std::cell::Cell::new(0) } }
    /// 📄️ The document whose declarations govern these reads.
    pub fn document(&self) -> &'a GltfDocument { self.document }
    /// 📏️ The aggregate decoded bytes declared by this document.
    pub fn decoded_bytes(&self) -> usize {
        *self.decoded_bytes.get_or_init(|| {
            #[cfg(test)]
            self.calculations.set(self.calculations.get() + 1);
            declared_decoded_view_bytes(self.document)
        })
    }
}

/// 🗜️ Decompresses once per distinct input: every later read of the same bytes shares the result.
fn decompress(reader: &GltfReadContext<'_>, source: &[u8], count: usize, stride: usize, mode: &str, filter: &str) -> Result<std::sync::Arc<[u8]>, String> {
    if reader.decoded_bytes() > MAX_DECODED_VIEW_BYTES {
        return Err("the compressed bufferViews of the document decompress to more than this reader materialises".into());
    }
    DECOMPRESSIONS.with_borrow_mut(|cache| {
        if let Some(entry) = cache.meshopt.iter().find(|entry| entry.count == count && entry.stride == stride && entry.mode == mode && entry.filter == filter && entry.source == source) {
            return entry.result.clone();
        }
        let length = count.saturating_mul(stride);
        if cache.retained.saturating_add(length) > MAX_DECODED_VIEW_BYTES {
            cache.clear();
        }
        let result = meshopt::decode(source, count, stride, mode, filter).map(std::sync::Arc::<[u8]>::from);
        let size = source.len().saturating_add(result.as_ref().map_or(0, |bytes| bytes.len()));
        if cache.reserve(size) {
            cache.meshopt.push(Decompression { count, stride, mode: mode.into(), filter: filter.into(), source: source.to_vec(), result: result.clone() });
        }
        result
    })
}
/// 🧩️ Borrows a complete core view when meshopt is optional and its declared and actual ranges exist.
pub fn meshopt_core_fallback<'a>(document: &GltfDocument, buffers: &'a [Vec<u8>], view: usize, required: bool) -> Option<&'a [u8]> {
    if required { return None; }
    let view = document.buffer_views.get(view)?;
    if view.byte_length == 0 { return None; }
    let end = view.byte_offset.checked_add(view.byte_length)?;
    if end > document.buffers.get(view.buffer)?.byte_length { return None; }
    buffers.get(view.buffer)?.get(view.byte_offset..end)
}

/// 📖️ The bytes of `document.bufferViews[view]`, decompressed when it carries `EXT_meshopt_compression`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn view_bytes<'a>(document: &GltfDocument, buffers: &'a [Vec<u8>], view: usize) -> Result<GltfViewBytes<'a>, String> {
    view_bytes_with(&GltfReadContext::new(document), buffers, view)
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum StoredRangeError { Missing, Empty, Bounds }
fn stored_range(buffers:&[Vec<u8>],buffer:usize,offset:usize,length:usize)->Result<std::ops::Range<usize>,StoredRangeError>{
 let bytes=buffers.get(buffer).ok_or(StoredRangeError::Missing)?;if bytes.is_empty(){return Err(StoredRangeError::Empty)}let end=offset.checked_add(length).ok_or(StoredRangeError::Bounds)?;if end>bytes.len(){return Err(StoredRangeError::Bounds)}Ok(offset..end)
}
#[cfg(any(test, feature = "testing"))]
#[path = "view-admission.rs"]
pub mod view_admission;

/// 📏️ Checks whether a byte range fits inside the declared glTF buffer.
pub fn declared_buffer_contains(document: &GltfDocument, buffer: usize, offset: usize, length: usize) -> bool {
    document.buffers.get(buffer).is_some_and(|declared| {
        offset.checked_add(length).is_some_and(|end| end <= declared.byte_length)
    })
}

/// 📖️ Reads a view under this document-bound admission.
pub fn view_bytes_with<'a>(reader: &GltfReadContext<'_>, buffers: &'a [Vec<u8>], view: usize) -> Result<GltfViewBytes<'a>, String> {
    let document = reader.document;
    let bv = document.buffer_views.get(view).ok_or_else(|| format!("bufferView index {view} out of range"))?;
    let compression = json_member(bv.extensions.as_ref(), "EXT_meshopt_compression");
    let slice = |buffer: usize, offset: usize, length: usize| -> Result<&'a [u8], String> {
        let range = stored_range(buffers,buffer,offset,length).map_err(|error|match error {
            StoredRangeError::Missing => format!("buffer index {buffer} out of range"),
            StoredRangeError::Empty => unavailable_buffer(document, buffer),
            StoredRangeError::Bounds => format!("bufferView {view} reaches beyond buffer {buffer}"),
        })?;
        Ok(&buffers[buffer][range])
    };
    let Some(extension) = compression else { return slice(bv.buffer, bv.byte_offset, bv.byte_length).map(GltfViewBytes::Stored) };
    let decoded: Result<GltfViewBytes<'a>, String> = (|| {
        let field = |name| json_index(json_member(Some(extension), name));
        let count = field("count").ok_or("EXT_meshopt_compression lacks a count")?;
        let stride = field("byteStride").ok_or("EXT_meshopt_compression lacks a byteStride")?;
        if count.checked_mul(stride) != Some(bv.byte_length) {
            return Err("EXT_meshopt_compression decoded length differs from bufferView byteLength".into());
        }
        if bv.byte_stride.is_some_and(|parent| parent != stride) {
            return Err("EXT_meshopt_compression stride differs from bufferView byteStride".into());
        }
        let buffer = field("buffer").ok_or("EXT_meshopt_compression lacks a buffer")?;
        let offset = match json_member(Some(extension), "byteOffset") {
            Some(value) => json_index(Some(value)).ok_or("EXT_meshopt_compression has an invalid byteOffset")?,
            None => 0,
        };
        let length = field("byteLength").ok_or("EXT_meshopt_compression lacks a byteLength")?;
        if !declared_buffer_contains(document, buffer, offset, length) {
            return Err("EXT_meshopt_compression reaches beyond the declared buffer".into());
        }
        let source = slice(buffer, offset, length)?;
        let mode = json_text(json_member(Some(extension), "mode")).ok_or("EXT_meshopt_compression lacks a mode")?;
        let filter = match json_member(Some(extension), "filter") {
            Some(value) => json_text(Some(value)).ok_or("EXT_meshopt_compression has an invalid filter")?,
            None => "NONE",
        };
        let bytes = decompress(reader, source, count, stride, mode, filter)?;
        if bytes.len() != bv.byte_length { return Err("EXT_meshopt_compression decoded length differs from bufferView byteLength".into()); }
        Ok(GltfViewBytes::Decoded(bytes))
    })();
    if decoded.is_err() {
        let required = document.extensions_required.iter().any(|name| name == "EXT_meshopt_compression");
        if let Some(bytes) = meshopt_core_fallback(document, buffers, view, required) { return Ok(GltfViewBytes::Stored(bytes)); }
    }
    decoded
}
//#region 🔖️Draco
/// 🐉️ The `KHR_draco_mesh_compression` extension of a primitive.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn draco_extension(primitive: &GltfPrimitive) -> Option<&GltfJson> {
    json_member(primitive.extensions.as_ref(), "KHR_draco_mesh_compression")
}
/// 🗺️ The semantic and Draco unique id of every attribute the extension packs.
fn draco_ids(extension: &GltfJson) -> Vec<(String, u32)> {
    match json_member(Some(extension), "attributes") {
        Some(GltfJson::Object(members)) => members.iter().filter_map(|(name, id)| Some((name.clone(), u32::try_from(json_index(Some(id))?).ok()?))).collect(),
        _ => Vec::new(),
    }
}
/// 🚦️ Whether a primitive only draws after unpacking: a packed accessor without data of its own (no fallback).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn draco_needed(document: &GltfDocument, primitive: &GltfPrimitive) -> bool {
    let Some(extension) = draco_extension(primitive) else { return false };
    let packed = json_member(Some(extension), "attributes");
    let bare = |accessor: usize| document.accessors.get(accessor).is_some_and(|accessor| accessor.buffer_view.is_none());
    primitive.indices.is_some_and(bare) || primitive.attributes.iter().any(|(name, accessor)| json_member(packed, name).is_some() && bare(*accessor))
}
/// 🧭️ The primitive that unpacks an accessor, with the attribute semantic (`None` for its indices). The search starts
/// at the last match, so walking a document in order stays linear in its primitives.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn draco_source(document: &GltfDocument, accessor: usize) -> Option<(&GltfPrimitive, Option<&str>)> {
    let meshes = document.meshes.len();
    let (last_mesh, last_primitive) = DRACO_CURSOR.get();
    (0..=meshes).filter(|_| meshes > 0).find_map(|step| {
        let mesh = (last_mesh % meshes + step) % meshes;
        let primitives = &document.meshes.get(mesh)?.primitives;
        primitives.iter().enumerate().skip(if step == 0 { last_primitive } else { 0 }).find_map(|(at, primitive)| {
            let extension = draco_extension(primitive)?;
            let semantic = if primitive.indices == Some(accessor) {
                None
            } else {
                let packed = json_member(Some(extension), "attributes");
                Some(primitive.attributes.iter().find(|(name, index)| *index == accessor && json_member(packed, name).is_some())?.0.as_str())
            };
            DRACO_CURSOR.set((mesh, at));
            Some((primitive, semantic))
        })
    })
}
/// 📐️ What the accessors without data of their own declare in a document with packed primitives.
fn declared_draco_bytes(document: &GltfDocument) -> usize {
    if !document.meshes.iter().flat_map(|mesh| mesh.primitives.iter()).any(|primitive| draco_extension(primitive).is_some()) {
        return 0;
    }
    document.accessors.iter().filter(|accessor| accessor.buffer_view.is_none()).fold(0usize, |total, accessor| total.saturating_add(accessor.count.saturating_mul(element_size(accessor.component_type, accessor.kind).max(4))))
}
/// 🐲️ The unpacked mesh of a primitive, decoded once per distinct input and checked against the accessors.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn draco_mesh(document: &GltfDocument, buffers: &[Vec<u8>], primitive: &GltfPrimitive) -> Result<std::sync::Arc<DracoMesh>, DracoRefusal> {
    draco_mesh_with(&GltfReadContext::new(document), buffers, primitive)
}

/// 🐲️ Decodes Draco under this document-bound admission.
pub fn draco_mesh_with(reader: &GltfReadContext<'_>, buffers: &[Vec<u8>], primitive: &GltfPrimitive) -> Result<std::sync::Arc<DracoMesh>, DracoRefusal> {
    let document = reader.document;
    let extension = draco_extension(primitive).ok_or(DracoRefusal::Malformed("the primitive is not compressed"))?;
    if primitive.mode.unwrap_or(4) != 4 {
        return Err(DracoRefusal::Unsupported("primitive mode other than triangles"));
    }
    let view = json_index(json_member(Some(extension), "bufferView")).ok_or(DracoRefusal::Malformed("the extension names no bufferView"))?;
    let ids = draco_ids(extension);
    let accessor = |semantic: &str| primitive.attributes.iter().find(|(name, _)| name == semantic).and_then(|(_, accessor)| document.accessors.get(*accessor));
    let corners = primitive.indices.and_then(|indices| document.accessors.get(indices)).map(|indices| indices.count).filter(|count| count % 3 == 0).ok_or(DracoRefusal::Malformed("the primitive needs indices for whole triangles"))?;
    let points = ids.iter().find_map(|(semantic, _)| accessor(semantic)).map(|accessor| accessor.count).ok_or(DracoRefusal::Malformed("the extension packs no attribute of the primitive"))?;
    if reader.decoded_bytes() > MAX_DECODED_VIEW_BYTES {
        return Err(DracoRefusal::TooLarge);
    }
    let source = view_bytes_with(reader, buffers, view).map_err(|_| DracoRefusal::Malformed("the compressed bufferView cannot be read"))?;
    let limits = DracoLimits { triangles: corners / 3, points, bytes: MAX_DECODED_VIEW_BYTES };
    let mesh = unpack(&source, ids, limits)?;
    let typed = |attribute: &DracoAttribute, component_type: GltfComponentType| draco_component_type(attribute.component) == Some(component_type);
    if mesh.attributes.iter().any(|attribute| accessor(&attribute.semantic).is_some_and(|accessor| !typed(attribute, accessor.component_type))) {
        return Err(DracoRefusal::Malformed("an accessor has another component type than the compressed data"));
    }
    let described = mesh.indices.len() == corners && mesh.points == points && mesh.attributes.iter().all(|attribute| accessor(&attribute.semantic).is_none_or(|accessor| accessor.count == points && accessor.kind.components() == attribute.components));
    if !described {
        return Err(DracoRefusal::Malformed("the accessors do not describe the compressed mesh"));
    }
    Ok(mesh)
}
/// 🔠️ The accessor component type that holds a decoded component unchanged; glTF has none for signed 32 bit.
fn draco_component_type(component: DracoComponent) -> Option<GltfComponentType> {
    match component {
        DracoComponent::I8 => Some(GltfComponentType::Byte),
        DracoComponent::U8 => Some(GltfComponentType::UnsignedByte),
        DracoComponent::I16 => Some(GltfComponentType::Short),
        DracoComponent::U16 => Some(GltfComponentType::UnsignedShort),
        DracoComponent::I32 => None,
        DracoComponent::U32 => Some(GltfComponentType::UnsignedInt),
        DracoComponent::F32 => Some(GltfComponentType::Float),
    }
}
/// 🗜️ Decodes once per distinct input inside the shared budget of decompressed data: a decode may hold what the cache
/// leaves free, and the cache is emptied for one that needs more.
fn unpack(source: &[u8], ids: Vec<(String, u32)>, limits: DracoLimits) -> Result<std::sync::Arc<DracoMesh>, DracoRefusal> {
    DECOMPRESSIONS.with_borrow_mut(|cache| {
        if let Some(entry) = cache.draco.iter().rev().find(|entry| entry.source == source && entry.limits == limits && entry.ids == ids) {
            return entry.result.clone();
        }
        let mut result = draco::decode(source, &ids, &DracoLimits { bytes: limits.bytes.saturating_sub(cache.retained), ..limits });
        if cache.retained > 0 && matches!(result, Err(DracoRefusal::TooLarge)) {
            cache.clear();
            result = draco::decode(source, &ids, &limits);
        }
        let result = result.map(std::sync::Arc::new);
        let length = result.as_ref().map_or(0, |mesh| {
            mesh.attributes.iter().fold(mesh.indices.len().saturating_mul(4), |total, attribute| {
                total.saturating_add(attribute.values.len())
            })
        });
        if cache.reserve(source.len().saturating_add(length)) {
            cache.draco.push(DracoDecompression { ids, limits, source: source.to_vec(), result: result.clone() });
        }
        result
    })
}
/// 🔢️ The components of one accessor of an unpacked mesh.
fn draco_components(mesh: &DracoMesh, semantic: Option<&str>, count: usize, components: usize) -> Result<Vec<f64>, String> {
    let wrong = || "the accessor does not describe the compressed mesh".to_string();
    let Some(semantic) = semantic else {
        return if components == 1 && mesh.indices.len() == count { Ok(mesh.indices.iter().map(|index| f64::from(*index)).collect()) } else { Err(wrong()) };
    };
    let attribute = mesh.attributes.iter().find(|attribute| attribute.semantic == semantic).ok_or_else(wrong)?;
    if attribute.components != components || mesh.points != count {
        return Err(wrong());
    }
    Ok(attribute
        .values
        .chunks_exact(attribute.component.byte_size())
        .map(|bytes| match attribute.component {
            DracoComponent::I8 => f64::from(bytes[0] as i8),
            DracoComponent::U8 => f64::from(bytes[0]),
            DracoComponent::I16 => f64::from(i16::from_le_bytes([bytes[0], bytes[1]])),
            DracoComponent::U16 => f64::from(u16::from_le_bytes([bytes[0], bytes[1]])),
            DracoComponent::I32 => f64::from(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
            DracoComponent::U32 => f64::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
            DracoComponent::F32 => f64::from(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        })
        .collect())
}
//#endregion 🔖️Draco
//#endregion 🔖️AccessorModel
//#region 🔖️DocumentCodec
/// ✅️ Checks the asset's format compatibility, including documents with zero meshes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn validate_document(document: &GltfDocument) -> Result<(), String> {
    let mut version = GltfAssetVersionCheck::default();
    while !version.advance(&document.asset)? {}
    Ok(())
}
//#endregion 🔖️DocumentCodec
//#region 🔖️GlbContainer
pub const GLB_MAGIC: &[u8; 4] = b"glTF";
pub const GLB_VERSION: u32 = 2;
pub const CHUNK_TYPE_JSON: &[u8; 4] = b"JSON";
pub const CHUNK_TYPE_BIN: &[u8; 4] = b"BIN\0";
//#endregion 🔖️GlbContainer
//#region 🪢️TaxonomyMounts




//#endregion 🪢️TaxonomyMounts
pub use semio_s_artifact_stdio_gltf_model_v2_0::standards::v2_0::subsets::any::io::meshopt;
#[path = "💾️binary/🦀️.rs"]
pub mod binary;
#[path = "🔗️uri/🦀️.rs"]
mod uri;
#[path = "🌳️scene/🦀️.rs"]
mod scene;
#[path = "🎨️material/🦀️.rs"]
mod material;
pub use material::*;
pub use scene::*;
pub use uri::*;
pub mod text {
    pub use semio_s_artifact_stdio_gltf_model_v2_0::standards::v2_0::subsets::any::io::text::*;
    pub use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::schema::diff;
}

//#region 🔖️SceneGeometry
/// 🧊️ What the mesh windows draw: every triangle primitive of every mesh node reachable from the default scene (else every scene),
/// positions placed by the node hierarchy's world matrices, indices read through the accessors. Unresolved buffers and non-triangle modes draw nothing.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn scene_geometry(document: &GltfDocument, buffers: &[Vec<u8>]) -> (Vec<[f64; 3]>, Vec<u32>, Vec<[f64; 3]>) {
    let roots: Vec<usize> = match document.scene {
        Some(index) => document.scenes.get(index).map(|scene| scene.nodes.clone()).unwrap_or_default(),
        None => document.scenes.iter().flat_map(|scene| scene.nodes.iter().copied()).collect(),
    };
    let mut stack: Vec<(usize, GltfMatrix, usize)> = roots.into_iter().map(|root| (root, GLTF_IDENTITY_MATRIX, 0)).collect();
    let (mut positions, mut triangles) = (Vec::new(), Vec::new());
    while let Some((index, parent, depth)) = stack.pop() {
        let Some(node) = document.nodes.get(index) else { continue };
        if depth > document.nodes.len() {
            continue;
        }
        let world = multiply_matrices(&parent, &node_local_matrix(node));
        stack.extend(node.children.iter().map(|child| (*child, world, depth + 1)));
        let Some(mesh) = node.mesh.and_then(|mesh| document.meshes.get(mesh)) else { continue };
        for primitive in mesh.primitives.iter().filter(|primitive| primitive.mode.unwrap_or(4) == 4) {
            let Some(position) = primitive.attributes.iter().find(|(name, _)| name == "POSITION").map(|(_, accessor)| *accessor) else { continue };
            let Ok(decoded) = decode_accessor(document, buffers, position) else { continue };
            let base = positions.len() as u32;
            let count = decoded.components.len() / 3;
            positions.extend(decoded.components.chunks_exact(3).map(|point| transform_point(&world, [point[0], point[1], point[2]])));
            let indices: Vec<u32> = match primitive.indices.map(|accessor| decode_accessor(document, buffers, accessor)) {
                Some(Ok(indices)) => indices.components.iter().map(|value| *value as u32).collect(),
                Some(Err(_)) => continue,
                None => (0..count as u32).collect(),
            };
            triangles.extend(indices.chunks_exact(3).filter(|face| face.iter().all(|index| (*index as usize) < count)).flatten().map(|index| base + index));
        }
    }
    (positions, triangles, Vec::new())
}
//#endregion 🔖️SceneGeometry


#[cfg(test)]
mod read_context_tests {
    use super::*;

    #[test]
    fn aggregate_is_computed_once_per_document_context() {
        let document = GltfDocument::default();
        let first = GltfReadContext::new(&document);
        let second = GltfReadContext::new(&document);
        for _ in 0..100 { assert_eq!(first.decoded_bytes(), 0); }
        assert_eq!(first.calculations.get(), 1);
        assert_eq!(second.calculations.get(), 0);
        assert_eq!(second.decoded_bytes(), 0);
        assert_eq!(second.calculations.get(), 1);
    }

    #[test]
    fn retained_decompression_payloads_stay_within_the_shared_capacity() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🎬️scene-assembly/🧪️tests/🧫️fixtures/meshopt-budget.json")).unwrap();
        assert_eq!(law["cacheCapacity"].as_u64().unwrap() as usize, MAX_DECODED_VIEW_BYTES);
        for case in law["cacheCases"].as_array().unwrap() {
            let size = |name| case[name].as_u64().unwrap() as usize;
            let mut cache = DecompressionCache { meshopt: Vec::new(), draco: Vec::new(), retained: size("held") };
            if cache.retained > 0 {
                cache.meshopt.push(Decompression { count: 0, stride: 0, mode: String::new(), filter: String::new(), source: Vec::new(), result: Err(String::new()) });
            }
            assert_eq!(cache.reserve(size("payload")), case["kept"].as_bool().unwrap());
            assert_eq!(cache.retained, size("retained"));
            assert_eq!(!cache.meshopt.is_empty(), case["preserved"].as_bool().unwrap());
        }
    }
}
