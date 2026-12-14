//! 🌡️ Document loads and supports in the engine: free thermal strain, prescribed displacements of restrained DOFs, grounded springs, and the CST edge and point loads, each against closed forms and the NumPy oracle `🐍️.py` (`🧫️fixtures/🌡️loads-supports/🔣️.json`).

use super::*;
use semio_s_fem_elements2d::Bar2;
use semio_s_fem_elements2d::BeamEb2;
use semio_s_fem_elements2d::PlaneKind;
use semio_s_fem_elements2d::Tri3Cst;
use semio_s_fem_elements2d::Tri6Lst;
use semio_s_fem_model::GroundSpring;
use semio_s_fem_model::PrescribedDisplacement;
use semio_s_fem_model::ThermalStrain;

fn oracle() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🌡️loads-supports/🔣️.json")).expect("loads and supports fixture")
}

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|entry| entry.as_f64().unwrap()).collect()
}

fn near(actual: f64, expected: f64, tolerance: f64, label: &str) {
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1.0), "{label}: {actual} != {expected}");
}

fn node(id: &str, x: f64, y: f64) -> Node {
    Node { id: id.into(), pos: [x, y, 0.0] }
}

fn fixed(node_id: &str, dofs: &[Dof]) -> Support {
    Support { node_id: node_id.into(), fixed: dofs.to_vec() }
}

fn case(id: &str) -> LoadCase {
    LoadCase { id: id.into(), nodal_loads: vec![], member_loads: vec![], self_weight: false, thermal: vec![], prescribed: vec![] }
}

fn thermal(element_id: &str, strain: f64) -> ThermalStrain {
    ThermalStrain { element_id: element_id.into(), strain }
}

fn solve(model: &AnalysisModel, load_case: &LoadCase) -> Result<StaticResult, FemError> {
    solve_multi_case(model, std::slice::from_ref(load_case), &[], [0.0; 3], &SolverSettings::default()).map(|mut results| results.remove(&ResultSource::LoadCase(load_case.id.clone())).expect("case result"))
}

fn displacement(result: &StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.displacements.iter().find(|entry| entry.node_id == node_id).expect("node").values[dof.index()]
}

fn reaction(result: &StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.reactions.iter().find(|entry| entry.node_id == node_id && entry.dof == dof).expect("reaction").value
}

fn axial(result: &StaticResult, element_id: &str) -> f64 {
    match &result.elements.iter().find(|(id, _)| id == element_id).expect("element").1 {
        ElementResult::Bar { n } => *n,
        ElementResult::Beam { stations } => stations[5].n,
        other => panic!("not a line element: {other:?}"),
    }
}

fn bar(id: &str, start: &str, end: &str) -> Elements {
    Elements::Bar2(Bar2 { id: id.into(), start: start.into(), end: end.into(), e: E_BAR, area: A_BAR, density: 0.0 })
}

const E_BAR: f64 = 2.0e5;
const A_BAR: f64 = 0.01;
const ALPHA_DT: f64 = 1.2e-5 * 40.0;

fn chain() -> AnalysisModel {
    AnalysisModel { nodes: vec![node("a", 0.0, 0.0), node("m", 1.0, 0.0), node("b", 2.0, 0.0)], elements: vec![bar("e1", "a", "m"), bar("e2", "m", "b")], supports: vec![fixed("a", &[Dof::Tx, Dof::Ty]), fixed("m", &[Dof::Ty]), fixed("b", &[Dof::Tx, Dof::Ty])] }
}

#[test]
fn a_bar_between_fixed_ends_carries_minus_e_alpha_dt() {
    let mut heated = case("heat");
    heated.thermal = vec![thermal("e1", ALPHA_DT), thermal("e2", ALPHA_DT)];
    let result = solve(&chain(), &heated).expect("solves");
    let force = E_BAR * A_BAR * ALPHA_DT;
    for id in ["e1", "e2"] {
        near(axial(&result, id), -force, 1e-12, id);
        near(axial(&result, id) / A_BAR, -E_BAR * ALPHA_DT, 1e-12, "stress -E alpha dT");
    }
    assert!(displacement(&result, "m", Dof::Tx).abs() < 1e-15);
    near(reaction(&result, "a", Dof::Tx), force, 1e-12, "left reaction pushes the bar back");
    near(reaction(&result, "b", Dof::Tx), -force, 1e-12, "right reaction pushes the bar back");
    assert!(result.checks.reaction_sum[Dof::Tx.index()].abs() < 1e-9 * force);
}

