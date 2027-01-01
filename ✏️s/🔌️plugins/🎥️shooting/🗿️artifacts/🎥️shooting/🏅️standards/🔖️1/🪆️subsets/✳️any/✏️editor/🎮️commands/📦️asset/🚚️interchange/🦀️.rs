//! 🚚️ Turns the common mesh files into the GLB `data:` URL the asset pipeline stores: glTF is Y-up in metres, OBJ is read as that,
//! STL as Z-up millimetres and PLY as Z-up metres. Objects, groups and `solid`s become named nodes, `usemtl` becomes named materials.

use std::collections::HashMap;

use replication::{ByteReference, StoredReference};
use semio_framework_mesh_engine::face_triangulation::{triangulate_face, TriangulationRefusal};
use semio_framework_pack_json::{json, parse, to_string, JsonMemberPolicy, Value};
use semio_framework_value::bytes::{decode_base64, encode_base64};
use semio_s_artifact_shooting_shooting_inferences::ShootingSnapshot;

const GLB_URL_PREFIX: &str = "data:model/gltf-binary;base64,";
const STL_METRES_PER_UNIT: f64 = 0.001;

/// 🧊️ The formats a model file is read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelFormat {
    Glb,
    Gltf,
    Obj,
    Stl,
    Ply,
}

impl ModelFormat {
    pub const ALL: [(Self, &'static str); 5] = [(Self::Glb, ".glb"), (Self::Gltf, ".gltf"), (Self::Obj, ".obj"), (Self::Stl, ".stl"), (Self::Ply, ".ply")];
}

/// 🚫️ Why a file is not stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelFault {
    Unsupported,
    /// 💔️ Damaged or incomplete, with the text line when the format has lines.
    Malformed(Option<usize>),
    /// 🔗️ The file the model needs beside itself.
    External(String),
    Empty,
    TooLarge,
}

/// 📦️ A readable model: the URL to store and the format of the file it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedModel {
    pub url: String,
    pub format: Option<ModelFormat>,
}

const DAMAGED: ModelFault = ModelFault::Malformed(None);

/// 🏷️ `name` without the extension of a supported format.
pub fn model_stem(name: &str) -> &str {
    ModelFormat::ALL.iter().find_map(|(_, extension)| name.len().checked_sub(extension.len()).filter(|&end| name.get(end..).is_some_and(|tail| tail.eq_ignore_ascii_case(extension))).map(|end| &name[..end])).unwrap_or(name)
}

/// 🧾️ The fault the browser found in a file it did not store, spelled `<fault>[:<line or file>]` after `semio-refused:`.
fn stated_fault(statement: &str) -> ModelFault {
    let (fault, detail) = statement.split_once(':').unwrap_or((statement, ""));
    match fault {
        "unsupported" => ModelFault::Unsupported,
        "external" => ModelFault::External(detail.to_string()),
        "empty" => ModelFault::Empty,
        "too-large" => ModelFault::TooLarge,
        _ => ModelFault::Malformed(detail.parse().ok()),
    }
}

fn names_byte_file(url: &str) -> bool {
    url.strip_prefix("semio-blob:").and_then(StoredReference::parse).is_some_and(|references| matches!(references.as_slice(), [StoredReference::Bytes(_)]))
}

/// 🗂️ The exact byte files named by the held Shooting snapshot, ordered and deduplicated.
pub fn snapshot_byte_references(snapshot: &ShootingSnapshot) -> Result<Vec<ByteReference>, ModelFault> {
    let mut references = Vec::new();
    for asset in &snapshot.assets {
        let Some(line) = asset.url.strip_prefix("semio-blob:") else { continue };
        match StoredReference::parse(line).as_deref() {
            Some([StoredReference::Bytes(reference)]) => references.push(*reference),
            _ => return Err(DAMAGED),
        }
    }
    references.sort_unstable();
    references.dedup();
    Ok(references)
}

/// 📥️ Reads `payload`, a `data:` URL of a file called `name`. A GLB is checked and kept as it is, every other format is converted to
/// at most `maximum_bytes` of GLB. A `semio-blob:` URL names a GLB the browser has checked or converted, and passes unread like a
/// path or web address; `semio-refused:` states why the browser stored nothing. The format is the one `name` states.
pub fn import_model(name: &str, payload: &str, maximum_bytes: usize) -> Result<ImportedModel, ModelFault> {
    let named = named_format(name);
    if let Some(statement) = payload.strip_prefix("semio-refused:") {
        return Err(stated_fault(statement));
    }
    let Some(data) = payload.strip_prefix("data:") else {
        return if names_byte_file(payload) || payload.starts_with('/') || payload.contains("://") { Ok(ImportedModel { url: payload.to_string(), format: named }) } else { Err(DAMAGED) };
    };
    let (media, text) = data.split_once(";base64,").ok_or(DAMAGED)?;
    let text = text.trim();
    let encoded_limit = maximum_bytes.div_ceil(3).saturating_mul(4);
    if text.len() > encoded_limit { return Err(ModelFault::TooLarge); }
    let bytes = decode_base64(text).map_err(|_| DAMAGED)?;
    if bytes.len() > maximum_bytes { return Err(ModelFault::TooLarge); }
    let format = if media == "model/gltf-binary" && bytes.starts_with(b"glTF") { ModelFormat::Glb } else { model_format(name, media, &bytes).ok_or(ModelFault::Unsupported)? };
    let glb = match format {
        ModelFormat::Glb => {
            let (document, binary) = read_glb(&bytes)?;
            check_document(&document, &binary)?;
            return Ok(ImportedModel { url: payload.to_string(), format: named.or(Some(format)) });
        }
        ModelFormat::Gltf => pack_gltf(&bytes)?,
        ModelFormat::Obj => read_obj(&bytes)?.write()?,
        ModelFormat::Stl => read_stl(&bytes)?.write()?,
        ModelFormat::Ply => read_ply(&bytes)?.write()?,
    };
    if glb.len() > maximum_bytes {
        return Err(ModelFault::TooLarge);
    }
    Ok(ImportedModel { url: format!("{GLB_URL_PREFIX}{}", encode_base64(&glb)), format: named.or(Some(format)) })
}

