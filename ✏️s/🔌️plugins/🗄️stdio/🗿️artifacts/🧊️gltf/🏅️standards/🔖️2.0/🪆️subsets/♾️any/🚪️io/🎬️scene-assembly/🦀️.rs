//! 🎬️ Turns a [`GltfSnapshot`] into render records: mesh, image and instance records, the rig lane, bounds,
//! statistics and findings. [`assemble`] never decodes vertex data; bodies are decoded on demand.

use crate::standards::v2_0::subsets::any::io::{decode_accessor_with, draco_extension, draco_mesh_with, draco_needed, draco_source, json_index, json_member, json_text, normalize_components, view_bytes_with, GltfReadContext};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfDocument, GltfJson, GltfPrimitive};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use std::collections::HashMap;

fn declared_buffer_contains(document: &GltfDocument, buffer: usize, offset: usize, length: usize) -> bool {
    document.buffers.get(buffer).is_some_and(|entry| offset.checked_add(length).is_some_and(|end| end <= entry.byte_length))
}


#[path = "🧱️types/🦀️.rs"]
mod types;
pub use types::*;

#[path = "📐️transform/🦀️.rs"]
mod transform;
pub use transform::{from_scene, local_from_world, to_scene};

#[path = "🧵️body/🦀️.rs"]
mod body;
pub use body::{image_body_json, mesh_body_json};

#[path = "🎨️material/🦀️.rs"]
mod material;

#[path = "🏞️preview/🦀️.rs"]
mod preview;
pub use preview::{png as ktx2_preview_png, PREVIEW_SIDE};

#[path = "🦴️rig/🦀️.rs"]
mod rig;

#[path = "gpu-instancing.rs"]
mod gpu_instancing;

#[path = "✅️validate/🦀️.rs"]
mod validate;
pub use validate::SUPPORTED_EXTENSIONS;

#[path = "📦️package/🦀️.rs"]
mod package;
pub use package::import_package;
#[cfg(feature = "testing")]
pub use package::{PackageMemberBytes, SourceArchive, SourceArchiveSet, SourceExclusive, SourcePreflight, StableSource, retirement_step};

/// 🧱️ The most instances one assembly places; nodes times primitives would otherwise grow quadratically with the file.
const MAX_INSTANCES: usize = 1 << 17;
/// 🩺️ The most findings one assembly reports.
const MAX_FINDINGS: usize = 1000;

/// 🧾️ Describes the provenance warning shared by validation and the editor's export controls.
pub fn opaque_glb_chunks_finding() -> GltfFinding {
    GltfFinding::new(
        GltfSeverity::Warning,
        "omitted-opaque-glb-chunks",
        "",
        "This model includes content from a GLB with unrecognized chunks. Exported copies omit those chunks. Keep the original GLB.",
        "Dieses Modell enthält Inhalte aus einer GLB-Datei mit unbekannten Datenblöcken. Diese Blöcke fehlen in exportierten Kopien. Behalten Sie die ursprüngliche GLB-Datei.",
    )
}

/// 👗️ The most variant materials one assembly lists; variants times primitives would otherwise grow quadratically.
const MAX_VARIANT_MATERIALS: usize = 1 << 14;