#[test]
fn a_free_bar_expands_by_alpha_dt_l_without_stress() {
    let mut model = chain();
    model.supports = vec![fixed("a", &[Dof::Tx, Dof::Ty]), fixed("m", &[Dof::Ty]), fixed("b", &[Dof::Ty])];
    let mut heated = case("heat");
    heated.thermal = vec![thermal("e1", ALPHA_DT), thermal("e2", ALPHA_DT)];
    let result = solve(&model, &heated).expect("solves");
    near(displacement(&result, "b", Dof::Tx), ALPHA_DT * 2.0, 1e-12, "tip expansion");
    near(displacement(&result, "m", Dof::Tx), ALPHA_DT, 1e-12, "mid expansion");
    assert!(axial(&result, "e1").abs() < 1e-9 && axial(&result, "e2").abs() < 1e-9);
}

#[test]
fn a_heated_beam_member_expands_and_a_restrained_one_carries_the_axial_force() {
    let beam = |restrained: bool| {
        let model = AnalysisModel { nodes: vec![node("a", 0.0, 0.0), node("b", 3.0, 0.0)], elements: vec![Elements::BeamEb2(BeamEb2 { id: "g".into(), start: "a".into(), end: "b".into(), e: E_BAR, area: A_BAR, iy: 1e-5, density: 0.0 })], supports: vec![fixed("a", &[Dof::Tx, Dof::Ty, Dof::Rz]), fixed("b", if restrained { &[Dof::Tx, Dof::Ty, Dof::Rz] } else { &[Dof::Ty, Dof::Rz] })] };
        let mut heated = case("heat");
        heated.thermal = vec![thermal("g", ALPHA_DT)];
        solve(&model, &heated).expect("solves")
    };
    near(displacement(&beam(false), "b", Dof::Tx), ALPHA_DT * 3.0, 1e-12, "free beam expands");
    assert!(axial(&beam(false), "g").abs() < 1e-8);
    near(axial(&beam(true), "g"), -E_BAR * A_BAR * ALPHA_DT, 1e-12, "restrained beam");
}

#[test]
fn a_ground_spring_in_series_with_a_bar_gives_the_series_stiffness() {
    let spring = 400.0;
    let stiffness = E_BAR * A_BAR / 1.0;
    let model = AnalysisModel { nodes: vec![node("a", 0.0, 0.0), node("b", 1.0, 0.0)], elements: vec![bar("e", "a", "b"), Elements::GroundSpring(GroundSpring::new("ks".into(), "a".into(), Dof::Tx, spring))], supports: vec![fixed("a", &[Dof::Ty]), fixed("b", &[Dof::Ty])] };
    let mut loaded = case("p");
    loaded.nodal_loads = vec![NodalLoad { node_id: "b".into(), dof: Dof::Tx, value: 50.0 }];
    let result = solve(&model, &loaded).expect("solves");
    near(displacement(&result, "b", Dof::Tx), 50.0 * (1.0 / spring + 1.0 / stiffness), 1e-12, "series flexibility");
    near(displacement(&result, "a", Dof::Tx), 50.0 / spring, 1e-12, "spring end");
    near(axial(&result, "ks"), 50.0, 1e-12, "spring force");
}

#[test]
fn a_rotational_ground_spring_adds_the_root_rotation_to_the_cantilever_tip() {
    let (length, e, iy, rotational, load) = (2.0, 2.0e5, 1.0e-4, 5.0e3, -10.0);
    let model = AnalysisModel { nodes: vec![node("a", 0.0, 0.0), node("b", length, 0.0)], elements: vec![Elements::BeamEb2(BeamEb2 { id: "g".into(), start: "a".into(), end: "b".into(), e, area: 0.01, iy, density: 0.0 }), Elements::GroundSpring(GroundSpring::new("kr".into(), "a".into(), Dof::Rz, rotational))], supports: vec![fixed("a", &[Dof::Tx, Dof::Ty]), fixed("b", &[Dof::Tx])] };
    let mut loaded = case("p");
    loaded.nodal_loads = vec![NodalLoad { node_id: "b".into(), dof: Dof::Ty, value: load }];
    let result = solve(&model, &loaded).expect("solves");
    let expected = load * length.powi(3) / (3.0 * e * iy) + load * length * length / rotational;
    near(displacement(&result, "b", Dof::Ty), expected, 1e-9, "tip deflection with a rotational root spring");
    near(displacement(&result, "a", Dof::Rz), load * length / rotational, 1e-9, "root rotation");
}

