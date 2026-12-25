//! 🎯️ Solver settings, plane strain, Tri6, principal stresses, recovery, the ZZ error and the adaptive loop.

use super::*;
use semio_s_fem_elements2d::PlaneKind;
use semio_s_fem_elements2d::Tri3Cst;
use semio_s_fem_elements2d::Tri6Lst;

const E: f64 = 1000.0;
const NU: f64 = 0.3;
const T: f64 = 0.1;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎯️accuracy/🔣️.json")).expect("accuracy fixture")
}

fn lattice_id(i: usize, j: usize) -> String {
    format!("n{i}_{j}")
}

struct Plate {
    model: AnalysisModel,
    case: LoadCase,
    nx: usize,
    ny: usize,
    h: f64,
}

#[derive(Clone, Copy)]
enum Traction {
    Uniform([f64; 2]),
    Bending(f64),
}

#[derive(Clone, Copy, PartialEq)]
enum Fix {
    Clamped,
    Roller,
    Bending,
}

fn edge_forces(traction: Traction, h: f64, quadratic: bool, y0: f64, y1: f64) -> Vec<[f64; 2]> {
    let at = |y: f64| match traction {
        Traction::Uniform([fx, fy]) => [fx / h, fy / h],
        Traction::Bending(sigma) => [sigma * (2.0 * y / h - 1.0) * T, 0.0],
    };
    let (q0, q1, length) = (at(y0), at(y1), y1 - y0);
    let blend = |a: f64, b: f64| [0, 1].map(|c| length * (a * q0[c] + b * q1[c]));
    if quadratic { vec![blend(1.0 / 6.0, 0.0), blend(1.0 / 3.0, 1.0 / 3.0), blend(0.0, 1.0 / 6.0)] } else { vec![blend(1.0 / 3.0, 1.0 / 6.0), blend(1.0 / 6.0, 1.0 / 3.0)] }
}

fn plate(nx: usize, ny: usize, l: f64, h: f64, quadratic: bool, kind: PlaneKind, e: f64, nu: f64, traction: Traction, fix: Fix) -> Plate {
    let mut used = std::collections::BTreeSet::new();
    let mut elements: Vec<Elements> = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let (a, b, c, d) = ((2 * i, 2 * j), (2 * i + 2, 2 * j), (2 * i + 2, 2 * j + 2), (2 * i, 2 * j + 2));
            let mid = |p: (usize, usize), q: (usize, usize)| ((p.0 + q.0) / 2, (p.1 + q.1) / 2);
            for (k, (p, q, r)) in [(a, b, c), (a, c, d)].into_iter().enumerate() {
                let mut ids = vec![p, q, r];
                if quadratic {
                    ids.extend([mid(p, q), mid(q, r), mid(r, p)]);
                }
                used.extend(ids.iter().copied());
                let names: Vec<String> = ids.iter().map(|&(x, y)| lattice_id(x, y)).collect();
                let id = format!("t{i}_{j}_{k}");
                if quadratic {
                    elements.push(Tri6Lst { id, nodes: names.try_into().unwrap(), e, nu, thickness: T, kind, density: 0.0 }.into());
                } else {
                    elements.push(Tri3Cst { id, nodes: names.try_into().unwrap(), e, nu, thickness: T, kind, density: 0.0 }.into());
                }
            }
        }
    }
    let nodes: Vec<Node> = used.iter().map(|&(i, j)| Node { id: lattice_id(i, j), pos: [l * i as f64 / (2 * nx) as f64, h * j as f64 / (2 * ny) as f64, 0.0] }).collect();
    let supports = used.iter().filter(|p| p.0 == 0).map(|&(i, j)| {
        let fixed = match fix {
            Fix::Clamped => vec![Dof::Tx, Dof::Ty],
            Fix::Roller if j == 0 => vec![Dof::Tx, Dof::Ty],
            Fix::Bending if j == ny => vec![Dof::Tx, Dof::Ty],
            _ => vec![Dof::Tx],
        };
        Support { node_id: lattice_id(i, j), fixed }
    }).collect();
    let mut force: std::collections::BTreeMap<(usize, usize), [f64; 2]> = Default::default();
    for j in 0..ny {
        let (y0, y1) = (h * j as f64 / ny as f64, h * (j + 1) as f64 / ny as f64);
        for (k, share) in edge_forces(traction, h, quadratic, y0, y1).into_iter().enumerate() {
            let slot = force.entry((2 * nx, if quadratic { 2 * j + k } else { 2 * j + 2 * k })).or_default();
            slot[0] += share[0];
            slot[1] += share[1];
        }
    }
    let nodal_loads = force.iter().flat_map(|(&(i, j), share)| [NodalLoad { node_id: lattice_id(i, j), dof: Dof::Tx, value: share[0] }, NodalLoad { node_id: lattice_id(i, j), dof: Dof::Ty, value: share[1] }]).collect();
    Plate { model: AnalysisModel { nodes, elements, supports }, case: LoadCase { id: "load".into(), nodal_loads, member_loads: vec![], self_weight: false, thermal: vec![], prescribed: vec![] }, nx, ny, h }
}

