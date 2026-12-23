//! 📤️ Serialize `s.stdio.semio/v1/mesh` into `s.stdio.stl/ascii/*` — mirror of the sibling
//! deserializer leaf. STL is Triangles-only, non-indexed, one-normal-per-facet, no material/UV/
//! color/multi-mesh concept — every mismatch below is a REAL, documented impedance gap, not a
//! silent drop:
//!
//! - A primitive whose `topology != Triangles` cannot be represented at all -> hard `Err`.
//! - `indices`, if present, must group into complete triangles (len % 3 == 0); non-indexed
//!   positions must themselves already be a flat triangle soup (len % 3 == 0).
//! - Per-vertex `normals` (if present) collapse to ONE facet normal per triangle (averaged, then
//!   renormalized) — STL structurally cannot carry 3 independent per-vertex normals; when the 3
//!   corner normals already agree (the common case, and what the sibling deserializer produces),
//!   this average is exact, not lossy.
//! - `uvs`/`colors`/`material_id` are dropped entirely (STL has no field for any of them).
//! - Multiple `SemioMesh`es flatten into ONE `solid` (STL is single-solid); `solid_name` is the
//!   FIRST mesh's id — later meshes' id boundaries are not preserved in the STL output.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioTopology};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_stl::schema::snapshot::StlTriangle;
use semio_s_artifact_stdio_stl::StlSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId::ANY };

//#region 🔖️NormalMath
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn face_normal(v0: SemioPoint3, v1: SemioPoint3, v2: SemioPoint3) -> [f64; 3] {
    let e1 = [v1.x - v0.x, v1.y - v0.y, v1.z - v0.z];
    let e2 = [v2.x - v0.x, v2.y - v0.y, v2.z - v0.z];
    let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
    normalize(n)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn average_normal(n0: SemioPoint3, n1: SemioPoint3, n2: SemioPoint3) -> [f64; 3] {
    normalize([(n0.x + n1.x + n2.x) / 3.0, (n0.y + n1.y + n2.y) / 3.0, (n0.z + n1.z + n2.z) / 3.0])
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-12 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, 0.0]
    }
}
//#endregion 🔖️NormalMath

/// 🔺️ Converts one already-validated triangle with the canonical STL normal policy.
pub fn stl_facet_from_points(vertices: [SemioPoint3; 3], normals: Option<[SemioPoint3; 3]>) -> StlTriangle {
    let [v0, v1, v2] = vertices;
    let normal = match normals { Some([n0, n1, n2]) => average_normal(n0, n1, n2), None => face_normal(v0, v1, v2) };
    StlTriangle { normal, vertices: [[v0.x, v0.y, v0.z], [v1.x, v1.y, v1.z], [v2.x, v2.y, v2.z]] }
}

pub struct SemioMeshToStl;

impl ArtifactSerializer for SemioMeshToStl {
    type From = SemioMeshSnapshot;
    type Into = StlSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::serialize(from).await?);
        let primitives: Vec<_> = from.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
        out = dropped(out, "semio.mesh-stl.colors", primitives.iter().filter(|primitive| !primitive.colors.is_empty()).count(), "primitives lost their vertex colors.", "Primitive haben ihre Eckpunktfarben verloren.");
        out = dropped(out, "semio.mesh-stl.uvs", primitives.iter().filter(|primitive| !primitive.uvs.is_empty()).count(), "primitives lost their texture coordinates.", "Primitive haben ihre Texturkoordinaten verloren.");
        out = dropped(out, "semio.mesh-stl.materials", from.materials.len(), "materials were dropped.", "Materialien wurden verworfen.");
        out = dropped(out, "semio.mesh-stl.textures", from.textures.len(), "textures were dropped.", "Texturen wurden verworfen.");
        out = dropped(out, "semio.mesh-stl.primitives", primitives.len().saturating_sub(1), "primitive or mesh boundaries were merged away.", "Primitiv- oder Netzgrenzen sind beim Zusammenführen entfallen.");
        out = dropped(out, "semio.mesh-stl.normals", primitives.iter().filter(|primitive| !primitive.normals.is_empty()).count(), "primitives had vertex normals reduced to one normal per facet.", "Primitive haben ihre Eckpunktnormalen auf eine Normale je Facette reduziert.");
        Ok(out)
    }

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let solid_name = from.meshes.first().map(|m| m.id.clone()).unwrap_or_default();
        let mut triangles = Vec::new();

        for mesh in &from.meshes {
            for prim in &mesh.primitives {
                if prim.topology != SemioTopology::Triangles {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner, format!("SemioMeshToStl: primitive {:?} has topology {:?}; STL can only represent Triangles", prim.id, prim.topology))));
                }
                let corner_indices: Vec<u32> = if !prim.indices.is_empty() {
                    if prim.indices.len() % 3 != 0 {
                        return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToStl: primitive {:?} indices length {} is not a multiple of 3", prim.id, prim.indices.len()))));
                    }
                    prim.indices.clone()
                } else {
                    if prim.positions.len() % 3 != 0 {
                        return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToStl: non-indexed primitive {:?} has {} positions, not a multiple of 3", prim.id, prim.positions.len()))));
                    }
                    (0..prim.positions.len() as u32).collect()
                };

                for face in corner_indices.chunks(3) {
                    let get = |i: u32| -> Result<SemioPoint3, store::PackError> { prim.positions.get(i as usize).copied().ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToStl: primitive {:?} index {i} out of bounds", prim.id)))) };
                    let (i0, i1, i2) = (face[0], face[1], face[2]);
                    let (v0, v1, v2) = (get(i0)?, get(i1)?, get(i2)?);
                    let normals = if !prim.normals.is_empty() {
                        let (n0, n1, n2) = (
                            *prim.normals.get(i0 as usize).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToStl: primitive {:?} normal index {i0} out of bounds", prim.id))))?,
                            *prim.normals.get(i1 as usize).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToStl: primitive {:?} normal index {i1} out of bounds", prim.id))))?,
                            *prim.normals.get(i2 as usize).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToStl: primitive {:?} normal index {i2} out of bounds", prim.id))))?,
                        );
                        Some([n0, n1, n2])
                    } else {
                        None
                    };
                    triangles.push(stl_facet_from_points([v0, v1, v2], normals));
                }
            }
        }

        Ok(StlSnapshot { schema: "stdio.stl".into(), solid_name, triangles })
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