#[test]
fn a_prescribed_displacement_strains_the_bar_and_is_reacted() {
    let model = chain();
    let mut settled = case("settlement");
    settled.prescribed = vec![PrescribedDisplacement { node_id: "b".into(), dof: Dof::Tx, value: 0.004 }];
    let result = solve(&model, &settled).expect("solves");
    let force = E_BAR * A_BAR * 0.004 / 2.0;
    near(displacement(&result, "b", Dof::Tx), 0.004, 1e-14, "prescribed value");
    near(displacement(&result, "m", Dof::Tx), 0.002, 1e-12, "interpolated");
    near(axial(&result, "e1"), force, 1e-12, "tension");
    near(reaction(&result, "b", Dof::Tx), force, 1e-12, "reaction at the moved support");
    near(reaction(&result, "a", Dof::Tx), -force, 1e-12, "reaction at the fixed end");
    assert!(result.checks.residual_norm < 1e-9);
}

#[test]
fn a_prescribed_displacement_superposes_in_a_combination() {
    let model = chain();
    let mut settled = case("settlement");
    settled.prescribed = vec![PrescribedDisplacement { node_id: "b".into(), dof: Dof::Tx, value: 0.004 }];
    let mut heated = case("heat");
    heated.thermal = vec![thermal("e1", ALPHA_DT), thermal("e2", ALPHA_DT)];
    let combination = Combination { id: "both".into(), terms: vec![("settlement".into(), 1.0), ("heat".into(), 0.5)] };
    let results = solve_multi_case(&model, &[settled, heated], std::slice::from_ref(&combination), [0.0; 3], &SolverSettings::default()).expect("solves");
    let combined = &results[&ResultSource::Combination("both".into())];
    let force = E_BAR * A_BAR * (0.004 / 2.0 - 0.5 * ALPHA_DT);
    near(axial(combined, "e1"), force, 1e-9, "superposed axial force");
    near(displacement(combined, "b", Dof::Tx), 0.004, 1e-12, "superposed displacement");
}

#[test]
fn a_prescribed_displacement_needs_a_restraint_at_that_dof() {
    let mut unrestrained = case("bad");
    unrestrained.prescribed = vec![PrescribedDisplacement { node_id: "m".into(), dof: Dof::Tx, value: 0.001 }];
    assert_eq!(solve(&chain(), &unrestrained).unwrap_err(), FemError::PrescribedNotRestrained { node_id: "m".into(), dof: Dof::Tx });
    let mut unknown = case("bad");
    unknown.thermal = vec![thermal("ghost", 1e-4)];
    assert_eq!(solve(&chain(), &unknown).unwrap_err(), FemError::UnknownElement("ghost".into()));
}

#[test]
fn the_iterative_solver_honours_prescribed_displacements_and_thermal_loads() {
    let model = chain();
    let mut load_case = case("mix");
    load_case.prescribed = vec![PrescribedDisplacement { node_id: "b".into(), dof: Dof::Tx, value: 0.004 }];
    load_case.thermal = vec![thermal("e1", ALPHA_DT)];
    let direct = solve(&model, &load_case).expect("direct");
    let settings = SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-13, ..Default::default() };
    let iterative = solve_multi_case(&model, std::slice::from_ref(&load_case), &[], [0.0; 3], &settings).expect("iterative").remove(&ResultSource::LoadCase("mix".into())).unwrap();
    for id in ["a", "m", "b"] {
        near(displacement(&iterative, id, Dof::Tx), displacement(&direct, id, Dof::Tx), 1e-8, id);
    }
}

fn tri3(case: &serde_json::Value) -> (Tri3Cst, Vec<[f64; 3]>) {
    let positions: Vec<[f64; 3]> = case["positions"].as_array().unwrap().iter().map(|row| numbers(row).try_into().unwrap()).collect();
    let kind = if case["kind"] == "stress" { PlaneKind::Stress } else { PlaneKind::Strain };
    (Tri3Cst { id: "t".into(), nodes: ["a".into(), "b".into(), "c".into()], e: case["e"].as_f64().unwrap(), nu: case["nu"].as_f64().unwrap(), thickness: case["thickness"].as_f64().unwrap(), kind, density: 0.0 }, positions)
}

