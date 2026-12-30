//! 🧵️ Render bodies, decoded on demand: little-endian base64 vertex streams and expanded index lists of one primitive, and
//! the bytes of one image.

use super::GltfRenderMode;
use crate::standards::v2_0::subsets::any::io::{append_base64, decode_accessor, decode_data_uri, decode_indices, view_bytes, GltfViewBytes};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfDocument, GltfPrimitive};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;

pub(super) fn attribute(attributes: &[(String, usize)], semantic: &str) -> Option<usize> {
    attributes.iter().find(|(name, _)| name == semantic).map(|(_, accessor)| *accessor)
}

/// 🔢️ How many consecutive `TEXCOORD_n` sets a primitive carries.
pub(super) fn uv_sets(primitive: &GltfPrimitive) -> u64 {
    (0..64).find(|set| attribute(&primitive.attributes, &format!("TEXCOORD_{set}")).is_none()).unwrap_or(64)
}

pub(super) fn render_mode(mode: u64) -> Option<GltfRenderMode> {
    match mode {
        0 => Some(GltfRenderMode::Points),
        1..=3 => Some(GltfRenderMode::Lines),
        4..=6 => Some(GltfRenderMode::Triangles),
        _ => None,
    }
}

/// 🧮️ How many elements a primitive of `mode` draws from `count` indices.
pub(super) fn element_count(mode: u64, count: usize) -> usize {
    match mode {
        0 => count,
        1 => count / 2,
        2 if count > 1 => count,
        3 => count.saturating_sub(1),
        4 => count / 3,
        5 | 6 => count.saturating_sub(2),
        _ => 0,
    }
}

/// 🪢️ Strips, fans and loops as plain lists; elements with an index beyond `vertices` are left out.
pub(super) fn expand(mode: u64, indices: &[u32], vertices: usize) -> Vec<u32> {
    let count = element_count(mode, indices.len());
    let size = match mode {
        0 => 1,
        1..=3 => 2,
        _ => 3,
    };
    let mut out = Vec::with_capacity(count * size);
    for element in 0..count {
        let corners: [usize; 3] = match mode {
            0 => [element, 0, 0],
            1 => [2 * element, 2 * element + 1, 0],
            2 => [element, (element + 1) % indices.len(), 0],
            3 => [element, element + 1, 0],
            4 => [3 * element, 3 * element + 1, 3 * element + 2],
            5 => [element, element + 1 + element % 2, element + 2 - element % 2],
            _ => [element + 1, element + 2, 0],
        };
        let corners = &corners[..size];
        if corners.iter().all(|corner| (indices[*corner] as usize) < vertices) {
            out.extend(corners.iter().map(|corner| indices[*corner]));
        }
    }
    out
}

fn floats(document: &GltfDocument, buffers: &[Vec<u8>], accessor: usize, shapes: &[GltfAccessorType], count: usize) -> Option<Vec<f32>> {
    let shape = document.accessors.get(accessor).filter(|accessor| shapes.contains(&accessor.kind) && accessor.count == count)?.kind;
    let decoded = decode_accessor(document, buffers, accessor).ok()?;
    debug_assert_eq!(decoded.components.len(), count * shape.components());
    Some(decoded.components.iter().map(|value| Some(*value as f32).filter(|value| value.is_finite()).unwrap_or(0.0)).collect())
}

fn append_words(out: &mut String, words: impl ExactSizeIterator<Item = [u8; 4]>) {
    out.reserve(words.len().saturating_mul(4).div_ceil(3).saturating_mul(4));
    let mut bytes = [0u8; 12];
    let mut count = 0;
    for word in words {
        bytes[count..count + 4].copy_from_slice(&word);
        count += 4;
        if count == bytes.len() {
            append_base64(out, &bytes);
            count = 0;
        }
    }
    append_base64(out, &bytes[..count]);
}

