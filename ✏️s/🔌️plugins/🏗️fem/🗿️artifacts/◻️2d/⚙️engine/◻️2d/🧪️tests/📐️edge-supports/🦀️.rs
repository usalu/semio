//! 📐️ Supports on a region edge or a segment through the whole cold path (document, mesh, assembly, solve): every mesh node on the line is restrained, corner and midside alike, the distributed spring is lumped consistently, and a roller edge slips along itself. Each against its closed form.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::with;
use crate::fem2d_engine::meshing::region_mesh_controls;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof, FemElementOrder, FemLoad, FemLoadCase, FemMeshSettings, FemRegion, FemSupport, FemSupportEdge, FemSupportSpring};
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_model::{Dof, StaticResult};
use semio_s_fem_node::planar::FemNodeValue;

const E: f64 = 1000.0;
const NU: f64 = 0.3;
const THICKNESS: f64 = 0.1;
const LENGTH: f64 = 4.0;
const HEIGHT: f64 = 2.0;

fn node(id: &str, x: f64, y: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y }
}

fn point(id: &str, node_id: &str, fixed: &[FemDof]) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: fixed.to_vec(), spring: Default::default(), edge: Default::default() }
}

fn along_region_edge(id: &str, region_id: &str, index: usize, fixed: &[FemDof], spring: FemSupportSpring) -> FemSupport {
    FemSupport { id: id.into(), node_id: String::new(), fixed: fixed.to_vec(), spring, edge: FemSupportEdge { region_id: region_id.into(), index, end_node_id: String::new() } }
}

fn along_segment(id: &str, start: &str, end: &str, fixed: &[FemDof], spring: FemSupportSpring) -> FemSupport {
    FemSupport { id: id.into(), node_id: start.into(), fixed: fixed.to_vec(), spring, edge: FemSupportEdge { region_id: String::new(), index: 0, end_node_id: end.into() } }
}

/// 🧱️ A `LENGTH × HEIGHT` plate whose right edge (edge 1 of the outline) carries a uniform tension `stress` (force per area of the end face, `stress · HEIGHT` per unit thickness would be the force, so the traction per length is `stress · THICKNESS`).
fn plate(order: FemElementOrder, size: f64, supports: Vec<FemSupport>, extra_nodes: Vec<FemNodeValue>) -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: extra_nodes,
        elements: vec![],
        regions: vec![FemRegion { id: "r".into(), name: "plate".into(), outline: vec![[0.0, 0.0], [LENGTH, 0.0], [LENGTH, HEIGHT], [0.0, HEIGHT]], holes: vec![], thickness: THICKNESS, material_id: "m".into(), mesh_size: Some(size) }],
        materials: vec![FemMaterialValue { id: "m".into(), name: "steel".into(), e: E, nu: NU, rho: 1.0, alpha: 0.0 }],
        sections: vec![],
        supports,
        load_cases: vec![FemLoadCase { id: "pull".into(), name: "pull".into(), loads: vec![FemLoad::Edge { id: "t".into(), region_id: "r".into(), edge: 1, fx0: 1.0, fy0: 0.0, fx1: 1.0, fy1: 0.0 }], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { order, ..FemMeshSettings::default() }),
    }
}

fn solved(doc: &Fem2dSnapshotValue) -> (StaticResult, Vec<semio_s_fem_model::Node>) {
    let (nodes, _, _) = with(doc, |d| crate::fem2d_engine::meshing::build_nodes_and_elements(d)).expect("resolves");
    let mut results = with(doc, |d| fem2d_solve_all(d)).expect("solves");
    (results.remove(&semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "pull").unwrap()).expect("case result"), nodes)
}

fn value(result: &StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.displacements.iter().find(|entry| entry.node_id == node_id).expect("node").values[dof.index()]
}

fn on_line(nodes: &[semio_s_fem_model::Node], x: f64) -> Vec<&semio_s_fem_model::Node> {
    nodes.iter().filter(|node| (node.pos[0] - x).abs() < 1e-9).collect()
}

fn near(actual: f64, expected: f64, tolerance: f64, label: &str) {
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1e-12), "{label}: {actual} != {expected}");
}