fn tri6(case: &serde_json::Value) -> (Tri6Lst, Vec<[f64; 3]>) {
    let positions: Vec<[f64; 3]> = case["positions"].as_array().unwrap().iter().map(|row| numbers(row).try_into().unwrap()).collect();
    let kind = if case["kind"] == "stress" { PlaneKind::Stress } else { PlaneKind::Strain };
    let nodes: Vec<String> = "abcdef".chars().map(String::from).collect();
    (Tri6Lst { id: "t".into(), nodes: nodes.try_into().unwrap(), e: case["e"].as_f64().unwrap(), nu: case["nu"].as_f64().unwrap(), thickness: case["thickness"].as_f64().unwrap(), kind, density: 0.0 }, positions)
}

fn plane_gauss(result: ElementResult) -> Vec<semio_s_fem_model::PlaneStress> {
    match result {
        ElementResult::Plane { gauss } => gauss,
        other => panic!("not a plane result: {other:?}"),
    }
}

fn stress_matches(label: &str, actual: &[semio_s_fem_model::PlaneStress], expected: &serde_json::Value) {
    for (point, (got, want)) in actual.iter().zip(expected.as_array().unwrap()).enumerate() {
        let want = numbers(want);
        for (name, (a, b)) in ["sxx", "syy", "sxy", "szz", "von Mises"].iter().zip([got.sxx, got.syy, got.sxy, got.szz, got.von_mises].into_iter().zip(want)) {
            near(a, b, 1e-9, &format!("{label} point {point} {name}"));
        }
    }
}

#[test]
fn cst_edge_point_and_thermal_loads_and_stresses_match_numpy() {
    for case in oracle()["tri3"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (element, positions) = tri3(case);
        let context = ElementContext { positions: positions.clone() };
        for load in case["edgeLoads"].as_array().unwrap() {
            let edge = load["edge"].as_u64().unwrap() as usize;
            let actual = Tri3Cst::edge_load(&positions, edge, numbers(&load["start"]).try_into().unwrap(), numbers(&load["end"]).try_into().unwrap()).unwrap();
            for (row, want) in numbers(&load["expected"]).iter().enumerate() {
                near(actual.get(row), *want, 1e-12, &format!("{id} edge {edge} row {row}"));
            }
        }
        let point = &case["point"];
        let actual = Tri3Cst::point_load(&positions, numbers(&point["at"]).try_into().unwrap(), numbers(&point["force"]).try_into().unwrap()).unwrap();
        for (row, want) in numbers(&point["expected"]).iter().enumerate() {
            near(actual.get(row), *want, 1e-12, &format!("{id} point row {row}"));
        }
        assert!(Tri3Cst::point_load(&positions, [100.0, 100.0], [1.0, 0.0]).is_none(), "a point outside the triangle is refused");
        let strain = case["strain"].as_f64().unwrap();
        let thermal_load = element.thermal_nodal_loads(&context, strain).unwrap();
        for (row, want) in numbers(&case["thermalLoad"]).iter().enumerate() {
            near(thermal_load.get(row), *want, 1e-9, &format!("{id} thermal row {row}"));
        }
        let u = VecD::from_vec(numbers(&case["displacement"]));
        stress_matches(&format!("{id} thermal stress"), &plane_gauss(element.recover_thermal(&context, &u, None, strain)), &case["thermalStress"]);
    }
}

#[test]
fn tri6_thermal_loads_and_stresses_match_numpy() {
    for case in oracle()["tri6"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let (element, positions) = tri6(case);
        let context = ElementContext { positions };
        let strain = case["strain"].as_f64().unwrap();
        let thermal_load = element.thermal_nodal_loads(&context, strain).unwrap();
        for (row, want) in numbers(&case["thermalLoad"]).iter().enumerate() {
            near(thermal_load.get(row), *want, 1e-9, &format!("{id} thermal row {row}"));
        }
        let u = VecD::from_vec(numbers(&case["displacement"]));
        stress_matches(&format!("{id} thermal stress"), &plane_gauss(element.recover_thermal(&context, &u, None, strain)), &case["thermalStress"]);
    }
}

