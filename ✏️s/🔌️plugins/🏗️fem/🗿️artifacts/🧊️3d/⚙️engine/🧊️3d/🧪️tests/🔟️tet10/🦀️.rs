//! 🔟️ The quadratic tetrahedron through the whole cold 3D path: a document with `mesh.order = quadratic` meshes to ten-node tetrahedra with shared midside nodes, the consistent face, area and point loads and the lumped face springs hold their closed forms, a clamped block converges to beam theory far faster than the linear one, and the assembled model reproduces a SciPy solve of the committed fixture.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::persist;
use crate::fem3d_engine::modal_buckling;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemElementOrder, FemLoad, FemLoadCase, FemMaterialValue, FemMeshSettings, FemNodeValue, FemSingularityMode, FemSingularitySettings, FemSolid, FemSupport, FemSupportFace};
use semio_s_fem_model::{Dof, StaticResult};
use semio_s_fem_static::Elements;

const E: f64 = 1000.0;
const NU: f64 = 0.3;
const ALL: [FemDof; 3] = [FemDof::Tx, FemDof::Ty, FemDof::Tz];

fn clamp(index: usize) -> FemSupport {
    FemSupport { id: "clamp".into(), node_id: String::new(), fixed: ALL.to_vec(), spring: Default::default(), face: FemSupportFace { solid_id: "b".into(), index } }
}