/// 🗂️ The `KHR_materials_variants` of the document and, per variant, the material records that differ.
fn variants(snapshot: &GltfSnapshot, meshes: &[GltfRenderMesh], images: &[material::ImageAvailability], findings: &mut Vec<GltfFinding>) -> Vec<GltfRigVariant> {
    let document = &snapshot.document;
    let Some(GltfJson::Array(names)) = json_member(json_member(document.extensions.as_ref(), "KHR_materials_variants"), "variants") else { return Vec::new() };
    let mut variants: Vec<GltfRigVariant> = names.iter().enumerate().take(MAX_VARIANT_MATERIALS).map(|(index, variant)| GltfRigVariant { name: json_text(json_member(Some(variant), "name")).map_or_else(|| index.to_string(), str::to_string), materials: Vec::new() }).collect();
    let mut left = MAX_VARIANT_MATERIALS;
    for record in meshes {
        let primitive = &document.meshes[record.mesh].primitives[record.primitive];
        let Some(GltfJson::Array(mappings)) = json_member(json_member(primitive.extensions.as_ref(), "KHR_materials_variants"), "mappings") else { continue };
        for (position, mapping) in mappings.iter().enumerate() {
            let pointer = format!("/meshes/{}/primitives/{}/extensions/KHR_materials_variants/mappings/{position}", record.mesh, record.primitive);
            let material = json_index(json_member(Some(mapping), "material")).filter(|material| *material < document.materials.len());
            let (Some(material), Some(GltfJson::Array(chosen))) = (material, json_member(Some(mapping), "variants")) else {
                findings.push(GltfFinding::new(GltfSeverity::Error, "missing-reference", pointer, "The variant mapping refers to a material that does not exist.", "Die Variantenzuordnung verweist auf ein fehlendes Material."));
                continue;
            };
            let shown = material::record(document, Some(material), body::uv_sets(primitive), images, &pointer, findings);
            for variant in chosen.iter().filter_map(|variant| json_index(Some(variant))) {
                if left == 0 {
                    return variants;
                }
                if let Some(variant) = variants.get_mut(variant) {
                    left -= 1;
                    variant.materials.push(GltfRigVariantMaterial { mesh_id: record.id.clone(), material: shown.clone() });
                }
            }
        }
    }
    variants
}

/// 🎞️ The rig lane as JSON.
pub fn rig_json(rig: &GltfRig) -> String {
    semio_framework_pack_json::to_json_string(rig)
}

/// #️⃣ A fast non-cryptographic content key.
fn hash(seed: u64, bytes: &[u8]) -> u64 {
    let mut words = bytes.chunks_exact(8);
    let state = words.by_ref().fold(mix_content_key(seed, bytes.len() as u64), |state, word| mix_content_key(state, u64::from_le_bytes([word[0], word[1], word[2], word[3], word[4], word[5], word[6], word[7]])));
    words.remainder().iter().fold(state, |state, byte| mix_content_key(state, u64::from(*byte)))
}

fn mix_content_key(state: u64, word: u64) -> u64 {
    (state ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29)
}

#[path = "inline-metadata.rs"]
mod inline_metadata;

/// 🖼️ Borrows or decodes the image selected by the same source policy as the scene; a KTX2 image comes as the PNG of
/// its preview level.
pub fn texture_image_data(snapshot: &GltfSnapshot, texture: usize) -> Option<(usize, ImageBytes<'_>, String)> {
    let load = |index| {
        let (bytes, mime) = body::image_bytes(snapshot, index).ok()?;
        Some(match mime.as_str() {
            "image/ktx2" => (ImageBytes::Inline(preview::png(&bytes).ok()?.to_vec()), "image/png".to_string(), Some(material::BASISU)),
            "image/webp" => (bytes, mime, Some(material::WEBP)),
            _ => (bytes, mime, None),
        })
    };
    material::choose_texture(&snapshot.document, texture, load, |(_, _, extension)| *extension).map(|(index, (bytes, mime, _))| (index, bytes, mime))
}

