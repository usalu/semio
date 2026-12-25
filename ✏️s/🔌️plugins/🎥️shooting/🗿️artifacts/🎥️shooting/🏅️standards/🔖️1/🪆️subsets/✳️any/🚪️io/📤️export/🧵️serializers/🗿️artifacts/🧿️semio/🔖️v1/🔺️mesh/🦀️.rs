//! 🔺️ shooting -> `s.stdio.semio@v1/mesh`: the embedded glTF assets placed in the scene.
//! Shooting is right-handed Z-up with assets placed by origin, quaternion `[x, y, z, w]` and per-axis scale around a glTF frame
//! turned +90° about X; the mesh hub is Y-up, so a world point `(x, y, z)` is written as `(x, z, -y)`.

use crate::{shooting_asset_scale, ShootingAsset, ShootingSnapshot};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_geometry;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

pub const SEMIO_MESH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

/// ⚠️ A typed loss of one kind of information.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostic
}

fn invalid(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}

/// 🔄️ Rotates `v` by the unit quaternion of `q` (`[x, y, z, w]`).
fn rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let length = q.iter().map(|part| part * part).sum::<f64>().sqrt();
    if length == 0.0 {
        return v;
    }
    let [x, y, z, w] = q.map(|part| part / length);
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let twice = cross([x, y, z], v).map(|part| 2.0 * part);
    let turned = cross([x, y, z], twice);
    [v[0] + w * twice[0] + turned[0], v[1] + w * twice[1] + turned[1], v[2] + w * twice[2] + turned[2]]
}

/// 📍️ The hub position of a glTF-frame point of `asset`.
pub fn place_point(asset: &ShootingAsset, point: SemioPoint3) -> SemioPoint3 {
    let scale = shooting_asset_scale(asset);
    let scaled = [point.x * scale[0], -point.z * scale[1], point.y * scale[2]];
    let turned = rotate(asset.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), scaled);
    let world: [f64; 3] = std::array::from_fn(|axis| turned[axis] + asset.origin[axis]);
    SemioPoint3 { x: world[0], y: world[2], z: -world[1] }
}

fn place_normal(asset: &ShootingAsset, normal: SemioPoint3) -> SemioPoint3 {
    let scale = shooting_asset_scale(asset).map(|factor| if factor == 0.0 { 1.0 } else { factor });
    let turned = rotate(asset.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), [normal.x / scale[0], -normal.z / scale[1], normal.y / scale[2]]);
    let length = turned.iter().map(|part| part * part).sum::<f64>().sqrt();
    let [x, y, z] = if length == 0.0 { turned } else { turned.map(|part| part / length) };
    SemioPoint3 { x, y: z, z: -y }
}

fn gltf_of(asset: &ShootingAsset) -> Result<Option<GltfSnapshot>, String> {
    let Some((_, payload)) = asset.url.strip_prefix("data:").and_then(|url| url.split_once(";base64,")) else { return Ok(None) };
    if !matches!(asset.format.as_str(), "glb" | "gltf") {
        return Ok(None);
    }
    let bytes = semio_framework_value::bytes::decode_base64(payload)?;
    if bytes.starts_with(b"glTF") { decode_glb(&bytes) } else { parse_gltf_document(&bytes) }.map(Some)
}

/// 🌳️ Whether every mesh is drawn at most once and untransformed, so its primitives are the model's geometry.
fn is_flat(snapshot: &GltfSnapshot) -> bool {
    let mut drawn = std::collections::BTreeSet::new();
    snapshot.document.nodes.iter().all(|node| node.matrix.is_none() && node.translation.is_none() && node.rotation.is_none() && node.scale.is_none() && node.mesh.is_none_or(|mesh| drawn.insert(mesh)))
}