const ORDERS: [FemElementOrder; 2] = [FemElementOrder::Linear, FemElementOrder::Quadratic];

#[test]
fn a_clamped_region_edge_restrains_every_mesh_node_on_it_corner_and_midside() {
    for order in ORDERS {
        let doc = plate(order, 0.5, vec![along_region_edge("clamp", "r", 3, &[FemDof::Tx, FemDof::Ty], Default::default())], vec![]);
        let (result, nodes) = solved(&doc);
        let left = on_line(&nodes, 0.0);
        assert!(left.len() >= 5, "{order:?}: the edge carries corner and midside nodes, got {}", left.len());
        for node in left {
            assert_eq!(value(&result, &node.id, Dof::Tx), 0.0, "{order:?} {} tx", node.id);
            assert_eq!(value(&result, &node.id, Dof::Ty), 0.0, "{order:?} {} ty", node.id);
        }
        let reaction: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tx).map(|entry| entry.value).sum();
        near(reaction, -HEIGHT * 1.0, 1e-9, "the clamp carries the whole traction");
    }
}

#[test]
fn a_roller_edge_slips_along_itself_while_a_clamp_does_not() {
    for order in ORDERS {
        let roller = plate(order, 0.5, vec![along_region_edge("roller", "r", 3, &[FemDof::Tx], Default::default()), point("pin", "o", &[FemDof::Ty])], vec![node("o", 0.0, 0.0), node("top", 0.0, HEIGHT)]);
        let (result, nodes) = solved(&roller);
        let sigma = 1.0 / THICKNESS;
        let strain = sigma / E;
        for node in on_line(&nodes, 0.0) {
            assert_eq!(value(&result, &node.id, Dof::Tx), 0.0, "{order:?} {} is held in x", node.id);
        }
        near(value(&result, "top", Dof::Ty), -NU * strain * HEIGHT, 1e-8, "the top of the roller edge slips down by the Poisson contraction");
        for node in nodes.iter().filter(|node| (node.pos[0] - LENGTH).abs() < 1e-9) {
            near(value(&result, &node.id, Dof::Tx), strain * LENGTH, 1e-8, "uniaxial stretch");
        }
        let clamped = plate(order, 0.5, vec![along_region_edge("clamp", "r", 3, &[FemDof::Tx, FemDof::Ty], Default::default())], vec![node("top", 0.0, HEIGHT)]);
        let (held, _) = solved(&clamped);
        assert_eq!(value(&held, "top", Dof::Ty), 0.0);
    }
}

#[test]
fn a_segment_between_two_document_nodes_acts_like_the_region_edge_it_follows() {
    for order in ORDERS {
        let by_edge = plate(order, 0.5, vec![along_region_edge("clamp", "r", 3, &[FemDof::Tx, FemDof::Ty], Default::default())], vec![node("a", 0.0, 0.0), node("b", 0.0, HEIGHT)]);
        let by_segment = plate(order, 0.5, vec![along_segment("clamp", "a", "b", &[FemDof::Tx, FemDof::Ty], Default::default())], vec![node("a", 0.0, 0.0), node("b", 0.0, HEIGHT)]);
        let ((edge_result, nodes), (segment_result, _)) = (solved(&by_edge), solved(&by_segment));
        for node in nodes.iter().filter(|node| node.pos[0] > 0.0) {
            near(value(&segment_result, &node.id, Dof::Tx), value(&edge_result, &node.id, Dof::Tx), 1e-12, "same tx");
            near(value(&segment_result, &node.id, Dof::Ty), value(&edge_result, &node.id, Dof::Ty), 1e-12, "same ty");
        }
    }
}

