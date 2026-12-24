//! 🕸️ lowpoly -> `s.stdio.semio@v1/mesh`: one mesh per object, named after it, with one triangle primitive carrying corner normals, UVs, vertex colours and the
//! composited paint as the base colour texture. Both sides are y-up, so positions are not turned; the hub counts `v` from the top of the image, so `v` is flipped.
//!
//! 🔖 `IoFidelity::Lossy`: the hub has no polygons, no transforms, no paint layers and no attributes besides normals, UVs and colours.

use crate::routes::{dropped, lowpoly_losses, refused, Loss};
use crate::scene::{export_objects, triangles_of, ExportOptions, SceneObject};
use semio_os_kernel::io::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba, SemioUv};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTexture, SemioTopology};
use std::collections::{HashMap, HashSet};

/// 🕸️ The mesh hub dialect.
pub const MESH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

fn point([x, y, z]: [f32; 3]) -> SemioPoint3 {
    SemioPoint3 { x: f64::from(x), y: f64::from(y), z: f64::from(z) }
}

fn primitive(object: &SceneObject, id: &str, material: Option<String>) -> SemioPrimitive {
    let mut primitive = SemioPrimitive { id: id.into(), topology: SemioTopology::Triangles, material_id: material, ..SemioPrimitive::default() };
    let textured = object.faces.iter().flat_map(|face| &face.corners).any(|corner| corner.uv.is_some());
    let coloured = object.faces.iter().flat_map(|face| &face.corners).any(|corner| corner.color.is_some());
    let mut pool: HashMap<(u32, [u32; 2], [u32; 3], [u32; 4]), u32> = HashMap::new();
    for face in &object.faces {
        for triple in triangles_of(&object.positions, face) {
            for corner in triple.map(|at| face.corners[at]) {
                let uv = corner.uv.unwrap_or_default();
                let normal = corner.normal.unwrap_or_default();
                let color = corner.color.unwrap_or([1.0; 4]);
                let index = *pool.entry((corner.vertex, uv.map(f32::to_bits), normal.map(f32::to_bits), color.map(f32::to_bits))).or_insert_with(|| {
                    primitive.positions.push(point(object.positions[corner.vertex as usize]));
                    primitive.normals.push(point(normal));
                    if textured {
                        primitive.uvs.push(SemioUv { u: f64::from(uv[0]), v: 1.0 - f64::from(uv[1]) });
                    }
                    if coloured {
                        primitive.colors.push(SemioRgba { r: color[0], g: color[1], b: color[2], a: color[3] });
                    }
                    (primitive.positions.len() - 1) as u32
                });
                primitive.indices.push(index);
            }
        }
    }
    primitive
}

/// 🧊️ The document as a mesh hub snapshot, placed in world space.
pub fn mesh_of(snapshot: &LowpolySnapshot, control: &mut IoRunControl<'_, '_>) -> IoResult<SemioMeshSnapshot> {
    let mut mesh = SemioMeshSnapshot::default();
    let mut names = HashSet::new();
    for object in &snapshot.objects {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let mut one = snapshot.clone();
        one.objects = vec![object.clone()];
        let Some(part) = export_objects(&one, &ExportOptions { apply_transforms: true, ..ExportOptions::default() }).map_err(refused)?.pop() else { continue };
        let mut name = part.name.clone();
        let mut suffix = 2;
        while !names.insert(name.clone()) {
            name = format!("{} {suffix}", part.name);
            suffix += 1;
        }
        let material = part.texture.as_ref().map(|_| format!("{}-paint", object.id));
        if let (Some(texture), Some(id)) = (&part.texture, &material) {
            let bytes = semio_framework_pixels::encode_png_rgba8(texture.width, texture.height, &texture.pixels).map_err(|error| refused(format!("texture: {error:?}")))?;
            mesh.textures.push(SemioTexture { id: id.clone(), mime: "image/png".into(), bytes });
            mesh.materials.push(SemioMaterial { id: id.clone(), base_color: SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, roughness: 1.0, base_color_texture: Some(id.clone()), ..SemioMaterial::default() });
        }
        mesh.meshes.push(SemioMesh { id: name, primitives: vec![primitive(&part, &object.id, material)] });
    }
    Ok(IoOutcome { value: mesh, diagnostics: dropped(&lowpoly_losses(snapshot, &[Loss::Polygons, Loss::Transforms, Loss::PaintLayers, Loss::Attributes, Loss::EmptyObjects])) })
}

/// 🧵️ `s.lowpoly.lowpoly@1/*` -> `s.stdio.semio@v1/mesh`.
pub struct LowpolyIntoMesh;

impl Serializer<LowpolySnapshot> for LowpolyIntoMesh {
    const INTO: Dialect = MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &LowpolySnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let outcome = mesh_of(from, control)?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}
