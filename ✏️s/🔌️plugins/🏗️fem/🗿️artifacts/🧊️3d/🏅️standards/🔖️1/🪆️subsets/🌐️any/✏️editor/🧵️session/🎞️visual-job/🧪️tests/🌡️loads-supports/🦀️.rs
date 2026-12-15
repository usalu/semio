//! 🌡️ The mounted staged numerical child against the cold bridge for the face, point, thermal, prescribed and spring features of the 3D document, plus the closed forms the mounted path must reproduce on its own.

use super::*;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemAxis, FemDof, FemElement, FemLoad, FemLoadCase, FemSection, FemSolid, FemSupport, FemSupportSpring};
use semio_s_fem_material::volumetric::FemMaterialValue;
use semio_s_fem_node::volumetric::FemNodeValue;

const E: f64 = 30e9;
const NU: f64 = 0.2;
const ALPHA: f64 = 1e-5;

fn node(id: &str, x: f64, y: f64, z: f64) -> FemNodeValue {
    FemNodeValue { id: id.into(), x, y, z }
}

fn support(id: &str, node_id: &str, fixed: &[FemDof], spring: FemSupportSpring) -> FemSupport {
    FemSupport { id: id.into(), node_id: node_id.into(), fixed: fixed.to_vec(), spring, face: Default::default() }
}

fn value(nodes: Vec<FemNodeValue>, elements: Vec<FemElement>, solids: Vec<FemSolid>, supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        nodes,
        elements,
        materials: vec![FemMaterialValue { id: "m".into(), name: "M".into(), e: E, g: E / (2.0 * (1.0 + NU)), nu: NU, rho: 2400.0, alpha: ALPHA }],
        sections: vec![FemSection { id: "s".into(), name: "S".into(), area: 0.01, iy: 8.0e-6, iz: 8.0e-6, j: 1.0e-5 }],
        solids,
        supports,
        load_cases: vec![FemLoadCase { id: "c".into(), name: "C".into(), loads, self_weight: false }],
        analysis: FemAnalysisSettings { tolerance: Some(1e-14), ..Default::default() },
        ..Default::default()
    }
}

fn block() -> FemSolid {
    FemSolid { id: "b".into(), name: "B".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers: 1, mesh_size: Some(1.0), material_id: "m".into(), axis: FemAxis::Z }
}

fn block_nodes() -> Vec<FemNodeValue> {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    (0..4).map(|index| node(&format!("c{index}"), corners[index].0, corners[index].1, 0.0)).chain((0..4).map(|index| node(&format!("t{index}"), corners[index].0, corners[index].1, 1.0))).collect()
}

fn z_fixed(prefix: &str, ids: &[&str]) -> Vec<FemSupport> {
    ids.iter().map(|id| support(&format!("{prefix}{id}"), id, &[FemDof::Tz], Default::default())).collect()
}

fn rigid() -> Vec<FemSupport> {
    vec![support("r0", "c0", &[FemDof::Tx, FemDof::Ty], Default::default()), support("r1", "c1", &[FemDof::Ty], Default::default())]
}

fn pinned_base() -> Vec<FemSupport> {
    (0..4).map(|index| support(&format!("p{index}"), &format!("c{index}"), &[FemDof::Tx, FemDof::Ty, FemDof::Tz], Default::default())).collect()
}

fn block_doc(supports: Vec<FemSupport>, loads: Vec<FemLoad>) -> Doc {
    Doc::new(Fem3dSnapshot::from_reference(value(block_nodes(), vec![], vec![block()], supports, loads)).expect("sealed block"))
}

struct Mounted {
    ids: Vec<String>,
    scalars: Vec<Fem3dSolverScalar>,
}

impl Mounted {
    fn of(&self, id: &str) -> &Fem3dSolverScalar {
        &self.scalars[self.ids.iter().position(|candidate| candidate == id).unwrap_or_else(|| panic!("node {id}"))]
    }
}

