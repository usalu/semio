//! 🕸️ lowpoly <- `s.stdio.semio@v1/mesh`: one object per mesh and material, named after the mesh, with welded positions, corner normals, UVs, vertex colours and the
//! base colour texture or factor as the paint layer. Both sides are y-up; the hub counts `v` from the top of the image, so `v` is flipped.
//!
//! 🔖 `IoFidelity::Lossy`: points, lines and the material channels besides the base colour are dropped, and the texture is resampled to the paint extent.

use crate::routes::{dropped, payload_bytes, refused};
use crate::scene::{infer_smoothing, objects_from_scene, solid_texture, weld, Corner, Face, Scene, SceneObject, Texture, MAXIMUM_OBJECTS, PAINT_SIDE};
use semio_os_kernel::io::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolySnapshot, LOWPOLY_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMeshSnapshot, SemioPrimitive, SemioTopology};

fn triangles(primitive: &SemioPrimitive) -> Vec<[u32; 3]> {
    let order: Vec<u32> = if primitive.indices.is_empty() { (0..primitive.positions.len() as u32).collect() } else { primitive.indices.clone() };
    match primitive.topology {
        SemioTopology::Triangles => order.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
        SemioTopology::TriangleStrip => order.windows(3).enumerate().map(|(at, t)| if at % 2 == 0 { [t[0], t[1], t[2]] } else { [t[1], t[0], t[2]] }).collect(),
        SemioTopology::TriangleFan => order.get(1..).unwrap_or_default().windows(2).map(|t| [order[0], t[0], t[1]]).collect(),
        SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => Vec::new(),
    }
}

fn texture_of(from: &SemioMeshSnapshot, material: &SemioMaterial, losses: &mut Vec<(&'static str, &'static str)>) -> Result<Option<Texture>, IoError> {
    if let Some(id) = &material.base_color_texture {
        let source = from.textures.iter().find(|texture| &texture.id == id).ok_or_else(|| refused(format!("material {:?} names a missing texture", material.id)))?;
        let texture = crate::import::deserializers::artifacts::obj::v3_0::any::decode_texture(source.bytes.clone()).map_err(refused)?;
        if (texture.width, texture.height) != (PAINT_SIDE as u32, PAINT_SIDE as u32) {
            losses.push(("lowpoly.mesh.texture-size", "textures were resampled to the paint extent"));
        }
        return Ok(Some(texture));
    }
    let color = material.base_color;
    Ok(Some(solid_texture([color.r, color.g, color.b, color.a].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8))))
}

/// 🧊️ The mesh hub snapshot as a lowpoly document; refuses one without a triangle.
pub fn lowpoly_of(from: &SemioMeshSnapshot, control: &mut IoRunControl<'_, '_>) -> IoResult<LowpolySnapshot> {
    let mut losses = Vec::new();
    let mut scene = Scene::default();
    let mut sources = 0usize;
    for mesh in &from.meshes {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let mut parts: Vec<(Option<&String>, SceneObject)> = Vec::new();
        for primitive in &mesh.primitives {
            let triples = triangles(primitive);
            if triples.is_empty() {
                if !primitive.positions.is_empty() {
                    losses.push(("lowpoly.mesh.points-lines", "points and lines have no lowpoly counterpart"));
                }
                continue;
            }
            let material = primitive.material_id.as_ref();
            let at = match parts.iter().position(|(known, _)| *known == material) {
                Some(at) => at,
                None => {
                    let found = material.and_then(|id| from.materials.iter().find(|material| &material.id == id));
                    let texture = match found {
                        Some(found) => {
                            if found.metallic != 0.0 || found.roughness != 1.0 || found.metallic_roughness_texture.is_some() || found.normal_texture.is_some() || found.occlusion_texture.is_some() || found.emissive_texture.is_some() {
                                losses.push(("lowpoly.mesh.material", "only the base colour of a material survives"));
                            }
                            texture_of(from, found, &mut losses)?
                        }
                        None => None,
                    };
                    parts.push((material, SceneObject { name: mesh.id.clone(), texture, ..SceneObject::default() }));
                    parts.len() - 1
                }
            };
            let object = &mut parts[at].1;
            let first = object.positions.len() as u32;
            object.positions.extend(primitive.positions.iter().map(|p| [p.x as f32, p.y as f32, p.z as f32]));
            for triple in triples {
                let corners = triple
                    .iter()
                    .map(|&index| {
                        let at = index as usize;
                        if at >= primitive.positions.len() {
                            return Err(refused(format!("primitive {:?} indexes a vertex it does not have", primitive.id)));
                        }
                        Ok(Corner {
                            vertex: first + index,
                            uv: primitive.uvs.get(at).map(|uv| [uv.u as f32, (1.0 - uv.v) as f32]),
                            normal: primitive.normals.get(at).map(|n| [n.x as f32, n.y as f32, n.z as f32]),
                            color: primitive.colors.get(at).map(|c| [c.r, c.g, c.b, c.a]),
                        })
                    })
                    .collect::<Result<Vec<_>, IoError>>()?;
                object.faces.push(Face { corners, smooth: false });
            }
        }
        for (_, mut object) in parts {
            weld(&mut object);
            infer_smoothing(&mut object);
            sources += object.faces.len();
            scene.objects.push(object);
        }
    }
    if scene.objects.len() > MAXIMUM_OBJECTS {
        losses.push(("lowpoly.mesh.merged-objects", "parts beyond the object ceiling were merged into one object"));
    }
    let objects = objects_from_scene(scene, &[], "").map_err(refused)?;
    let kept: usize = objects.iter().filter_map(|object| object.mesh_state.as_ref()).map(|state| state.faces.len()).sum();
    if kept != sources {
        losses.push(("lowpoly.mesh.degenerate", "degenerate faces were dropped"));
    }
    losses.sort_unstable();
    losses.dedup();
    Ok(IoOutcome { value: LowpolySnapshot { schema: LOWPOLY_DOCUMENT_SCHEMA.into(), objects, groups: Vec::new() }, diagnostics: dropped(&losses) })
}

/// 🧩️ `s.stdio.semio@v1/mesh` -> `s.lowpoly.lowpoly@1/*`.
pub struct MeshIntoLowpoly;

impl Deserializer<LowpolySnapshot> for MeshIntoLowpoly {
    const FROM: Dialect = crate::export::serializers::artifacts::semio::v1::mesh::MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LowpolySnapshot> {
        let from = <SemioMeshSnapshot as pack::snapshot::ArtifactPack>::decode_pack(payload_bytes(payload)).map_err(refused)?;
        lowpoly_of(&from, control)
    }
}