fn solve_plate(plate: &Plate, settings: &SolverSettings) -> Result<StaticResult, FemError> {
    solve_multi_case(&plate.model, std::slice::from_ref(&plate.case), &[], [0.0; 3], settings).map(|mut results| results.remove(&ResultSource::LoadCase("load".into())).expect("load case"))
}

fn tip_uy(plate: &Plate, result: &StaticResult) -> f64 {
    let edge: Vec<f64> = result.displacements.iter().filter(|d| d.node_id.starts_with(&format!("n{}_", 2 * plate.nx))).map(|d| d.values[Dof::Ty.index()]).collect();
    edge.iter().sum::<f64>() / edge.len() as f64
}

fn timoshenko_tip(l: f64, h: f64, e_bending: f64, g: f64, p: f64) -> f64 {
    let inertia = T * h.powi(3) / 12.0;
    p * l.powi(3) / (3.0 * e_bending * inertia) + p * l / (5.0 / 6.0 * g * T * h)
}

fn gauss_of(result: &StaticResult) -> Vec<PlaneStress> {
    result.elements.iter().flat_map(|(_, r)| match r { ElementResult::Plane { gauss } => gauss.clone(), _ => vec![] }).collect()
}

fn relative(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

// #region 🔖️Fixture
fn fixture_model(kind: PlaneKind) -> (AnalysisModel, LoadCase) {
    let f = fixture();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let nodes: Vec<Node> = f["nodes"].as_array().unwrap().iter().map(|n| Node { id: n["id"].as_str().unwrap().into(), pos: [number(&n["x"]), number(&n["y"]), 0.0] }).collect();
    let (e, nu, thickness) = (number(&f["material"]["e"]), number(&f["material"]["nu"]), number(&f["material"]["thickness"]));
    let elements: Vec<Elements> = f["triangles"].as_array().unwrap().iter().enumerate().map(|(k, t)| {
        let names: Vec<String> = t.as_array().unwrap().iter().map(|n| n.as_str().unwrap().to_string()).collect();
        Tri3Cst { id: format!("t{k}"), nodes: names.try_into().unwrap(), e, nu, thickness, kind, density: 0.0 }.into()
    }).collect();
    let supports = f["fixed"].as_array().unwrap().iter().map(|n| Support { node_id: n.as_str().unwrap().into(), fixed: vec![Dof::Tx, Dof::Ty] }).collect();
    let nodal_loads = f["loads"].as_array().unwrap().iter().flat_map(|l| [NodalLoad { node_id: l["node"].as_str().unwrap().into(), dof: Dof::Tx, value: number(&l["fx"]) }, NodalLoad { node_id: l["node"].as_str().unwrap().into(), dof: Dof::Ty, value: number(&l["fy"]) }]).collect();
    (AnalysisModel { nodes, elements, supports }, LoadCase { id: "load".into(), nodal_loads, member_loads: vec![], self_weight: false, thermal: vec![], prescribed: vec![] })
}

#[test]
fn numpy_oracle_agrees_on_plane_stress_and_plane_strain_for_every_solver() {
    let f = fixture();
    let solvers = [SolverSettings::default(), SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-12, preconditioner: PreconditionerKind::Jacobi, ..Default::default() }, SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-12, ..Default::default() }];
    for (kind, key) in [(PlaneKind::Stress, "planeStress"), (PlaneKind::Strain, "planeStrain")] {
        let (model, case) = fixture_model(kind);
        let oracle = &f[key];
        for settings in &solvers {
            let results = solve_multi_case(&model, std::slice::from_ref(&case), &[], [0.0; 3], settings).expect("solves");
            let result = results.get(&ResultSource::LoadCase("load".into())).unwrap();
            for d in &result.displacements {
                let expected = &oracle["displacements"][d.node_id.as_str()];
                for axis in 0..2 {
                    assert!((d.values[axis] - expected[axis].as_f64().unwrap()).abs() < 1e-8, "{key} {} axis {axis}", d.node_id);
                }
            }
            for (k, (_, element)) in result.elements.iter().enumerate() {
                let ElementResult::Plane { gauss } = element else { panic!("plane element") };
                let expected = &oracle["elements"][k];
                let stress = expected["stress"].as_array().unwrap();
                for (value, want) in [gauss[0].sxx, gauss[0].syy, gauss[0].sxy, gauss[0].szz].iter().zip(stress) {
                    assert!((value - want.as_f64().unwrap()).abs() < 1e-7, "{key} element {k} stress");
                }
                for (scalar, name) in [(StressScalar::Principal1, "s1"), (StressScalar::Principal2, "s2"), (StressScalar::Principal3, "s3"), (StressScalar::MaxShear, "maxShear"), (StressScalar::PrincipalAngle, "angleDeg")] {
                    let actual = element_scalar_average(element, scalar).unwrap();
                    assert!((actual - expected["principal"][name].as_f64().unwrap()).abs() < 1e-6, "{key} element {k} {name}");
                }
            }
            let zz = zz_error(&model, result);
            let want = &oracle["zz"];
            assert!(relative(zz.relative_percent, want["relativePercent"].as_f64().unwrap()) < 1e-7, "{key} zz percent {} vs {}", zz.relative_percent, want["relativePercent"]);
            assert!(relative(zz.energy, want["energy"].as_f64().unwrap()) < 1e-7);
            for (indicator, eta) in zz.elements.iter().zip(want["etas"].as_array().unwrap()) {
                assert!((indicator.eta - eta.as_f64().unwrap()).abs() < 1e-7 * (1.0 + eta.as_f64().unwrap()));
            }
        }
    }
}