/// 🧱️ Whether the KTX2 image `index` can be shown; a finding says why not.
fn ktx2_availability(snapshot: &GltfSnapshot, index: usize, findings: &mut Vec<GltfFinding>) -> material::ImageAvailability {
    use semio_s_artifact_stdio_gltf_ktx2::Ktx2Refusal;
    let Ok((bytes, _)) = body::image_bytes(snapshot, index) else { return material::ImageAvailability::Missing };
    let Err(refusal) = preview::png(&bytes) else { return material::ImageAvailability::Ktx2 };
    let pointer = format!("/images/{index}");
    findings.push(match refusal {
        Ktx2Refusal::Unsupported(what) => GltfFinding::new(GltfSeverity::Warning, "unsupported-ktx2", pointer, &format!("The KTX2 texture uses a {what} that cannot be shown; its data is kept."), &format!("Die KTX2-Textur nutzt ein Merkmal, das nicht angezeigt werden kann ({what}); ihre Daten bleiben erhalten.")),
        Ktx2Refusal::TooLarge => GltfFinding::new(GltfSeverity::Warning, "texture-too-large", pointer, "The KTX2 texture is too large to be shown; its data is kept.", "Die KTX2-Textur ist zum Anzeigen zu groß; ihre Daten bleiben erhalten."),
        Ktx2Refusal::NotKtx2 | Ktx2Refusal::Malformed(_) => GltfFinding::new(GltfSeverity::Error, "unreadable-image", pointer, &format!("The image cannot be read: {refusal}"), &format!("Das Bild ist nicht lesbar: {refusal}")),
    });
    material::ImageAvailability::Missing
}

pub use body::{ImageBytes, image_bytes};

struct Keys<'a> {
    snapshot: &'a GltfSnapshot,
    oversized: bool,
    meshopt_required: bool,
    views: HashMap<usize, u64>,
}

impl Keys<'_> {
    /// 🧿️ The key of one bufferView, over its stored (possibly compressed) bytes.
    fn view(&mut self, view: usize) -> u64 {
        let snapshot = self.snapshot;
        let (oversized, required) = (self.oversized, self.meshopt_required);
        *self.views.entry(view).or_insert_with(|| {
            let Some(source) = snapshot.document.buffer_views.get(view) else { return 0 };
            let compressed = json_member(source.extensions.as_ref(), "EXT_meshopt_compression");
            let (buffer, offset, length) = match compressed {
                Some(extension) => {
                    let field = |name| crate::standards::v2_0::subsets::any::io::json_index(json_member(Some(extension), name)).unwrap_or(0);
                    (field("buffer"), field("byteOffset"), field("byteLength"))
                }
                None => (source.buffer, source.byte_offset, source.byte_length),
            };
            let bytes = snapshot.buffers.get(buffer).and_then(|bytes| bytes.get(offset..offset.checked_add(length)?)).unwrap_or_default();
            let mut key = hash(source.byte_stride.unwrap_or(0) as u64, bytes);
            if let Some(extension) = compressed {
                let declared = declared_buffer_contains(&snapshot.document, buffer, offset, length);
                key = hash(key, &[u8::from(oversized), u8::from(required), u8::from(declared)]);
                key = hash(key, &(source.byte_length as u64).to_le_bytes());
                for name in ["buffer", "byteOffset", "byteLength", "count", "byteStride"] {
                    let member = json_member(Some(extension), name);
                    let value = json_index(member);
                    key = hash(key, &[u8::from(member.is_some()), u8::from(value.is_some())]);
                    key = hash(key, &(value.unwrap_or(0) as u64).to_le_bytes());
                }
                for name in ["mode", "filter"] {
                    let member = json_member(Some(extension), name);
                    let value = json_text(member);
                    key = hash(key, &[u8::from(member.is_some()), u8::from(value.is_some())]);
                    let value = value.unwrap_or("");
                    key = hash(key, &(value.len() as u64).to_le_bytes());
                    key = hash(key, value.as_bytes());
                }
                if !required {
                    let declared = snapshot.document.buffers.get(source.buffer).map_or(0, |buffer| buffer.byte_length);
                    for value in [source.byte_offset, source.byte_length, declared] { key = hash(key, &(value as u64).to_le_bytes()); }
                    let fallback = snapshot.buffers.get(source.buffer).and_then(|bytes| bytes.get(source.byte_offset..source.byte_offset.checked_add(source.byte_length)?)).unwrap_or_default();
                    key = hash(key, fallback);
                }
            }
            key
        })
    }

    fn accessor(&mut self, seed: u64, index: usize) -> u64 {
        let Some(accessor) = self.snapshot.document.accessors.get(index) else { return seed };
        let mut fields = vec![accessor.byte_offset as u64, accessor.count as u64, accessor.component_type.code(), accessor.kind.components() as u64, u64::from(accessor.normalized)];
        fields.extend(accessor.buffer_view.map(|view| self.view(view)));
        if let Some(sparse) = &accessor.sparse {
            fields.extend([sparse.count as u64, sparse.indices.byte_offset as u64, sparse.indices.component_type.code(), self.view(sparse.indices.buffer_view), sparse.values.byte_offset as u64, self.view(sparse.values.buffer_view)]);
        }
        fields.iter().fold(seed, |state, field| hash(state, &field.to_le_bytes()))
    }

    fn primitive(&mut self, primitive: &GltfPrimitive) -> String {
        let mut key = primitive.mode.unwrap_or(4);
        for (name, accessor) in primitive.attributes.iter().chain(primitive.targets.iter().flat_map(|target| target.0.iter())) {
            key = self.accessor(hash(key, name.as_bytes()), *accessor);
        }
        if let Some(indices) = primitive.indices {
            key = self.accessor(hash(key, b"indices"), indices);
        }
        let draco = draco_extension(primitive);
        if let Some(view) = json_index(json_member(draco, "bufferView")) {
            key = hash(key, &self.view(view).to_le_bytes());
        }
        if let Some(GltfJson::Object(attributes)) = json_member(draco, "attributes") {
            for (semantic, value) in attributes {
                if let Some(id) = json_index(Some(value)).and_then(|value| u32::try_from(value).ok()) {
                    key = hash(key, &(semantic.len() as u64).to_le_bytes());
                    key = hash(key, semantic.as_bytes());
                    key = hash(key, &id.to_le_bytes());
                }
            }
        }
        format!("{key:016x}")
    }
}

