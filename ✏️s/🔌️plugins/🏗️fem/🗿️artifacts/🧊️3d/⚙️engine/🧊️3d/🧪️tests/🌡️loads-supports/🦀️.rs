//! 🌡️ Face tractions, point forces, thermal strains, springs and settlements of the 3D document against closed forms: a unit block under every one of them and trusses and a frame under the member ones.

use super::*;
#[path = "../🧰️persisted/🦀️.rs"]
mod persisted;
use crate::fem3d_engine::meshing;
use persisted::{persist, Persisted};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemElement, FemLoad, FemLoadCase, FemMaterialValue, FemMeshSettings, FemNodeValue, FemSection, FemSingularityMode, FemSingularitySettings, FemSolid, FemSupport, FemSupportSpring};
use semio_s_fem_model::{Dof, ElementResult};

const E: f64 = 30e9;
const NU: f64 = 0.2;
const ALPHA: f64 = 1e-5;

fn material() -> FemMaterialValue {
    FemMaterialValue { id: "m".into(), name: "m".into(), e: E, g: E / (2.0 * (1.0 + NU)), nu: NU, rho: 2400.0, alpha: ALPHA }
}

fn node(id: &str, x: f64, y: f64, z: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y, z }
}

fn support(id: &str, node_id: &str, fixed: &[FemDof], spring: FemSupportSpring) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: fixed.to_vec(), spring, face: Default::default() }
}

fn pinned(id: &str, node_id: &str, fixed: &[FemDof]) -> FemSupport {
    support(id, node_id, fixed, FemSupportSpring::default())
}

