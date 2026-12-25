//! 🧷️ Line springs, edge and point loads, thermal loads and prescribed displacements of a 2D document through the whole cold path (document, mesh, assembly, solve), each against its closed form. The element kernels are checked against NumPy in the shared engine's `🌡️loads-supports` laws.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::with;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof, FemElement, FemLoad, FemLoadCase, FemRegion, FemSection, FemSupport, FemSupportEdge, FemSupportSpring};
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_model::{Dof, ElementResult, StaticResult};
use semio_s_fem_node::planar::FemNodeValue;

const E: f64 = 2.0e5;
const ALPHA: f64 = 1.2e-5;
const THICKNESS: f64 = 0.1;

fn node(id: &str, x: f64, y: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y }
}

fn support(id: &str, node_id: &str, fixed: &[FemDof]) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: fixed.to_vec(), spring: Default::default(), edge: Default::default() }
}

fn document(supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![node("c0", 0.0, 0.0), node("c1", 4.0, 0.0), node("c2", 4.0, 2.0), node("c3", 0.0, 2.0)],
        elements: vec![],
        regions: vec![FemRegion { id: "r".into(), name: "plate".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]], holes: vec![], thickness: THICKNESS, material_id: "m".into(), mesh_size: 1.0 }],
        materials: vec![FemMaterialValue { id: "m".into(), name: "steel".into(), e: E, nu: 0.3, rho: 7850.0, alpha: ALPHA }],
        sections: vec![FemSection { id: "s".into(), name: "rod".into(), area: 0.01, iy: 1.0e-6 }],
        supports,
        load_cases: vec![FemLoadCase { id: "case".into(), name: "case".into(), loads, self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    }
}

fn bar(loads: Vec<FemLoad>) -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![node("a", 0.0, 0.0), node("b", 2.0, 0.0)],
        elements: vec![FemElement::Bar { id: "e".into(), start: "a".into(), end: "b".into(), material_id: "m".into(), section_id: "s".into() }],
        regions: vec![],
        ..document(vec![support("sa", "a", &[FemDof::Tx, FemDof::Ty]), support("sb", "b", &[FemDof::Tx, FemDof::Ty])], loads)
    }
}

fn pinned() -> Vec<FemSupport> {
    vec![support("s0", "c0", &[FemDof::Tx, FemDof::Ty]), support("s3", "c3", &[FemDof::Tx])]
}

fn solved(doc: &Fem2dSnapshotValue) -> StaticResult {
    let mut results = with(doc, fem2d_solve_all).expect("solves");
    results.remove(&encode_result_source_parts("loadCase", "case").unwrap()).expect("case result")
}

fn displacement(result: &StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.displacements.iter().find(|entry| entry.node_id == node_id).expect("node").values[dof.index()]
}

fn reaction_sum(result: &StaticResult, dof: Dof) -> f64 {
    result.reactions.iter().filter(|entry| entry.dof == dof).map(|entry| entry.value).sum()
}

fn near(actual: f64, expected: f64, tolerance: f64, label: &str) {
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1e-12), "{label}: {actual} != {expected}");
}

fn traction(fx0: f64, fx1: f64) -> FemLoad {
    FemLoad::Edge { id: "q".into(), region_id: "r".into(), edge: 1, fx0, fy0: 0.0, fx1, fy1: 0.0 }
}

#[test]
fn a_spring_along_a_region_edge_moves_the_edge_by_traction_over_stiffness_and_carries_no_reaction() {
    let spring = FemSupport { spring: FemSupportSpring { tx: 50.0, ..Default::default() }, edge: FemSupportEdge { region_id: "r".into(), index: 3, end_node_id: String::new() }, ..support("elastic", "", &[]) };
    let result = solved(&document(vec![spring, support("pin", "c0", &[FemDof::Ty])], vec![traction(1.0, 1.0)]));
    let stretch = 1.0 / THICKNESS / E * 4.0;
    near(displacement(&result, "c3", Dof::Tx), 1.0 / 50.0, 1e-8, "sprung edge");
    near(displacement(&result, "c2", Dof::Tx), 1.0 / 50.0 + stretch, 1e-8, "loaded edge");
    assert!(reaction_sum(&result, Dof::Tx).abs() < 1e-9, "a spring carries no reaction");
}

