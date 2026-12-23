//! 🌐️ Explicit installed FEM document to Semio mesh conversion owned by foreign export composition.

use crate::files::member_prism;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMesh;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioPrimitive;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioTopology;

//#region 🔖️SemioMeshBridge
/// 🌉️ The mesh of the model: every `FemRegion` triangulated and extruded by its own `thickness` (`triangulate`, `extrude_tri_mesh`, `split_to_tets`,
/// `boundary_faces`), and every bar and beam as a square prism of its section area in the model plane.
pub(crate) fn build_semio_mesh_snapshot(doc: &Fem2dSnapshot) -> SemioMeshSnapshot {
    let mut meshes = Vec::with_capacity(doc.regions.len());
    for region in &doc.regions {
        let domain = semio_s_fem_mesh::PlanarDomain { outer: region.outline.clone(), holes: region.holes.clone() };
        let opts = semio_s_fem_mesh::MeshOpts { max_edge: region.mesh_size, min_angle_deg: 20.0 };
        let Ok(tri_mesh) = semio_s_fem_mesh::triangulate(&domain, &opts) else { continue };
        let volume = semio_s_fem_mesh_derived::extrude_tri_mesh(&tri_mesh, region.thickness, 1);
        let tets = semio_s_fem_mesh_derived::split_to_tets(&volume);
        let faces = semio_s_fem_mesh_derived::boundary_faces(&tets);
        let positions: Vec<SemioPoint3> = tets.points.iter().map(|p| SemioPoint3 { x: p[0], y: p[1], z: p[2] }).collect();
        let indices: Vec<u32> = faces.iter().flat_map(|f| f.iter().copied()).collect();
        meshes.push(SemioMesh { id: region.id.clone(), primitives: vec![SemioPrimitive { id: format!("{}-surface", region.id), topology: SemioTopology::Triangles, positions, indices, ..Default::default() }] });
    }
    let position = |id: &str| doc.nodes.iter().find(|node| node.id.as_str() == id).map(|node| [node.x, node.y, 0.0]);
    meshes.extend(doc.elements.iter().filter_map(|element| match element {
        FemElement::Bar { id, start, end, section_id, .. } | FemElement::Beam { id, start, end, section_id, .. } => {
            let area = doc.sections.iter().find(|section| &section.id == section_id)?.area;
            member_prism(id, position(start)?, position(end)?, area)
        }
    }));
    SemioMeshSnapshot { meshes, ..Default::default() }
}
//#endregion 🔖️SemioMeshBridge