fn plate(kind: PlaneKind, quadratic: bool) -> AnalysisModel {
    let (e, nu, thickness) = (1000.0, 0.3, 0.1);
    if quadratic {
        let corners = [[0.0, 0.0], [2.0, 0.0], [0.0, 1.0]];
        let mid = |a: usize, b: usize| [(corners[a][0] + corners[b][0]) / 2.0, (corners[a][1] + corners[b][1]) / 2.0];
        let points = [corners[0], corners[1], corners[2], mid(0, 1), mid(1, 2), mid(2, 0)];
        let ids: Vec<String> = (0..6).map(|i| format!("n{i}")).collect();
        let nodes = ids.iter().zip(points).map(|(id, p)| node(id, p[0], p[1])).collect();
        let element = Elements::Tri6Lst(Tri6Lst { id: "t".into(), nodes: ids.clone().try_into().unwrap(), e, nu, thickness, kind, density: 0.0 });
        let supports = vec![fixed("n0", &[Dof::Tx, Dof::Ty]), fixed("n1", &[Dof::Ty])];
        return AnalysisModel { nodes, elements: vec![element], supports };
    }
    let nodes = vec![node("n0", 0.0, 0.0), node("n1", 2.0, 0.0), node("n2", 2.0, 1.0), node("n3", 0.0, 1.0)];
    let element = |id: &str, a: &str, b: &str, c: &str| Elements::Tri3Cst(Tri3Cst { id: id.into(), nodes: [a.into(), b.into(), c.into()], e, nu, thickness, kind, density: 0.0 });
    AnalysisModel { nodes, elements: vec![element("t0", "n0", "n1", "n2"), element("t1", "n0", "n2", "n3")], supports: vec![fixed("n0", &[Dof::Tx, Dof::Ty]), fixed("n1", &[Dof::Ty])] }
}

fn all_fixed(mut model: AnalysisModel) -> AnalysisModel {
    model.supports = model.nodes.iter().map(|n| fixed(&n.id, &[Dof::Tx, Dof::Ty])).collect();
    model
}

#[test]
fn a_fully_restrained_plate_carries_the_closed_form_thermal_stress() {
    let (e, nu, strain) = (1000.0, 0.3, 1.0e-3);
    for quadratic in [false, true] {
        for kind in [PlaneKind::Stress, PlaneKind::Strain] {
            let model = all_fixed(plate(kind, quadratic));
            let mut heated = case("heat");
            heated.thermal = model.elements.iter().map(|element| thermal(element.id(), strain)).collect();
            let result = solve(&model, &heated).expect("solves");
            let in_plane = match kind {
                PlaneKind::Stress => -e * strain / (1.0 - nu),
                PlaneKind::Strain => -e * strain / (1.0 - 2.0 * nu),
            };
            let out_of_plane = match kind {
                PlaneKind::Stress => 0.0,
                PlaneKind::Strain => in_plane,
            };
            for (id, element) in &result.elements {
                for gauss in plane_gauss(element.clone()) {
                    near(gauss.sxx, in_plane, 1e-9, &format!("{id} sxx quadratic={quadratic}"));
                    near(gauss.syy, in_plane, 1e-9, &format!("{id} syy"));
                    near(gauss.szz, out_of_plane, 1e-9, &format!("{id} szz"));
                    assert!(gauss.sxy.abs() < 1e-8 * in_plane.abs());
                }
            }
        }
    }
}

#[test]
fn a_free_plate_expands_uniformly_without_in_plane_stress() {
    let (e, nu, strain) = (1000.0, 0.3, 1.0e-3);
    for quadratic in [false, true] {
        for kind in [PlaneKind::Stress, PlaneKind::Strain] {
            let model = plate(kind, quadratic);
            let mut heated = case("heat");
            heated.thermal = model.elements.iter().map(|element| thermal(element.id(), strain)).collect();
            let result = solve(&model, &heated).expect("solves");
            let free = if kind == PlaneKind::Stress { strain } else { (1.0 + nu) * strain };
            for entry in &model.nodes {
                near(displacement(&result, &entry.id, Dof::Tx), free * entry.pos[0], 1e-9, &format!("{} ux quadratic={quadratic}", entry.id));
                near(displacement(&result, &entry.id, Dof::Ty), free * entry.pos[1], 1e-9, &format!("{} uy", entry.id));
            }
            for (_, element) in &result.elements {
                for gauss in plane_gauss(element.clone()) {
                    assert!(gauss.sxx.abs() < 1e-7 && gauss.syy.abs() < 1e-7 && gauss.sxy.abs() < 1e-7);
                    near(gauss.szz, if kind == PlaneKind::Stress { 0.0 } else { -e * strain }, 1e-9, "szz");
                }
            }
        }
    }
}

