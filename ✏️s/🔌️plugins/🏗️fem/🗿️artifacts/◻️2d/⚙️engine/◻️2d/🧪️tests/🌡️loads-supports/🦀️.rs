//! 🌡️ The document features of continuum loads and supports through the whole cold path (document, mesh, assembly, solve): elastic supports, prescribed displacements, thermal loads, edge and point loads, each against its closed form.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use persisted::with;
use crate::fem2d_engine::meshing::{mesh_region, region_mesh_controls};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof, FemElement, FemElementOrder, FemLoad, FemLoadCase, FemMeshSettings, FemRegion, FemSection, FemSupport, FemSupportSpring};
use semio_s_fem_material::planar::FemMaterialValue;
use semio_s_fem_model::{Dof, ElementResult, StaticResult};
use semio_s_fem_node::planar::FemNodeValue;

const E: f64 = 2.0e5;
const ALPHA: f64 = 1.2e-5;

fn node(id: &str, x: f64, y: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y }
}

fn support(id: &str, node_id: &str, fixed: &[FemDof]) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: fixed.to_vec(), spring: Default::default() }
}

fn case(id: &str, loads: Vec<FemLoad>) -> FemLoadCase {
    FemLoadCase { id: id.into(), name: id.into(), loads, self_weight: false }
}

fn bar_doc() -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![node("a", 0.0, 0.0), node("b", 2.0, 0.0)],
        elements: vec![FemElement::Bar { id: "e".into(), start: "a".into(), end: "b".into(), material_id: "m".into(), section_id: "s".into() }],
        regions: vec![],
        materials: vec![FemMaterialValue { id: "m".into(), name: "steel".into(), e: E, nu: 0.3, rho: 7850.0, alpha: ALPHA }],
        sections: vec![FemSection { id: "s".into(), name: "rod".into(), area: 0.01, iy: 1.0e-6 }],
        supports: vec![support("sa", "a", &[FemDof::Ty]), support("sb", "b", &[FemDof::Ty])],
        load_cases: vec![],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    }
}

fn plate_doc(order: FemElementOrder) -> Fem2dSnapshotValue {
    Fem2dSnapshotValue {
        nodes: vec![node("c0", 0.0, 0.0), node("c1", 4.0, 0.0), node("c2", 4.0, 2.0), node("c3", 0.0, 2.0)],
        elements: vec![],
        regions: vec![FemRegion { id: "r".into(), name: "plate".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]], holes: vec![], thickness: 0.1, material_id: "m".into(), mesh_size: Some(1.0) }],
        materials: vec![FemMaterialValue { id: "m".into(), name: "steel".into(), e: E, nu: 0.3, rho: 7850.0, alpha: ALPHA }],
        sections: vec![],
        supports: vec![support("s0", "c0", &[FemDof::Tx, FemDof::Ty]), support("s3", "c3", &[FemDof::Tx])],
        load_cases: vec![],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { order, ..FemMeshSettings::default() }),
    }
}