fn block(order: FemElementOrder, length: f64, size: f64, layers: usize, loads: Vec<FemLoad>, self_weight: bool) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        nodes: vec![],
        elements: vec![],
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, g: E / (2.0 * (1.0 + NU)), nu: NU, rho: 2.0, alpha: 1e-5 }],
        sections: vec![],
        solids: vec![FemSolid { id: "b".into(), name: "b".into(), outline: vec![[0.0, 0.0], [length, 0.0], [length, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers, mesh_size: Some(size), material_id: "m".into(), axis: FemAxis::Z }],
        supports: vec![clamp(5)],
        load_cases: vec![FemLoadCase { id: "c".into(), name: "c".into(), loads, self_weight }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { order, singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn tip_load(fz: f64) -> Vec<FemLoad> {
    vec![FemLoad::Face { id: "t".into(), solid_id: "b".into(), face: 3, fx: 0.0, fy: 0.0, fz }]
}

fn solve(value: Fem3dSnapshotValue) -> (StaticResult, Vec<semio_s_fem_model::Node>) {
    let doc = persist(value);
    let (nodes, _, _, _) = meshing::resolve_geometry(&doc).expect("resolves");
    (fem3d_solve(&doc, "c").expect("solves"), nodes)
}

fn at(result: &StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.displacements.iter().find(|entry| entry.node_id == node_id).unwrap_or_else(|| panic!("node {node_id}")).values[dof.index()]
}

fn tip(order: FemElementOrder, length: f64, size: f64, layers: usize) -> f64 {
    let (result, nodes) = solve(block(order, length, size, layers, tip_load(-1.0), false));
    let end: Vec<_> = nodes.iter().filter(|node| (node.pos[0] - length).abs() < 1e-9).collect();
    end.iter().map(|node| -at(&result, &node.id, Dof::Tz)).sum::<f64>() / end.len() as f64
}

fn close(actual: f64, expected: f64, relative: f64, label: &str) {
    assert!((actual - expected).abs() <= relative * expected.abs().max(1e-12), "{label}: {actual} vs {expected}");
}

#[test]
fn a_quadratic_document_meshes_to_ten_node_tetrahedra_that_share_their_midside_nodes() {
    let doc = persist(block(FemElementOrder::Quadratic, 2.0, 0.5, 2, tip_load(-1.0), false));
    let (nodes, meshes, failures) = meshing::mesh_solids_partial(&doc);
    assert!(failures.is_empty());
    let mesh = &meshes[0];
    assert!(!mesh.tets.is_empty() && mesh.tets10.len() == mesh.tets.len());
    let corners = mesh.tets.iter().flatten().collect::<std::collections::BTreeSet<_>>().len();
    let edges = mesh.tets.iter().flat_map(|tet| semio_s_fem_mesh_derived::TET10_EDGE_CORNERS.iter().map(move |[a, b]| (tet[*a].min(tet[*b]), tet[*a].max(tet[*b])))).collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(mesh.points.len(), corners + edges, "one midside node per distinct edge");
    assert_eq!(mesh.midsides.len(), edges);
    assert_eq!(nodes.len(), mesh.points.len(), "the merged mesh nodes");
    for (tet, tet10) in mesh.tets.iter().zip(&mesh.tets10) {
        assert_eq!(&tet10[..4], tet);
        for (slot, [a, b]) in semio_s_fem_mesh_derived::TET10_EDGE_CORNERS.iter().enumerate() {
            let (p, q, m) = (mesh.points[tet[*a] as usize], mesh.points[tet[*b] as usize], mesh.points[tet10[4 + slot] as usize]);
            for axis in 0..3 {
                assert!((m[axis] - (p[axis] + q[axis]) / 2.0).abs() < 1e-12, "midside node at the edge midpoint");
            }
        }
    }
    let (_, elements, _, _) = meshing::resolve_geometry(&doc).expect("resolves");
    assert!(elements.iter().filter(|element| matches!(element, Elements::Tet10(_))).count() == mesh.tets.len() && !elements.iter().any(|element| matches!(element, Elements::Tet4(_))));
    let linear = persist(block(FemElementOrder::Linear, 2.0, 0.5, 2, tip_load(-1.0), false));
    let (_, linear_meshes, _) = meshing::mesh_solids_partial(&linear);
    assert!(linear_meshes[0].tets10.is_empty());
    assert_eq!(linear_meshes[0].tets.len(), mesh.tets.len(), "the corner tetrahedra are the linear ones");
    assert_eq!(linear_meshes[0].boundary_tris.len(), mesh.boundary_tris.len());
    let sorted = |tets: &[[u32; 4]]| { let mut sorted: Vec<[u32; 4]> = tets.iter().map(|tet| { let mut tet = *tet; tet.sort(); tet }).collect(); sorted.sort(); sorted };
    assert_eq!(sorted(&linear_meshes[0].tets), sorted(&mesh.tets), "the same tetrahedra");
}

#[test]
fn consistent_face_loads_and_the_clamp_balance_exactly_for_quadratic_tetrahedra() {
    let (result, _) = solve(block(FemElementOrder::Quadratic, 2.0, 1.0, 2, tip_load(-2.5), false));
    let vertical: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tz).map(|entry| entry.value).sum();
    close(vertical, 2.5, 1e-9, "the clamp carries the whole face traction (area 1)");
}

#[test]
fn self_weight_and_an_area_load_reach_the_clamp_for_quadratic_tetrahedra() {
    let doc = persist(block(FemElementOrder::Quadratic, 2.0, 1.0, 2, vec![FemLoad::Area { id: "a".into(), solid_id: "b".into(), pressure: 4.0 }], true));
    let results = fem3d_solve_all(&doc).expect("solves");
    let result = results.values().next().expect("one case");
    let vertical: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tz).map(|entry| entry.value).sum();
    close(vertical, 4.0 * 2.0 + 2.0 * 2.0 * 9.81, 1e-9, "pressure times the plan area plus the weight");
}

#[test]
fn a_quadratic_clamped_block_beats_the_linear_one_against_beam_theory() {
    let length: f64 = 3.0;
    let shear_modulus = E / (2.0 * (1.0 + NU));
    let timoshenko = length.powi(3) / (3.0 * E / 12.0) + length / ((5.0 / 6.0) * shear_modulus);
    let linear = tip(FemElementOrder::Linear, length, 1.0, 2);
    let quadratic = tip(FemElementOrder::Quadratic, length, 1.0, 2);
    let (linear_error, quadratic_error) = ((timoshenko - linear) / timoshenko, (timoshenko - quadratic) / timoshenko);
    println!("tip {linear} (error {linear_error:.4}) linear, {quadratic} (error {quadratic_error:.4}) quadratic, Timoshenko {timoshenko}");
    assert!(quadratic_error.abs() < 0.15, "the quadratic tip is within 15 % of Timoshenko: {quadratic_error} (linear {linear_error})");
    assert!(quadratic_error.abs() * 4.0 < linear_error, "quadratic is far more accurate: {quadratic_error} against {linear_error}");
}

#[test]
fn a_quadratic_clamped_block_rings_near_the_euler_bernoulli_frequency_and_below_the_linear_one() {
    let length: f64 = 3.0;
    let euler = 1.8751_f64.powi(2) / (2.0 * std::f64::consts::PI * length * length) * (E / 12.0 / 2.0).sqrt();
    let first = |order: FemElementOrder| modal_buckling::fem3d_modal(&persist(block(order, length, 1.0, 2, vec![], false))).expect("modal").frequencies_hz[0];
    let (linear, quadratic) = (first(FemElementOrder::Linear), first(FemElementOrder::Quadratic));
    println!("first frequency {linear} Hz linear, {quadratic} Hz quadratic, Euler-Bernoulli {euler} Hz");
    assert!(quadratic < linear, "the quadratic block is the softer one: {quadratic} against {linear}");
    assert!((quadratic - euler).abs() < 0.15 * euler, "the quadratic frequency is within 15 % of Euler-Bernoulli: {quadratic} against {euler}");
}

#[test]
fn a_quadratic_point_load_and_a_face_spring_are_consistent() {
    let point = vec![FemLoad::Point { id: "p".into(), solid_id: "b".into(), x: 1.3, y: 0.4, z: 0.7, fx: 0.0, fy: 0.0, fz: -3.0 }];
    let (result, _) = solve(block(FemElementOrder::Quadratic, 2.0, 1.0, 2, point, false));
    let vertical: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tz).map(|entry| entry.value).sum();
    close(vertical, 3.0, 1e-9, "a point force is shared by the shape functions and balances");
    let mut spring = block(FemElementOrder::Quadratic, 2.0, 1.0, 2, vec![FemLoad::Face { id: "t".into(), solid_id: "b".into(), face: 3, fx: 2.0, fy: 0.0, fz: 0.0 }], false);
    spring.nodes = vec![FemNodeValue { id: "n".into(), x: 0.0, y: 0.0, z: 0.0 }];
    spring.supports = vec![FemSupport { id: "elastic".into(), node_id: String::new(), fixed: vec![], spring: semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupportSpring { tx: 40.0, ..Default::default() }, face: FemSupportFace { solid_id: "b".into(), index: 5 } }, FemSupport { id: "p".into(), node_id: "n".into(), fixed: vec![FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() }];
    let (result, nodes) = solve(spring);
    for node in nodes.iter().filter(|node| node.pos[0].abs() < 1e-9) {
        close(at(&result, &node.id, Dof::Tx), 2.0 / 40.0, 1e-6, "every node of the sprung face moves by the stress over k");
    }
}

#[test]
#[ignore = "writes the model the SciPy oracle solves: SEMIO_TET10_DUMP=<path> cargo test dump_the_quadratic_model -- --ignored"]
fn dump_the_quadratic_model() {
    let path = std::env::var("SEMIO_TET10_DUMP").expect("SEMIO_TET10_DUMP names the output file");
    let doc = persist(block(FemElementOrder::Quadratic, 2.0, 1.0, 1, tip_load(-1.5), false));
    let model = build_model(&doc, "c").expect("model");
    let nodes: Vec<serde_json::Value> = model.nodes.iter().map(|node| serde_json::json!(node.pos)).collect();
    let index = |id: &str| model.nodes.iter().position(|node| node.id == id).expect("node");
    let elements: Vec<serde_json::Value> = model.elements.iter().filter_map(|element| match element { Elements::Tet10(tet) => Some(serde_json::json!(tet.nodes.iter().map(|id| index(id)).collect::<Vec<_>>())), _ => None }).collect();
    let fixed: Vec<serde_json::Value> = model.supports.iter().flat_map(|support| support.fixed.iter().map(|dof| serde_json::json!([index(&support.node_id), dof.index()])).collect::<Vec<_>>()).collect();
    let loads: Vec<serde_json::Value> = model.nodal_loads.iter().map(|load| serde_json::json!([index(&load.node_id), load.dof.index(), load.value])).collect();
    let dump = serde_json::json!({ "length": 2.0, "size": 1.0, "layers": 1, "traction": -1.5, "e": E, "nu": NU, "nodes": nodes, "elements": elements, "fixed": fixed, "loads": loads });
    std::fs::write(path, serde_json::to_string(&dump).unwrap()).expect("written");
}

#[test]
fn the_assembled_quadratic_model_reproduces_the_committed_scipy_solve() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔟️tet10/🔣️.json")).expect("fixture parses");
    let length = fixture["length"].as_f64().expect("length");
    let doc = persist(block(FemElementOrder::Quadratic, length, fixture["size"].as_f64().expect("size"), fixture["layers"].as_u64().expect("layers") as usize, tip_load(fixture["traction"].as_f64().expect("traction")), false));
    let model = build_model(&doc, "c").expect("model");
    let key = |p: [f64; 3]| format!("{:.6},{:.6},{:.6}", p[0], p[1], p[2]);
    let nodes = fixture["nodes"].as_array().expect("nodes");
    let mut mine: Vec<String> = model.nodes.iter().map(|node| key(node.pos)).collect();
    let mut theirs: Vec<String> = nodes.iter().map(|node| key([node[0].as_f64().unwrap(), node[1].as_f64().unwrap(), node[2].as_f64().unwrap()])).collect();
    mine.sort();
    theirs.sort();
    assert_eq!(mine, theirs, "the engine mesh and the fixture mesh are the same point set");
    let result = semio_s_fem_static::solve_linear_static(&model).expect("solves");
    let scale = fixture["displacements"].as_array().unwrap().iter().flat_map(|u| u.as_array().unwrap().iter().map(|v| v.as_f64().unwrap().abs())).fold(0.0, f64::max);
    for (node, expected) in nodes.iter().zip(fixture["displacements"].as_array().unwrap()) {
        let position = key([node[0].as_f64().unwrap(), node[1].as_f64().unwrap(), node[2].as_f64().unwrap()]);
        let id = &model.nodes.iter().find(|candidate| key(candidate.pos) == position).expect("matching node").id;
        for (axis, dof) in [Dof::Tx, Dof::Ty, Dof::Tz].into_iter().enumerate() {
            let (got, want) = (at(&result, id, dof), expected[axis].as_f64().unwrap());
            assert!((got - want).abs() <= 1e-8 * scale, "{position} {dof:?}: {got} vs {want}");
        }
    }
}
