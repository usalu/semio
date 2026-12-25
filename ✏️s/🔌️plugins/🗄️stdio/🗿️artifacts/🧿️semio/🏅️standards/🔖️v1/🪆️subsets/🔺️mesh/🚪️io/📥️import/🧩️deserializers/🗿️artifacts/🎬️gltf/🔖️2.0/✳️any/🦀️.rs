//! 📥️ Deserialize `s.stdio.semio/v1/mesh` from `s.stdio.gltf/2.0/*` — gltf is the RICHEST source
//! in the mesh↔{gltf,stl,obj,ply,las} family: multi-primitive meshes, PBR materials, and textures
//! all map fully. Reuses the gltf artifact's own `engine::decode_accessor`/`decode_data_uri` (byte
//! walk already solved there) — this file only maps the already-typed `GltfDocument` shape onto
//! `SemioMeshSnapshot`.
//!
//! 🔖 Documented lossiness (real, honest impedance mismatches — never silently fabricated):
//! - The node transforms of the default scene are applied and meshes are instanced per node; the
//!   hierarchy itself, `skins`, `animations` and `cameras` have no counterpart and are dropped.
//! - `GltfPrimitive.mode == 2` (`LINE_LOOP`) has no `SemioTopology` variant — a primitive using it
//!   is a hard `Err`, never silently downgraded to `LineStrip`.
//! - Texture bindings retain their actual image source IDs. Sampler settings, alternate UV sets,
//!   normal scale, occlusion strength and other glTF material extensions remain outside this contract.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioUv;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTexture, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_accessor;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfComponentType;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfImage;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfNode;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfPrimitive;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

//#region 🔖️Topology
/// 🔺️ gltf `primitive.mode` (§5.19.4, default 4/TRIANGLES when absent) -> `SemioTopology`. Mode 2
/// (`LINE_LOOP`) is a real, honest gap — `SemioTopology` has no closed-loop line variant.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn gltf_mode_to_topology(mode: Option<u64>) -> Result<SemioTopology, String> {
    match mode.unwrap_or(4) {
        0 => Ok(SemioTopology::Points),
        1 => Ok(SemioTopology::Lines),
        2 => Err("gltf primitive mode 2 (LINE_LOOP) has no SemioTopology counterpart".into()),
        3 => Ok(SemioTopology::LineStrip),
        4 => Ok(SemioTopology::Triangles),
        5 => Ok(SemioTopology::TriangleStrip),
        6 => Ok(SemioTopology::TriangleFan),
        other => Err(format!("unsupported gltf primitive mode {other}")),
    }
}
//#endregion 🔖️Topology

//#region 🔖️AccessorHelpers
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn find_attr(attributes: &[(String, usize)], name: &str) -> Option<usize> {
    attributes.iter().find(|(n, _)| n == name).map(|(_, idx)| *idx)
}