#[test]
fn solid_principal_stresses_match_numpy_eigenvalues() {
    for case in fixture()["solidPrincipal"].as_array().unwrap() {
        let t: Vec<f64> = case["tensor"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let state = principal_solid(t[0], t[1], t[2], t[3], t[4], t[5]);
        for (actual, key) in [(state.s1, "s1"), (state.s2, "s2"), (state.s3, "s3"), (state.max_shear, "maxShear")] {
            assert!((actual - case[key].as_f64().unwrap()).abs() < 1e-9, "{key} of {t:?}");
        }
    }
}
// #endregion 🔖️Fixture

// #region 🔖️Principal
#[test]
fn principal_stresses_of_known_states() {
    let uniaxial = principal_plane(100.0, 0.0, 0.0);
    assert_eq!((uniaxial.s1, uniaxial.s2, uniaxial.angle_deg), (100.0, 0.0, 0.0));
    let shear = principal_plane(0.0, 0.0, 30.0);
    assert!((shear.s1 - 30.0).abs() < 1e-12 && (shear.s2 + 30.0).abs() < 1e-12 && (shear.angle_deg - 45.0).abs() < 1e-12);
    let vertical = principal_plane(0.0, 80.0, 0.0);
    assert_eq!((vertical.s1, vertical.s2, vertical.angle_deg), (80.0, 0.0, 90.0));
    let hydrostatic = principal_solid(50.0, 50.0, 50.0, 0.0, 0.0, 0.0);
    assert_eq!((hydrostatic.s1, hydrostatic.s3, hydrostatic.max_shear), (50.0, 50.0, 0.0));
    let diagonal = principal_solid(10.0, -30.0, 5.0, 0.0, 0.0, 0.0);
    assert!((diagonal.s1 - 10.0).abs() < 1e-12 && (diagonal.s2 - 5.0).abs() < 1e-12 && (diagonal.s3 + 30.0).abs() < 1e-12 && (diagonal.max_shear - 20.0).abs() < 1e-12);
}

#[test]
fn principal_scalars_follow_plane_strain_out_of_plane_stress() {
    let gauss = PlaneStress { sxx: 100.0, syy: 20.0, sxy: 0.0, szz: 36.0, von_mises: 0.0 };
    assert_eq!(plane_principal_scalar(&gauss, StressScalar::Principal3), Some(36.0));
    assert_eq!(plane_principal_scalar(&gauss, StressScalar::MaxShear), Some(0.5 * (100.0 - 20.0)));
    let stress = PlaneStress { szz: 0.0, ..gauss };
    assert_eq!(plane_principal_scalar(&stress, StressScalar::MaxShear), Some(50.0));
    assert_eq!(plane_principal_scalar(&stress, StressScalar::Sxx), None);
}
// #endregion 🔖️Principal

// #region 🔖️Formulation
#[test]
fn uniaxial_patch_test_is_exact_for_tri3_and_tri6_in_both_formulations() {
    let (l, h, p) = (3.0, 2.0, 40.0);
    for quadratic in [false, true] {
        for kind in [PlaneKind::Stress, PlaneKind::Strain] {
            let plate = plate(3, 2, l, h, quadratic, kind, E, NU, Traction::Uniform([p, 0.0]), Fix::Roller);
            let result = solve_plate(&plate, &SolverSettings::default()).expect("solves");
            let sigma = p / (h * T);
            for g in gauss_of(&result) {
                assert!(relative(g.sxx, sigma) < 1e-9 && g.syy.abs() < 1e-8 && g.sxy.abs() < 1e-8, "quadratic {quadratic} {kind:?}: {g:?}");
                let szz = if kind == PlaneKind::Strain { NU * sigma } else { 0.0 };
                assert!((g.szz - szz).abs() < 1e-8);
            }
            let factor = if kind == PlaneKind::Strain { 1.0 - NU * NU } else { 1.0 };
            let ux = result.displacements.iter().find(|d| d.node_id == lattice_id(2 * plate.nx, 0)).unwrap().values[0];
            assert!(relative(ux, sigma * l * factor / E) < 1e-9);
        }
    }
}

#[test]
fn plane_strain_cantilever_is_plane_stress_with_effective_constants_and_matches_the_beam() {
    let (l, h, p) = (6.0, 1.0, 1.0);
    let strain = plate(12, 2, l, h, true, PlaneKind::Strain, E, NU, Traction::Uniform([0.0, -p]), Fix::Clamped);
    let effective = plate(12, 2, l, h, true, PlaneKind::Stress, E / (1.0 - NU * NU), NU / (1.0 - NU), Traction::Uniform([0.0, -p]), Fix::Clamped);
    let settings = SolverSettings::default();
    let tip_strain = tip_uy(&strain, &solve_plate(&strain, &settings).unwrap());
    let tip_effective = tip_uy(&effective, &solve_plate(&effective, &settings).unwrap());
    assert!(relative(tip_strain, tip_effective) < 1e-9, "{tip_strain} vs {tip_effective}");
    let analytical = -timoshenko_tip(l, h, E / (1.0 - NU * NU), E / (2.0 * (1.0 + NU)), p);
    assert!(relative(tip_strain, analytical) < 0.05, "{tip_strain} vs {analytical}");
    let stress = plate(12, 2, l, h, true, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, -p]), Fix::Clamped);
    let tip_stress = tip_uy(&stress, &solve_plate(&stress, &settings).unwrap());
    assert!(relative(tip_stress, -timoshenko_tip(l, h, E, E / (2.0 * (1.0 + NU)), p)) < 0.05);
    assert!(tip_strain.abs() < tip_stress.abs());
}