fn geometry(asset: &ShootingAsset, snapshot: &GltfSnapshot, diagnostics: &mut Vec<Diagnostic>) -> IoResult<SemioMeshSnapshot> {
    if is_flat(snapshot) {
        let value = ::semio_framework_async::poll::resolve_ready(<SemioMeshFromGltf as ArtifactDeserializer>::deserialize(snapshot)).map_err(|error| invalid(format!("asset {:?}: {error}", asset.id)))?;
        return Ok(IoOutcome::clean(value));
    }
    diagnostics.push(loss("shooting.export.materials", format!("asset {:?} has a transformed node hierarchy; its triangles are placed and its materials, normals and uvs are dropped", asset.id)));
    let (positions, indices, _) = scene_geometry(&snapshot.document, &snapshot.buffers);
    let primitive = SemioPrimitive { id: "triangles".into(), topology: SemioTopology::Triangles, positions: positions.into_iter().map(|[x, y, z]| SemioPoint3 { x, y, z }).collect(), indices, ..Default::default() };
    Ok(IoOutcome::clean(SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes: vec![SemioMesh { id: "scene".into(), primitives: vec![primitive] }], materials: Vec::new(), textures: Vec::new() }))
}

fn scene_losses(from: &ShootingSnapshot, diagnostics: &mut Vec<Diagnostic>) {
    if !from.shots.is_empty() {
        diagnostics.push(loss("shooting.export.shots", format!("{} shots have no mesh counterpart", from.shots.len())));
    }
    if !from.saved_cameras.is_empty() {
        diagnostics.push(loss("shooting.export.cameras", format!("{} saved cameras have no mesh counterpart", from.saved_cameras.len())));
    }
    diagnostics.push(loss("shooting.export.lighting", "scene lighting and materials have no mesh counterpart"));
    if from.emblem.is_some() {
        diagnostics.push(loss("shooting.export.emblem", "the emblem image is not part of the scene geometry"));
    }
}

pub struct ShootingIntoSemioMesh;

impl Serializer<ShootingSnapshot> for ShootingIntoSemioMesh {
    const INTO: Dialect = SEMIO_MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &ShootingSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut diagnostics = Vec::new();
        scene_losses(from, &mut diagnostics);
        let mut hub = SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes: Vec::new(), materials: Vec::new(), textures: Vec::new() };
        for asset in &from.assets {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let snapshot = match gltf_of(asset).map_err(|error| invalid(format!("asset {:?}: {error}", asset.id)))? {
                Some(snapshot) => snapshot,
                None => {
                    let held = if asset.url.starts_with("semio-blob:") { "keeps its model beside the document" } else { "embeds no glTF model" };
                    diagnostics.push(loss("shooting.export.geometry", format!("asset {:?} {held}; it has no geometry here", asset.id)));
                    continue;
                }
            };
            let outcome = geometry(asset, &snapshot, &mut diagnostics)?;
            let scoped = |id: &str| format!("{}/{id}", asset.id);
            let mirrored = shooting_asset_scale(asset).iter().product::<f64>() < 0.0;
            let count = outcome.value.meshes.len();
            for (index, mut mesh) in outcome.value.meshes.into_iter().enumerate() {
                mesh.id = if count == 1 { asset.id.clone() } else { scoped(&index.to_string()) };
                for primitive in &mut mesh.primitives {
                    primitive.id = scoped(&primitive.id);
                    primitive.positions.iter_mut().for_each(|point| *point = place_point(asset, *point));
                    primitive.normals.iter_mut().for_each(|normal| *normal = place_normal(asset, *normal));
                    primitive.material_id = primitive.material_id.as_deref().map(scoped);
                    if mirrored && primitive.topology == SemioTopology::Triangles {
                        if primitive.indices.is_empty() {
                            primitive.indices = (0..primitive.positions.len() as u32).collect();
                        }
                        primitive.indices.chunks_exact_mut(3).for_each(|face| face.swap(1, 2));
                    }
                }
                hub.meshes.push(mesh);
            }
            for mut material in outcome.value.materials {
                material.id = scoped(&material.id);
                for slot in [&mut material.base_color_texture, &mut material.metallic_roughness_texture, &mut material.normal_texture, &mut material.occlusion_texture, &mut material.emissive_texture] {
                    *slot = slot.as_deref().map(scoped);
                }
                hub.materials.push(material);
            }
            hub.textures.extend(outcome.value.textures.into_iter().map(|mut texture| {
                texture.id = scoped(&texture.id);
                texture
            }));
        }
        Ok(IoOutcome { value: IoPayload::Binary(<SemioMeshSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&hub)), diagnostics })
    }
}
