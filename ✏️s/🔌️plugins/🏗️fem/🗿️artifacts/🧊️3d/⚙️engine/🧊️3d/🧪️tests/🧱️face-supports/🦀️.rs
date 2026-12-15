//! 🧱️ Supports on a face of a solid through the whole cold path (document, mesh, assembly, solve): every mesh node on the face is restrained, a roller face slips along itself, the distributed spring is lumped consistently, and a clamped block under a tip load converges toward beam theory. Each against its closed form.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::persist;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemLoad, FemLoadCase, FemMaterialValue, FemMeshSettings, FemNodeValue, FemSingularityMode, FemSingularitySettings, FemSolid, FemSupport, FemSupportFace, FemSupportSpring};
use semio_s_fem_model::{Dof, StaticResult};

const E: f64 = 1000.0;
const NU: f64 = 0.25;

fn node(id: &str, x: f64, y: f64, z: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y, z }
}

fn point(id: &str, node_id: &str, fixed: &[FemDof]) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: fixed.to_vec(), spring: Default::default(), face: Default::default() }
}

fn on_face(id: &str, solid_id: &str, index: usize, fixed: &[FemDof], spring: FemSupportSpring) -> FemSupport {
    FemSupport { id: id.into(), node_id: String::new(), fixed: fixed.to_vec(), spring, face: FemSupportFace { solid_id: solid_id.into(), index } }
}

