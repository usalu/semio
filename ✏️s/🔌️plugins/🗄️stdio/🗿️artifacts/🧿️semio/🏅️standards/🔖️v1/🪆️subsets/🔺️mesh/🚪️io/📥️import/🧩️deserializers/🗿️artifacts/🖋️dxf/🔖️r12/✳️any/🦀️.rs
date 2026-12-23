//! 📥️ Deserialize `s.stdio.semio/v1/mesh` from `s.stdio.dxf/r12/*`: `3DFACE`, `SOLID`, `MESH` and polyface or polygon meshes become triangles, one mesh per layer.
//!
//! 🔖 Documented lossiness: every other entity (lines, curves, text, block references) has no surface; [`dxf_skipped_entities`] counts them so a caller can report them.
//! Coordinates are taken as written; DXF has no normals, texture coordinates or materials.

use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::schema::snapshot::DxfValue;
use semio_s_artifact_stdio_dxf::{DxfEntity, DxfPolyline, DxfSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use {semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId,semio_plugin::ArtifactDeserializer};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

pub struct SemioMeshFromDxf;

fn number(codes: &[(i32, DxfValue)], wanted: i32) -> Option<f64> {
    codes.iter().find(|(code, _)| *code == wanted).and_then(|(_, value)| match value {
        DxfValue::Double { value } => Some(*value),
        DxfValue::Int { value } => Some(*value as f64),
        DxfValue::Str { value } => value.trim().parse().ok(),
        DxfValue::Point { .. } => None,
    })
}

/// 🕸️ The quads of a polygon mesh: a `POLYLINE` stating 71 rows and 72 columns.
fn polyline_faces(polyline: &DxfPolyline) -> Vec<Vec<[f64; 3]>> {
    let points: Vec<[f64; 3]> = polyline.vertices.iter().map(|vertex| [vertex.x, vertex.y, vertex.z]).collect();
    let size = |code| number(&polyline.unknown_group_codes, code).unwrap_or(0.0) as usize;
    let (rows, columns) = (size(71), size(72));
    if rows < 2 || columns < 2 || rows.checked_mul(columns) != Some(points.len()) {
        return Vec::new();
    }
    (0..rows - 1).flat_map(|row| (0..columns - 1).map(move |column| [row * columns + column, row * columns + column + 1, (row + 1) * columns + column + 1, (row + 1) * columns + column])).map(|quad| quad.iter().map(|index| points[*index]).collect()).collect()
}

fn indexed_faces(vertices: &[[f64; 3]], faces: &[Vec<usize>]) -> Vec<Vec<[f64; 3]>> {
    faces.iter().filter_map(|face| face.iter().map(|index| vertices.get(*index).copied()).collect()).collect()
}

/// 🧩️ The layer and corner loops of one entity; `None` when it has no surface.
fn surface(entity: &DxfEntity) -> Option<(String, Vec<Vec<[f64; 3]>>)> {
    let faces = match entity {
        DxfEntity::Face3d(face) => {
            let mut loop_ = face.points.to_vec();
            loop_.dedup();
            vec![loop_]
        }
        DxfEntity::Solid(solid) => {
            let [a, b, c, d] = solid.points;
            let mut loop_ = vec![a, b, d, c];
            loop_.dedup();
            vec![loop_]
        }
        DxfEntity::Polyline(polyline) => polyline_faces(polyline),
        DxfEntity::Mesh(mesh) => indexed_faces(&mesh.vertices, &mesh.faces),
        DxfEntity::PolyfaceMesh(mesh) => indexed_faces(&mesh.vertices, &mesh.faces),
        _ => return None,
    };
    let layer = Some(entity.layer()).filter(|layer| !layer.is_empty()).unwrap_or("0");
    (!faces.is_empty()).then(|| (layer.to_string(), faces))
}

/// 🕳️ The entity kinds of `from` that carry no surface, with how often each occurs.
pub fn dxf_skipped_entities(from: &DxfSnapshot) -> Vec<(String, usize)> {
    let mut skipped = std::collections::BTreeMap::<String, usize>::new();
    for entity in from.entities.iter().filter(|entity| surface(entity).is_none()) {
        *skipped.entry(entity.kind_name().to_string()).or_default() += 1;
    }
    skipped.into_iter().collect()
}

impl ArtifactDeserializer for SemioMeshFromDxf {
    type From = DxfSnapshot;
    type Into = SemioMeshSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut layers = Vec::<(String, Vec<SemioPoint3>)>::new();
        for (layer, faces) in from.entities.iter().filter_map(surface) {
            let slot = match layers.iter().position(|(name, _)| *name == layer) {
                Some(slot) => slot,
                None => {
                    layers.push((layer, Vec::new()));
                    layers.len() - 1
                }
            };
            for face in faces {
                for corner in 1..face.len().saturating_sub(1) {
                    layers[slot].1.extend([face[0], face[corner], face[corner + 1]].map(|[x, y, z]| SemioPoint3 { x, y, z }));
                }
            }
        }
        let meshes = layers
            .into_iter()
            .filter(|(_, positions)| !positions.is_empty())
            .map(|(layer, positions)| SemioMesh { primitives: vec![SemioPrimitive { id: format!("{layer}-prim-0"), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: Vec::new(), material_id: None }], id: layer })
            .collect();
        Ok(SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes, materials: Vec::new(), textures: Vec::new() })
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