#[test]
fn a_mixed_model_with_edge_point_thermal_prescribed_and_spring_matches_numpy() {
    let fixture = oracle();
    let mixed = &fixture["mixed"];
    let (e, nu, thickness) = (mixed["e"].as_f64().unwrap(), mixed["nu"].as_f64().unwrap(), mixed["thickness"].as_f64().unwrap());
    let points: Vec<[f64; 2]> = mixed["nodes"].as_array().unwrap().iter().map(|row| numbers(row).try_into().unwrap()).collect();
    let nodes: Vec<Node> = points.iter().enumerate().map(|(i, p)| node(&format!("n{i}"), p[0], p[1])).collect();
    let triangle = |index: usize| {
        let ids: Vec<usize> = mixed["triangles"][index].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
        ids
    };
    let elements: Vec<Elements> = (0..2).map(|index| {
        let ids = triangle(index);
        Elements::Tri3Cst(Tri3Cst { id: format!("t{index}"), nodes: [format!("n{}", ids[0]), format!("n{}", ids[1]), format!("n{}", ids[2])], e, nu, thickness, kind: PlaneKind::Stress, density: 0.0 })
    }).collect();
    let spring = &mixed["spring"];
    let mut all = elements;
    all.push(Elements::GroundSpring(GroundSpring::new("ks".into(), format!("n{}", spring["node"]), Dof::Ty, spring["k"].as_f64().unwrap())));
    let model = AnalysisModel { nodes: nodes.clone(), elements: all, supports: vec![fixed("n0", &[Dof::Tx, Dof::Ty]), fixed("n3", &[Dof::Tx])] };

    let positions_of = |index: usize| -> Vec<[f64; 3]> { triangle(index).iter().map(|&i| [points[i][0], points[i][1], 0.0]).collect() };
    let mut load_case = case("mix");
    load_case.thermal = vec![thermal("t0", mixed["thermalStrain"].as_f64().unwrap())];
    load_case.prescribed = vec![PrescribedDisplacement { node_id: "n3".into(), dof: Dof::Tx, value: mixed["prescribed"]["value"].as_f64().unwrap() }];
    let edge = &mixed["edgeTraction"];
    let edge_loads = Tri3Cst::edge_load(&positions_of(0), edge["edge"].as_u64().unwrap() as usize, numbers(&edge["start"]).try_into().unwrap(), numbers(&edge["end"]).try_into().unwrap()).unwrap();
    let point = &mixed["point"];
    let point_loads = Tri3Cst::point_load(&positions_of(1), numbers(&point["at"]).try_into().unwrap(), numbers(&point["force"]).try_into().unwrap()).unwrap();
    for (index, loads) in [(0, edge_loads), (1, point_loads)] {
        let ids = triangle(index);
        for (slot, &node_index) in ids.iter().enumerate() {
            for (axis, dof) in [Dof::Tx, Dof::Ty].into_iter().enumerate() {
                load_case.nodal_loads.push(NodalLoad { node_id: format!("n{node_index}"), dof, value: loads.get(2 * slot + axis) });
            }
        }
    }
    let result = solve(&model, &load_case).expect("solves");
    let expected = numbers(&mixed["displacement"]);
    for (index, _) in nodes.iter().enumerate() {
        near(displacement(&result, &format!("n{index}"), Dof::Tx), expected[2 * index], 1e-8, &format!("n{index} ux"));
        near(displacement(&result, &format!("n{index}"), Dof::Ty), expected[2 * index + 1], 1e-8, &format!("n{index} uy"));
    }
    near(reaction(&result, "n0", Dof::Tx), mixed["reactions"]["n0Tx"].as_f64().unwrap(), 1e-8, "n0 Rx");
    near(reaction(&result, "n0", Dof::Ty), mixed["reactions"]["n0Ty"].as_f64().unwrap(), 1e-8, "n0 Ry");
    near(reaction(&result, "n3", Dof::Tx), mixed["reactions"]["n3Tx"].as_f64().unwrap(), 1e-8, "n3 Rx");
    stress_matches("triangle 0 stress", &plane_gauss(result.elements.iter().find(|(id, _)| id == "t0").unwrap().1.clone()), &serde_json::json!([mixed["triangle0Stress"]]));
}