fn run_mounted(doc: &Doc, request: Fem3dResultRequest) -> Mounted {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    child.request = request;
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    let (mut terminal, mut failure) = (false, None);
    for _ in 0..400_000 {
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        match outcome.expect("the numerical turn ran") { Ok(done) => terminal = done, Err(fault) => failure = Some(format!("{:?}: {fault:?}", child.stage)) }
        if terminal || failure.is_some() { break; }
    }
    assert!(failure.is_none() && terminal, "mounted child stopped: {failure:?} at {:?}", child.stage);
    let ids: Vec<String> = (0..child.analysis_node_ids.len()).map(|index| child.analysis_node_ids.get(index).cloned().expect("id")).collect();
    let scalars = (0..ids.len()).map(|index| fields.scalar(index).expect("published scalar")).collect();
    for _ in 0..200_000 { if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    caller.retire(bank);
    Mounted { ids, scalars }
}

fn close(actual: f64, expected: f64, relative: f64, what: &str) {
    assert!((actual - expected).abs() <= relative * expected.abs().max(1e-12), "{what}: {actual} vs {expected}");
}

/// 🔬️ The mounted displacements and reactions of every shared node against the cold bridge, within `relative` of the largest value.
fn assert_matches_cold(doc: &Doc, relative: f64) -> Mounted {
    let mounted = run_mounted(doc, Fem3dResultRequest::default());
    let cold = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_solve(doc, "c").expect("cold solve");
    let scale_u = cold.displacements.iter().flat_map(|d| d.values.iter()).fold(0.0f64, |m, v| m.max(v.abs()));
    let scale_r = cold.reactions.iter().fold(0.0f64, |m, r| m.max(r.value.abs()));
    let mut compared = 0;
    for displacement in &cold.displacements {
        let Some(index) = mounted.ids.iter().position(|id| *id == displacement.node_id) else { continue };
        for axis in 0..3 {
            let (got, want) = (mounted.scalars[index].displacement[axis], displacement.values[axis]);
            assert!((got - want).abs() <= relative * scale_u.max(1e-30), "displacement {} axis {axis}: {got} vs {want}", displacement.node_id);
        }
        compared += 1;
    }
    assert!(compared > 0, "no shared node");
    for reaction in cold.reactions.iter().filter(|r| r.dof.index() < 3) {
        let Some(index) = mounted.ids.iter().position(|id| *id == reaction.node_id) else { continue };
        let got = mounted.scalars[index].reaction[reaction.dof.index()];
        assert!((got - reaction.value).abs() <= relative * scale_r.max(1e-30), "reaction {} {:?}: {got} vs {}", reaction.node_id, reaction.dof, reaction.value);
    }
    mounted
}

#[test]
fn a_mounted_block_fixed_between_both_faces_carries_minus_e_alpha_delta_t_like_the_cold_bridge() {
    let doc = block_doc([z_fixed("zb", &["c0", "c1", "c2", "c3"]), z_fixed("zt", &["t0", "t1", "t2", "t3"]), rigid()].concat(), vec![FemLoad::Thermal { id: "t".into(), solid_id: "b".into(), delta_t: 50.0 }]);
    let mounted = assert_matches_cold(&doc, 1e-7);
    let expected = E * ALPHA * 50.0;
    for scalar in &mounted.scalars {
        close(scalar.contour, expected, 1e-6, "von Mises of the uniaxial thermal stress");
    }
    let bottom: f64 = (0..4).map(|index| mounted.of(&format!("c{index}")).reaction[2]).sum();
    close(bottom, expected, 1e-6, "bottom reaction");
}

#[test]
fn a_mounted_free_block_expands_by_alpha_delta_t_without_stress() {
    let doc = block_doc([z_fixed("zb", &["c0", "c1", "c2"]), rigid()].concat(), vec![FemLoad::Thermal { id: "t".into(), solid_id: "b".into(), delta_t: 50.0 }]);
    let mounted = assert_matches_cold(&doc, 1e-7);
    close(mounted.of("c1").displacement[0], ALPHA * 50.0, 1e-6, "free expansion");
    assert!(mounted.scalars.iter().all(|scalar| scalar.contour < 1e-6 * E * ALPHA * 50.0));
}

#[test]
fn a_mounted_face_traction_matches_the_cold_bridge_on_every_face() {
    for face in 0..6 {
        let doc = block_doc(pinned_base(), vec![FemLoad::Face { id: "f".into(), solid_id: "b".into(), face, fx: 3.0e5, fy: -2.0e5, fz: -5.0e5 }]);
        assert_matches_cold(&doc, 1e-7);
    }
}

#[test]
fn a_mounted_top_traction_is_the_uniaxial_hooke_shortening() {
    let p = 2.0e6;
    let doc = block_doc([z_fixed("zb", &["c0", "c1", "c2", "c3"]), rigid()].concat(), vec![FemLoad::Face { id: "f".into(), solid_id: "b".into(), face: 1, fx: 0.0, fy: 0.0, fz: -p }]);
    let mounted = assert_matches_cold(&doc, 1e-7);
    close(mounted.of("t2").displacement[2], -p / E, 1e-6, "top displacement");
}

#[test]
fn a_mounted_point_force_inside_a_solid_matches_the_cold_bridge() {
    let doc = block_doc(pinned_base(), vec![FemLoad::Point { id: "p".into(), solid_id: "b".into(), x: 0.3, y: 0.4, z: 0.6, fx: 1.0e5, fy: -2.0e5, fz: -3.0e5 }]);
    assert_matches_cold(&doc, 1e-7);
}

#[test]
fn a_mounted_point_force_outside_the_solid_is_a_fault() {
    let doc = block_doc(pinned_base(), vec![FemLoad::Point { id: "p".into(), solid_id: "b".into(), x: 2.0, y: 0.4, z: 0.6, fx: 1.0, fy: 0.0, fz: 0.0 }]);
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    let mut failure = None;
    for _ in 0..400_000 {
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(&doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        if let Err(fault) = outcome.expect("turn") { failure = Some(format!("{fault:?}")); }
        if failure.is_some() { break; }
    }
    assert!(failure.is_some_and(|fault| fault.contains("point-outside") || fault.contains("112, 111, 105")), "the point force outside is refused");
    for _ in 0..200_000 { if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    caller.retire(bank);
}

#[test]
fn a_mounted_settlement_strains_the_block_and_reacts_like_the_cold_bridge() {
    let delta = 1.0e-3;
    let loads = (0..4).map(|index| FemLoad::Prescribed { id: format!("d{index}"), node_id: format!("c{index}"), dof: FemDof::Tz, value: -delta }).collect();
    let doc = block_doc([z_fixed("zb", &["c0", "c1", "c2", "c3"]), z_fixed("zt", &["t0", "t1", "t2", "t3"]), rigid()].concat(), loads);
    let mounted = assert_matches_cold(&doc, 1e-7);
    close(mounted.of("c2").displacement[2], -delta, 1e-9, "prescribed displacement is displayed");
    let top: f64 = (0..4).map(|index| mounted.of(&format!("t{index}")).reaction[2]).sum();
    close(top, -E * delta, 1e-6, "settlement reaction E·A·δ/h");
}

fn bar_doc(spring: f64, restrained: [bool; 2], loads: Vec<FemLoad>) -> Doc {
    let ends = restrained.map(|restrained| if restrained { vec![FemDof::Tx, FemDof::Ty, FemDof::Tz] } else { vec![FemDof::Tx, FemDof::Ty] });
    let supports = vec![support("s1", "n1", &ends[0], FemSupportSpring { tz: spring, ..Default::default() }), support("s2", "n2", &ends[1], Default::default())];
    Doc::new(Fem3dSnapshot::from_reference(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", 0.0, 0.0, 2.0)], vec![FemElement::Bar { id: "b1".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into() }], vec![], supports, loads)).expect("sealed bar"))
}

#[test]
fn a_mounted_spring_support_in_series_with_a_bar_adds_the_flexibilities() {
    let (k, load) = (4.0e8, 1.0e5);
    let doc = bar_doc(k, [false, false], vec![FemLoad::Nodal { id: "l".into(), node_id: "n2".into(), dof: FemDof::Tz, value: load }]);
    let mounted = assert_matches_cold(&doc, 1e-7);
    close(mounted.of("n2").displacement[2], load * (1.0 / k + 2.0 / (E * 0.01)), 1e-7, "series displacement");
    close(mounted.of("n1").displacement[2], load / k, 1e-7, "spring displacement");
}

#[test]
fn a_mounted_prescribed_bar_settlement_reacts_with_ea_delta_over_l() {
    let delta = 2.0e-3;
    let doc = bar_doc(0.0, [true, true], vec![FemLoad::Prescribed { id: "d".into(), node_id: "n1".into(), dof: FemDof::Tz, value: -delta }]);
    let mounted = assert_matches_cold(&doc, 1e-7);
    close(mounted.of("n2").reaction[2].abs(), E * 0.01 / 2.0 * delta, 1e-7, "bar settlement reaction");
}

#[test]
fn a_mounted_member_under_delta_t_between_fixed_ends_matches_the_cold_bridge() {
    let supports = vec![support("s1", "n1", &FemDof::ALL, Default::default()), support("s2", "n2", &FemDof::ALL, Default::default())];
    let doc = Doc::new(Fem3dSnapshot::from_reference(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", 2.0, 1.0, 2.0)], vec![FemElement::Frame { id: "b1".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into(), roll: 0.0 }], vec![], supports, vec![FemLoad::MemberThermal { id: "t".into(), element_id: "b1".into(), delta_t: 40.0 }])).expect("sealed frame"));
    let mounted = assert_matches_cold(&doc, 1e-7);
    let force = E * 0.01 * ALPHA * 40.0;
    close(mounted.of("n2").reaction[2].abs(), force * 2.0 / 3.0, 1e-6, "axial thermal force projected on z");
}

#[test]
fn a_mounted_rotational_spring_at_a_frame_root_adds_p_l_squared_over_k_to_the_tip_deflection() {
    let (p, length, k) = (5.0e3, 3.0, 2.0e7);
    let fixed = [FemDof::Tx, FemDof::Ty, FemDof::Tz, FemDof::Rx, FemDof::Rz];
    let doc = Doc::new(Fem3dSnapshot::from_reference(value(vec![node("n1", 0.0, 0.0, 0.0), node("n2", length, 0.0, 0.0)], vec![FemElement::Frame { id: "f".into(), start: "n1".into(), end: "n2".into(), material_id: "m".into(), section_id: "s".into(), roll: 0.0 }], vec![], vec![support("s1", "n1", &fixed, FemSupportSpring { ry: k, ..Default::default() })], vec![FemLoad::Nodal { id: "l".into(), node_id: "n2".into(), dof: FemDof::Tz, value: -p }])).expect("sealed cantilever"));
    let mounted = assert_matches_cold(&doc, 1e-7);
    close(mounted.of("n2").displacement[2].abs(), p * length.powi(3) / (3.0 * E * 8.0e-6) + p * length * length / k, 1e-6, "tip deflection with the root spring");
}

#[test]
fn a_mounted_block_on_corner_springs_matches_the_cold_bridge() {
    let spring = FemSupportSpring { tz: 5.0e9, ..Default::default() };
    let mut supports = rigid();
    supports.extend((0..4).map(|index| support(&format!("k{index}"), &format!("c{index}"), &[], spring)));
    let doc = block_doc(supports, vec![FemLoad::Face { id: "f".into(), solid_id: "b".into(), face: 1, fx: 0.0, fy: 0.0, fz: -1.0e6 }]);
    assert_matches_cold(&doc, 1e-7);
}