#[test]
fn tri6_cantilever_is_far_more_accurate_than_tri3() {
    let (l, h, p) = (6.0, 1.0, 1.0);
    let reference = -timoshenko_tip(l, h, E, E / (2.0 * (1.0 + NU)), p);
    let settings = SolverSettings::default();
    let error = |quadratic: bool, nx: usize, ny: usize| {
        let plate = plate(nx, ny, l, h, quadratic, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, -p]), Fix::Clamped);
        relative(tip_uy(&plate, &solve_plate(&plate, &settings).unwrap()), reference)
    };
    let (tri3, tri6) = (error(false, 6, 1), error(true, 6, 1));
    assert!(tri6 < 0.1 * tri3, "tri3 {tri3} tri6 {tri6}");
    assert!(error(true, 12, 2) < 0.03);
    assert!(error(true, 12, 2) < error(true, 6, 1));
}
// #endregion 🔖️Formulation

// #region 🔖️Solvers
#[test]
fn pcg_agrees_with_ldlt_for_both_preconditioners() {
    for quadratic in [false, true] {
        let n = if quadratic { 4 } else { 9 };
        let plate = plate(n, n, 4.0, 4.0, quadratic, PlaneKind::Stress, E, NU, Traction::Uniform([3.0, -5.0]), Fix::Clamped);
        let direct = solve_plate(&plate, &SolverSettings::default()).expect("direct");
        for preconditioner in [PreconditionerKind::Jacobi, PreconditionerKind::Ssor] {
            let settings = SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-11, preconditioner, ..Default::default() };
            let iterative = solve_plate(&plate, &settings).expect("iterative");
            let scale = direct.displacements.iter().flat_map(|d| d.values).fold(0.0, |m: f64, v| m.max(v.abs()));
            for (a, b) in direct.displacements.iter().zip(&iterative.displacements) {
                for axis in 0..6 {
                    assert!((a.values[axis] - b.values[axis]).abs() < 1e-7 * scale, "{preconditioner:?} quadratic {quadratic}");
                }
            }
            assert!(iterative.checks.residual_norm < 1e-6);
        }
    }
}

