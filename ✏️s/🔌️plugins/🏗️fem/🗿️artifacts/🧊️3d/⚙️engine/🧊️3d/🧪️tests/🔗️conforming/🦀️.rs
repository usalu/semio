use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use crate::fem3d_engine::meshing::SolidMesh;
use persisted::{persist, Persisted};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemLoad, FemLoadCase, FemMaterialValue, FemMeshSettings, FemNodeValue, FemSingularityMode, FemSingularitySettings, FemSolid, FemSupport};
use std::collections::{HashMap, HashSet};

fn block(id: &str, [x0, y0, x1, y1]: [f64; 4], base_z: f64, height: f64, layers: usize, mesh_size: f64) -> FemSolid {
    FemSolid { id: id.into(), name: id.into(), outline: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]], holes: vec![], base_z, height, layers, mesh_size: mesh_size, material_id: "m".into(), axis: FemAxis::Z }
}

fn node(id: &str, x: f64, y: f64, z: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y, z }
}

fn fixed(id: &str, node_id: &str) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() }
}

fn document_value(solids: Vec<FemSolid>, nodes: Vec<FemNodeValue>, supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        nodes,
        elements: vec![],
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: 1.0e9, g: 0.4e9, nu: 0.25, rho: 1000.0, alpha: 0.0 }],
        sections: vec![],
        solids,
        supports,
        load_cases: vec![FemLoadCase { id: "press".into(), name: "press".into(), loads, self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn document(solids: Vec<FemSolid>, nodes: Vec<FemNodeValue>, supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Persisted {
    persist(document_value(solids, nodes, supports, loads))
}

fn displacement_of(doc: &Fem3dSnapshot, node_id: &str) -> [f64; 3] {
    let result = fem3d_solve(doc, "press").expect("the structure solves");
    let found = result.displacements.iter().find(|d| d.node_id == node_id).expect("the node is in the model");
    [found.values[0], found.values[1], found.values[2]]
}

fn ids_at(mesh: &SolidMesh, level: f64) -> HashSet<String> {
    mesh.points.iter().zip(&mesh.node_ids).filter(|(p, _)| (p[2] - level).abs() < 1e-9).map(|(_, id)| id.clone()).collect()
}

fn base_corners(supports: &mut Vec<FemSupport>, nodes: &mut Vec<FemNodeValue>, [x0, y0, x1, y1]: [f64; 4]) {
    for (index, (x, y)) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].into_iter().enumerate() {
        nodes.push(node(&format!("c{index}"), x, y, 0.0));
        supports.push(fixed(&format!("s{index}"), &format!("c{index}")));
    }
}

#[test]
fn two_stacked_blocks_deform_like_one_block() {
    let (mut nodes, mut supports) = (vec![node("tip", 0.0, 0.0, 2.0)], vec![]);
    base_corners(&mut supports, &mut nodes, [0.0, 0.0, 1.0, 1.0]);
    let stacked = document(
        vec![block("lower", [0.0, 0.0, 1.0, 1.0], 0.0, 1.0, 1, 0.4), block("upper", [0.0, 0.0, 1.0, 1.0], 1.0, 1.0, 1, 0.4)],
        nodes.clone(),
        supports.clone(),
        vec![FemLoad::Area { id: "a".into(), solid_id: "upper".into(), pressure: 1.0e6 }],
    );
    let whole = document(vec![block("whole", [0.0, 0.0, 1.0, 1.0], 0.0, 2.0, 2, 0.4)], nodes, supports, vec![FemLoad::Area { id: "a".into(), solid_id: "whole".into(), pressure: 1.0e6 }]);
    let (stacked_tip, whole_tip) = (displacement_of(&stacked, "tip"), displacement_of(&whole, "tip"));
    assert!(whole_tip[2] < 0.0);
    for axis in 0..3 {
        assert!((stacked_tip[axis] - whole_tip[axis]).abs() <= 1e-9 * whole_tip[2].abs(), "axis {axis}: stacked {stacked_tip:?} whole {whole_tip:?}");
    }
    let (_, stacked_meshes) = meshing::mesh_solids(&stacked).unwrap();
    let (_, whole_meshes) = meshing::mesh_solids(&whole).unwrap();
    assert_eq!(stacked_meshes[0].tets.len() + stacked_meshes[1].tets.len(), whole_meshes[0].tets.len());
    assert_eq!(ids_at(&stacked_meshes[0], 1.0), ids_at(&stacked_meshes[1], 1.0), "the interface nodes are shared");
}

#[test]
fn a_slab_on_a_larger_raft_meets_it_in_shared_nodes_and_triangles() {
    let doc = document(vec![block("raft", [0.0, 0.0, 3.0, 2.0], -0.5, 0.5, 1, 0.5), block("slab", [0.5, 0.5, 2.5, 1.5], 0.0, 0.5, 1, 0.5)], vec![], vec![], vec![]);
    let (nodes, meshes) = meshing::mesh_solids(&doc).unwrap();
    let (raft_top, slab_bottom) = (ids_at(&meshes[0], 0.0), ids_at(&meshes[1], 0.0));
    assert!(slab_bottom.len() >= 8 && slab_bottom.is_subset(&raft_top), "every slab base node is a raft top node");
    let slab_footprint_area = meshing::footprint_area(&meshes[1]);
    assert!((slab_footprint_area - 2.0).abs() < 1e-12);
    let triangle_keys = |mesh: &SolidMesh, level: f64| -> HashSet<[String; 3]> {
        mesh.boundary_tris.iter().filter(|tri| tri.iter().all(|&v| (mesh.points[v as usize][2] - level).abs() < 1e-9)).map(|tri| { let mut ids = tri.map(|v| mesh.node_ids[v as usize].clone()); ids.sort(); ids }).collect()
    };
    let (raft_faces, slab_faces) = (triangle_keys(&meshes[0], 0.0), triangle_keys(&meshes[1], 0.0));
    assert!(!slab_faces.is_empty() && slab_faces.is_subset(&raft_faces), "the slab base is made of raft top triangles");
    let unique: HashSet<(u64, u64, u64)> = nodes.iter().map(|n| (n.pos[0].to_bits(), n.pos[1].to_bits(), n.pos[2].to_bits())).collect();
    assert_eq!(unique.len(), nodes.len());
}

#[test]
fn blocks_side_by_side_with_different_layers_share_every_interface_node() {
    let doc = document(vec![block("left", [0.0, 0.0, 1.0, 1.0], 0.0, 1.0, 1, 0.4), block("right", [1.0, 0.0, 2.0, 1.0], 0.0, 1.0, 3, 0.25)], vec![], vec![], vec![]);
    let (_, meshes) = meshing::mesh_solids(&doc).unwrap();
    assert_eq!(meshes[0].levels, meshes[1].levels);
    assert_eq!(meshes[0].levels.len(), 4, "the coarser solid takes the finer layering of its neighbour");
    let wall = |mesh: &SolidMesh| -> HashMap<(u64, u64, u64), String> { mesh.points.iter().zip(&mesh.node_ids).filter(|(p, _)| p[0] == 1.0).map(|(p, id)| ((p[0].to_bits(), p[1].to_bits(), p[2].to_bits()), id.clone())).collect() };
    let (left, right) = (wall(&meshes[0]), wall(&meshes[1]));
    assert!(left.len() >= 16 && left == right, "left {} right {}", left.len(), right.len());
}

fn stretched(solids: Vec<FemSolid>, force: f64) -> Persisted {
    let corners = [("a", 0.0, 0.0, 0.0), ("b", 0.0, 1.0, 0.0), ("c", 0.0, 0.0, 0.5), ("d", 0.0, 1.0, 0.5), ("e", 2.0, 0.0, 0.0), ("f", 2.0, 1.0, 0.0), ("g", 2.0, 0.0, 0.5), ("h", 2.0, 1.0, 0.5)];
    let nodes: Vec<FemNodeValue> = corners.iter().map(|&(id, x, y, z)| node(id, x, y, z)).collect();
    let mut supports: Vec<FemSupport> = ["a", "b", "c", "d"].into_iter().map(|id| FemSupport { id: format!("tx{id}"), node_id: id.into(), fixed: vec![FemDof::Tx], spring: Default::default(), face: Default::default() }).collect();
    supports.push(FemSupport { id: "ya".into(), node_id: "a".into(), fixed: vec![FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() });
    supports.push(FemSupport { id: "yc".into(), node_id: "c".into(), fixed: vec![FemDof::Ty], spring: Default::default(), face: Default::default() });
    let boundary_only = |mut value: Fem3dSnapshotValue| {
        value.mesh = Some(FemMeshSettings { min_angle: 0.0, singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() });
        persist(value)
    };
    let probe = boundary_only(document_value(solids.clone(), nodes.clone(), vec![], vec![]));
    let (_, meshes) = meshing::mesh_solids(&probe).unwrap();
    let mut weights: HashMap<String, f64> = HashMap::new();
    for mesh in &meshes {
        for tri in mesh.boundary_tris.iter().filter(|tri| tri.iter().all(|&v| (mesh.points[v as usize][0] - 2.0).abs() < 1e-9)) {
            let p = tri.map(|v| mesh.points[v as usize]);
            let (u, v) = ([p[1][1] - p[0][1], p[1][2] - p[0][2]], [p[2][1] - p[0][1], p[2][2] - p[0][2]]);
            let area = 0.5 * (u[0] * v[1] - u[1] * v[0]).abs();
            for vertex in tri {
                *weights.entry(mesh.node_ids[*vertex as usize].clone()).or_default() += area / 3.0;
            }
        }
    }
    assert_eq!(weights.len(), 4, "the end face is four nodes: {weights:?}");
    let loads = ["e", "f", "g", "h"].into_iter().map(|id| FemLoad::Nodal { id: format!("p{id}"), node_id: id.into(), dof: FemDof::Tx, value: force * weights[id] / 0.5 }).collect();
    boundary_only(document_value(solids, nodes, supports, loads))
}

#[test]
fn halves_side_by_side_stretch_exactly_like_the_block_of_their_union() {
    let force = 1.0e6;
    let analytic = force / 0.5 * 2.0 / 1.0e9;
    let coarse = |solid: FemSolid| FemSolid { mesh_size: 10.0, ..solid };
    let halves = stretched(vec![coarse(block("a", [0.0, 0.0, 1.0, 1.0], 0.0, 0.5, 1, 10.0)), coarse(block("b", [1.0, 0.0, 2.0, 1.0], 0.0, 0.5, 1, 10.0))], force);
    let whole = stretched(vec![coarse(block("w", [0.0, 0.0, 2.0, 1.0], 0.0, 0.5, 1, 10.0))], force);
    for tip in ["e", "f", "g", "h"] {
        let (split, joined) = (displacement_of(&halves, tip)[0], displacement_of(&whole, tip)[0]);
        assert!((joined - analytic).abs() < 1e-9 * analytic && (split - analytic).abs() < 1e-9 * analytic, "{tip}: halves {split} union {joined} analytic {analytic}");
    }
}

#[test]
fn a_node_inside_a_solid_adds_its_level_and_becomes_a_vertex() {
    let doc = document(vec![block("post", [0.0, 0.0, 1.0, 1.0], 0.0, 1.0, 1, 0.5)], vec![node("hook", 0.5, 0.5, 0.4)], vec![], vec![]);
    let (nodes, meshes) = meshing::mesh_solids(&doc).unwrap();
    assert_eq!(meshes[0].levels, vec![0.0, 0.4, 1.0]);
    let hook = nodes.iter().filter(|n| (n.pos[0] - 0.5).abs() < 1e-9 && (n.pos[1] - 0.5).abs() < 1e-9 && (n.pos[2] - 0.4).abs() < 1e-9).collect::<Vec<_>>();
    assert_eq!(hook.len(), 1);
    assert_eq!(hook[0].id, "hook");
}

#[test]
fn solids_group_by_touching_along_the_same_axis_only() {
    let mut walled = block("wall", [0.0, 0.0, 1.0, 1.0], 0.0, 1.0, 1, 0.5);
    walled.axis = FemAxis::X;
    let doc = document(vec![block("a", [0.0, 0.0, 1.0, 1.0], 0.0, 1.0, 1, 0.5), block("b", [1.0, 0.0, 2.0, 1.0], 1.0, 1.0, 1, 0.5), block("far", [5.0, 5.0, 6.0, 6.0], 0.0, 1.0, 1, 0.5), walled], vec![], vec![], vec![]);
    assert_eq!(meshing::solid_groups(&doc), vec![vec![0, 1], vec![2], vec![3]]);
}

#[test]
fn a_wall_of_another_axis_standing_on_a_slab_meets_it_in_every_node_of_its_base() {
    let wall = FemSolid { id: "wall".into(), name: "wall".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.5, height: 0.5, layers: 1, mesh_size: 0.3, material_id: "m".into(), axis: FemAxis::X };
    let doc = document(vec![block("slab", [0.0, 0.0, 2.0, 1.0], -0.5, 0.5, 1, 0.3), wall], vec![], vec![], vec![]);
    let (nodes, meshes) = meshing::mesh_solids(&doc).unwrap();
    let ticks = |mesh: &SolidMesh| -> HashSet<String> { mesh.points.iter().zip(&mesh.node_ids).filter(|(p, _)| p[2].abs() < 1e-9 && p[0] >= 0.5 - 1e-9 && p[0] <= 1.0 + 1e-9 && (p[1] * 4.0 - (p[1] * 4.0).round()).abs() < 1e-9).map(|(_, id)| id.clone()).collect() };
    let (slab_top, wall_base) = (ticks(&meshes[0]), ticks(&meshes[1]));
    assert!(wall_base.len() >= 10, "the wall base has its ticks along each of its sides: {}", wall_base.len());
    assert!(wall_base.is_subset(&slab_top), "every wall base tick is a slab top node: {:?}", wall_base.difference(&slab_top).collect::<Vec<_>>());
    let unique: HashSet<(u64, u64, u64)> = nodes.iter().map(|n| (n.pos[0].to_bits(), n.pos[1].to_bits(), n.pos[2].to_bits())).collect();
    assert_eq!(unique.len(), nodes.len());
}

#[test]
fn a_slab_end_on_the_face_of_a_wall_of_another_axis_takes_the_levels_of_the_contact() {
    let wall = FemSolid { id: "wall".into(), name: "wall".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 0.5, layers: 1, mesh_size: 0.5, material_id: "m".into(), axis: FemAxis::X };
    let doc = document(vec![block("floor", [0.5, 0.0, 2.0, 1.0], 0.4, 0.2, 1, 0.5), wall], vec![], vec![], vec![]);
    let (_, meshes) = meshing::mesh_solids(&doc).unwrap();
    assert!(meshes[1].levels.contains(&0.0) && meshes[1].levels.contains(&0.5), "the wall keeps its own extent {:?}", meshes[1].levels);
    assert!(meshes[0].levels.len() == 3 && (meshes[0].levels[1] - 0.5).abs() < 1e-9, "the floor takes the level of the wall's vertices on its end face {:?}", meshes[0].levels);
    let wall_face: HashSet<String> = meshes[1].points.iter().zip(&meshes[1].node_ids).filter(|(p, _)| (p[0] - 0.5).abs() < 1e-9 && p[2] >= 0.4 - 1e-9 && p[2] <= 0.6 + 1e-9).map(|(_, id)| id.clone()).collect();
    let floor_edge: HashSet<String> = meshes[0].points.iter().zip(&meshes[0].node_ids).filter(|(p, _)| (p[0] - 0.5).abs() < 1e-9).map(|(_, id)| id.clone()).collect();
    let met = floor_edge.intersection(&wall_face).count();
    assert!(met >= 9, "the floor end and the wall face meet in {met} of {} floor nodes (vertices the mesher adds later hang on the face)", floor_edge.len());
}