/// 🖼️️ Resolves one `image`'s raw bytes: embedded `bufferView` first, then a `data:` uri; an
/// external image payloads require a supplied buffer view and otherwise fail explicitly.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn resolve_image_bytes(document: &GltfDocument, buffers: &[Vec<u8>], image: &GltfImage) -> Result<Vec<u8>, store::PackError> {
    if let Some(index) = image.buffer_view {
        let view = document.buffer_views.get(index).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: image buffer view is out of bounds")))?;
        let buffer = buffers.get(view.buffer).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: image buffer is unavailable")))?;
        let end = view.byte_offset.checked_add(view.byte_length).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: image buffer range overflow")))?;
        return buffer.get(view.byte_offset..end).map(|bytes| bytes.to_vec()).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: image bytes are out of bounds")));
    }
    match image.uri.as_deref() {
        Some(uri) if uri.starts_with("data:") => decode_data_uri(uri).map_err(|error| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshFromGltf: invalid image data URI: {error}")))),
        _ => Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: image bytes must be embedded or supplied through a buffer view"))),
    }
}
fn texture_id(document: &GltfDocument, index: Option<usize>) -> Result<Option<String>, store::PackError> {
    index.map(|index| {
        let source = document.textures.get(index).and_then(|texture| texture.source).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: material texture source is unavailable")))?;
        if source >= document.images.len() { return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromGltf: material image source is out of bounds"))); }
        Ok(format!("tex-{source}"))
    }).transpose()
}
//#endregion 🔖️AccessorHelpers

//#region 🔖️PrimitiveMapping
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_primitive(document: &GltfDocument, buffers: &[Vec<u8>], prim: &GltfPrimitive, id: String, material_id: Option<String>) -> Result<SemioPrimitive, String> {
    let topology = gltf_mode_to_topology(prim.mode)?;
    let position = decode_accessor(document, buffers, find_attr(&prim.attributes, "POSITION").ok_or("primitive missing mandatory POSITION attribute")?)?;
    if position.accessor_type.components() != 3 || position.count == 0 || position.count > u32::MAX as usize || position.components.iter().any(|value| !value.is_finite() || !(*value as f32).is_finite()) { return Err("POSITION needs a finite three-component vertex domain".into()); }
    let positions = position.components.chunks_exact(3).map(|values| SemioPoint3 { x: values[0], y: values[1], z: values[2] }).collect();
    let normals = match find_attr(&prim.attributes, "NORMAL") {
        Some(index) => {
            let values = decode_accessor(document, buffers, index)?;
            if values.accessor_type.components() != 3 || values.count != position.count || values.components.iter().any(|value| !value.is_finite()) || values.components.chunks_exact(3).any(|value| value.iter().map(|value| value * value).sum::<f64>() <= 1e-24) { return Err("NORMAL needs one finite nonzero three-component tuple per vertex".into()); }
            values.components.chunks_exact(3).map(|values| SemioPoint3 { x: values[0], y: values[1], z: values[2] }).collect()
        }, None => Vec::new(),
    };
    let uvs = match find_attr(&prim.attributes, "TEXCOORD_0") {
        Some(index) => {
            let values = decode_accessor(document, buffers, index)?;
            if values.accessor_type.components() != 2 || values.count != position.count || values.components.iter().any(|value| !value.is_finite() || !(*value as f32).is_finite()) { return Err("TEXCOORD_0 needs one finite two-component tuple per vertex".into()); }
            values.components.chunks_exact(2).map(|values| SemioUv { u: values[0], v: values[1] }).collect()
        }, None => Vec::new(),
    };
    let colors = match find_attr(&prim.attributes, "COLOR_0") {
        Some(index) => {
            let values = decode_accessor(document, buffers, index)?;
            let width = values.accessor_type.components();
            if !matches!(width, 3 | 4) || values.count != position.count || values.components.iter().any(|value| !value.is_finite() || !(0.0..=1.0).contains(value)) { return Err("COLOR_0 needs one normalized three- or four-component tuple per vertex".into()); }
            values.components.chunks_exact(width).map(|values| SemioRgba { r: values[0] as f32, g: values[1] as f32, b: values[2] as f32, a: if width == 4 { values[3] as f32 } else { 1.0 } }).collect()
        }, None => Vec::new(),
    };
    let indices = match prim.indices {
        Some(index) => {
            let values = decode_accessor(document, buffers, index)?;
            let maximum = match values.component_type { GltfComponentType::UnsignedByte => u8::MAX as f64, GltfComponentType::UnsignedShort => u16::MAX as f64, GltfComponentType::UnsignedInt => u32::MAX as f64, _ => return Err("primitive indices need an unsigned integer component type".into()) };
            if values.accessor_type.components() != 1 || values.normalized || values.components.iter().any(|value| !value.is_finite() || value.fract() != 0.0 || *value < 0.0 || *value >= position.count as f64 || *value == maximum) { return Err("primitive indices need unnormalized unsigned scalar values inside the vertex domain".into()); }
            values.components.iter().map(|value| *value as u32).collect()
        }, None => Vec::new(),
    };
    Ok(SemioPrimitive { id, topology, positions, normals, uvs, colors, indices, material_id })
}
//#endregion 🔖️PrimitiveMapping

//#region 🔖️Placement
const MAX_NODES: usize = 65_536;
const MAX_DEPTH: usize = 128;
const MAX_PRIMITIVES: usize = 65_536;
const MAX_VERTICES: usize = 8_000_000;
const MAX_INDICES: usize = 24_000_000;

type Matrix = [f64; 16];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// 🚫️ A refused scene graph, stated with its cause.
fn refusal(kind: semio_framework_value::ValueRefusalKind, cause: String) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(kind, format!("SemioMeshFromGltf: {cause}")))
}