fn named_format(name: &str) -> Option<ModelFormat> {
    ModelFormat::ALL.iter().find(|(_, extension)| name.len() > extension.len() && name.to_ascii_lowercase().ends_with(extension)).map(|(format, _)| *format)
}

fn model_format(name: &str, media: &str, bytes: &[u8]) -> Option<ModelFormat> {
    let declared = match media {
        "model/gltf-binary" => Some(ModelFormat::Glb),
        "model/gltf+json" => Some(ModelFormat::Gltf),
        "model/obj" => Some(ModelFormat::Obj),
        "model/stl" => Some(ModelFormat::Stl),
        "model/ply" => Some(ModelFormat::Ply),
        _ => None,
    };
    named_format(name).or(declared).or_else(|| {
        let start = bytes.trim_ascii_start();
        if bytes.starts_with(b"glTF") {
            Some(ModelFormat::Glb)
        } else if bytes.starts_with(b"ply\n") || bytes.starts_with(b"ply\r") {
            Some(ModelFormat::Ply)
        } else if start.starts_with(b"{") {
            Some(ModelFormat::Gltf)
        } else if start.starts_with(b"solid") || binary_stl_bytes(bytes) == Some(bytes.len()) {
            Some(ModelFormat::Stl)
        } else {
            bytes.split(|&byte| byte == b'\n').any(|line| line.starts_with(b"v ")).then_some(ModelFormat::Obj)
        }
    })
}

//#region 🔖️Gltf
fn read_json(bytes: &[u8]) -> Result<Value, ModelFault> {
    let text = std::str::from_utf8(bytes).map_err(|_| DAMAGED)?;
    parse(text.trim_start_matches('\u{feff}'), JsonMemberPolicy::Reject).map_err(|_| DAMAGED)
}

fn read_glb(bytes: &[u8]) -> Result<(Value, &[u8]), ModelFault> {
    let word = |at: usize| bytes.get(at..at + 4).map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]) as usize).ok_or(DAMAGED);
    if !bytes.starts_with(b"glTF") || word(4)? != 2 || word(8)? != bytes.len() || bytes.get(16..20) != Some(b"JSON") {
        return Err(DAMAGED);
    }
    let end = word(12)?.checked_add(20).ok_or(DAMAGED)?;
    let document = read_json(bytes.get(20..end).ok_or(DAMAGED)?)?;
    let binary = if end == bytes.len() {
        &[][..]
    } else {
        let length = word(end)?;
        if bytes.get(end + 4..end + 8) != Some(b"BIN\0") {
            return Err(DAMAGED);
        }
        bytes.get(end + 8..(end + 8).checked_add(length).ok_or(DAMAGED)?).ok_or(DAMAGED)?
    };
    Ok((document, binary))
}