/// 🚦️ Whether an accessor can be decoded, decided from its declarations alone.
fn readable(reader: &GltfReadContext<'_>, snapshot: &GltfSnapshot, index: usize) -> bool {
    let document = &snapshot.document;
    let Some(accessor) = document.accessors.get(index) else { return false };
    let available = |view: usize| {
        document.buffer_views.get(view).is_some_and(|source| match json_member(source.extensions.as_ref(), "EXT_meshopt_compression") {
            Some(_) => view_bytes_with(reader, &snapshot.buffers, view).is_ok(),
            None => snapshot.buffers.get(source.buffer).is_some_and(|bytes| source.byte_offset.checked_add(source.byte_length).is_some_and(|end| end <= bytes.len())),
        })
    };
    let sparse = accessor.sparse.as_ref().is_none_or(|sparse| sparse.count <= accessor.count && available(sparse.indices.buffer_view) && available(sparse.values.buffer_view));
    let dense = match accessor.buffer_view {
        Some(view) => {
            let size = crate::standards::v2_0::subsets::any::io::element_size(accessor.component_type, accessor.kind);
            available(view)
                && document.buffer_views.get(view).is_some_and(|view| {
                    let stride = view.byte_stride.unwrap_or(size);
                    stride >= size && accessor.count.saturating_sub(1).checked_mul(stride).and_then(|end| end.checked_add(accessor.byte_offset)).and_then(|end| end.checked_add(size)).is_some_and(|end| end <= view.byte_length)
                })
        }
        None => draco_source(document, index).is_some() || accessor.count.checked_mul(accessor.kind.components()).is_some_and(|length| length <= crate::standards::v2_0::subsets::any::io::MAX_ZERO_FILLED_COMPONENTS),
    };
    sparse && dense
}

type Bounds = ([f64; 3], [f64; 3]);

/// 📦️ The local bounds of a POSITION accessor: from `min` and `max`, else from one decode.
pub fn local_bounds(snapshot: &GltfSnapshot, index: usize) -> Option<Bounds> {
    local_bounds_with(&GltfReadContext::new(&snapshot.document), snapshot, index)
}