fn invalid(cause: String) -> store::PackError {
    refusal(semio_framework_value::ValueRefusalKind::InvalidValue, cause)
}

fn excessive(cause: String) -> store::PackError {
    refusal(semio_framework_value::ValueRefusalKind::OwnershipLimit, cause)
}

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|at| (0..4).map(|k| a[k * 4 + at % 4] * b[at / 4 * 4 + k]).sum::<f64>())
}

/// 🧭️ The column-major local transform of a node: its matrix, else translation · rotation · scale.
fn local_matrix(node: &GltfNode) -> Result<Matrix, store::PackError> {
    let matrix = node.matrix.unwrap_or_else(|| {
        let rotation = node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let length = rotation.iter().map(|value| value * value).sum::<f64>().sqrt();
        let [x, y, z, w] = if length > 0.0 { rotation.map(|value| value / length) } else { [0.0, 0.0, 0.0, 1.0] };
        let [sx, sy, sz] = node.scale.unwrap_or([1.0, 1.0, 1.0]);
        let [tx, ty, tz] = node.translation.unwrap_or([0.0, 0.0, 0.0]);
        [
            (1.0 - 2.0 * (y * y + z * z)) * sx, 2.0 * (x * y + z * w) * sx, 2.0 * (x * z - y * w) * sx, 0.0,
            2.0 * (x * y - z * w) * sy, (1.0 - 2.0 * (x * x + z * z)) * sy, 2.0 * (y * z + x * w) * sy, 0.0,
            2.0 * (x * z + y * w) * sz, 2.0 * (y * z - x * w) * sz, (1.0 - 2.0 * (x * x + y * y)) * sz, 0.0,
            tx, ty, tz, 1.0,
        ]
    });
    if matrix.iter().any(|value| !value.is_finite()) || [matrix[3], matrix[7], matrix[11], matrix[15]] != [0.0, 0.0, 0.0, 1.0] { return Err(invalid("a node transform is not a finite affine matrix".to_string())); }
    Ok(matrix)
}

/// 🌳️ Every mesh the default scene draws (all root nodes without a scene) with its world matrix, in scene order.
fn mesh_instances(document: &GltfDocument) -> Result<Vec<(usize, Matrix)>, store::PackError> {
    let nodes = &document.nodes;
    if nodes.len() > MAX_NODES { return Err(excessive(format!("more than {MAX_NODES} nodes"))); }
    let scene = document.scene.or_else(|| (!document.scenes.is_empty()).then_some(0));
    let roots: Vec<usize> = match scene {
        Some(index) => document.scenes.get(index).ok_or_else(|| invalid(format!("scene {index} does not exist")))?.nodes.clone(),
        None => {
            let mut child = vec![false; nodes.len()];
            for index in nodes.iter().flat_map(|node| node.children.iter()) {
                if let Some(flag) = child.get_mut(*index) { *flag = true; }
            }
            (0..nodes.len()).filter(|index| !child[*index]).collect()
        }
    };
    let mut pending: Vec<(usize, Matrix, usize)> = roots.iter().rev().map(|index| (*index, IDENTITY, 1)).collect();
    let mut visited = vec![false; nodes.len()];
    let mut instances = Vec::new();
    while let Some((index, parent, depth)) = pending.pop() {
        let node = nodes.get(index).ok_or_else(|| invalid(format!("node {index} does not exist")))?;
        if std::mem::replace(&mut visited[index], true) { return Err(invalid(format!("node {index} is reached twice: the node hierarchy holds a cycle or a shared child"))); }
        if depth > MAX_DEPTH { return Err(excessive(format!("the node hierarchy is deeper than {MAX_DEPTH} levels"))); }
        let world = multiply(&parent, &local_matrix(node)?);
        if let Some(mesh) = node.mesh { instances.push((mesh, if node.skin.is_some() { IDENTITY } else { world })); }
        if pending.len() + node.children.len() > MAX_NODES { return Err(excessive(format!("more than {MAX_NODES} node references"))); }
        pending.extend(node.children.iter().rev().map(|child| (*child, world, depth + 1)));
    }
    if scene.is_none() && visited.contains(&false) { return Err(invalid("the node hierarchy holds a cycle".to_string())); }
    Ok(instances)
}