fn value(nodes: Vec<FemNodeValue>, elements: Vec<FemElement>, solids: Vec<FemSolid>, supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        nodes,
        elements,
        materials: vec![material()],
        sections: vec![FemSection { id: "s".into(), name: "s".into(), area: 0.01, iy: 8.0e-6, iz: 8.0e-6, j: 1.0e-5 }],
        solids,
        supports,
        load_cases: vec![FemLoadCase { id: "c".into(), name: "c".into(), loads, self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn unit_block() -> FemSolid {
    FemSolid { id: "b".into(), name: "b".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers: 1, mesh_size: Some(1.0), material_id: "m".into(), axis: FemAxis::Z }
}

fn block_nodes() -> Vec<FemNodeValue> {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    (0..4).map(|index| node(&format!("c{index}"), corners[index].0, corners[index].1, 0.0)).chain((0..4).map(|index| node(&format!("t{index}"), corners[index].0, corners[index].1, 1.0))).collect()
}

fn rigid_base() -> Vec<FemSupport> {
    vec![pinned("r0", "c0", &[FemDof::Tx, FemDof::Ty]), pinned("r1", "c1", &[FemDof::Ty])]
}

fn block_doc(mut supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Persisted {
    supports.extend(rigid_base());
    persist(value(block_nodes(), vec![], vec![unit_block()], supports, loads))
}

fn z_fixed(prefix: &str, ids: &[&str]) -> Vec<FemSupport> {
    ids.iter().map(|id| pinned(&format!("{prefix}{id}"), id, &[FemDof::Tz])).collect()
}

fn bottom() -> Vec<FemSupport> {
    z_fixed("zb", &["c0", "c1", "c2", "c3"])
}

fn top() -> Vec<FemSupport> {
    z_fixed("zt", &["t0", "t1", "t2", "t3"])
}

fn solid_stresses(result: &semio_s_fem_model::StaticResult) -> Vec<[f64; 6]> {
    result.elements.iter().filter_map(|(_, element)| match element {
        ElementResult::Solid { gauss } => Some(gauss.iter().map(|s| [s.sxx, s.syy, s.szz, s.sxy, s.syz, s.sxz]).collect::<Vec<_>>()),
        _ => None,
    }).flatten().collect()
}

fn displacement(result: &semio_s_fem_model::StaticResult, node_id: &str, dof: Dof) -> f64 {
    result.displacements.iter().find(|d| d.node_id == node_id).unwrap_or_else(|| panic!("node {node_id}")).values[dof.index()]
}

fn reaction_sum(result: &semio_s_fem_model::StaticResult, prefix: &str, dof: Dof) -> f64 {
    result.reactions.iter().filter(|r| r.node_id.starts_with(prefix) && r.dof == dof).map(|r| r.value).sum()
}

fn close(actual: f64, expected: f64, relative: f64) {
    assert!((actual - expected).abs() <= relative * expected.abs().max(1e-12), "{actual} vs {expected}");
}

fn heat(delta_t: f64) -> Vec<FemLoad> {
    vec![FemLoad::Thermal { id: "t".into(), solid_id: "b".into(), delta_t }]
}

#[test]
fn a_block_fixed_between_both_faces_under_delta_t_carries_minus_e_alpha_delta_t() {
    let doc = block_doc([bottom(), top()].concat(), heat(50.0));
    let result = fem3d_solve(&doc, "c").expect("solves");
    let expected = -E * ALPHA * 50.0;
    let stresses = solid_stresses(&result);
    assert!(!stresses.is_empty());
    for stress in &stresses {
        close(stress[2], expected, 1e-6);
        assert!(stress[0].abs() < 1e-6 * expected.abs() && stress[1].abs() < 1e-6 * expected.abs() && stress[3].abs() + stress[4].abs() + stress[5].abs() < 1e-6 * expected.abs(), "uniaxial: {stress:?}");
    }
    close(reaction_sum(&result, "c", Dof::Tz), -expected, 1e-6);
    close(reaction_sum(&result, "t", Dof::Tz), expected, 1e-6);
}

#[test]
fn a_block_restrained_in_all_directions_carries_the_hydrostatic_thermal_stress() {
    let fixed = [FemDof::Tx, FemDof::Ty, FemDof::Tz];
    let supports = (0..4).flat_map(|index| [pinned(&format!("fc{index}"), &format!("c{index}"), &fixed), pinned(&format!("ft{index}"), &format!("t{index}"), &fixed)]).collect();
    let doc = persist(value(block_nodes(), vec![], vec![unit_block()], supports, heat(-20.0)));
    let result = fem3d_solve(&doc, "c").expect("solves");
    let expected = -E * ALPHA * -20.0 / (1.0 - 2.0 * NU);
    for stress in solid_stresses(&result) {
        for axis in 0..3 {
            close(stress[axis], expected, 1e-6);
        }
    }
}

#[test]
fn a_free_block_expands_by_alpha_delta_t_without_stress() {
    let doc = block_doc(z_fixed("zb", &["c0", "c1", "c2"]), heat(50.0));
    let result = fem3d_solve(&doc, "c").expect("solves");
    let scale = E * ALPHA * 50.0;
    for stress in solid_stresses(&result) {
        assert!(stress.iter().all(|component| component.abs() < 1e-6 * scale), "{stress:?}");
    }
    close(displacement(&result, "c1", Dof::Tx), ALPHA * 50.0, 1e-6);
    close(displacement(&result, "c3", Dof::Ty), ALPHA * 50.0, 1e-6);
    close(displacement(&result, "t2", Dof::Tz), ALPHA * 50.0, 1e-6);
}

#[test]
fn a_thermal_load_on_a_material_without_alpha_leaves_the_block_unstressed() {
    let mut value = value(block_nodes(), vec![], vec![unit_block()], [bottom(), top(), rigid_base()].concat(), heat(50.0));
    value.materials[0].alpha = 0.0;
    let doc = persist(value);
    let result = fem3d_solve(&doc, "c").expect("solves");
    assert!(solid_stresses(&result).iter().flatten().all(|component| component.abs() < 1e-3));
}

#[test]
fn a_uniform_face_traction_on_the_top_is_the_uniaxial_stress_and_the_hooke_shortening() {
    let p = 2.0e6;
    let doc = block_doc(bottom(), vec![FemLoad::Face { id: "f".into(), solid_id: "b".into(), face: 1, fx: 0.0, fy: 0.0, fz: -p }]);
    let result = fem3d_solve(&doc, "c").expect("solves");
    for stress in solid_stresses(&result) {
        close(stress[2], -p, 1e-6);
        assert!(stress[0].abs() < 1e-6 * p && stress[1].abs() < 1e-6 * p, "{stress:?}");
    }
    close(displacement(&result, "t2", Dof::Tz), -p / E, 1e-6);
    close(reaction_sum(&result, "c", Dof::Tz), p, 1e-6);
}

#[test]
fn a_face_traction_resultant_is_the_traction_times_the_face_area_on_every_face() {
    let t = [3.0e3, -2.0e3, 5.0e3];
    for face in 0..6 {
        let doc = block_doc(bottom(), vec![FemLoad::Face { id: "f".into(), solid_id: "b".into(), face, fx: t[0], fy: t[1], fz: t[2] }]);
        let (_, _, solids, _) = meshing::resolve_geometry(&doc).expect("resolves");
        let lowered = meshing::translate_loads(&doc, &doc.load_cases[0].loads, &solids).expect("lowers");
        for (index, dof) in [Dof::Tx, Dof::Ty, Dof::Tz].into_iter().enumerate() {
            let sum: f64 = lowered.nodal_loads.iter().filter(|load| load.dof == dof).map(|load| load.value).sum();
            close(sum, t[index], 1e-12);
        }
    }
}

#[test]
fn a_face_the_solid_does_not_have_is_refused() {
    let doc = block_doc(bottom(), vec![FemLoad::Face { id: "f".into(), solid_id: "b".into(), face: 6, fx: 1.0, fy: 0.0, fz: 0.0 }]);
    let (_, _, solids, _) = meshing::resolve_geometry(&doc).expect("resolves");
    assert!(matches!(meshing::translate_loads(&doc, &doc.load_cases[0].loads, &solids), Err(Fem3dError::UnknownFace { face: 6, .. })));
}

#[test]
fn a_point_force_inside_a_solid_equilibrates_and_its_footprint_becomes_a_mesh_node() {
    let (x, y, z) = (0.3, 0.4, 0.6);
    let force = [10.0, -20.0, 30.0];
    let doc = block_doc(bottom(), vec![FemLoad::Point { id: "p".into(), solid_id: "b".into(), x, y, z, fx: force[0], fy: force[1], fz: force[2] }]);
    let (nodes, _, solids, _) = meshing::resolve_geometry(&doc).expect("resolves");
    assert!(solids[0].footprint.points.iter().any(|point| (point[0] - x).abs() < 1e-9 && (point[1] - y).abs() < 1e-9), "the load point is a footprint vertex");
    let lowered = meshing::translate_loads(&doc, &doc.load_cases[0].loads, &solids).expect("lowers");
    let position = |id: &str| nodes.iter().find(|node| node.id == id).map(|node| [node.x, node.y, node.z]).expect("node");
    for (axis, dof) in [Dof::Tx, Dof::Ty, Dof::Tz].into_iter().enumerate() {
        let sum: f64 = lowered.nodal_loads.iter().filter(|load| load.dof == dof).map(|load| load.value).sum();
        close(sum, force[axis], 1e-12);
        let moment: f64 = lowered.nodal_loads.iter().filter(|load| load.dof == dof).map(|load| load.value * position(&load.node_id)[(axis + 1) % 3]).sum();
        close(moment, force[axis] * [x, y, z][(axis + 1) % 3], 1e-9);
    }
    let outside = block_doc(bottom(), vec![FemLoad::Point { id: "p".into(), solid_id: "b".into(), x: 2.0, y, z, fx: 1.0, fy: 0.0, fz: 0.0 }]);
    let (_, _, solids, _) = meshing::resolve_geometry(&outside).expect("resolves");
    assert!(matches!(meshing::translate_loads(&outside, &outside.load_cases[0].loads, &solids), Err(Fem3dError::PointOutsideSolid { .. })));
}

#[test]
fn a_settlement_of_the_base_strains_the_block_and_reacts_with_e_a_delta_over_h() {
    let delta = 1.0e-3;
    let loads = (0..4).map(|index| FemLoad::Prescribed { id: format!("d{index}"), node_id: format!("c{index}"), dof: FemDof::Tz, value: -delta }).collect();
    let doc = block_doc([bottom(), top()].concat(), loads);
    let result = fem3d_solve(&doc, "c").expect("solves");
    for stress in solid_stresses(&result) {
        close(stress[2], E * delta, 1e-6);
    }
    close(displacement(&result, "c2", Dof::Tz), -delta, 1e-9);
    close(reaction_sum(&result, "t", Dof::Tz), -E * delta, 1e-6);
}

fn bar_doc(spring: f64, restrained: [bool; 2], loads: Vec<FemLoad>) -> Persisted {
    let ends = restrained.map(|restrained| if restrained { vec![FemDof::Tx, FemDof::Ty, FemDof::Tz] } else { vec![FemDof::Tx, FemDof::Ty] });
    let supports = vec![support("s1", "n1", &ends[0], FemSupportSpring { tz: spring, ..Default::default() }), pinned("s2", "n2", &ends[1])];
    persist(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", 0.0, 0.0, 2.0)], vec![FemElement::Bar { id: "b1".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into() }], vec![], supports, loads))
}

#[test]
fn a_spring_support_in_series_with_a_bar_adds_the_flexibilities() {
    let (k, load) = (4.0e8, 1.0e5);
    let doc = bar_doc(k, [false, false], vec![FemLoad::Nodal { id: "l".into(), node_id: "n2".into(), dof: FemDof::Tz, value: load }]);
    let result = fem3d_solve(&doc, "c").expect("solves");
    let bar = E * 0.01 / 2.0;
    close(displacement(&result, "n2", Dof::Tz), load * (1.0 / k + 1.0 / bar), 1e-9);
    close(displacement(&result, "n1", Dof::Tz), load / k, 1e-9);
}

#[test]
fn a_prescribed_settlement_of_a_bar_end_reacts_with_ea_delta_over_l() {
    let delta = 2.0e-3;
    let doc = bar_doc(0.0, [true, true], vec![FemLoad::Prescribed { id: "d".into(), node_id: "n1".into(), dof: FemDof::Tz, value: -delta }]);
    let result = fem3d_solve(&doc, "c").expect("solves");
    close(reaction_sum(&result, "n2", Dof::Tz).abs(), E * 0.01 / 2.0 * delta, 1e-9);
}

#[test]
fn a_member_under_delta_t_between_fixed_ends_carries_minus_e_a_alpha_delta_t() {
    let supports = vec![pinned("s1", "n1", &FemDof::ALL), pinned("s2", "n2", &FemDof::ALL)];
    let load = vec![FemLoad::MemberThermal { id: "t".into(), element_id: "b1".into(), delta_t: 40.0 }];
    let doc = persist(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", 0.0, 0.0, 2.0)], vec![FemElement::Bar { id: "b1".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into() }], vec![], supports.clone(), load.clone()));
    let result = fem3d_solve(&doc, "c").expect("solves");
    let n = result.elements.iter().find_map(|(id, element)| match element { ElementResult::Bar { n } if id == "b1" => Some(*n), _ => None }).expect("bar");
    close(n, -E * 0.01 * ALPHA * 40.0, 1e-9);
    let frame = persist(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", 2.0, 1.0, 2.0)], vec![FemElement::Frame { id: "b1".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into(), roll: 0.0 }], vec![], supports, load));
    let result = fem3d_solve(&frame, "c").expect("solves");
    let stations = result.elements.iter().find_map(|(id, element)| match element { ElementResult::Beam { stations } if id == "b1" => Some(stations.clone()), _ => None }).expect("frame");
    for station in stations {
        close(station.n, -E * 0.01 * ALPHA * 40.0, 1e-9);
    }
}

#[test]
fn a_free_member_grows_by_alpha_delta_t_times_its_length() {
    let supports = vec![pinned("s1", "n1", &FemDof::ALL), pinned("s2", "n2", &[FemDof::Tx, FemDof::Ty])];
    let load = vec![FemLoad::MemberThermal { id: "t".into(), element_id: "b1".into(), delta_t: 40.0 }];
    let doc = persist(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", 0.0, 0.0, 2.0)], vec![FemElement::Bar { id: "b1".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into() }], vec![], supports, load));
    let result = fem3d_solve(&doc, "c").expect("solves");
    close(displacement(&result, "n2", Dof::Tz), ALPHA * 40.0 * 2.0, 1e-9);
}

#[test]
fn a_rotational_spring_at_a_frame_root_adds_p_l_squared_over_k_to_the_tip_deflection() {
    let (p, length, k) = (5.0e3, 3.0, 2.0e7);
    let spring = FemSupportSpring { ry: k, ..Default::default() };
    let fixed = [FemDof::Tx, FemDof::Ty, FemDof::Tz, FemDof::Rx, FemDof::Rz];
    let doc = persist(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", length, 0.0, 0.0)], vec![FemElement::Frame { id: "f".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into(), roll: 0.0 }], vec![], vec![support("s1", "n1", &fixed, spring)], vec![FemLoad::Nodal { id: "l".into(), node_id: "n2".into(), dof: FemDof::Tz, value: -p }]));
    let result = fem3d_solve(&doc, "c").expect("solves");
    let expected = p * length.powi(3) / (3.0 * E * 8.0e-6) + p * length * length / k;
    close(displacement(&result, "n2", Dof::Tz).abs(), expected, 1e-6);
}

#[test]
fn thermal_loads_survive_the_multi_case_path_and_a_combination() {
    let mut value = value(block_nodes(), vec![], vec![unit_block()], [bottom(), top(), rigid_base()].concat(), heat(25.0));
    value.load_cases.push(FemLoadCase { id: "d".into(), name: "d".into(), loads: heat(25.0), self_weight: false });
    value.combinations.push(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemCombination { id: "k".into(), name: "k".into(), terms: [("c".to_string(), 1.0), ("d".to_string(), 1.0)].into_iter().collect() });
    let doc = persist(value);
    let all = fem3d_solve_all(&doc).expect("solves");
    let single = |kind: &str, id: &str| &all[&semio_s_fem_analyses_model::encode_result_source_parts(kind, id).expect("source")];
    let stress = |result: &semio_s_fem_model::StaticResult| solid_stresses(result)[0][2];
    close(stress(single("combination", "k")), 2.0 * stress(single("loadCase", "c")), 1e-9);
    close(stress(single("loadCase", "c")), -E * ALPHA * 25.0, 1e-6);
}