fn solved(doc: &Fem2dSnapshotValue, case_id: &str) -> StaticResult {
    let mut results = with(doc, |d| fem2d_solve_all(d)).expect("solves");
    results.remove(&semio_s_fem_analyses_model::encode_result_source_parts("loadCase", case_id).unwrap()).expect("case result")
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

#[test]
fn a_spring_support_in_series_with_a_bar_gives_the_series_flexibility() {
    let mut doc = bar_doc();
    doc.supports = vec![FemSupport { spring: FemSupportSpring { tx: 400.0, ..Default::default() }, ..support("sa", "a", &[FemDof::Ty]) }, support("sb", "b", &[FemDof::Ty])];
    doc.load_cases = vec![case("p", vec![FemLoad::Nodal { id: "l".into(), node_id: "b".into(), dof: FemDof::Tx, value: 50.0 }])];
    let result = solved(&doc, "p");
    near(displacement(&result, "b", Dof::Tx), 50.0 * (1.0 / 400.0 + 2.0 / (E * 0.01)), 1e-9, "series tip displacement");
    near(displacement(&result, "a", Dof::Tx), 50.0 / 400.0, 1e-9, "spring end");
}

#[test]
fn a_rotational_spring_support_restrains_a_pinned_beam_end_elastically() {
    let (length, load, rotational, e, iy) = (3.0, -10.0, 1.0e4, 2.0e5, 1.0e-4);
    let doc = Fem2dSnapshotValue {
        nodes: vec![node("a", 0.0, 0.0), node("b", length, 0.0)],
        elements: vec![FemElement::Beam { id: "g".into(), start: "a".into(), end: "b".into(), material_id: "m".into(), section_id: "s".into() }],
        regions: vec![],
        materials: vec![FemMaterialValue { id: "m".into(), name: "steel".into(), e, nu: 0.3, rho: 7850.0, alpha: 0.0 }],
        sections: vec![FemSection { id: "s".into(), name: "ipe".into(), area: 0.01, iy }],
        supports: vec![FemSupport { spring: FemSupportSpring { rz: rotational, ..Default::default() }, ..support("sa", "a", &[FemDof::Tx, FemDof::Ty]) }, support("sb", "b", &[FemDof::Tx])],
        load_cases: vec![case("p", vec![FemLoad::Nodal { id: "l".into(), node_id: "b".into(), dof: FemDof::Ty, value: load }])],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: None,
    };
    let result = solved(&doc, "p");
    near(displacement(&result, "b", Dof::Ty), load * length.powi(3) / (3.0 * e * iy) + load * length * length / rotational, 1e-8, "cantilever with a rotational root spring");
}

#[test]
fn a_prescribed_displacement_of_a_support_is_imposed_and_reacted() {
    let mut doc = bar_doc();
    doc.supports = vec![support("sa", "a", &[FemDof::Tx, FemDof::Ty]), support("sb", "b", &[FemDof::Tx, FemDof::Ty])];
    doc.load_cases = vec![case("settlement", vec![FemLoad::Prescribed { id: "u".into(), node_id: "b".into(), dof: FemDof::Tx, value: 0.002 }])];
    let result = solved(&doc, "settlement");
    near(displacement(&result, "b", Dof::Tx), 0.002, 1e-12, "imposed value");
    let force = E * 0.01 * 0.002 / 2.0;
    near(result.reactions.iter().find(|entry| entry.node_id == "b" && entry.dof == Dof::Tx).unwrap().value, force, 1e-9, "reaction at the moved support");
    match &result.elements[0].1 {
        ElementResult::Bar { n } => near(*n, force, 1e-9, "bar force"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_member_temperature_change_between_fixed_ends_gives_minus_e_alpha_dt() {
    let mut doc = bar_doc();
    doc.supports = vec![support("sa", "a", &[FemDof::Tx, FemDof::Ty]), support("sb", "b", &[FemDof::Tx, FemDof::Ty])];
    doc.load_cases = vec![case("heat", vec![FemLoad::MemberThermal { id: "t".into(), element_id: "e".into(), delta_t: 40.0 }])];
    let result = solved(&doc, "heat");
    match &result.elements[0].1 {
        ElementResult::Bar { n } => near(*n / 0.01, -E * ALPHA * 40.0, 1e-9, "sigma = -E alpha dT"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_region_temperature_change_expands_a_free_plate_by_alpha_dt() {
    for order in [FemElementOrder::Linear, FemElementOrder::Quadratic] {
        let mut doc = plate_doc(order);
        doc.supports = vec![support("s0", "c0", &[FemDof::Tx, FemDof::Ty]), support("s1", "c1", &[FemDof::Ty])];
        doc.load_cases = vec![case("heat", vec![FemLoad::Thermal { id: "t".into(), region_id: "r".into(), delta_t: 25.0 }])];
        let result = solved(&doc, "heat");
        let strain = ALPHA * 25.0;
        near(displacement(&result, "c2", Dof::Tx), strain * 4.0, 1e-8, "x expansion");
        near(displacement(&result, "c2", Dof::Ty), strain * 2.0, 1e-8, "y expansion");
        for (_, element) in &result.elements {
            if let ElementResult::Plane { gauss } = element {
                assert!(gauss.iter().all(|point| point.sxx.abs() < 1e-3 && point.syy.abs() < 1e-3), "a free plate carries no thermal stress");
            }
        }
    }
}

#[test]
fn a_uniform_edge_traction_is_balanced_by_the_reactions_and_loads_only_the_edge_nodes() {
    for order in [FemElementOrder::Linear, FemElementOrder::Quadratic] {
        let mut doc = plate_doc(order);
        let traction = 5.0e3;
        doc.load_cases = vec![case("pull", vec![FemLoad::Edge { id: "q".into(), region_id: "r".into(), edge: 1, fx0: traction, fy0: 0.0, fx1: traction, fy1: 0.0 }])];
        let result = solved(&doc, "pull");
        near(reaction_sum(&result, Dof::Tx), -traction * 2.0, 1e-9, "the reactions balance the edge force");
        assert!(reaction_sum(&result, Dof::Ty).abs() < 1e-6, "no vertical resultant");
        assert!(displacement(&result, "c1", Dof::Tx) > 0.0 && displacement(&result, "c2", Dof::Tx) > 0.0, "the loaded edge moves outward");
    }
}

#[test]
fn a_linearly_varying_edge_traction_carries_its_trapezoid_resultant() {
    let mut doc = plate_doc(FemElementOrder::Linear);
    doc.load_cases = vec![case("ramp", vec![FemLoad::Edge { id: "q".into(), region_id: "r".into(), edge: 1, fx0: 0.0, fy0: 0.0, fx1: 8.0e3, fy1: 0.0 }])];
    let result = solved(&doc, "ramp");
    near(reaction_sum(&result, Dof::Tx), -8.0e3 * 2.0 / 2.0, 1e-9, "triangle resultant");
    assert_eq!(with(&doc, |d| fem2d_solve_all(d)).map(|r| r.len()), Ok(1));
}

#[test]
fn an_edge_load_on_a_missing_edge_is_refused() {
    let mut doc = plate_doc(FemElementOrder::Linear);
    doc.load_cases = vec![case("bad", vec![FemLoad::Edge { id: "q".into(), region_id: "r".into(), edge: 9, fx0: 1.0, fy0: 0.0, fx1: 1.0, fy1: 0.0 }])];
    assert!(matches!(with(&doc, |d| fem2d_solve_all(d)), Err(Fem2dError::UnknownEdge { edge: 9, .. })));
}

#[test]
fn a_point_load_inside_a_region_becomes_a_mesh_node_and_carries_its_force() {
    for order in [FemElementOrder::Linear, FemElementOrder::Quadratic] {
        let mut doc = plate_doc(order);
        doc.load_cases = vec![case("p", vec![FemLoad::Point { id: "f".into(), region_id: "r".into(), x: 1.3, y: 0.7, fx: 300.0, fy: -200.0 }])];
        let region = doc.regions[0].clone();
        let outcome = with(&doc, |d| mesh_region(d, &region)).expect("meshes");
        assert!(outcome.mesh.points.iter().any(|point| (point[0] - 1.3).abs() < 1e-9 && (point[1] - 0.7).abs() < 1e-9), "the load point is a mesh node");
        let result = solved(&doc, "p");
        near(reaction_sum(&result, Dof::Tx), -300.0, 1e-9, "x equilibrium");
        near(reaction_sum(&result, Dof::Ty), 200.0, 1e-9, "y equilibrium");
    }
}

#[test]
fn a_point_load_outside_the_region_is_refused() {
    let mut doc = plate_doc(FemElementOrder::Linear);
    doc.load_cases = vec![case("p", vec![FemLoad::Point { id: "f".into(), region_id: "r".into(), x: 9.0, y: 9.0, fx: 1.0, fy: 0.0 }])];
    assert!(matches!(with(&doc, |d| fem2d_solve_all(d)), Err(Fem2dError::PointOutsideRegion { .. })));
}

#[test]
fn the_mesher_controls_pick_up_point_loads_and_edge_ends() {
    let mut doc = plate_doc(FemElementOrder::Linear);
    doc.load_cases = vec![case("p", vec![FemLoad::Point { id: "f".into(), region_id: "r".into(), x: 1.3, y: 0.7, fx: 1.0, fy: 0.0 }, FemLoad::Edge { id: "q".into(), region_id: "r".into(), edge: 1, fx0: 1.0, fy0: 0.0, fx1: 1.0, fy1: 0.0 }])];
    let region = doc.regions[0].clone();
    let controls = with(&doc, |d| region_mesh_controls(d, &region));
    assert!(controls.load_points.contains(&[1.3, 0.7]));
    assert!(controls.load_points.contains(&[4.0, 0.0]) && controls.load_points.contains(&[4.0, 2.0]));
}
