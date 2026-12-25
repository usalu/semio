//! 🌳️ the artifact tree).
//! 🗺️ FEM 2D module engine — cheap mesh preview + nodal stress bridge (pure FE algorithm, moved out of

use crate::fem2d_engine::meshing::mesh_region;
use crate::fem2d_engine::meshing::resolve_geometry;
use crate::fem2d_engine::Fem2dError;
use semio_s_fem_model::StaticResult;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use std::collections::HashMap;

/// 🗺️ One meshed region's cheap preview geometry — mesh points plus triangle vertex indices, WITHOUT
/// building any `semio_s_fem_model::Element`. Used purely for a mesh-edge preview overlay in the model window
/// and to correlate `fem2d_solve_all`'s `Tri3Cst` results (ids `"{region_id}_t{tri_index}"`, see
/// `crate::fem2d_engine::meshing::build_nodes_and_elements`) back to screen-space triangles
/// for contour rendering.
pub struct RegionMesh {
    pub region_id: String,
    pub points: Vec<[f64; 2]>,
    pub tris: Vec<[u32; 3]>,
    /// 🪪️ Per-point node id, SAME coincident-node resolution `build_nodes_and_elements` uses (existing
    /// doc node within `1e-9` reused, else synthesized `"{region_id}_m{point_index}"`) — lets a caller
    /// (the results window's nodal-averaged contour rendering) map `fem2d_nodal_von_mises`'s node-keyed
    /// map straight onto this mesh's triangles.
    pub node_ids: Vec<String>,
}

/// 📄️ Triangulates every `FemRegion` in `doc` (same [`mesh_region`] as
/// `build_nodes_and_elements`, so triangle indices/ids line up deterministically with solved results)
/// and returns just the geometry — cheap enough to call on every render.
pub fn fem2d_mesh_preview(doc: &Fem2dSnapshot) -> Result<Vec<RegionMesh>, Fem2dError> {
    let mut out = Vec::with_capacity(doc.regions.len());
    for region in &doc.regions {
        let tri_mesh = mesh_region(doc, region)?.mesh;
        let node_ids = tri_mesh
            .points
            .iter()
            .enumerate()
            .map(|(point_index, p)| match doc.nodes.iter().find(|n| (n.x - p[0]).abs() < 1e-9 && (n.y - p[1]).abs() < 1e-9) {
                Some(n) => n.id.as_str().to_owned(),
                None => format!("{}_m{}", region.id, point_index),
            })
            .collect();
        out.push(RegionMesh { region_id: region.id.clone(), points: tri_mesh.points, tris: tri_mesh.tris, node_ids });
    }
    Ok(out)
}

/// 🎨️ Nodal-averaged von Mises stress for an already solved result of this document, keyed by node id.
pub fn fem2d_nodal_von_mises(doc: &Fem2dSnapshot, result: &StaticResult) -> Result<HashMap<String, f64>, Fem2dError> {
    fem2d_nodal_stress(doc, result, semio_s_fem_analyses::StressScalar::VonMises)
}

/// 🌡️ Nodal-averaged values of any recovered stress quantity of an already solved result, keyed by node id.
pub fn fem2d_nodal_stress(doc: &Fem2dSnapshot, result: &StaticResult, scalar: semio_s_fem_analyses::StressScalar) -> Result<HashMap<String, f64>, Fem2dError> {
    let (nodes, elements, _regions, supports) = resolve_geometry(doc)?;
    let model = semio_s_fem_analyses_model::AnalysisModel { nodes, elements, supports };
    Ok(semio_s_fem_analyses::nodal_averaged_scalar(&model, result, scalar))
}

// #region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🧪️Tests