fn append_word_buffer(out: &mut String, format: &str, words: impl ExactSizeIterator<Item = [u8; 4]>) {
    out.push_str("{\"");
    out.push_str(format);
    out.push_str(r#"":""#);
    append_words(out, words);
    out.push_str(r#""}"#);
}

pub(super) fn float_base64(values: &[f32]) -> String {
    let mut out = String::new();
    append_words(&mut out, values.iter().map(|value| value.to_le_bytes()));
    out
}

fn append_float_buffer(out: &mut String, values: &[f32]) {
    append_word_buffer(out, "f32", values.iter().map(|value| value.to_le_bytes()));
}

fn append_float_member(out: &mut String, field: &str, values: &[f32]) {
    out.push_str(r#",""#);
    out.push_str(field);
    out.push_str("\":");
    append_float_buffer(out, values);
}

#[cfg(test)]
#[path = "word-base64-tests.rs"]
mod word_base64_tests;

/// 🏋️ The four strongest of the eight influences of every vertex, their weights summing to one.
fn strongest(first: &(Vec<f32>, Vec<f32>), second: &(Vec<f32>, Vec<f32>)) -> (Vec<f32>, Vec<f32>) {
    let (mut joints, mut weights) = (Vec::with_capacity(first.0.len()), Vec::with_capacity(first.1.len()));
    for vertex in 0..first.0.len() / 4 {
        let mut influences: [(f32, f32); 8] = std::array::from_fn(|slot| {
            let (set, at) = (if slot < 4 { first } else { second }, vertex * 4 + slot % 4);
            (set.0[at], set.1[at].max(0.0))
        });
        influences.sort_by(|a, b| b.1.total_cmp(&a.1));
        let sum: f32 = influences[..4].iter().map(|influence| influence.1).sum();
        for (joint, weight) in &influences[..4] {
            joints.push(*joint);
            weights.push(if sum > 0.0 { weight / sum } else { 0.0 });
        }
    }
    (joints, weights)
}

/// 🕸️ The render body of one primitive as JSON; `None` when its positions or indices do not decode.
pub fn mesh_body_json(snapshot: &GltfSnapshot, mesh: usize, primitive: usize) -> Option<String> {
    let document = &snapshot.document;
    let buffers = &snapshot.buffers;
    let primitive = document.meshes.get(mesh)?.primitives.get(primitive)?;
    let mode = primitive.mode.unwrap_or(4);
    let render = render_mode(mode)?;
    let position = attribute(&primitive.attributes, "POSITION")?;
    let count = document.accessors.get(position)?.count;
    let positions = floats(document, buffers, position, &[GltfAccessorType::Vec3], count)?;
    let indices = match primitive.indices {
        Some(accessor) => decode_indices(document, buffers, accessor).ok()?,
        None => (0..u32::try_from(count).ok()?).collect(),
    };
    let read = |semantic: &str, shapes: &[GltfAccessorType]| attribute(&primitive.attributes, semantic).and_then(|accessor| floats(document, buffers, accessor, shapes, count));
    let mut json = format!(r#"{{"mode":"{}""#, render.as_str());
    append_float_member(&mut json, "positions", &positions);
    json.push_str(r#","indices":"#);
    append_word_buffer(&mut json, "u32", expand(mode, &indices, count).into_iter().map(u32::to_le_bytes));
    let mut member = |name: &str, values: Option<Vec<f32>>| {
        if let Some(values) = values {
            append_float_member(&mut json, name, &values);
        }
    };
    member("normals", read("NORMAL", &[GltfAccessorType::Vec3]));
    member("tangents", read("TANGENT", &[GltfAccessorType::Vec4]));
    let texture_coordinates = |set: u64| read(&format!("TEXCOORD_{set}"), &[GltfAccessorType::Vec2]).unwrap_or_else(|| vec![0.0; count * 2]);
    let uv_sets = uv_sets(primitive);
    member("uvs", (uv_sets > 0).then(|| texture_coordinates(0)));
    member("colors", read("COLOR_0", &[GltfAccessorType::Vec3, GltfAccessorType::Vec4]).map(|colors| if colors.len() == count * 3 { colors.chunks_exact(3).flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 1.0]).collect() } else { colors }));
    let set = |index: u64| Some((read(&format!("JOINTS_{index}"), &[GltfAccessorType::Vec4])?, read(&format!("WEIGHTS_{index}"), &[GltfAccessorType::Vec4])?));
    let (joints, weights) = match (set(0), set(1)) {
        (Some(first), Some(second)) => {
            let (joints, weights) = strongest(&first, &second);
            (Some(joints), Some(weights))
        }
        _ => (read("JOINTS_0", &[GltfAccessorType::Vec4]), read("WEIGHTS_0", &[GltfAccessorType::Vec4])),
    };
    if let Some(weights) = weights {
        append_float_member(&mut json, "weights", &weights);
    }
    if let Some(joints) = joints {
        json.push_str(r#","joints":"#);
        append_word_buffer(&mut json, "u32", joints.into_iter().map(|joint| (joint as u32).to_le_bytes()));
    }
    if uv_sets > 1 {
        json.push_str(r#","uvSets":["#);
        for set in 1..uv_sets {
            if set != 1 { json.push(','); }
            append_float_buffer(&mut json, &texture_coordinates(set));
        }
        json.push(']');
    }
    if !primitive.targets.is_empty() {
        let mut zeros = 0usize;
        json.push_str(r#","morphs":["#);
        for (index, target) in primitive.targets.iter().enumerate() {
            if index != 0 { json.push(','); }
            let read = |semantic: &str| attribute(&target.0, semantic).and_then(|accessor| floats(document, buffers, accessor, &[GltfAccessorType::Vec3], count));
            let positions = read("POSITION").unwrap_or_else(|| {
                zeros = zeros.saturating_add(count * 3);
                if zeros <= crate::standards::v2_0::subsets::any::io::MAX_ZERO_FILLED_COMPONENTS { vec![0.0; count * 3] } else { Vec::new() }
            });
            json.push_str(r#"{"positions":"#);
            append_float_buffer(&mut json, &positions);
            if let Some(normals) = read("NORMAL") {
                append_float_member(&mut json, "normals", &normals);
            }
            json.push('}');
        }
        json.push(']');
    }
    json.push('}');
    Some(json)
}

pub(super) const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// 🔮️ The mime type the leading bytes prove.
pub(super) fn sniffed_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(PNG_MAGIC) {
        Some("image/png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.len() > 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else if bytes.starts_with(b"\xabKTX 20\xbb\r\n\x1a\n") {
        Some("image/ktx2")
    } else {
        None
    }
}

/// 🗂️ The storage borrowed or owned for the duration of one image operation.
pub enum ImageBytes<'a> {
    View(GltfViewBytes<'a>),
    Inline(Vec<u8>),
}

impl std::ops::Deref for ImageBytes<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::View(bytes) => bytes,
            Self::Inline(bytes) => bytes,
        }
    }
}

/// 🖼️ The encoded bytes and mime type of one image, from its bufferView or `data:` URI.
pub(super) fn image_bytes(snapshot: &GltfSnapshot, image: usize) -> Result<(ImageBytes<'_>, String), String> {
    let source = snapshot.document.images.get(image).ok_or("image index out of range")?;
    let (bytes, declared) = match (source.buffer_view, source.uri.as_deref()) {
        (Some(view), _) => (ImageBytes::View(view_bytes(&snapshot.document, &snapshot.buffers, view)?), None),
        (None, Some(uri)) if uri.starts_with("data:") => (ImageBytes::Inline(decode_data_uri(uri)?), uri[5..].split([';', ',']).next().filter(|mime| !mime.is_empty())),
        (None, Some(uri)) => return Err(format!("image uri {uri:?} is external")),
        (None, None) => return Err("image has neither uri nor bufferView".into()),
    };
    let claimed = source.mime_type.as_deref().or(declared);
    let sniffed = sniffed_mime(&bytes);
    if sniffed.is_none() && claimed.is_some_and(|mime| ["image/png", "image/jpeg", "image/webp", "image/ktx2"].contains(&mime)) {
        return Err("the data is not the image format it claims to be".into());
    }
    let mime = sniffed.or(claimed).ok_or("image format is unknown")?.to_string();
    Ok((bytes, mime))
}

/// 🏞️ The body `{ "image": { "mime", "base64" } }` of one image.
pub fn image_body_json(snapshot: &GltfSnapshot, image: usize) -> Option<String> {
    let (mut bytes, mut mime) = image_bytes(snapshot, image).ok()?;
    if mime == "image/ktx2" {
        (bytes, mime) = (ImageBytes::Inline(super::preview::png(&bytes).ok()?.to_vec()), "image/png".to_string());
    }
    let mime = semio_framework_pack_json::to_json_string(&mime);
    const HEAD: &str = r#"{"image":{"mime":"#;
    const BODY: &str = r#","base64":""#;
    const TAIL: &str = r#""}}"#;
    let mut json = String::with_capacity(HEAD.len() + mime.len() + BODY.len() + bytes.len().div_ceil(3) * 4 + TAIL.len());
    json.push_str(HEAD);
    json.push_str(&mime);
    json.push_str(BODY);
    append_base64(&mut json, &bytes);
    json.push_str(TAIL);
    Some(json)
}

/// 🟨 Dimensions from the first frame header in [JPEG T.81](https://www.w3.org/Graphics/JPEG/itu-t81.pdf#page=35).
fn jpeg_size(bytes: &[u8]) -> Option<[u32; 2]> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        let marker = loop {
            at += 1;
            let byte = *bytes.get(at)?;
            if byte != 0xff {
                break byte;
            }
        };
        at += 1;
        match marker {
            0 | 0xd8..=0xda => return None,
            1 | 0xd0..=0xd7 => continue,
            _ => {}
        }
        let length = usize::from(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
        if length < 2 {
            return None;
        }
        let end = at.checked_add(length)?;
        let segment = bytes.get(at..end)?;
        if (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker) {
            let components = usize::from(*segment.get(7)?);
            if components == 0 || length != 8 + 3 * components {
                return None;
            }
            let height = u32::from(u16::from_be_bytes([segment[3], segment[4]]));
            let width = u32::from(u16::from_be_bytes([segment[5], segment[6]]));
            return (width != 0 && height != 0).then_some([width, height]);
        }
        at = end;
    }
}

/// 📐️ Pixel size from PNG, JPEG, WebP or the [KTX2 header](https://registry.khronos.org/KTX/specs/2.0/ktxspec.v2.html).
pub(super) fn image_size(bytes: &[u8]) -> Option<[u32; 2]> {
    let big = |at: usize, width: usize| bytes.get(at..at + width).map(|slice| slice.iter().fold(0u32, |value, byte| (value << 8) | u32::from(*byte)));
    let little = |at: usize, width: usize| bytes.get(at..at + width).map(|slice| slice.iter().rev().fold(0u32, |value, byte| (value << 8) | u32::from(*byte)));
    match sniffed_mime(bytes)? {
        "image/png" => Some([big(16, 4)?, big(20, 4)?]),
        "image/jpeg" => jpeg_size(bytes),
        "image/ktx2" if bytes.len() >= 80 => {
            let width = little(20, 4)?;
            let height = little(24, 4)?;
            (width > 0 && height > 0).then_some([width, height])
        }
        "image/webp" => match bytes.get(12..16)? {
            b"VP8X" => Some([little(24, 3)? + 1, little(27, 3)? + 1]),
            b"VP8L" => little(21, 4).map(|bits| [(bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1]),
            b"VP8 " => Some([little(26, 2)? & 0x3fff, little(28, 2)? & 0x3fff]),
            _ => None,
        },
        _ => None,
    }
}