#[test]
fn ssor_needs_fewer_iterations_than_jacobi() {
    let plate = plate(9, 9, 4.0, 4.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([3.0, -5.0]), Fix::Clamped);
    let iterations = |preconditioner| {
        let mut last = 0;
        let settings = SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-10, preconditioner, ..Default::default() };
        solve_multi_case_observed(&plate.model, std::slice::from_ref(&plate.case), &[], [0.0; 3], &settings, &mut |p| { last = last.max(p.iteration); true }).expect("solves");
        last
    };
    let (jacobi, ssor) = (iterations(PreconditionerKind::Jacobi), iterations(PreconditionerKind::Ssor));
    assert!(ssor < jacobi, "ssor {ssor} jacobi {jacobi}");
}

#[test]
fn iterative_solver_reports_non_convergence_with_a_typed_error() {
    let plate = plate(6, 6, 4.0, 4.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([3.0, -5.0]), Fix::Clamped);
    let settings = SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-14, max_iterations: 3, ..Default::default() };
    match solve_plate(&plate, &settings) {
        Err(FemError::NotConverged { iterations, residual }) => assert!(iterations == 3 && residual > 1e-14),
        other => panic!("expected NotConverged, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn residual_gate_rejects_a_loosely_converged_solution() {
    let plate = plate(6, 6, 4.0, 4.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([3.0, -5.0]), Fix::Clamped);
    let settings = SolverSettings { solver: SolverKind::Iterative, tolerance: 1e-2, ..Default::default() };
    match solve_plate(&plate, &settings) {
        Err(FemError::ResidualExceeded { residual, limit }) => assert!(residual > limit && limit == 1e-6),
        other => panic!("expected ResidualExceeded, got {:?}", other.map(|_| ())),
    }
    assert!(solve_plate(&plate, &SolverSettings { residual_limit: 1.0, ..settings }).is_ok());
}

#[test]
fn observer_sees_every_pcg_iteration_and_cancels() {
    let plate = plate(6, 6, 4.0, 4.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([3.0, -5.0]), Fix::Clamped);
    let settings = SolverSettings { solver: SolverKind::Iterative, ..Default::default() };
    let mut stages = Vec::new();
    let mut iterations = 0;
    solve_multi_case_observed(&plate.model, std::slice::from_ref(&plate.case), &[], [0.0; 3], &settings, &mut |p| { if !stages.contains(&p.stage) { stages.push(p.stage); } iterations = iterations.max(p.iteration); true }).expect("solves");
    assert!(iterations > 1 && stages.contains(&FemJobStage::Assemble) && stages.contains(&FemJobStage::Solve) && stages.contains(&FemJobStage::Recover));
    let mut seen = 0;
    let cancelled = solve_multi_case_observed(&plate.model, std::slice::from_ref(&plate.case), &[], [0.0; 3], &settings, &mut |p| { if p.iteration > 0 { seen += 1; } p.iteration < 2 });
    assert_eq!(cancelled.map(|_| ()), Err(FemError::Cancelled));
    assert_eq!(seen, 2);
}

fn cantilever_beam(n: usize) -> AnalysisModel {
    let (e, area, iy, density, total_l) = (200e9, 0.005, 8e-6, 7850.0, 3.0);
    let dl = total_l / n as f64;
    AnalysisModel {
        nodes: (0..=n).map(|i| Node { id: format!("n{i}"), pos: [dl * i as f64, 0.0, 0.0] }).collect(),
        elements: (0..n).map(|i| semio_s_fem_elements2d::BeamEb2 { id: format!("e{i}"), start: format!("n{i}"), end: format!("n{}", i + 1), e, area, iy, density }.into()).collect(),
        supports: vec![Support { node_id: "n0".into(), fixed: vec![Dof::Tx, Dof::Ty, Dof::Rz] }],
    }
}

#[test]
fn eigen_settings_bound_the_iterations_and_the_tolerance() {
    let model = cantilever_beam(12);
    let loose = modal(&model, 3, &SolverSettings::default()).expect("default settings converge");
    let tight = modal(&model, 3, &SolverSettings { eigen_tolerance: 1e-10, eigen_max_iterations: 200, ..Default::default() }).expect("tight settings converge");
    for (a, b) in loose.frequencies_hz.iter().zip(&tight.frequencies_hz) {
        assert!(relative(*a, *b) < 1e-6);
    }
    let stalled = modal(&model, 3, &SolverSettings { eigen_tolerance: 1e-14, eigen_max_iterations: 1, ..Default::default() });
    assert!(matches!(stalled, Err(FemError::EigenNotConverged { .. })), "{:?}", stalled.map(|_| ()));
}
// #endregion 🔖️Solvers

// #region 🔖️Recovery
#[test]
fn nodal_average_is_weighted_by_element_area() {
    let node = |id: &str, x: f64, y: f64| Node { id: id.into(), pos: [x, y, 0.0] };
    let tri = |id: &str, a: &str, b: &str, c: &str| -> Elements { Tri3Cst { id: id.into(), nodes: [a.into(), b.into(), c.into()], e: E, nu: NU, thickness: T, kind: PlaneKind::Stress, density: 0.0 }.into() };
    let model = AnalysisModel { nodes: vec![node("a", 0.0, 0.0), node("b", 2.0, 0.0), node("c", 0.0, 1.0), node("d", 0.0, -3.0)], elements: vec![tri("small", "a", "b", "c"), tri("large", "a", "d", "b")], supports: vec![] };
    let plane = |sxx: f64| ElementResult::Plane { gauss: vec![PlaneStress { sxx, syy: 0.0, sxy: 0.0, szz: 0.0, von_mises: 0.0 }] };
    let result = StaticResult { displacements: vec![], reactions: vec![], elements: vec![("small".into(), plane(0.0)), ("large".into(), plane(4.0))], checks: SolutionChecks { residual_norm: 0.0, reaction_sum: [0.0; 6] } };
    let averaged = nodal_averaged_scalar(&model, &result, StressScalar::Sxx);
    assert!((averaged["a"] - 3.0).abs() < 1e-12, "area 1 and 3 weights");
    assert_eq!((averaged["c"], averaged["d"]), (0.0, 4.0));
    assert!((recover_triangle_nodal_stress(&model, &result)["a"][0] - 3.0).abs() < 1e-12);
}

#[test]
fn tri6_recovery_extrapolates_the_linear_stress_to_the_corners() {
    let gauss: Vec<PlaneStress> = triangle_rule(2).iter().map(|(bary, _)| PlaneStress { sxx: 2.0 + 3.0 * bary[1] - bary[2], syy: 0.0, sxy: 0.0, szz: 0.0, von_mises: 0.0 }).collect();
    let corners = triangle_corner_stress(&gauss, 2);
    for (corner, expected) in corners.iter().zip([2.0, 5.0, 1.0]) {
        assert!((corner[0] - expected).abs() < 1e-12);
    }
}

const SIGMA: f64 = 10.0;

fn bending_plate(n: usize, quadratic: bool) -> Plate {
    plate(2 * n, n, 4.0, 2.0, quadratic, PlaneKind::Stress, E, NU, Traction::Bending(SIGMA), Fix::Bending)
}

fn zz_bending(n: usize, quadratic: bool) -> (f64, f64) {
    let plate = bending_plate(n, quadratic);
    let result = solve_plate(&plate, &SolverSettings::default()).expect("solves");
    let zz = zz_error(&plate.model, &result);
    let node_slot = node_index_of(&plate.model.nodes);
    let c = [1.0 / E, -NU / E, 1.0 / (E / (2.0 * (1.0 + NU)))];
    let (mut energy, mut error) = (0.0, 0.0);
    for ((_, element), model_element) in result.elements.iter().zip(&plate.model.elements) {
        let ElementResult::Plane { gauss } = element else { panic!("plane") };
        let ids = model_element.node_ids();
        let p = positions_of(&node_slot, &plate.model.nodes, &ids[..3]);
        let area2 = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        for (k, (bary, weight)) in triangle_rule(2).iter().enumerate() {
            let y: f64 = (0..3).map(|c| bary[c] * p[c][1]).sum();
            let exact = SIGMA * (2.0 * y / plate.h - 1.0);
            let g = &gauss[if gauss.len() == 1 { 0 } else { k }];
            let scale = weight * area2.abs() * T;
            energy += scale * (c[0] * exact * exact);
            error += scale * (c[0] * (exact - g.sxx).powi(2) + c[0] * g.syy.powi(2) - 2.0 * c[1] * (exact - g.sxx) * g.syy + c[2] * g.sxy.powi(2));
        }
    }
    (zz.relative_percent, 100.0 * (error / (energy + error)).sqrt())
}

#[test]
fn zz_error_decreases_at_the_expected_rate_under_uniform_refinement() {
    let tri3: Vec<(f64, f64)> = [4, 8, 16, 32].iter().map(|&n| zz_bending(n, false)).collect();
    let rates: Vec<f64> = tri3.windows(2).map(|w| (w[0].0 / w[1].0).log2()).collect();
    let true_rates: Vec<f64> = tri3.windows(2).map(|w| (w[0].1 / w[1].1).log2()).collect();
    assert!((0.9..1.1).contains(rates.last().unwrap()) && rates.windows(2).all(|w| w[1] > w[0]), "estimated rates {rates:?} true rates {true_rates:?}");
    assert!(rates.iter().zip(&true_rates).all(|(a, b)| (a - b).abs() < 0.05), "estimated rates {rates:?} true rates {true_rates:?}");
    let (estimate, truth) = tri3[3];
    assert!((0.8..1.25).contains(&(estimate / truth)), "effectivity {} ({estimate} vs {truth})", estimate / truth);
}

#[test]
fn zz_error_of_a_tri6_mesh_vanishes_for_the_quadratic_bending_solution() {
    for n in [1, 2, 4] {
        let (estimate, truth) = zz_bending(n, true);
        assert!(estimate < 1e-6 && truth < 1e-6, "n {n}: {estimate} {truth}");
    }
    let plate = bending_plate(2, true);
    let result = solve_plate(&plate, &SolverSettings::default()).unwrap();
    let corner = result.displacements.iter().find(|d| d.node_id == lattice_id(2 * plate.nx, 2 * plate.ny)).unwrap();
    assert!(relative(corner.values[0], SIGMA * 4.0 / E) < 1e-8, "{}", corner.values[0]);
}

#[test]
fn zz_error_of_a_clamped_cantilever_decreases_under_refinement() {
    let percent = |n: usize| {
        let plate = plate(2 * n, n, 2.0, 1.0, true, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, -1.0]), Fix::Clamped);
        zz_error(&plate.model, &solve_plate(&plate, &SolverSettings::default()).unwrap()).relative_percent
    };
    let values: Vec<f64> = [1, 2, 4, 8].iter().map(|&n| percent(n)).collect();
    assert!(values.windows(2).all(|w| w[1] < w[0] && (w[0] / w[1]).log2() > 0.7), "{values:?}");
}
// #endregion 🔖️Recovery