fn local_bounds_with(reader: &GltfReadContext<'_>, snapshot: &GltfSnapshot, index: usize) -> Option<Bounds> {
    let accessor = snapshot.document.accessors.get(index)?;
    if let (Some(min), Some(max)) = (&accessor.min, &accessor.max) {
        if min.len() == 3 && max.len() == 3 {
            let mut corners = [min[0], min[1], min[2], max[0], max[1], max[2]];
            if accessor.normalized {
                normalize_components(accessor.component_type, &mut corners).ok()?;
            }
            if corners.iter().all(|value| value.is_finite()) {
                return Some(([corners[0], corners[1], corners[2]], [corners[3], corners[4], corners[5]]));
            }
        }
    }
    let decoded = decode_accessor_with(reader, &snapshot.buffers, index).ok()?;
    let mut points = decoded.components.chunks_exact(3).filter(|point| point.iter().all(|value| value.is_finite()));
    let first = points.next()?;
    let first = [first[0], first[1], first[2]];
    Some(points.fold((first, first), |(min, max), point| (std::array::from_fn(|axis| min[axis].min(point[axis])), std::array::from_fn(|axis| max[axis].max(point[axis])))))
}

fn grow(bounds: &mut Option<Bounds>, local: Bounds, matrix: &[f64; 16]) {
    for corner in 0..8 {
        let point: [f64; 3] = std::array::from_fn(|axis| if corner & (1 << axis) == 0 { local.0[axis] } else { local.1[axis] });
        let placed: [f64; 3] = std::array::from_fn(|row| matrix[row] * point[0] + matrix[4 + row] * point[1] + matrix[8 + row] * point[2] + matrix[12 + row]);
        if placed.iter().all(|value| value.is_finite()) {
            let (min, max) = bounds.get_or_insert((placed, placed));
            for axis in 0..3 {
                min[axis] = min[axis].min(placed[axis]);
                max[axis] = max[axis].max(placed[axis]);
            }
        }
    }
}

/// 🎬️ The scene a document shows and new content joins: its default scene when that exists, else its first; `None` for a
/// document without scenes, which shows every root node.
pub fn shown_scene(document: &GltfDocument) -> Option<usize> {
    document.scene.filter(|scene| *scene < document.scenes.len()).or_else(|| (!document.scenes.is_empty()).then_some(0))
}

fn geometry(reader: &GltfReadContext<'_>, snapshot: &GltfSnapshot, primitive: &GltfPrimitive) -> Result<Option<(GltfRenderMode, usize, Option<Bounds>, bool)>, ()> {
    let document = &snapshot.document;
    let Some(render) = body::render_mode(primitive.mode.unwrap_or(4)) else { return Ok(None) };
    let Some(position) = body::attribute(&primitive.attributes, "POSITION") else { return Ok(None) };
    if draco_needed(document, primitive) && draco_mesh_with(reader, &snapshot.buffers, primitive).is_err() { return Ok(None); }
    if !readable(reader, snapshot, position) || !document.accessors.get(position).is_some_and(|accessor| accessor.kind == GltfAccessorType::Vec3) || !primitive.indices.is_none_or(|indices| readable(reader, snapshot, indices)) { return Err(()); }
    let skinned = body::attribute(&primitive.attributes, "JOINTS_0").is_some() && body::attribute(&primitive.attributes, "WEIGHTS_0").is_some();
    Ok(Some((render, position, local_bounds_with(reader, snapshot, position), skinned)))
}

struct Placement<'a> {
    node: usize,
    mesh: usize,
    primitive: usize,
    matrix: &'a transform::Matrix4,
    local: Option<(usize, &'a transform::Matrix4)>,
}