/// 🧱️ One primitive in world space: normals follow the inverse transpose, a mirroring matrix reverses the winding.
fn placed_primitive(source: &SemioPrimitive, m: &Matrix, id: String) -> Result<SemioPrimitive, store::PackError> {
    let mut out = source.clone();
    out.id = id;
    if *m == IDENTITY { return Ok(out); }
    for point in &mut out.positions {
        let [x, y, z]: [f64; 3] = std::array::from_fn(|row| m[row] * point.x + m[4 + row] * point.y + m[8 + row] * point.z + m[12 + row]);
        if [x, y, z].iter().any(|value| !(*value as f32).is_finite()) { return Err(invalid("a node transform moves a vertex out of the finite range".to_string())); }
        *point = SemioPoint3 { x, y, z };
    }
    let column = |i: usize| [m[i * 4], m[i * 4 + 1], m[i * 4 + 2]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let cofactors = [cross(column(1), column(2)), cross(column(2), column(0)), cross(column(0), column(1))];
    let determinant: f64 = column(0).iter().zip(cofactors[0]).map(|(a, b)| a * b).sum();
    let sign = if determinant < 0.0 { -1.0 } else { 1.0 };
    let mut degenerate = false;
    for normal in &mut out.normals {
        let v: [f64; 3] = std::array::from_fn(|row| sign * (cofactors[0][row] * normal.x + cofactors[1][row] * normal.y + cofactors[2][row] * normal.z));
        let length = v.iter().map(|value| value * value).sum::<f64>().sqrt();
        if length > 0.0 && length.is_finite() { *normal = SemioPoint3 { x: v[0] / length, y: v[1] / length, z: v[2] / length }; } else { degenerate = true; }
    }
    if degenerate { out.normals.clear(); }
    if determinant < 0.0 && matches!(out.topology, SemioTopology::Triangles | SemioTopology::TriangleStrip | SemioTopology::TriangleFan) {
        let order: Vec<u32> = if out.indices.is_empty() { (0..out.positions.len() as u32).collect() } else { std::mem::take(&mut out.indices) };
        out.indices = match out.topology {
            SemioTopology::TriangleStrip => order.windows(3).enumerate().flat_map(|(i, t)| if i % 2 == 0 { [t[0], t[2], t[1]] } else { [t[0], t[1], t[2]] }).collect(),
            SemioTopology::TriangleFan => match order.split_first() {
                Some((first, rest)) => rest.windows(2).flat_map(|pair| [*first, pair[1], pair[0]]).collect(),
                None => Vec::new(),
            },
            _ => order.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect(),
        };
        out.topology = SemioTopology::Triangles;
    }
    Ok(out)
}

/// 🎬️ Instances the meshes per drawing node; a file that draws no mesh through a node keeps its meshes as authored.
fn place(document: &GltfDocument, mut snapshot: SemioMeshSnapshot) -> Result<SemioMeshSnapshot, store::PackError> {
    let instances = mesh_instances(document)?;
    if instances.is_empty() { return Ok(snapshot); }
    let source = std::mem::take(&mut snapshot.meshes);
    let mut uses = vec![0usize; source.len()];
    let (mut primitive_total, mut vertex_total, mut index_total) = (0usize, 0usize, 0usize);
    let mut placed = Vec::with_capacity(instances.len());
    for (index, world) in instances {
        let mesh = source.get(index).ok_or_else(|| invalid(format!("mesh {index} does not exist")))?;
        for primitive in &mesh.primitives {
            primitive_total = primitive_total.saturating_add(1);
            vertex_total = vertex_total.saturating_add(primitive.positions.len());
            index_total = index_total.saturating_add(primitive.indices.len().max(primitive.positions.len()));
        }
        if primitive_total > MAX_PRIMITIVES || vertex_total > MAX_VERTICES || index_total > MAX_INDICES { return Err(excessive(format!("the instanced scene exceeds {MAX_PRIMITIVES} primitives, {MAX_VERTICES} vertices or {MAX_INDICES} indices"))); }
        uses[index] += 1;
        let id = match uses[index] { 1 => mesh.id.clone(), n => format!("{}~{n}", mesh.id) };
        let primitives = mesh.primitives.iter().enumerate().map(|(part, primitive)| placed_primitive(primitive, &world, format!("{id}-prim-{part}"))).collect::<Result<Vec<_>, store::PackError>>()?;
        placed.push(SemioMesh { id, primitives });
    }
    snapshot.meshes = placed;
    Ok(snapshot)
}
//#endregion 🔖️Placement

pub struct SemioMeshFromGltf;

impl SemioMeshFromGltf {
    /// 📚️ The file's meshes in their own coordinates, one per glTF mesh in document order, for readers that place nodes themselves.
    pub fn local(from: &GltfSnapshot) -> Result<SemioMeshSnapshot, store::PackError> {
        let document = &from.document;

        let materials: Vec<SemioMaterial> = document
            .materials
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let pbr = m.pbr_metallic_roughness.clone().unwrap_or_default();
                Ok(SemioMaterial {
                    id: format!("mat-{i}"),
                    base_color: SemioRgba { r: pbr.base_color_factor[0] as f32, g: pbr.base_color_factor[1] as f32, b: pbr.base_color_factor[2] as f32, a: pbr.base_color_factor[3] as f32 },
                    metallic: pbr.metallic_factor as f32,
                    roughness: pbr.roughness_factor as f32,
                    base_color_texture: texture_id(document, pbr.base_color_texture.as_ref().map(|info| info.index))?,
                    metallic_roughness_texture: texture_id(document, pbr.metallic_roughness_texture.as_ref().map(|info| info.index))?,
                    normal_texture: texture_id(document, m.normal_texture.as_ref().map(|info| info.index))?,
                    occlusion_texture: texture_id(document, m.occlusion_texture.as_ref().map(|info| info.index))?,
                    emissive_texture: texture_id(document, m.emissive_texture.as_ref().map(|info| info.index))?,
                })
            })
            .collect::<Result<_, store::PackError>>()?;

        let textures: Vec<SemioTexture> = document.images.iter().enumerate().map(|(i, img)| Ok(SemioTexture { id: format!("tex-{i}"), mime: img.mime_type.clone().unwrap_or_else(|| img.uri.as_deref().and_then(|uri| uri.strip_prefix("data:")).and_then(|value| value.split_once(';')).map(|(mime,_)|mime.to_owned()).unwrap_or_default()), bytes: resolve_image_bytes(document, &from.buffers, img)? })).collect::<Result<_, store::PackError>>()?;

        let mut meshes = Vec::with_capacity(document.meshes.len());
        for (mi, gmesh) in document.meshes.iter().enumerate() {
            let mesh_id = gmesh.name.clone().unwrap_or_else(|| format!("mesh-{mi}"));
            let mut primitives = Vec::with_capacity(gmesh.primitives.len());
            for (pi, prim) in gmesh.primitives.iter().enumerate() {
                let material_id = prim.material.map(|idx| format!("mat-{idx}"));
                let sp = decode_primitive(document, &from.buffers, prim, format!("{mesh_id}-prim-{pi}"), material_id).map_err(|e| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshFromGltf: mesh {mi} primitive {pi}: {e}"))))?;
                primitives.push(sp);
            }
            meshes.push(SemioMesh { id: mesh_id, primitives });
        }

        Ok(SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes, materials, textures })
    }
}

impl ArtifactDeserializer for SemioMeshFromGltf {
    type From = GltfSnapshot;
    type Into = SemioMeshSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn deserialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::deserialize(from).await?);
        out = dropped(out, "semio.mesh-gltf.scene", from.document.skins.len() + from.document.cameras.len(), "skins or cameras were dropped.", "Skins oder Kameras wurden verworfen.");
        out = dropped(out, "semio.mesh-gltf.animations", from.document.animations.len(), "animations were dropped.", "Animationen wurden verworfen.");
        Ok(out)
    }

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        place(&from.document, Self::local(from)?)
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