// #region 🔖️Adaptive
#[test]
fn adaptive_sizes_shrink_where_the_error_is_large_and_respect_the_clamps() {
    let plate = plate(4, 2, 2.0, 1.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, -1.0]), Fix::Clamped);
    let result = solve_plate(&plate, &SolverSettings::default()).unwrap();
    let error = zz_error(&plate.model, &result);
    let settings = AdaptiveSettings { target_percent: 1.0, ..Default::default() };
    let points = adaptive_size_points(&plate.model, &error, &settings);
    assert!(!points.is_empty());
    assert!(points.iter().all(|p| p.size >= settings.min_size && p.size >= 0.2 * 0.25 - 1e-12 && p.size < 0.6 && p.at[2] == 0.0 && p.radius.is_some()));
    assert!(adaptive_size_points(&plate.model, &error, &AdaptiveSettings { min_factor: 1.0, ..settings }).is_empty());
    let loose = adaptive_size_points(&plate.model, &error, &AdaptiveSettings { target_percent: 10.0, ..settings });
    assert!(loose.len() <= points.len() && loose.iter().map(|p| p.size).sum::<f64>() / loose.len().max(1) as f64 >= points.iter().map(|p| p.size).sum::<f64>() / points.len() as f64);
    }

fn remesh_by_level(calls: &std::cell::RefCell<Vec<usize>>) -> impl FnMut(&[SizePoint]) -> Result<AdaptiveProblem, String> + '_ {
    move |points| {
        let level = calls.borrow().len();
        calls.borrow_mut().push(points.len());
        let n = 2usize << level;
        let plate = plate(2 * n, n, 2.0, 1.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, -1.0]), Fix::Clamped);
        Ok(AdaptiveProblem { model: plate.model, cases: vec![plate.case], combinations: vec![], gravity: [0.0; 3], truncated: false, singular: vec![] })
    }
}

