//! 🧵️ Render bodies, decoded on demand: little-endian base64 vertex streams and expanded index lists of one primitive, and
//! the bytes of one image.

use super::GltfRenderMode;
use crate::standards::v2_0::subsets::any::io::{b64_encode, decode_accessor, decode_data_uri, decode_indices, view_bytes, GltfViewBytes};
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

fn integers(values: &[u32]) -> String {
    format!("{{\"u32\":\"{}\"}}", b64_encode(&values.iter().flat_map(|value| value.to_le_bytes()).collect::<Vec<_>>()))
}

pub(super) fn float_base64(values: &[f32]) -> String {
    b64_encode(&values.iter().flat_map(|value| value.to_le_bytes()).collect::<Vec<_>>())
}

fn buffer(values: &[f32]) -> String {
    format!("{{\"f32\":\"{}\"}}", float_base64(values))
}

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
    let mut members = vec![format!("\"mode\":\"{}\"", render.as_str()), format!("\"positions\":{}", buffer(&positions)), format!("\"indices\":{}", integers(&expand(mode, &indices, count)))];
    let mut member = |name: &str, values: Option<Vec<f32>>| {
        if let Some(values) = values {
            members.push(format!("\"{name}\":{}", buffer(&values)));
        }
    };
    member("normals", read("NORMAL", &[GltfAccessorType::Vec3]));
    member("tangents", read("TANGENT", &[GltfAccessorType::Vec4]));
    let texture_coordinates = |set: u64| read(&format!("TEXCOORD_{set}"), &[GltfAccessorType::Vec2]).unwrap_or_else(|| vec![0.0; count * 2]);
    member("uvs", (uv_sets(primitive) > 0).then(|| texture_coordinates(0)));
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
        members.push(format!("\"weights\":{}", buffer(&weights)));
    }
    if let Some(joints) = joints {
        members.push(format!("\"joints\":{}", integers(&joints.iter().map(|joint| *joint as u32).collect::<Vec<_>>())));
    }
    let sets: Vec<String> = (1..uv_sets(primitive)).map(|set| buffer(&texture_coordinates(set))).collect();
    if !sets.is_empty() {
        members.push(format!("\"uvSets\":[{}]", sets.join(",")));
    }
    if !primitive.targets.is_empty() {
        let mut zeros = 0usize;
        let morphs: Vec<String> = primitive
            .targets
            .iter()
            .map(|target| {
                let read = |semantic: &str| attribute(&target.0, semantic).and_then(|accessor| floats(document, buffers, accessor, &[GltfAccessorType::Vec3], count));
                let positions = read("POSITION").unwrap_or_else(|| {
                    zeros = zeros.saturating_add(count * 3);
                    if zeros <= crate::standards::v2_0::subsets::any::io::MAX_ZERO_FILLED_COMPONENTS { vec![0.0; count * 3] } else { Vec::new() }
                });
                match read("NORMAL") {
                    Some(normals) => format!("{{\"positions\":{},\"normals\":{}}}", buffer(&positions), buffer(&normals)),
                    None => format!("{{\"positions\":{}}}", buffer(&positions)),
                }
            })
            .collect();
        members.push(format!("\"morphs\":[{}]", morphs.join(",")));
    }
    Some(format!("{{{}}}", members.join(",")))
}

/// 🔮️ The mime type the leading bytes prove.
pub(super) fn sniffed_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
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

/// 🖼️ The encoded bytes and mime type of one image, from its bufferView or `data:` URI.
pub(super) fn image_bytes(snapshot: &GltfSnapshot, image: usize) -> Result<(GltfViewBytes<'_>, String), String> {
    let source = snapshot.document.images.get(image).ok_or("image index out of range")?;
    let (bytes, declared) = match (source.buffer_view, source.uri.as_deref()) {
        (Some(view), _) => (view_bytes(&snapshot.document, &snapshot.buffers, view)?, None),
        (None, Some(uri)) if uri.starts_with("data:") => (GltfViewBytes::Decoded(decode_data_uri(uri)?.into()), uri[5..].split([';', ',']).next().filter(|mime| !mime.is_empty())),
        (None, Some(uri)) => return Err(format!("image uri {uri:?} is external")),
        (None, None) => return Err("image has neither uri nor bufferView".into()),
    };
    let claimed = source.mime_type.as_deref().or(declared);
    if sniffed_mime(&bytes).is_none() && claimed.is_some_and(|mime| ["image/png", "image/jpeg", "image/webp", "image/ktx2"].contains(&mime)) {
        return Err("the data is not the image format it claims to be".into());
    }
    let mime = sniffed_mime(&bytes).or(claimed).ok_or("image format is unknown")?.to_string();
    Ok((bytes, mime))
}

/// 🏞️ The body `{ "image": { "mime", "base64" } }` of one image.
pub fn image_body_json(snapshot: &GltfSnapshot, image: usize) -> Option<String> {
    let (bytes, mime) = image_bytes(snapshot, image).ok()?;
    Some(format!("{{\"image\":{{\"mime\":{},\"base64\":\"{}\"}}}}", semio_framework_pack_json::to_json_string(&mime), b64_encode(&bytes)))
}

/// 📐️ Pixel size read from a PNG, JPEG or WebP header.
pub(super) fn image_size(bytes: &[u8]) -> Option<[u32; 2]> {
    let big = |at: usize, width: usize| bytes.get(at..at + width).map(|slice| slice.iter().fold(0u32, |value, byte| (value << 8) | u32::from(*byte)));
    let little = |at: usize, width: usize| bytes.get(at..at + width).map(|slice| slice.iter().rev().fold(0u32, |value, byte| (value << 8) | u32::from(*byte)));
    match sniffed_mime(bytes)? {
        "image/png" => Some([big(16, 4)?, big(20, 4)?]),
        "image/jpeg" => {
            let mut at = 2;
            while at + 4 <= bytes.len() {
                let marker = bytes[at + 1];
                if bytes[at] != 0xff {
                    return None;
                }
                if (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker) {
                    return Some([big(at + 7, 2)?, big(at + 5, 2)?]);
                }
                at += 2 + big(at + 2, 2)? as usize;
            }
            None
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