fn traverse(
    reader: &GltfReadContext<'_>,
    snapshot: &GltfSnapshot,
    scene: Option<usize>,
    parents: Option<&[Option<usize>]>,
    mut visit: impl FnMut(usize),
    mut place: impl FnMut(Placement<'_>),
) -> (Vec<(usize, gpu_instancing::Problem)>, bool) {
    let document = &snapshot.document;
    let roots: Vec<usize> = match scene.filter(|scene| *scene < document.scenes.len()).or_else(|| shown_scene(document)) {
        Some(index) => document.scenes[index].nodes.clone(),
        None => {
            let computed;
            let parents = match parents {
                Some(parents) => parents,
                None => { computed = transform::parents(snapshot); &computed }
            };
            (0..document.nodes.len()).filter(|node| parents[*node].is_none()).collect()
        }
    };
    let mut visited = vec![false; document.nodes.len()];
    let mut remaining = MAX_INSTANCES;
    let mut truncated = false;
    let mut problems = Vec::new();
    let mut stack: Vec<(usize, transform::Matrix4)> = roots.into_iter().rev().map(|root| (root, transform::IDENTITY)).collect();
    while let Some((index, parent)) = stack.pop() {
        let Some(node) = document.nodes.get(index) else { continue };
        if std::mem::replace(&mut visited[index], true) { continue; }
        visit(index);
        let world = transform::product(&parent, &transform::node_matrix(node));
        stack.extend(node.children.iter().rev().map(|child| (*child, world)));
        if remaining == 0 {
            truncated |= node.mesh.is_some();
            continue;
        }
        let transforms = match gpu_instancing::read(reader, &snapshot.buffers, node) {
            Ok(transforms) => transforms,
            Err(problem) => {
                if problems.len() < MAX_FINDINGS { problems.push((index, problem)); }
                continue;
            }
        };
        let Some((mesh_index, mesh)) = node.mesh.and_then(|mesh| Some((mesh, document.meshes.get(mesh)?))) else { continue };
        if mesh.primitives.is_empty() { continue; }
        'batch: for instance in 0..transforms.as_ref().map_or(1, |transforms| transforms.count) {
            let local = transforms.as_ref().map(|transforms| transforms.matrix(instance));
            let matrix = to_scene(local.as_ref().map_or(world, |local| transform::product(&world, local)));
            for primitive in 0..mesh.primitives.len() {
                if remaining == 0 {
                    truncated = true;
                    break 'batch;
                }
                remaining -= 1;
                place(Placement {
                    node: index, mesh: mesh_index, primitive, matrix: &matrix,
                    local: local.as_ref().map(|matrix| (instance, matrix)),
                });
            }
        }
    }
    (problems, truncated)
}

fn moving_instance_nodes(document: &GltfDocument) -> Vec<bool> {
    use crate::standards::v2_0::subsets::any::schema::snapshot::GltfAnimationPath;
    let mut moving = vec![false; document.nodes.len()];
    let mut stack = Vec::new();
    let add = |node: usize, moving: &mut [bool], stack: &mut Vec<usize>| {
        if let Some(mark) = moving.get_mut(node) {
            if !std::mem::replace(mark, true) { stack.push(node); }
        }
    };
    for channel in document.animations.iter().flat_map(|animation| &animation.channels) {
        if channel.target.path != GltfAnimationPath::Weights {
            if let Some(node) = channel.target.node { add(node, &mut moving, &mut stack); }
        }
    }
    while let Some(node) = stack.pop() {
        for child in &document.nodes[node].children { add(*child, &mut moving, &mut stack); }
    }
    moving
}

/// 📦️ Bounds of the visible drawable scene, without constructing render records.
pub fn bounds(snapshot: &GltfSnapshot, scene: Option<usize>) -> Option<Bounds> {
    let reader = GltfReadContext::new(&snapshot.document);
    let mut records = HashMap::new();
    let mut bounds = None;
    let _ = traverse(&reader, snapshot, scene, None, |_| {}, |Placement { mesh, primitive, matrix, .. }| {
        let local = records.entry((mesh, primitive)).or_insert_with(|| {
            geometry(&reader, snapshot, &snapshot.document.meshes[mesh].primitives[primitive]).ok().flatten().map(|(_, _, local, _)| local)
        });
        let Some(local) = *local else { return };
        if let Some(local) = local { grow(&mut bounds, local, matrix); }
    });
    bounds
}

