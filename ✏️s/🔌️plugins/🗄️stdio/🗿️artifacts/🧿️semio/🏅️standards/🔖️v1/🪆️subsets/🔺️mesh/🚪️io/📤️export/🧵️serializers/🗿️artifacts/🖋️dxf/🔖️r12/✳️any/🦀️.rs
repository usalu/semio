//! 📤️ Serialize `s.stdio.semio/v1/mesh` into `s.stdio.dxf/r12/*`: one `3DFACE` per triangle, the mesh id as its layer.
//!
//! 🔖 Documented lossiness: DXF R12 faces hold positions only, so normals, texture coordinates, colours, materials and textures are dropped, and point or line primitives are left out.
//! Layer names are reduced to the R12 character set.

use semio_s_artifact_stdio_dxf::{DxfEntity, DxfFace3d, DxfSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use {semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId,semio_plugin::ArtifactSerializer};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

pub struct SemioMeshToDxf;

fn layer_name(id: &str) -> String {
    let name: String = id.chars().take(31).map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '$') { c } else { '_' }).collect();
    if name.is_empty() {
        "0".into()
    } else {
        name
    }
}

fn triangles(primitive: &SemioPrimitive) -> Vec<[usize; 3]> {
    let order: Vec<usize> = if primitive.indices.is_empty() { (0..primitive.positions.len()).collect() } else { primitive.indices.iter().map(|index| *index as usize).collect() };
    let found: Vec<[usize; 3]> = match primitive.topology {
        SemioTopology::Triangles => order.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect(),
        SemioTopology::TriangleStrip => order.windows(3).enumerate().map(|(i, t)| if i % 2 == 0 { [t[0], t[1], t[2]] } else { [t[1], t[0], t[2]] }).collect(),
        SemioTopology::TriangleFan => order.windows(2).skip(1).map(|t| [order[0], t[0], t[1]]).collect(),
        SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => Vec::new(),
    };
    found.into_iter().filter(|t| t.iter().all(|index| *index < primitive.positions.len())).collect()
}

impl ArtifactSerializer for SemioMeshToDxf {
    type From = SemioMeshSnapshot;
    type Into = DxfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut entities = Vec::new();
        for mesh in &from.meshes {
            let layer = layer_name(&mesh.id);
            for primitive in &mesh.primitives {
                for [a, b, c] in triangles(primitive) {
                    let points = [a, b, c, c].map(|corner| {
                        let point = &primitive.positions[corner];
                        [point.x, point.y, point.z]
                    });
                    entities.push(DxfEntity::Face3d(DxfFace3d { points, invisible_edges: 0, layer: layer.clone(), unknown_group_codes: Vec::new() }));
                }
            }
        }
        Ok(DxfSnapshot { schema: semio_s_artifact_stdio_dxf::STDIO_DXF_DOCUMENT_SCHEMA.into(), entities, ..DxfSnapshot::default() })
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