#[test]
fn adaptive_loop_refines_until_the_target_or_the_iteration_limit() {
    let source = ResultSource::LoadCase("load".into());
    let calls = std::cell::RefCell::new(Vec::new());
    let mut remesh = remesh_by_level(&calls);
    let settings = AdaptiveSettings { target_percent: 1.0, max_iterations: 2, ..Default::default() };
    let outcome = adaptive_solve(&settings, &SolverSettings::default(), std::slice::from_ref(&source), &mut remesh, &mut |_| true).unwrap();
    assert!(!outcome.converged && outcome.history.len() == 3);
    assert!(outcome.history.windows(2).all(|w| w[1].relative_percent < w[0].relative_percent && w[1].element_count > w[0].element_count));
    assert_eq!(calls.borrow()[0], 0);
    assert!(calls.borrow()[1] > 0 && calls.borrow()[2] >= calls.borrow()[1]);
    assert!(!outcome.points.is_empty());

    let first = outcome.history[0].relative_percent;
    let calls = std::cell::RefCell::new(Vec::new());
    let mut remesh = remesh_by_level(&calls);
    let outcome = adaptive_solve(&AdaptiveSettings { target_percent: first * 0.8, max_iterations: 5, ..settings }, &SolverSettings::default(), std::slice::from_ref(&source), &mut remesh, &mut |_| true).unwrap();
    assert!(outcome.converged && outcome.history.len() == 2 && outcome.error.relative_percent <= first * 0.8);

    let calls = std::cell::RefCell::new(Vec::new());
    let mut remesh = remesh_by_level(&calls);
    let outcome = adaptive_solve(&AdaptiveSettings { target_percent: 99.0, ..settings }, &SolverSettings::default(), std::slice::from_ref(&source), &mut remesh, &mut |_| true).unwrap();
    assert!(outcome.converged && outcome.history.len() == 1 && calls.borrow().len() == 1);
}