/// 🎭️ Assembles `scene` when it exists, else the [`shown_scene`].
pub fn assemble(snapshot: &GltfSnapshot, scene: Option<usize>) -> GltfAssembly {
    let document = &snapshot.document;
    let reader = GltfReadContext::new(document);
    let mut findings = Vec::new();
    validate::validate(&reader, snapshot, &mut findings);
    let mut out = GltfAssembly {
        statistics: GltfStatistics {
            nodes: document.nodes.len(),
            meshes: document.meshes.len(),
            primitives: document.meshes.iter().map(|mesh| mesh.primitives.len()).sum(),
            materials: document.materials.len(),
            textures: document.textures.len(),
            images: document.images.len(),
            animations: document.animations.len(),
            skins: document.skins.len(),
            bytes: snapshot.buffers.iter().map(|buffer| buffer.len() as u64).sum(),
            ..GltfStatistics::default()
        },
        ..GltfAssembly::default()
    };

    let mut images = vec![material::ImageAvailability::Missing; document.images.len()];
    for (index, image) in document.images.iter().enumerate() {
        let inline_png = image.uri.as_deref().filter(|_| image.buffer_view.is_none()).and_then(inline_metadata::png);
        let metadata = match inline_png {
            Some(metadata) => Ok((metadata.length, metadata.size, metadata.key, String::from("image/png"))),
            None => body::image_bytes(snapshot, index).map(|(bytes, mime)| (bytes.len(), body::image_size(&bytes), hash(0, &bytes), mime)),
        };
        match metadata {
            Ok((length, size, key, mime)) => {
                images[index] = match mime.as_str() {
                    "image/webp" => material::ImageAvailability::Webp,
                    "image/ktx2" => ktx2_availability(snapshot, index, &mut findings),
                    _ => material::ImageAvailability::Other,
                };
                if image.buffer_view.is_none() {
                    out.statistics.bytes += length as u64;
                }
                out.images.push(GltfRenderImage { id: format!("image-{index}"), image: index, name: image.name.clone().unwrap_or_default(), mime, byte_length: length, size, key: format!("{:016x}", key) });
            }
            Err(error) => findings.push(GltfFinding::new(GltfSeverity::Error, "unreadable-image", format!("/images/{index}"), &format!("The image cannot be read: {error}"), &format!("Das Bild ist nicht lesbar: {error}"))),
        }
    }

    let parents = transform::parents(snapshot);
    let mut keys = Keys { snapshot, oversized: reader.decoded_bytes() > crate::standards::v2_0::subsets::any::io::MAX_DECODED_VIEW_BYTES, meshopt_required: document.extensions_required.iter().any(|name| name == "EXT_meshopt_compression"), views: HashMap::new() };
    let mut records: HashMap<(usize, usize), Option<(usize, Option<Bounds>, bool)>> = HashMap::new();
    let mut bindings = Vec::new();
    let mut offsets = Vec::new();
    let mut visible = Vec::new();
    let moving = std::cell::OnceCell::new();
    let (problems, truncated) = traverse(&reader, snapshot, scene, Some(&parents), |node| visible.push(node),
        |Placement { node: index, mesh: mesh_index, primitive: primitive_index, matrix, local: offset }| {
        let node = &document.nodes[index];
        let mesh = &document.meshes[mesh_index];
        let primitive = &mesh.primitives[primitive_index];
        let record = *records.entry((mesh_index, primitive_index)).or_insert_with(|| {
            let (render, position, local, skinned) = match geometry(&reader, snapshot, primitive) {
                Ok(Some(value)) => value,
                Ok(None) => return None,
                Err(()) => {
                    findings.push(GltfFinding::new(GltfSeverity::Error, "unreadable-primitive", format!("/meshes/{mesh_index}/primitives/{primitive_index}"), "The positions or indices cannot be read; the primitive is not shown.", "Positionen oder Indizes sind nicht lesbar; das Primitiv wird nicht angezeigt."));
                    return None;
                }
            };
            let mode = primitive.mode.unwrap_or(4);
            let vertex_count = document.accessors[position].count;
            let index_count = primitive.indices.map_or(vertex_count, |indices| document.accessors[indices].count);
            let pointer = format!("/materials/{}", primitive.material.unwrap_or(0));
            out.meshes.push(GltfRenderMesh {
                id: format!("mesh-{mesh_index}-{primitive_index}"),
                mesh: mesh_index,
                primitive: primitive_index,
                name: mesh.name.clone().unwrap_or_default(),
                mode: render,
                vertex_count,
                element_count: body::element_count(mode, index_count),
                key: keys.primitive(primitive),
                material: material::record(document, primitive.material, body::uv_sets(primitive), &images, &pointer, &mut findings),
            });
            Some((out.meshes.len() - 1, local, skinned))
        });
        let Some((record, local, skinned)) = record else { return };
        let record = &out.meshes[record];
        out.statistics.vertices += record.vertex_count as u64;
        if record.mode == GltfRenderMode::Triangles {
            out.statistics.triangles += record.element_count as u64;
        }
        if let Some(local) = local {
            grow(&mut out.bounds, local, matrix);
        }
        let id = match offset {
            Some((instance, _)) => format!("node-{index}-{primitive_index}@{instance}"),
            None => format!("node-{index}-{primitive_index}"),
        };
        if let Some(skin) = node.skin.filter(|_| skinned) {
            bindings.push(GltfRigBinding { instance: id.clone(), node: index, skin });
        }
        if let Some((_, local)) = offset {
            if node.skin.is_some() || !primitive.targets.is_empty() || moving.get_or_init(|| moving_instance_nodes(document))[index] {
                offsets.push(GltfRigInstanceOffset { instance: id.clone(), node: index, matrix: *local });
            }
        }
        out.instances.push(GltfRenderInstance { id, interaction_id: format!("node-{index}"), mesh_id: record.id.clone(), node: index, name: node.name.clone().unwrap_or_default(), matrix: *matrix });
    });
    for (node, problem) in problems {
        let path = format!("/nodes/{node}/extensions/{}", gpu_instancing::EXTENSION);
        let finding = match problem {
            gpu_instancing::Problem::Invalid => GltfFinding::new(GltfSeverity::Error, "invalid-gpu-instancing", path,
                "The mesh instance transforms are inconsistent.", "Die Transformationen der Mesh-Instanzen sind inkonsistent."),
            gpu_instancing::Problem::TooMany => GltfFinding::new(GltfSeverity::Warning, "too-many-gpu-instances", path,
                "This mesh has more instances than the viewport can display.", "Dieses Mesh hat mehr Instanzen, als die Ansicht darstellen kann."),
        };
        findings.push(finding);
    }
    if truncated {
        findings.push(GltfFinding::new(GltfSeverity::Warning, "too-many-instances", "/nodes", "The scene places too many primitives; the rest is not shown.", "Die Szene platziert zu viele Primitive; der Rest wird nicht angezeigt."));
    }

    let (rig, skins) = rig::assemble(snapshot, &parents, &visible, &mut findings);
    out.rig = rig;
    out.rig.instance_offsets = offsets;
    out.rig.variants = variants(snapshot, &out.meshes, &images, &mut findings);
    out.rig.bindings = bindings.into_iter().filter_map(|binding| Some(GltfRigBinding { skin: skins.get(binding.skin).copied().flatten()?, ..binding })).collect();
    findings.sort_by_key(|finding| finding.severity);
    findings.truncate(MAX_FINDINGS - usize::from(snapshot.omitted_opaque_glb_chunks));
    if snapshot.omitted_opaque_glb_chunks {
        let first_warning = findings.partition_point(|finding| finding.severity == GltfSeverity::Error);
        findings.insert(first_warning, opaque_glb_chunks_finding());
    }
    out.findings = findings;
    out
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/private.rs"]
mod tests;
