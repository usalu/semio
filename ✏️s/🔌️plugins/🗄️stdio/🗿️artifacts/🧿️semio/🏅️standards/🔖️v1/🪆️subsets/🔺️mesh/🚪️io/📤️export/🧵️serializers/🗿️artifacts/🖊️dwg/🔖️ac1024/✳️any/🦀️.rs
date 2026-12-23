//! 📤️ `s.stdio.semio/v1/mesh` → `dwg` (ac1024) — mirrors the import leaf. Builds one
//! `DwgGeometry::PolyfaceMesh` entity per `SemioMesh` (one real DWG layer, named after the mesh's
//! own `id`, per `DwgDrawing::ensure_layer`), then encodes the whole `DwgDrawing` through the
//! relocated (ticket 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS G2) hand-
//! rolled DWG logical model. Native bytes are materialized only by the DWG serializer.
//!
//! 🔖 Documented lossiness (mirrors the import leaf's list): non-`Triangles` topology is a hard
//! `Err` (`DwgGeometry::PolyfaceMesh` has no fan/strip semantics to preserve, matching the OBJ/
//! gltf mesh bridges' own convention); `normals`/`uvs`/`colors`/`material_id` have no DWG
//! polyface-mesh field to round-trip through and are dropped (DWG entities carry vertex
//! positions + face indices only).

#[cfg(test)]
use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioTopology};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgColor;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgEntity;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgGeometry;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId::ANY };

/// 📐 The logical drawing bridge's version identifier.

//#region 🔖️Serializer
pub struct SemioMeshToDwg;

impl ArtifactSerializer for SemioMeshToDwg {
    type From = SemioMeshSnapshot;
    type Into = DwgSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::serialize(from).await?);
        let primitives: Vec<_> = from.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
        out = dropped(out, "semio.mesh-dwg.colors", primitives.iter().filter(|primitive| !primitive.colors.is_empty()).count(), "primitives lost their vertex colors.", "Primitive haben ihre Eckpunktfarben verloren.");
        out = dropped(out, "semio.mesh-dwg.uvs", primitives.iter().filter(|primitive| !primitive.uvs.is_empty()).count(), "primitives lost their texture coordinates.", "Primitive haben ihre Texturkoordinaten verloren.");
        out = dropped(out, "semio.mesh-dwg.normals", primitives.iter().filter(|primitive| !primitive.normals.is_empty()).count(), "primitives lost their vertex normals.", "Primitive haben ihre Eckpunktnormalen verloren.");
        out = dropped(out, "semio.mesh-dwg.materials", from.materials.len(), "materials were dropped.", "Materialien wurden verworfen.");
        out = dropped(out, "semio.mesh-dwg.textures", from.textures.len(), "textures were dropped.", "Texturen wurden verworfen.");
        out = dropped(out, "semio.mesh-dwg.primitives", from.meshes.iter().map(|mesh| mesh.primitives.len().saturating_sub(1)).sum(), "primitive boundaries inside a mesh were merged away.", "Primitivgrenzen innerhalb eines Netzes sind entfallen.");
        Ok(out)
    }

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut drawing = DwgDrawing::default();
        for mesh in &from.meshes {
            let layer = drawing.ensure_layer(&mesh.id);
            let mut vertices: Vec<[f64; 3]> = Vec::new();
            let mut faces: Vec<[i32; 4]> = Vec::new();
            for prim in &mesh.primitives {
                if prim.topology != SemioTopology::Triangles {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner, format!("SemioMeshToDwg: primitive {:?} has topology {:?}; this codec only exports Triangles", prim.id, prim.topology))));
                }
                let base = vertices.len() as i32;
                for p in &prim.positions {
                    vertices.push([p.x, p.y, p.z]);
                }
                let corner_indices: Vec<u32> = if !prim.indices.is_empty() {
                    if prim.indices.len() % 3 != 0 {
                        return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToDwg: primitive {:?} indices length {} is not a multiple of 3", prim.id, prim.indices.len()))));
                    }
                    prim.indices.clone()
                } else {
                    if prim.positions.len() % 3 != 0 {
                        return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToDwg: non-indexed primitive {:?} has {} positions, not a multiple of 3", prim.id, prim.positions.len()))));
                    }
                    (0..prim.positions.len() as u32).collect()
                };
                for tri in corner_indices.chunks(3) {
                    let [a, b, c] = [tri[0] as i32 + base + 1, tri[1] as i32 + base + 1, tri[2] as i32 + base + 1];
                    faces.push([a, b, c, c]);
                }
            }
            if vertices.is_empty() {
                continue;
            }
            drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry: DwgGeometry::PolyfaceMesh { vertices, faces } });
        }

        let snapshot = DwgSnapshot::from_drawing(&drawing).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
        Ok(snapshot)
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