#[test]
fn adaptive_loop_reports_cancellation_missing_sources_and_remesh_errors() {
    let calls = std::cell::RefCell::new(Vec::new());
    let source = ResultSource::LoadCase("load".into());
    let settings = AdaptiveSettings::default();
    let mut remesh = remesh_by_level(&calls);
    let cancelled = adaptive_solve(&settings, &SolverSettings::default(), std::slice::from_ref(&source), &mut remesh, &mut |_| false);
    assert!(matches!(cancelled, Err(AdaptiveError::Cancelled)));
    let mut remesh = remesh_by_level(&calls);
    let missing = adaptive_solve(&settings, &SolverSettings::default(), &[ResultSource::LoadCase("nope".into())], &mut remesh, &mut |_| true);
    assert!(matches!(missing, Err(AdaptiveError::MissingSource)));
    let failed = adaptive_solve::<String>(&settings, &SolverSettings::default(), std::slice::from_ref(&source), &mut |_| Err("budget".to_string()), &mut |_| true);
    assert!(matches!(failed, Err(AdaptiveError::Remesh(ref message)) if message == "budget"));
}
// #endregion 🔖️Adaptive

#[path = "../🔭️estimate/🦀️.rs"]
mod estimate_tests;

#[path = "../🔺️quadratic-triangle/🦀️.rs"]
mod quadratic_triangle_tests;