#[test]
fn a_segment_support_covers_only_the_part_of_the_edge_between_its_nodes() {
    let doc = plate(FemElementOrder::Linear, 0.25, vec![along_segment("half", "a", "b", &[FemDof::Tx, FemDof::Ty], Default::default()), point("pin", "o", &[FemDof::Ty])], vec![node("o", 0.0, 0.0), node("a", 0.0, 0.5), node("b", 0.0, 1.5)]);
    let (result, nodes) = solved(&doc);
    let covered: Vec<_> = on_line(&nodes, 0.0).into_iter().filter(|node| (0.5 - 1e-9..=1.5 + 1e-9).contains(&node.pos[1])).collect();
    assert!(covered.len() >= 5);
    for node in &covered {
        assert_eq!(value(&result, &node.id, Dof::Tx), 0.0);
        assert_eq!(value(&result, &node.id, Dof::Ty), 0.0);
    }
    let outside = on_line(&nodes, 0.0).into_iter().filter(|node| node.pos[1] > 1.5 + 1e-9).collect::<Vec<_>>();
    assert!(!outside.is_empty() && outside.iter().any(|node| value(&result, &node.id, Dof::Tx) != 0.0), "the edge beyond the segment moves");
}

#[test]
fn a_distributed_edge_spring_is_lumped_consistently_and_matches_the_closed_form() {
    let stiffness = 50.0;
    for order in ORDERS {
        let spring = FemSupportSpring { tx: stiffness, ..Default::default() };
        let doc = plate(order, 0.5, vec![along_region_edge("elastic", "r", 3, &[], spring), point("pin", "o", &[FemDof::Ty])], vec![node("o", 0.0, 0.0)]);
        let (result, nodes) = solved(&doc);
        let sigma = 1.0 / THICKNESS;
        let force = 1.0 * HEIGHT;
        let left = force / (stiffness * HEIGHT);
        let stretch = sigma / E * LENGTH;
        for node in on_line(&nodes, 0.0) {
            near(value(&result, &node.id, Dof::Tx), left, 1e-8, "every node of the sprung edge moves by F / (k H)");
        }
        for node in on_line(&nodes, LENGTH) {
            near(value(&result, &node.id, Dof::Tx), left + stretch, 1e-8, "the far end adds the elastic stretch");
        }
        let reaction: f64 = result.reactions.iter().filter(|entry| entry.dof == Dof::Tx).map(|entry| entry.value).sum();
        assert!(reaction.abs() < 1e-9 * force, "a spring carries no reaction: {reaction}");
    }
}

#[test]
fn a_support_line_the_document_cannot_resolve_is_refused() {
    let missing_edge = plate(FemElementOrder::Linear, 0.5, vec![along_region_edge("x", "r", 9, &[FemDof::Tx], Default::default())], vec![]);
    assert!(matches!(with(&missing_edge, |d| fem2d_solve_all(d)), Err(Fem2dError::UnknownEdge { edge: 9, .. })));
    let missing_region = plate(FemElementOrder::Linear, 0.5, vec![along_region_edge("x", "nowhere", 0, &[FemDof::Tx], Default::default())], vec![]);
    assert!(Fem2dSnapshot::from_reference(missing_region).is_err(), "the document refuses a support on a region it does not have");
    let missing_node = plate(FemElementOrder::Linear, 0.5, vec![along_segment("x", "a", "ghost", &[FemDof::Tx], Default::default())], vec![node("a", 0.0, 0.0)]);
    assert!(Fem2dSnapshot::from_reference(missing_node).is_err(), "the document refuses a segment to a node it does not have");
    let rotation = plate(FemElementOrder::Linear, 0.5, vec![along_region_edge("x", "r", 3, &[FemDof::Rz], Default::default())], vec![]);
    assert!(Fem2dSnapshot::from_reference(rotation).is_err(), "a line support restrains only tx and ty");
}

#[test]
fn the_ends_of_a_support_line_become_forced_mesh_vertices() {
    let doc = plate(FemElementOrder::Linear, 0.5, vec![along_segment("part", "a", "b", &[FemDof::Tx], Default::default()), along_region_edge("edge", "r", 3, &[FemDof::Ty], Default::default())], vec![node("a", 0.0, 0.3), node("b", 0.0, 1.7)]);
    let controls = with(&doc, |d| region_mesh_controls(d, &d.regions[0]));
    for corner in [[0.0, 0.0], [0.0, HEIGHT], [0.0, 0.3], [0.0, 1.7]] {
        assert!(controls.anchor_points.contains(&corner), "{corner:?} anchors the mesh: {:?}", controls.anchor_points);
    }
}