#[test]
fn a_linearly_varying_edge_traction_is_balanced_by_its_resultant() {
    near(reaction_sum(&solved(&document(pinned(), vec![traction(0.0, 8.0e3)])), Dof::Tx), -8.0e3, 1e-9, "triangle resultant");
}

#[test]
fn a_region_temperature_change_expands_a_free_plate_without_stress() {
    let supports = vec![support("s0", "c0", &[FemDof::Tx, FemDof::Ty]), support("s1", "c1", &[FemDof::Ty])];
    let doc = document(supports, vec![FemLoad::Thermal { id: "t".into(), region_id: "r".into(), delta_t: 25.0 }]);
    for result in [solved(&doc), with(&doc, |d| fem2d_solve(d, "case")).expect("solves alone")] {
        near(displacement(&result, "c2", Dof::Tx), ALPHA * 25.0 * 4.0, 1e-8, "x expansion");
        near(displacement(&result, "c2", Dof::Ty), ALPHA * 25.0 * 2.0, 1e-8, "y expansion");
        for (_, element) in &result.elements {
            if let ElementResult::Plane { gauss } = element {
                assert!(gauss.iter().all(|point| point.sxx.abs() < 1e-6 && point.syy.abs() < 1e-6), "free expansion is stress free");
            }
        }
    }
}

#[test]
fn a_point_load_inside_a_region_is_carried_by_a_forced_mesh_vertex() {
    let load = FemLoad::Point { id: "f".into(), region_id: "r".into(), x: 1.3, y: 0.7, fx: 300.0, fy: -200.0 };
    let result = solved(&document(pinned(), vec![load]));
    near(reaction_sum(&result, Dof::Tx), -300.0, 1e-9, "x equilibrium");
    near(reaction_sum(&result, Dof::Ty), 200.0, 1e-9, "y equilibrium");
}

#[test]
fn a_heated_and_a_displaced_bar_between_fixed_ends_carry_the_closed_form_force() {
    let heated = solved(&bar(vec![FemLoad::MemberThermal { id: "t".into(), element_id: "e".into(), delta_t: 40.0 }]));
    let moved = solved(&bar(vec![FemLoad::Prescribed { id: "u".into(), node_id: "b".into(), dof: FemDof::Tx, value: 0.002 }]));
    for (result, force) in [(heated, -E * 0.01 * ALPHA * 40.0), (moved, E * 0.01 * 0.002 / 2.0)] {
        match &result.elements[0].1 {
            ElementResult::Bar { n } => near(*n, force, 1e-9, "bar force"),
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn loads_and_supports_the_mesh_cannot_carry_are_refused() {
    let missing = FemLoad::Edge { id: "q".into(), region_id: "r".into(), edge: 9, fx0: 1.0, fy0: 0.0, fx1: 1.0, fy1: 0.0 };
    assert!(matches!(with(&document(pinned(), vec![missing]), fem2d_solve_all), Err(Fem2dError::UnknownEdge { edge: 9, .. })));
    let outside = FemLoad::Point { id: "f".into(), region_id: "r".into(), x: 9.0, y: 9.0, fx: 1.0, fy: 0.0 };
    assert!(matches!(with(&document(pinned(), vec![outside]), fem2d_solve_all), Err(Fem2dError::PointOutsideRegion { .. })));
    let along = FemSupport { edge: FemSupportEdge { end_node_id: "b".into(), ..Default::default() }, ..support("l", "a", &[FemDof::Tx]) };
    assert!(matches!(with(&Fem2dSnapshotValue { supports: vec![along], ..bar(vec![]) }, fem2d_solve_all), Err(Fem2dError::UnmeshedSupportLine { .. })));
}