fn write_glb(document: &Value, binary: &[u8]) -> Vec<u8> {
    let mut text = to_string(document).into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let body = binary.len().next_multiple_of(4);
    let total = 20 + text.len() + if body == 0 { 0 } else { 8 + body };
    let mut glb = Vec::with_capacity(total);
    glb.extend_from_slice(b"glTF");
    for word in [2, total as u32, text.len() as u32] {
        glb.extend_from_slice(&word.to_le_bytes());
    }
    glb.extend_from_slice(b"JSON");
    glb.extend_from_slice(&text);
    if body != 0 {
        glb.extend_from_slice(&(body as u32).to_le_bytes());
        glb.extend_from_slice(b"BIN\0");
        glb.extend_from_slice(binary);
        glb.resize(total, 0);
    }
    glb
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

fn number(value: &Value, key: &str) -> Result<usize, ModelFault> {
    value.get(key).map_or(Ok(0), |value| value.as_u64().and_then(|value| usize::try_from(value).ok()).ok_or(DAMAGED))
}

fn external(uri: &str) -> ModelFault {
    ModelFault::External(uri.chars().take(80).collect())
}

fn data_uri(uri: &str) -> Result<(&str, Vec<u8>), ModelFault> {
    let (media, text) = uri.strip_prefix("data:").ok_or_else(|| external(uri))?.split_once(";base64,").ok_or(DAMAGED)?;
    Ok((media, decode_base64(text).map_err(|_| DAMAGED)?))
}

/// 📦️ Recognizes the bounded envelope of a native BRep source carrier.
fn is_brep_source_carrier(bytes: &[u8]) -> bool {
    if bytes.len() < 13 || !bytes.starts_with(b"SBRP\x01") || !matches!(bytes[5], 1 | 2) || !matches!(bytes[6], 1 | 2) { return false; }
    let id_len = u16::from_le_bytes([bytes[7], bytes[8]]) as usize;
    let pack_len = u32::from_le_bytes([bytes[9], bytes[10], bytes[11], bytes[12]]) as usize;
    let Some(end) = 13usize.checked_add(id_len) else { return false };
    if !(1..=1024).contains(&id_len) || !(1..=4 * 1024 * 1024).contains(&pack_len) || end.checked_add(pack_len) != Some(bytes.len()) { return false; }
    let Some(id) = bytes.get(13..end).and_then(|id| std::str::from_utf8(id).ok()) else { return false };
    !id.trim().is_empty() && id.chars().count() <= 256
}

/// 📎️ Checks that a large source view is plain and contains a bounded carrier.
fn is_large_brep_view(view: &Value, document: &Value, binary: &[u8]) -> bool {
    if view.as_object().is_none() || view.get("byteStride").is_some() || view.get("buffer").is_none() || number(view, "buffer") != Ok(0) { return false; }
    if let Some(extensions) = view.get("extensions") {
        if extensions.as_object().is_none() || extensions.get("EXT_meshopt_compression").is_some() { return false; }
    }
    if list(document, "buffers").first().is_none_or(|buffer| buffer.get("uri").is_some()) { return false; }
    let (Ok(start), Ok(length)) = (number(view, "byteOffset"), number(view, "byteLength")) else { return false };
    start.checked_add(length).and_then(|end| binary.get(start..end)).is_some_and(is_brep_source_carrier)
}

/// 🔎️ Every reference of a glTF document stays inside it and there is something to draw.
fn check_document(document: &Value, binary: &[u8]) -> Result<(), ModelFault> {
    if !document.get("asset").and_then(|asset| asset.get("version")).and_then(Value::as_str).is_some_and(|version| version.starts_with("2.")) {
        return Err(DAMAGED);
    }
    for entry in list(document, "buffers").iter().chain(list(document, "images")) {
        if let Some(uri) = entry.get("uri").and_then(Value::as_str).filter(|uri| !uri.starts_with("data:")) {
            return Err(external(uri));
        }
    }
    let mut buffers = Vec::new();
    for (index, buffer) in list(document, "buffers").iter().enumerate() {
        let length = number(buffer, "byteLength")?;
        if buffer.get("uri").is_none() && (index != 0 || length > binary.len()) {
            return Err(DAMAGED);
        }
        buffers.push(length);
    }
    let mut views = Vec::new();
    for view in list(document, "bufferViews") {
        let length = number(view, "byteLength")?;
        let end = number(view, "byteOffset")?.checked_add(length).ok_or(DAMAGED)?;
        if buffers.get(number(view, "buffer")?).is_none_or(|&buffer| end > buffer) {
            return Err(DAMAGED);
        }
        views.push((length, number(view, "byteStride")?));
    }
    for name in ["SEMIO_brep", "SEMIO_brep_topology"] {
        if let Some(extension) = document.get("extensions").and_then(|extensions| extensions.get(name)) {
            let index = extension.get("bufferView").and_then(Value::as_u64).and_then(|index| usize::try_from(index).ok()).ok_or(DAMAGED)?;
            let &(length, stride) = views.get(index).ok_or(DAMAGED)?;
            if length == 0 || stride != 0 { return Err(DAMAGED); }
            if length > 262_144 {
                let view = list(document, "bufferViews").get(index).ok_or(DAMAGED)?;
                if name != "SEMIO_brep" || !is_large_brep_view(view, document, binary) { return Err(DAMAGED); }
            }
        }
    }
    let accessors = list(document, "accessors");
    for accessor in accessors {
        if accessor.get("bufferView").is_none() {
            continue;
        }
        let &(length, stride) = views.get(number(accessor, "bufferView")?).ok_or(DAMAGED)?;
        let component = match number(accessor, "componentType")? {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => return Err(DAMAGED),
        };
        let components = match accessor.get("type").and_then(Value::as_str) {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4" | "MAT2") => 4,
            Some("MAT3") => 9,
            Some("MAT4") => 16,
            _ => return Err(DAMAGED),
        };
        let size = component * components;
        let count = number(accessor, "count")?;
        let end = count.checked_sub(1).and_then(|steps| steps.checked_mul(stride.max(size))).and_then(|end| end.checked_add(size)).and_then(|end| end.checked_add(number(accessor, "byteOffset").ok()?));
        if end.is_none_or(|end| end > length) {
            return Err(DAMAGED);
        }
    }
    let mut drawn = false;
    for primitive in list(document, "meshes").iter().flat_map(|mesh| list(mesh, "primitives")) {
        let attributes = primitive.get("attributes").and_then(Value::as_object).ok_or(DAMAGED)?;
        for reference in attributes.iter().map(|(_, value)| value).chain(primitive.get("indices")) {
            if reference.as_u64().is_none_or(|index| index >= accessors.len() as u64) {
                return Err(DAMAGED);
            }
        }
        drawn |= attributes.get("POSITION").is_some();
    }
    if drawn { Ok(()) } else { Err(ModelFault::Empty) }
}

/// 🧳️ A `.gltf` with embedded data as one GLB: its buffers and images move into the binary chunk.
fn pack_gltf(bytes: &[u8]) -> Result<Vec<u8>, ModelFault> {
    let mut document = read_json(bytes)?;
    let mut binary = Vec::new();
    let mut bases = Vec::new();
    for buffer in list(&document, "buffers") {
        let uri = buffer.get("uri").and_then(Value::as_str).ok_or(DAMAGED)?;
        let (_, data) = data_uri(uri)?;
        let length = number(buffer, "byteLength")?;
        binary.resize(binary.len().next_multiple_of(4), 0);
        bases.push((binary.len(), length));
        binary.extend_from_slice(data.get(..length).ok_or(DAMAGED)?);
    }
    let mut views = Vec::new();
    for view in list(&document, "bufferViews") {
        let &(base, length) = bases.get(number(view, "buffer")?).ok_or(DAMAGED)?;
        let offset = number(view, "byteOffset")?;
        if offset.checked_add(number(view, "byteLength")?).is_none_or(|end| end > length) {
            return Err(DAMAGED);
        }
        let mut view = view.as_object().ok_or(DAMAGED)?.clone();
        view.insert("buffer", json!(0u64));
        view.insert("byteOffset", json!((base + offset) as u64));
        views.push(Value::Object(view));
    }
    let mut images = Vec::new();
    for image in list(&document, "images") {
        let mut image = image.as_object().ok_or(DAMAGED)?.clone();
        if let Some(uri) = image.get("uri").and_then(Value::as_str) {
            let (media, data) = data_uri(uri)?;
            let media = media.to_string();
            binary.resize(binary.len().next_multiple_of(4), 0);
            images.push((views.len(), media));
            views.push(json!({ "buffer": 0u64, "byteOffset": (binary.len() as u64), "byteLength": (data.len() as u64) }));
            binary.extend_from_slice(&data);
            image.remove("uri");
        } else {
            images.push((usize::MAX, String::new()));
        }
    }
    let root = document.as_object_mut().ok_or(DAMAGED)?;
    if let Some(entries) = root.get_mut("images").and_then(Value::as_array_mut) {
        for (entry, (view, media)) in entries.iter_mut().zip(images) {
            let Some(entry) = entry.as_object_mut().filter(|_| view != usize::MAX) else { continue };
            entry.remove("uri");
            entry.insert("bufferView", json!(view as u64));
            entry.insert("mimeType", json!(media));
        }
    }
    if !binary.is_empty() {
        root.insert("buffers", Value::Array(vec![json!({ "byteLength": (binary.len() as u64) })]));
        root.insert("bufferViews", Value::Array(views));
    }
    check_document(&document, &binary)?;
    Ok(write_glb(&document, &binary))
}
//#endregion 🔖️Gltf

//#region 🔖️Scene
const TRIANGLES: u64 = 4;
const LINES: u64 = 1;

#[derive(Default)]
struct Surface {
    material: usize,
    mode: u64,
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    has_uv: bool,
    colors: Vec<[f32; 3]>,
    indices: Vec<u32>,
    corners: HashMap<[u32; 3], u32>,
}

impl Surface {
    fn corner(&mut self, key: [u32; 3], point: [f32; 3], normal: Option<[f32; 3]>, uv: Option<[f32; 2]>, color: Option<[f32; 3]>) {
        let next = self.points.len() as u32;
        let index = *self.corners.entry(key).or_insert(next);
        if index == next {
            self.points.push(point);
            self.normals.extend(normal);
            if uv.is_some() && !self.has_uv {
                self.uvs.resize(next as usize, [0.0, 0.0]);
                self.has_uv = true;
            }
            if self.has_uv { self.uvs.push(uv.unwrap_or([0.0, 0.0])); }
            self.colors.extend(color);
        }
        self.indices.push(index);
    }
}

struct Part {
    name: String,
    surfaces: Vec<Surface>,
}

struct Scene {
    parts: Vec<Part>,
    materials: Vec<String>,
}

impl Scene {
    fn new() -> Self {
        Self { parts: Vec::new(), materials: vec![String::new()] }
    }

    fn material(&mut self, name: &str) -> usize {
        self.materials.iter().position(|known| known == name).unwrap_or_else(|| {
            self.materials.push(name.to_string());
            self.materials.len() - 1
        })
    }

    fn surface(&mut self, name: &str, material: usize, mode: u64) -> &mut Surface {
        let part = match self.parts.iter().rposition(|part| part.name == name) {
            Some(part) => part,
            None => {
                self.parts.push(Part { name: name.to_string(), surfaces: Vec::new() });
                self.parts.len() - 1
            }
        };
        let surfaces = &mut self.parts[part].surfaces;
        let surface = match surfaces.iter().position(|surface| surface.material == material && surface.mode == mode) {
            Some(surface) => surface,
            None => {
                surfaces.push(Surface { material, mode, ..Surface::default() });
                surfaces.len() - 1
            }
        };
        &mut surfaces[surface]
    }

    fn write(mut self) -> Result<Vec<u8>, ModelFault> {
        for part in &mut self.parts {
            part.surfaces.retain(|surface| !surface.indices.is_empty());
        }
        self.parts.retain(|part| !part.surfaces.is_empty());
        if self.parts.is_empty() {
            return Err(ModelFault::Empty);
        }
        let mut binary = Vec::new();
        let (mut views, mut accessors, mut meshes, mut nodes) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut add = |data: &[u8], target: u64, mut accessor: semio_framework_pack_json::Object| {
            accessor.insert("bufferView", json!(views.len() as u64));
            views.push(json!({ "buffer": 0u64, "byteOffset": (binary.len() as u64), "byteLength": (data.len() as u64), "target": target }));
            binary.extend_from_slice(data);
            accessors.push(Value::Object(accessor));
            accessors.len() as u64 - 1
        };
        for part in &self.parts {
            let mut primitives = Vec::new();
            for surface in &part.surfaces {
                let mut low = [f32::MAX; 3];
                let mut high = [f32::MIN; 3];
                for point in &surface.points {
                    for axis in 0..3 {
                        low[axis] = low[axis].min(point[axis]);
                        high[axis] = high[axis].max(point[axis]);
                    }
                }
                let bytes = |points: &[[f32; 3]]| points.iter().flatten().flat_map(|value| value.to_le_bytes()).collect::<Vec<u8>>();
                let vectors = |count: usize| json!({ "componentType": 5126u64, "count": (count as u64), "type": "VEC3" }).as_object().cloned().unwrap_or_default();
                let mut position = vectors(surface.points.len());
                position.insert("min", Value::Array(low.iter().map(|&value| json!(f64::from(value))).collect()));
                position.insert("max", Value::Array(high.iter().map(|&value| json!(f64::from(value))).collect()));
                let mut attributes = semio_framework_pack_json::Object::new();
                attributes.insert("POSITION", json!(add(&bytes(&surface.points), 34962, position)));
                if surface.normals.len() == surface.points.len() {
                    attributes.insert("NORMAL", json!(add(&bytes(&surface.normals), 34962, vectors(surface.normals.len()))));
                }
                if surface.colors.len() == surface.points.len() {
                    attributes.insert("COLOR_0", json!(add(&bytes(&surface.colors), 34962, vectors(surface.colors.len()))));
                }
                if surface.has_uv {
                    let uv_bytes: Vec<u8> = surface.uvs.iter().flatten().flat_map(|value| value.to_le_bytes()).collect();
                    let uv_accessor = json!({ "componentType": 5126u64, "count": (surface.uvs.len() as u64), "type": "VEC2" }).as_object().cloned().unwrap_or_default();
                    attributes.insert("TEXCOORD_0", json!(add(&uv_bytes, 34962, uv_accessor)));
                }
                let indices: Vec<u8> = surface.indices.iter().flat_map(|index| index.to_le_bytes()).collect();
                let scalars = json!({ "componentType": 5125u64, "count": (surface.indices.len() as u64), "type": "SCALAR" }).as_object().cloned().unwrap_or_default();
                let indices = add(&indices, 34963, scalars);
                primitives.push(json!({ "attributes": (Value::Object(attributes)), "indices": indices, "material": (surface.material as u64), "mode": (surface.mode) }));
            }
            let mut mesh = semio_framework_pack_json::Object::new();
            let mut node = semio_framework_pack_json::Object::new();
            node.insert("mesh", json!(meshes.len() as u64));
            if !part.name.is_empty() {
                node.insert("name", json!(part.name.clone()));
                if self.parts.len() > 1 || part.surfaces.iter().all(|surface| surface.material == part.surfaces[0].material) {
                    mesh.insert("name", json!(part.name.clone()));
                }
            }
            mesh.insert("primitives", Value::Array(primitives));
            meshes.push(Value::Object(mesh));
            nodes.push(Value::Object(node));
        }
        let colored = self.parts.iter().any(|part| part.surfaces.iter().any(|surface| !surface.colors.is_empty()));
        let materials = self
            .materials
            .iter()
            .map(|name| {
                let base = if colored { 1.0 } else { 0.8 };
                let mut material = json!({ "doubleSided": true, "pbrMetallicRoughness": { "baseColorFactor": [base, base, base, 1.0], "metallicFactor": 0.0, "roughnessFactor": 1.0 } }).as_object().cloned().unwrap_or_default();
                if !name.is_empty() {
                    material.insert("name", json!(name.clone()));
                }
                Value::Object(material)
            })
            .collect();
        let document = json!({
            "asset": { "version": "2.0" },
            "scene": 0u64,
            "scenes": [{ "nodes": (Value::Array((0..nodes.len() as u64).map(|node| json!(node)).collect())) }],
            "nodes": (Value::Array(nodes)),
            "meshes": (Value::Array(meshes)),
            "materials": (Value::Array(materials)),
            "accessors": (Value::Array(accessors)),
            "bufferViews": (Value::Array(views)),
            "buffers": [{ "byteLength": (binary.len() as u64) }]
        });
        Ok(write_glb(&document, &binary))
    }
}

fn finite(value: f64) -> Option<f32> {
    Some(value as f32).filter(|value| value.is_finite())
}

/// 🧭️ A Z-up point in glTF's Y-up frame.
fn from_z_up([x, y, z]: [f64; 3], scale: f64) -> Option<[f32; 3]> {
    Some([finite(x * scale)?, finite(z * scale)?, finite(-y * scale)?])
}

fn unit([x, y, z]: [f32; 3]) -> Option<[f32; 3]> {
    let length = (x * x + y * y + z * z).sqrt();
    (length.is_finite() && length > 0.0).then(|| [x / length, y / length, z / length])
}

/// 🔺️ The triangles of one face; a face without area has none, a self-intersecting one is refused.
fn triangles(corners: &[[f32; 3]]) -> Option<Vec<[u32; 3]>> {
    if corners.len() == 3 {
        return Some(vec![[0, 1, 2]]);
    }
    let corners: Vec<[f64; 3]> = corners.iter().map(|corner| corner.map(f64::from)).collect();
    match triangulate_face(&corners, &[]) {
        Err(TriangulationRefusal::Degenerate) => Some(Vec::new()),
        triangles => triangles.ok(),
    }
}

fn triple<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<[f64; 3]> {
    let mut next = || words.next()?.parse::<f64>().ok().filter(|value| value.is_finite());
    Some([next()?, next()?, next()?])
}
//#endregion 🔖️Scene

//#region 🔖️Obj
/// 🔢️ A 1-based or end-relative OBJ index among `count` records.
fn obj_index(word: &str, count: usize) -> Option<usize> {
    let raw: i64 = word.parse().ok()?;
    let index = if raw > 0 { raw - 1 } else if raw < 0 { i64::try_from(count).ok()? + raw } else { return None };
    usize::try_from(index).ok().filter(|&index| index < count)
}

fn read_obj(bytes: &[u8]) -> Result<Scene, ModelFault> {
    if bytes.contains(&0) {
        return Err(DAMAGED);
    }
    let text = String::from_utf8_lossy(bytes);
    let mut scene = Scene::new();
    let (mut points, mut normals, mut uvs) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 3]>::new(), Vec::<[f32; 2]>::new());
    let (mut object, mut group, mut material) = (String::new(), String::new(), 0);
    let mut held = String::new();
    for (number, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        if let Some(head) = line.strip_suffix('\\') {
            held.push_str(head);
            held.push(' ');
            continue;
        }
        held.push_str(line);
        let record = std::mem::take(&mut held);
        let record = record.split('#').next().unwrap_or_default().trim();
        let (keyword, rest) = record.split_once(char::is_whitespace).unwrap_or((record, ""));
        let rest = rest.trim();
        let mut words = rest.split_whitespace();
        let damaged = ModelFault::Malformed(Some(number + 1));
        let part = if group.is_empty() { object.as_str() } else { group.as_str() };
        match keyword {
            "v" | "vn" => {
                let vector = triple(&mut words).and_then(|[x, y, z]| Some([finite(x)?, finite(y)?, finite(z)?])).ok_or(damaged)?;
                if keyword == "v" { points.push(vector) } else { normals.push(vector) }
            }
            "vt" => {
                let u = words.next().and_then(|v| v.parse::<f64>().ok()).and_then(finite).ok_or_else(|| damaged.clone())?;
                let v = words.next().unwrap_or("0").parse::<f64>().ok().and_then(finite).ok_or_else(|| damaged.clone())?;
                uvs.push([u, v]);
            }
            "o" => (object, group) = (rest.to_string(), String::new()),
            "g" => group = if rest == "default" || rest == "off" { String::new() } else { rest.to_string() },
            "usemtl" => material = scene.material(rest),
            "f" | "l" => {
                let mut corners = Vec::new();
                for word in words {
                    let mut fields = word.split('/');
                    let point = fields.next().and_then(|field| obj_index(field, points.len())).ok_or_else(|| damaged.clone())?;
                    let uv = match fields.next().filter(|field| !field.is_empty()) {
                        Some(field) => Some(obj_index(field, uvs.len()).ok_or_else(|| damaged.clone())?),
                        None => None,
                    };
                    let normal = match fields.next().filter(|field| !field.is_empty()) {
                        Some(field) => Some(obj_index(field, normals.len()).ok_or_else(|| damaged.clone())?),
                        None => None,
                    };
                    corners.push((point, normal, uv));
                }
                let put = |surface: &mut Surface, corner: (usize, Option<usize>, Option<usize>)| {
                    let normal = corner.1.and_then(|normal| unit(normals[normal]));
                    surface.corner([corner.0 as u32, corner.1.map_or(u32::MAX, |normal| normal as u32), corner.2.map_or(u32::MAX, |uv| uv as u32)], points[corner.0], normal, corner.2.map(|uv| uvs[uv]), None);
                };
                if keyword == "l" {
                    if corners.len() < 2 {
                        return Err(damaged);
                    }
                    let surface = scene.surface(part, material, LINES);
                    for pair in corners.windows(2) {
                        put(surface, (pair[0].0, None, pair[0].2));
                        put(surface, (pair[1].0, None, pair[1].2));
                    }
                } else {
                    if corners.len() < 3 {
                        return Err(damaged);
                    }
                    let shape: Vec<[f32; 3]> = corners.iter().map(|corner| points[corner.0]).collect();
                    let faces = triangles(&shape).ok_or(damaged)?;
                    let surface = scene.surface(part, material, TRIANGLES);
                    for corner in faces.into_iter().flatten() {
                        put(surface, corners[corner as usize]);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(scene)
}
//#endregion 🔖️Obj

//#region 🔖️Stl
/// 📏️ The length a binary STL declaring this many facets has.
fn binary_stl_bytes(bytes: &[u8]) -> Option<usize> {
    let count = bytes.get(80..84)?;
    (u32::from_le_bytes([count[0], count[1], count[2], count[3]]) as usize).checked_mul(50)?.checked_add(84)
}

fn stl_facet(scene: &mut Scene, name: &str, corners: [[f64; 3]; 3]) -> Option<()> {
    let [a, b, c] = corners.map(|corner| from_z_up(corner, STL_METRES_PER_UNIT));
    let points = [a?, b?, c?];
    if points[0] == points[1] || points[1] == points[2] || points[2] == points[0] {
        return Some(());
    }
    let surface = scene.surface(name, 0, TRIANGLES);
    for point in points {
        surface.corner(point.map(f32::to_bits), point, None, None, None);
    }
    Some(())
}

fn read_stl(bytes: &[u8]) -> Result<Scene, ModelFault> {
    let mut scene = Scene::new();
    if binary_stl_bytes(bytes) == Some(bytes.len()) {
        for facet in bytes[84..].chunks_exact(50) {
            let value = |at: usize| f64::from(f32::from_le_bytes([facet[at], facet[at + 1], facet[at + 2], facet[at + 3]]));
            let corner = |number: usize| std::array::from_fn(|axis| value(12 * number + 4 * axis));
            stl_facet(&mut scene, "", [corner(1), corner(2), corner(3)]).ok_or(DAMAGED)?;
        }
        return Ok(scene);
    }
    let text = String::from_utf8_lossy(bytes);
    if !text.trim_start().starts_with("solid") || bytes.contains(&0) {
        return Err(DAMAGED);
    }
    let (mut name, mut open, mut corners) = (String::new(), false, Vec::new());
    let mut last = 0;
    for (number, line) in text.lines().enumerate() {
        let damaged = ModelFault::Malformed(Some(number + 1));
        let line = line.trim();
        last = number + 1;
        let (keyword, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match keyword {
            "" => {}
            "solid" if !open => (name, open) = (rest.trim().to_string(), true),
            "facet" | "endfacet" | "outer" if open => corners.clear(),
            "vertex" if open => corners.push(triple(&mut rest.split_whitespace()).ok_or(damaged)?),
            "endloop" if open => {
                let &[a, b, c] = corners.as_slice() else { return Err(damaged) };
                stl_facet(&mut scene, &name, [a, b, c]).ok_or(damaged)?;
            }
            "endsolid" if open => open = false,
            _ => return Err(damaged),
        }
    }
    if open { Err(ModelFault::Malformed(Some(last))) } else { Ok(scene) }
}
//#endregion 🔖️Stl

//#region 🔖️Ply
#[derive(Clone, Copy)]
enum PlyKind {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    F64,
}

impl PlyKind {
    fn read(word: &str) -> Option<Self> {
        Some(match word {
            "char" | "int8" => Self::I8,
            "uchar" | "uint8" => Self::U8,
            "short" | "int16" => Self::I16,
            "ushort" | "uint16" => Self::U16,
            "int" | "int32" => Self::I32,
            "uint" | "uint32" => Self::U32,
            "float" | "float32" => Self::F32,
            "double" | "float64" => Self::F64,
            _ => return None,
        })
    }
}

struct PlyProperty {
    name: String,
    count: Option<PlyKind>,
    kind: PlyKind,
}

struct PlyElement {
    name: String,
    rows: usize,
    properties: Vec<PlyProperty>,
}

enum PlyBody<'a> {
    Ascii(std::str::SplitAsciiWhitespace<'a>),
    Binary { bytes: &'a [u8], big: bool },
}

impl PlyBody<'_> {
    fn value(&mut self, kind: PlyKind) -> Option<f64> {
        match self {
            Self::Ascii(words) => words.next()?.parse::<f64>().ok(),
            Self::Binary { bytes, big } => {
                macro_rules! take {
                    ($kind:ty) => {{
                        let (head, tail) = bytes.split_first_chunk()?;
                        *bytes = tail;
                        f64::from(if *big { <$kind>::from_be_bytes(*head) } else { <$kind>::from_le_bytes(*head) })
                    }};
                }
                Some(match kind {
                    PlyKind::I8 => take!(i8),
                    PlyKind::U8 => take!(u8),
                    PlyKind::I16 => take!(i16),
                    PlyKind::U16 => take!(u16),
                    PlyKind::I32 => take!(i32),
                    PlyKind::U32 => take!(u32),
                    PlyKind::F32 => take!(f32),
                    PlyKind::F64 => take!(f64),
                })
            }
        }
    }
}

fn read_ply(bytes: &[u8]) -> Result<Scene, ModelFault> {
    let marker = b"end_header";
    let end = bytes.windows(marker.len()).position(|window| window == marker).ok_or(DAMAGED)?;
    let start = end + bytes[end..].iter().position(|&byte| byte == b'\n').ok_or(DAMAGED)? + 1;
    let header = std::str::from_utf8(&bytes[..end]).map_err(|_| DAMAGED)?;
    let mut lines = header.lines().map(str::trim);
    if lines.next() != Some("ply") {
        return Err(ModelFault::Malformed(Some(1)));
    }
    let (mut format, mut elements) = (None, Vec::<PlyElement>::new());
    for (number, line) in lines.enumerate() {
        let damaged = ModelFault::Malformed(Some(number + 2));
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] | ["comment" | "obj_info", ..] => {}
            ["format", name, _] => format = Some(*name),
            ["element", name, rows] => elements.push(PlyElement { name: (*name).to_string(), rows: rows.parse().map_err(|_| damaged)?, properties: Vec::new() }),
            ["property", "list", count, kind, name] => {
                let property = PlyKind::read(count).zip(PlyKind::read(kind)).map(|(count, kind)| PlyProperty { name: (*name).to_string(), count: Some(count), kind });
                elements.last_mut().zip(property).map(|(element, property)| element.properties.push(property)).ok_or(damaged)?;
            }
            ["property", kind, name] => {
                let property = PlyKind::read(kind).map(|kind| PlyProperty { name: (*name).to_string(), count: None, kind });
                elements.last_mut().zip(property).map(|(element, property)| element.properties.push(property)).ok_or(damaged)?;
            }
            _ => return Err(damaged),
        }
    }
    let data = &bytes[start..];
    let mut body = match format {
        Some("ascii") => PlyBody::Ascii(std::str::from_utf8(data).map_err(|_| DAMAGED)?.split_ascii_whitespace()),
        Some("binary_little_endian") => PlyBody::Binary { bytes: data, big: false },
        Some("binary_big_endian") => PlyBody::Binary { bytes: data, big: true },
        _ => return Err(DAMAGED),
    };
    let (mut points, mut normals, mut colors, mut faces, mut edges) = (Vec::new(), Vec::new(), Vec::<[f32; 3]>::new(), Vec::new(), Vec::new());
    for element in &elements {
        if element.rows > data.len() || (element.rows > 0 && element.properties.is_empty()) {
            return Err(DAMAGED);
        }
        let rgb = element.name == "vertex" && ["red", "green", "blue"].iter().all(|name| {
            let mut matches = element.properties.iter().filter(|property| property.name == *name);
            matches.next().is_some_and(|property| property.count.is_none() && matches!(property.kind, PlyKind::U8)) && matches.next().is_none()
        });
        for _ in 0..element.rows {
            let mut scalars = HashMap::new();
            let mut corners = None;
            for property in &element.properties {
                let Some(count) = property.count else {
                    scalars.insert(property.name.as_str(), body.value(property.kind).ok_or(DAMAGED)?);
                    continue;
                };
                let count = body.value(count).filter(|&count| count >= 0.0 && count <= data.len() as f64).ok_or(DAMAGED)? as usize;
                let values = (0..count).map(|_| body.value(property.kind)).collect::<Option<Vec<_>>>().ok_or(DAMAGED)?;
                if matches!(property.name.as_str(), "vertex_indices" | "vertex_index") {
                    corners = Some(values);
                }
            }
            let read = |names: [&str; 3]| Some([*scalars.get(names[0])?, *scalars.get(names[1])?, *scalars.get(names[2])?]);
            match element.name.as_str() {
                "vertex" => {
                    points.push(read(["x", "y", "z"]).and_then(|point| from_z_up(point, 1.0)).ok_or(DAMAGED)?);
                    normals.extend(read(["nx", "ny", "nz"]).and_then(|normal| from_z_up(normal, 1.0)).and_then(unit));
                    if rgb {
                        let channels = read(["red", "green", "blue"]).ok_or(DAMAGED)?;
                        if channels.iter().any(|value| !value.is_finite() || value.fract() != 0.0 || *value < 0.0 || *value > 255.0) { return Err(DAMAGED); }
                        colors.push(channels.map(|value| { let c = value / 255.0; (if c < 0.04045 { c * 0.0773993808 } else { (c * 0.9478672986 + 0.0521327014).powf(2.4) }) as f32 }));
                    }
                }
                "face" => faces.push(corners.ok_or(DAMAGED)?),
                "edge" => edges.push([*scalars.get("vertex1").ok_or(DAMAGED)?, *scalars.get("vertex2").ok_or(DAMAGED)?]),
                _ => {}
            }
        }
    }
    let index = |value: f64| Some(value as usize).filter(|&index| value >= 0.0 && value.fract() == 0.0 && index < points.len()).ok_or(DAMAGED);
    let smooth = normals.len() == points.len();
    let mut scene = Scene::new();
    let put = |surface: &mut Surface, point: usize| surface.corner([point as u32, 0, 0], points[point], smooth.then(|| normals[point]), None, (colors.len() == points.len()).then(|| colors[point]));
    for face in faces {
        let face = face.into_iter().map(index).collect::<Result<Vec<_>, _>>()?;
        if face.len() < 3 {
            return Err(DAMAGED);
        }
        let shape: Vec<[f32; 3]> = face.iter().map(|&point| points[point]).collect();
        let surface = scene.surface("", 0, TRIANGLES);
        for corner in triangles(&shape).ok_or(DAMAGED)?.into_iter().flatten() {
            put(surface, face[corner as usize]);
        }
    }
    for edge in edges {
        let [from, to] = [index(edge[0])?, index(edge[1])?];
        let surface = scene.surface("", 0, LINES);
        put(surface, from);
        put(surface, to);
    }
    Ok(scene)
}
//#endregion 🔖️Ply

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