fn bar(length: f64, size: f64, layers: u32, nodes: Vec<FemNodeValue>, supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        nodes,
        elements: vec![],
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, g: E / (2.0 * (1.0 + NU)), nu: NU, rho: 1.0, alpha: 0.0 }],
        sections: vec![],
        solids: vec![FemSolid { id: "b".into(), name: "b".into(), outline: vec![[0.0, 0.0], [length, 0.0], [length, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers, mesh_size: Some(size), material_id: "m".into(), axis: FemAxis::Z }],
        supports,
        load_cases: vec![FemLoadCase { id: "c".into(), name: "c".into(), loads, self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn pull(stress: f64) -> Vec<FemLoad> {
    vec![FemLoad::Face { id: "t".into(), solid_id: "b".into(), face: 3, fx: stress, fy: 0.0, fz: 0.0 }]
}

fn solve(value: Fem3dSnapshotValue) -> (StaticResult, Vec<semio_s_fem_model::Node>) {
    let doc = persist(value);
    let (nodes, _, _, _) = meshing::resolve_geometry(&doc).expect("resolves");
    (fem3d_solve(&doc, "c").expect("solves"), nodes)
}

fn at(result: &StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.displacements.iter().find(|entry| entry.node_id == node_id).unwrap_or_else(|| panic!("node {node_id}")).values[dof.index()]
}

fn on_plane(nodes: &[semio_s_fem_model::Node], x: f64) -> Vec<&semio_s_fem_model::Node> {
    nodes.iter().filter(|node| (node.pos[0] - x).abs() < 1e-9).collect()
}

fn close(actual: f64, expected: f64, relative: f64, label: &str) {
    assert!((actual - expected).abs() <= relative * expected.abs().max(1e-12), "{label}: {actual} vs {expected}");
}

const ALL: [FemDof; 3] = [FemDof::Tx, FemDof::Ty, FemDof::Tz];

#[test]
fn a_clamped_face_restrains_every_mesh_node_on_it() {
    let (result, nodes) = solve(bar(2.0, 0.5, 2, vec![], vec![on_face("clamp", "b", 5, &ALL, Default::default())], pull(1.0)));
    let wall = on_plane(&nodes, 0.0);
    assert!(wall.len() > 4, "the face carries more nodes than its corners: {}", wall.len());
    for node in wall {
        for dof in [Dof::Tx, Dof::Ty, Dof::Tz] {
            assert_eq!(at(&result, &node.id, dof), 0.0, "{} {dof:?}", node.id);
        }
    }
    let reaction: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tx).map(|entry| entry.value).sum();
    close(reaction, -1.0, 1e-9, "the clamp carries the whole traction");
}

#[test]
fn a_roller_face_slips_along_itself() {
    let nodes = vec![node("a", 0.0, 0.0, 0.0), node("b", 0.0, 1.0, 0.0), node("c", 0.0, 1.0, 1.0)];
    let supports = vec![on_face("roller", "b", 5, &[FemDof::Tx], Default::default()), point("pa", "a", &[FemDof::Ty, FemDof::Tz]), point("pb", "b", &[FemDof::Tz])];
    let (result, _) = solve(bar(2.0, 1.0, 1, nodes, supports, pull(2.0)));
    let strain = 2.0 / E;
    close(at(&result, "c", Dof::Ty), -NU * strain, 1e-8, "the roller face slips in y by the Poisson contraction");
    close(at(&result, "c", Dof::Tz), -NU * strain, 1e-8, "the roller face slips in z by the Poisson contraction");
    assert_eq!(at(&result, "c", Dof::Tx), 0.0);
}

#[test]
fn a_distributed_face_spring_is_lumped_consistently_and_matches_the_closed_form() {
    let stiffness = 40.0;
    let nodes = vec![node("a", 0.0, 0.0, 0.0), node("b", 0.0, 1.0, 0.0)];
    let supports = vec![on_face("elastic", "b", 5, &[], FemSupportSpring { tx: stiffness, ..Default::default() }), point("pa", "a", &[FemDof::Ty, FemDof::Tz]), point("pb", "b", &[FemDof::Tz])];
    let (result, nodes) = solve(bar(2.0, 0.5, 2, nodes, supports, pull(2.0)));
    for node in on_plane(&nodes, 0.0) {
        close(at(&result, &node.id, Dof::Tx), 2.0 / stiffness, 1e-8, "every node of the sprung face moves by the stress over k");
    }
    for node in on_plane(&nodes, 2.0) {
        close(at(&result, &node.id, Dof::Tx), 2.0 / stiffness + 2.0 / E * 2.0, 1e-8, "the far face adds the elastic stretch");
    }
}

#[test]
fn a_block_clamped_by_a_face_converges_toward_beam_theory_under_a_tip_load() {
    let length = 4.0;
    let inertia = 1.0 / 12.0;
    let shear_modulus = E / (2.0 * (1.0 + NU));
    let timoshenko = length.powi(3) / (3.0 * E * inertia) + length / ((5.0 / 6.0) * shear_modulus);
    let mut errors = Vec::new();
    for (size, layers) in [(1.0, 1), (0.5, 2), (0.25, 4)] {
        let loads = vec![FemLoad::Face { id: "t".into(), solid_id: "b".into(), face: 3, fx: 0.0, fy: 0.0, fz: -1.0 }];
        let (result, nodes) = solve(bar(length, size, layers, vec![], vec![on_face("clamp", "b", 5, &ALL, Default::default())], loads));
        let end = on_plane(&nodes, length);
        let tip = end.iter().map(|node| -at(&result, &node.id, Dof::Tz)).sum::<f64>() / end.len() as f64;
        errors.push((timoshenko - tip) / timoshenko);
        eprintln!("size {size}: tip {tip} vs Timoshenko {timoshenko}, error {:.4}", errors.last().unwrap());
    }
    assert!(errors.windows(2).all(|pair| pair[1] < pair[0]), "refining moves the tip toward beam theory: {errors:?}");
    assert!(errors[2] < 0.35 && errors[2] > -0.05, "the finest block is within reach of beam theory: {errors:?}");
}

#[test]
fn a_face_support_the_document_cannot_resolve_is_refused() {
    let missing_face = bar(2.0, 1.0, 1, vec![], vec![on_face("x", "b", 9, &ALL, Default::default())], pull(1.0));
    let doc = persist(missing_face);
    assert!(matches!(fem3d_solve_all(&doc), Err(Fem3dError::UnknownFace { face: 9, .. })));
    drop(doc);
    let missing_solid = bar(2.0, 1.0, 1, vec![], vec![on_face("x", "nowhere", 0, &ALL, Default::default())], pull(1.0));
    assert!(Fem3dSnapshot::from_reference(missing_solid).is_err(), "the document refuses a face support on a solid it does not have");
    let rotation = bar(2.0, 1.0, 1, vec![], vec![on_face("x", "b", 0, &[FemDof::Rx], Default::default())], pull(1.0));
    assert!(Fem3dSnapshot::from_reference(rotation).is_err(), "a face support restrains only translations");
}
