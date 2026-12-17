//! 🪜️ The passes of the mounted numerical child: a cross-axis contact meshes and solves like the cold bridge, and the adaptive loop against the cold loop: pass by pass the mounted loop meshes the same tetrahedra and finds the same error as the cold one, the passes retire through their close ladders, a cancelled retirement closes to the exact terminal, and the loop's error falls faster than uniform refinement (slope of the error against the tetrahedra).

use super::*;
use semio_s_artifact_fem_3d_engine::fem3d_engine::adaptive::{fem3d_solve_all_observed, AdaptiveIteration, AdaptiveStop, Fem3dAdaptiveStatus};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAdaptiveSettings, FemAxis, FemDof, FemLoad, FemLoadCase, FemMeshSettings, FemSingularityMode, FemSingularitySettings, FemSolid, FemSupport, FemSupportFace};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::FemAnalysisSettings;
use semio_s_fem_material::volumetric::FemMaterialValue;

const E: f64 = 1000.0;
const HEIGHT: f64 = 0.5;

fn slab(size: f64, layers: usize, adaptive: FemAdaptiveSettings, max_elements: usize) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, g: E / 2.6, nu: 0.3, rho: 1.0, alpha: 0.0 }],
        solids: vec![FemSolid { id: "l".into(), name: "l".into(), outline: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]], holes: vec![], base_z: 0.0, height: HEIGHT, layers, mesh_size: Some(size), material_id: "m".into(), axis: FemAxis::Z }],
        supports: vec![FemSupport { id: "clamp".into(), node_id: String::new(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: FemSupportFace { solid_id: "l".into(), index: 6 } }],
        load_cases: vec![FemLoadCase { id: "pull".into(), name: "pull".into(), loads: vec![FemLoad::Face { id: "t".into(), solid_id: "l".into(), face: 3, fx: 0.0, fy: 0.0, fz: -1.0 }], self_weight: false }],
        analysis: FemAnalysisSettings { tolerance: Some(1e-14), ..Default::default() },
        mesh: Some(FemMeshSettings { max_elements, adaptive, singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
        ..Default::default()
    }
}

fn looped(target: f64, iterations: u32, max_elements: usize) -> Doc {
    Doc::new(Fem3dSnapshot::from_reference(slab(0.5, 2, FemAdaptiveSettings { enabled: true, target_error: target, max_iterations: iterations, ..Default::default() }, max_elements)).expect("sealed slab"))
}

struct Driven {
    status: Fem3dAdaptiveStatus,
    nodes: Vec<usize>,
    ids: Vec<String>,
    scalars: Vec<Fem3dSolverScalar>,
    stages: Vec<&'static str>,
    fresh_passes: Vec<usize>,
}

fn drive(doc: &Doc, retirement_turns_before_cancel: Option<usize>) -> (Driven, Option<(bool, bool)>) {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut passes = Fem3dAdaptivePasses::new(doc);
    let mut child = Some(Box::new(Fem3dNumericalChild::new()));
    let mut fields = Some(Fem3dSolverView::new(freshness(19), doc.nodes.len()));
    let mut backing = Fem3dBackingCredit::new();
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    let (mut nodes, mut waited, mut closed, mut ids, mut scalars, mut stages, mut fresh_passes) = (Vec::new(), 0usize, None, Vec::new(), Vec::new(), Vec::<&'static str>::new(), Vec::<usize>::new());
    for _ in 0..2_000_000 {
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| {
            outcome = Some(if passes.retiring() {
                passes.retire(&mut child, &mut fields, &mut backing, freshness(19), doc.nodes.len(), cx).map(|_| false)
            } else {
                child.as_mut().expect("a child").step(doc, fields.as_mut().expect("a solver view"), &mut backing, freshness(19), operation, cx)
            });
            Ok(())
        }).expect("original numerical turn");
        if let Some(live) = child.as_ref() { let name = live.stage.progress_stage(); if stages.last() != Some(&name) { stages.push(name); } }
        match outcome.expect("the turn ran") {
            Ok(true) => {
                let live = child.as_mut().expect("a child");
                nodes.push(live.analysis_node_ids.len());
                ids = (0..live.analysis_node_ids.len()).map(|index| live.analysis_node_ids.get(index).cloned().expect("id")).collect();
                scalars = (0..ids.len()).filter_map(|index| fields.as_ref().and_then(|view| view.scalar(index))).collect();
                let ended = passes.finish(live);
                if passes.take_fresh_pass() { fresh_passes.push(passes.status.history.len()); }
                if ended {
                    break;
                }
            }
            Ok(false) => {}
            Err(fault) => panic!("mounted adaptive loop stopped: {fault:?}"),
        }
        if passes.retiring() {
            waited += 1;
            if retirement_turns_before_cancel.is_some_and(|limit| waited > limit) {
                break;
            }
        }
    }
    if let Some(live) = child.as_mut() {
        for _ in 0..200_000 {
            if close_with(&mut caller, live, TEST_GRANT).0 {
                break;
            }
        }
        closed = Some((live.terminal_is_empty(), true));
    }
    if let Some(view) = fields.as_mut() {
        let mut terminal = false;
        for _ in 0..10_000 {
            let (done, items, bytes) = view.close_step(1 << 20);
            assert!(items == 0 || backing.release(items, bytes), "the credit of the solver view returns");
            if done {
                terminal = true;
                break;
            }
        }
        closed = closed.map(|(child, _)| (child, terminal));
    }
    caller.retire(bank);
    (Driven { status: passes.status.clone(), nodes, ids, scalars, stages, fresh_passes }, closed)
}

fn slope(rows: &[(f64, f64)]) -> f64 {
    let n = rows.len() as f64;
    let (xs, ys): (Vec<f64>, Vec<f64>) = rows.iter().map(|(elements, value)| (elements.ln(), value.ln())).unzip();
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / xs.iter().map(|x| (x - mx).powi(2)).sum::<f64>()
}

/// 🔬️ The tetrahedra of every pass agree to 1 % (the refinement cut sorts elements of nearly tied error, so the last bits of an exact solve move a few elements across it); the error agrees to 1 %: the mounted solve is a preconditioned CG to a residual tolerance, the cold one a direct factorisation, and the fine, thin tetrahedra of a late pass amplify the difference of the two displacement fields.
fn assert_same_passes(mounted: &[AdaptiveIteration], cold: &[AdaptiveIteration]) {
    assert_eq!(mounted.len(), cold.len(), "{mounted:?} against {cold:?}");
    for (pass, (a, b)) in mounted.iter().zip(cold).enumerate() {
        assert!((a.element_count as f64 - b.element_count as f64).abs() <= 0.01 * b.element_count as f64, "pass {pass} tetrahedra: mounted {} cold {}", a.element_count, b.element_count);
        assert!((a.relative_percent - b.relative_percent).abs() <= 1e-2 * b.relative_percent, "pass {pass}: mounted {} cold {}", a.relative_percent, b.relative_percent);
    }
}

/// 🔬️ LAW: the mounted loop is the cold loop, and converges faster than uniform refinement. Per pass the child closes through its ladder and a fresh child meshes the refined plan, so the tetrahedra of every pass and the ZZ error of every pass equal the cold loop's, the stop reason is the same and the pass limit is honoured.
#[test]
fn the_mounted_loop_meshes_and_estimates_pass_by_pass_like_the_cold_loop() {
    let doc = looped(0.01, 2, 100_000);
    let cold = fem3d_solve_all_observed(&doc, &mut |_| true).expect("cold loop").adaptive.expect("the loop ran");
    let (mounted, closed) = drive(&doc, None);
    assert_same_passes(&mounted.status.history, &cold.history);
    assert_eq!((mounted.status.stop, mounted.status.enabled, mounted.status.iteration_limit), (Some(cold.stop), true, 2));
    assert_eq!(mounted.status.stop, Some(AdaptiveStop::MaxIterations));
    assert!(mounted.nodes.len() == 3 && mounted.nodes.windows(2).all(|w| w[1] > w[0]), "every pass is finer: {:?}", mounted.nodes);
    assert_eq!(closed, Some((true, true)));
    let rows: Vec<(f64, f64)> = mounted.status.history.iter().map(|pass| (pass.element_count as f64, pass.relative_percent)).collect();
    assert!(rows.windows(2).all(|w| w[1].1 < w[0].1 && w[1].0 > w[0].0), "the error falls with every pass: {rows:?}");
    let uniform = uniform_rows();
    assert!(slope(&rows) < slope(&uniform) - 0.03, "adaptive {} uniform {}: {rows:?} against {uniform:?}", slope(&rows), slope(&uniform));
}

/// 📉️ The error (ZZ percent) of uniform refinement of the same slab at sizes 0.5, 0.25 and 0.125 (the layers follow the size): the cold loop with no pass left is one solve and one estimate.
fn uniform_rows() -> Vec<(f64, f64)> {
    [0.5, 0.25, 0.125].iter().map(|&size| {
        let layers = (HEIGHT / size).ceil() as usize;
        let doc = Doc::new(Fem3dSnapshot::from_reference(slab(size, layers, FemAdaptiveSettings { enabled: true, target_error: 0.01, max_iterations: 0, ..Default::default() }, 100_000)).unwrap());
        let pass = fem3d_solve_all_observed(&doc, &mut |_| true).unwrap().adaptive.unwrap().history[0];
        (pass.element_count as f64, pass.relative_percent)
    }).collect()
}

#[test]
fn the_mounted_loop_stops_at_the_target_and_without_a_loop_runs_one_pass() {
    let cold_doc = looped(60.0, 4, 100_000);
    let cold = fem3d_solve_all_observed(&cold_doc, &mut |_| true).unwrap().adaptive.unwrap();
    let (mounted, _) = drive(&cold_doc, None);
    assert_eq!((mounted.status.stop, mounted.status.converged(), cold.converged), (Some(AdaptiveStop::Converged), true, true));
    assert_same_passes(&mounted.status.history, &cold.history);
    let off = Doc::new(Fem3dSnapshot::from_reference(slab(0.5, 2, FemAdaptiveSettings::default(), 100_000)).unwrap());
    let (plain, _) = drive(&off, None);
    assert_eq!((plain.status.enabled, plain.status.history.len(), plain.nodes.len()), (false, 0, 1));
}

#[test]
fn the_mounted_loop_honours_the_element_budget() {
    let first = fem3d_solve_all_observed(&looped(0.01, 1, 100_000), &mut |_| true).unwrap().adaptive.unwrap();
    let doc = looped(0.01, 6, first.history[1].element_count);
    let cold = fem3d_solve_all_observed(&doc, &mut |_| true).unwrap().adaptive.unwrap();
    let (mounted, _) = drive(&doc, None);
    assert_eq!((mounted.status.stop, cold.stop), (Some(AdaptiveStop::MaxElements), AdaptiveStop::MaxElements));
    assert_same_passes(&mounted.status.history, &cold.history);
}

#[test]
fn a_loop_cancelled_while_a_pass_retires_closes_every_owner() {
    let (_, closed) = drive(&looped(0.01, 3, 100_000), Some(5));
    assert_eq!(closed, Some((true, true)), "the child and the solver view close to their exact terminal");
}

fn cross_axis_doc() -> Doc {
    let beam = FemSolid { id: "beam".into(), name: "beam".into(), outline: vec![[1.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers: 1, mesh_size: Some(0.4), material_id: "m".into(), axis: FemAxis::Y };
    let column = FemSolid { id: "column".into(), name: "column".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers: 1, mesh_size: Some(0.3), material_id: "m".into(), axis: FemAxis::Z };
    let pin = |id: &str, node_id: &str, fixed: Vec<FemDof>| FemSupport { id: id.into(), node_id: node_id.into(), fixed, spring: Default::default(), face: Default::default() };
    let value = Fem3dSnapshotValue {
        nodes: vec![semio_s_fem_node::volumetric::FemNodeValue { id: "origin".into(), x: 0.0, y: 0.0, z: 0.0 }, semio_s_fem_node::volumetric::FemNodeValue { id: "top".into(), x: 0.0, y: 0.0, z: 1.0 }],
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: 1.0e9, g: 0.4e9, nu: 0.25, rho: 1000.0, alpha: 0.0 }],
        solids: vec![column, beam],
        supports: vec![FemSupport { id: "wall".into(), node_id: String::new(), fixed: vec![FemDof::Tx], spring: Default::default(), face: FemSupportFace { solid_id: "column".into(), index: 5 } }, pin("pin-yz", "origin", vec![FemDof::Ty, FemDof::Tz]), pin("pin-y", "top", vec![FemDof::Ty])],
        load_cases: vec![FemLoadCase { id: "press".into(), name: "press".into(), loads: vec![FemLoad::Face { id: "pull".into(), solid_id: "beam".into(), face: 3, fx: 1.0e6, fy: 0.0, fz: 0.0 }], self_weight: false }],
        analysis: FemAnalysisSettings { tolerance: Some(1e-14), ..Default::default() },
        mesh: Some(FemMeshSettings { singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
        ..Default::default()
    };
    Doc::new(Fem3dSnapshot::from_reference(value).expect("sealed cross-axis pair"))
}

/// 🔗️ LAW: solids of different axes that touch side wall to side wall share their contact grid in the mounted session too (the plan is the one the cold bridge meshes): the mounted solve equals the cold one at every node and passes the patch test of a uniform stress across the contact.
#[test]
fn the_mounted_cross_axis_contact_conforms_and_solves_like_the_cold_bridge() {
    let doc = cross_axis_doc();
    let cold = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_solve(&doc, "press").expect("cold solve");
    let (mounted, _) = drive(&doc, None);
    assert_eq!(mounted.nodes.len(), 1);
    assert_eq!(mounted.ids.len(), cold.displacements.len(), "the mounted mesh has the nodes of the cold mesh");
    let largest = 1.0e6 * 2.0 / 1.0e9;
    let mut compared = 0;
    for displacement in &cold.displacements {
        let index = mounted.ids.iter().position(|id| *id == displacement.node_id).expect("the mounted node");
        for axis in 0..3 {
            assert!((mounted.scalars[index].displacement[axis] - displacement.values[axis]).abs() <= 1e-7 * largest, "{} axis {axis}", displacement.node_id);
        }
        compared += 1;
    }
    assert!(compared > 300, "{compared}");
    let strained = cold.displacements.iter().filter(|d| (d.values[0] - largest).abs() <= 1e-7 * largest).count();
    assert!(strained >= 25, "the loaded end of the beam moves by stress times length over E: {strained}");
}

fn doc_of(value: Fem3dSnapshotValue) -> Doc {
    Doc::new(Fem3dSnapshot::from_reference(value).expect("sealed document"))
}

fn adaptive_of(target: f64, iterations: u32) -> FemAdaptiveSettings {
    FemAdaptiveSettings { enabled: true, target_error: target, max_iterations: iterations, ..Default::default() }
}

fn pull(id: &str, load: [f64; 3]) -> FemLoadCase {
    FemLoadCase { id: id.into(), name: id.into(), loads: vec![FemLoad::Face { id: format!("{id}-face"), solid_id: "l".into(), face: 3, fx: load[0], fy: load[1], fz: load[2] }], self_weight: false }
}

fn heated_slab(iterations: u32) -> Doc {
    let mut value = slab(0.5, 2, adaptive_of(0.01, iterations), 100_000);
    value.materials[0].alpha = 1.0e-5;
    value.load_cases[0].loads.push(FemLoad::Thermal { id: "heat".into(), solid_id: "l".into(), delta_t: 200.0 });
    doc_of(value)
}

fn two_cases(iterations: u32) -> Doc {
    let mut value = slab(0.5, 2, adaptive_of(0.01, iterations), 100_000);
    value.load_cases.push(pull("side", [3.0, 0.0, 0.0]));
    doc_of(value)
}

/// 🌡️ LAW: the mounted estimate measures the mechanical stress `D(ε − ε₀)`: a loaded slab heated by 200 K estimates the same error as the cold loop (which recovers the mechanical stress), pass by pass; the total-strain stress would carry the thermal strain as spurious error.
#[test]
fn the_mounted_estimate_of_a_heated_slab_equals_the_cold_estimate() {
    let doc = heated_slab(1);
    let cold = fem3d_solve_all_observed(&doc, &mut |_| true).expect("cold loop").adaptive.expect("the loop ran");
    let (mounted, closed) = drive(&doc, None);
    assert_same_passes(&mounted.status.history, &cold.history);
    assert_eq!(closed, Some((true, true)));
}

fn free_expansion_doc() -> Doc {
    let pin = |id: &str, node_id: &str, fixed: Vec<FemDof>| FemSupport { id: id.into(), node_id: node_id.into(), fixed, spring: Default::default(), face: Default::default() };
    let node = |id: &str, x: f64, y: f64| semio_s_fem_node::volumetric::FemNodeValue { id: id.into(), x, y, z: 0.0 };
    let value = Fem3dSnapshotValue {
        nodes: vec![node("a", 0.0, 0.0), node("b", 1.0, 0.0), node("c", 0.0, 1.0)],
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, g: E / 2.6, nu: 0.3, rho: 1.0, alpha: 1.0e-5 }],
        solids: vec![FemSolid { id: "l".into(), name: "l".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 1.0, layers: 2, mesh_size: Some(0.5), material_id: "m".into(), axis: FemAxis::Z }],
        supports: vec![pin("p1", "a", vec![FemDof::Tx, FemDof::Ty, FemDof::Tz]), pin("p2", "b", vec![FemDof::Ty, FemDof::Tz]), pin("p3", "c", vec![FemDof::Tz])],
        load_cases: vec![FemLoadCase { id: "heat".into(), name: "heat".into(), loads: vec![FemLoad::Thermal { id: "heat".into(), solid_id: "l".into(), delta_t: 100.0 }], self_weight: false }],
        analysis: FemAnalysisSettings { tolerance: Some(1e-14), ..Default::default() },
        mesh: Some(FemMeshSettings { adaptive: adaptive_of(1.0, 0), singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
        ..Default::default()
    };
    doc_of(value)
}

/// 🌡️ LAW: a body that expands freely under a uniform temperature change is stress free, so the mounted estimate finds no energy (the total-strain stress of the same field would carry about `E ε² V` = 1e-3).
#[test]
fn the_mounted_estimate_of_a_freely_expanding_solid_vanishes() {
    let doc = free_expansion_doc();
    let (mounted, closed) = drive(&doc, None);
    assert_eq!(mounted.status.history.len(), 1);
    assert!(mounted.status.history[0].energy.abs() < 1e-9, "{:?}", mounted.status.history);
    assert_eq!(closed, Some((true, true)));
}

type Turned = (semio_framework_job::OriginalJobFixtureCaller, Box<Fem3dNumericalChild>, Fem3dSolverView, Fem3dBackingCredit, RetainedCloneGrant);

fn close_all(mut caller: semio_framework_job::OriginalJobFixtureCaller, child: &mut Fem3dNumericalChild, fields: &mut Fem3dSolverView, backing: &mut Fem3dBackingCredit, bank: RetainedCloneGrant) {
    for _ in 0..200_000 {
        if close_with(&mut caller, child, TEST_GRANT).0 {
            break;
        }
    }
    assert!(child.terminal_is_empty() && child.estimate_progress().is_none());
    let mut closed = false;
    for _ in 0..10_000 {
        let (done, items, bytes) = fields.close_step(1 << 20);
        assert!(items == 0 || backing.release(items, bytes));
        if done {
            closed = true;
            break;
        }
    }
    assert!(closed);
    caller.retire(bank);
}

fn start(doc: &Doc) -> Turned {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    (caller, Box::new(Fem3dNumericalChild::new()), Fem3dSolverView::new(freshness(19), doc.nodes.len()), Fem3dBackingCredit::new(), bank)
}

fn advance(caller: &mut semio_framework_job::OriginalJobFixtureCaller, doc: &Doc, child: &mut Fem3dNumericalChild, fields: &mut Fem3dSolverView, backing: &mut Fem3dBackingCredit, until_estimate: bool) -> bool {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut finished = false;
    caller.turn(TEST_GRANT, |cx| {
        for _ in 0..if until_estimate { 256 } else { 1 } {
            if finished || (until_estimate && child.stage == Fem3dNumericalStage::AdaptiveEstimate) {
                break;
            }
            finished = child.advance_one(doc, fields, backing, freshness(19), operation, cx).expect("a numerical unit");
        }
        Ok(())
    }).expect("original numerical turn");
    finished
}

/// 🔭️ LAW: the estimate is stepped chunk by chunk (more than one turn on a mesh of a few hundred tetrahedra), its progress never decreases and ends at the total, and the pass ends with the same decision as the cold estimate.
#[test]
fn the_mounted_estimate_reports_monotone_progress_chunk_by_chunk() {
    let doc = looped(0.01, 0, 100_000);
    let (mut caller, mut child, mut fields, mut backing, bank) = start(&doc);
    let mut seen = Vec::new();
    while child.stage != Fem3dNumericalStage::AdaptiveEstimate {
        assert!(!advance(&mut caller, &doc, &mut child, &mut fields, &mut backing, true));
    }
    for _ in 0..2_000_000 {
        if advance(&mut caller, &doc, &mut child, &mut fields, &mut backing, false) {
            break;
        }
        if let Some(progress) = child.estimate_progress() {
            seen.push(progress);
        }
    }
    assert!(seen.len() >= 2, "{}", seen.len());
    assert!(seen.windows(2).all(|pair| pair[1].done >= pair[0].done && pair[1].total == pair[0].total), "{seen:?}");
    assert!(seen.iter().all(|progress| progress.done < progress.total));
    assert!(child.estimate_progress().is_none());
    let cold = fem3d_solve_all_observed(&doc, &mut |_| true).expect("cold loop").adaptive.expect("the loop ran");
    let record = child.adaptive_record.take().expect("the pass recorded its error");
    assert!((record.relative_percent - cold.history[0].relative_percent).abs() <= 1e-2 * cold.history[0].relative_percent);
    assert_eq!(record.element_count, cold.history[0].element_count);
    close_all(caller, &mut child, &mut fields, &mut backing, bank);
}

/// 🛑️ LAW: cancelling in the middle of the estimate (a cancelled context at the next turn) fails the turn and the child and the solver view close to their exact terminal with the estimate job dropped.
#[test]
fn a_cancelled_estimate_closes_to_the_exact_terminal() {
    let doc = looped(0.01, 0, 100_000);
    let (mut caller, mut child, mut fields, mut backing, bank) = start(&doc);
    let grant = TEST_GRANT;
    while child.stage != Fem3dNumericalStage::AdaptiveEstimate {
        assert!(!advance(&mut caller, &doc, &mut child, &mut fields, &mut backing, true));
    }
    for _ in 0..2_000_000 {
        assert!(!advance(&mut caller, &doc, &mut child, &mut fields, &mut backing, false), "the estimate has to be in flight");
        if child.estimate_progress().is_some_and(|progress| progress.done > 0) {
            break;
        }
    }
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let cancelled = semio_framework_job::root_cancel_token();
    cancelled.cancel_now();
    let (mut sequence, mut receipt) = (0, semio_framework_job::RetainedCloneProgress::default());
    let mut context = StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, u64::MAX, grant), cancelled, || Some(0), &mut sequence, &mut receipt);
    assert!(child.step(&doc, &mut fields, &mut backing, freshness(19), operation, &mut context).is_err());
    close_all(caller, &mut child, &mut fields, &mut backing, bank);
}

/// 🔁️ LAW: the loop watches every load case: a two-case document runs one round per case on every mesh (the displayed case last), the mounted history equals the cold loop's (which estimates every source and refines on the envelope), the first pass reports the worst of the two single-case errors, and the displayed fields are the displayed case's.
#[test]
fn the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope() {
    let doc = two_cases(1);
    let cold = fem3d_solve_all_observed(&doc, &mut |_| true).expect("cold loop").adaptive.expect("the loop ran");
    let (mounted, closed) = drive(&doc, None);
    assert_same_passes(&mounted.status.history, &cold.history);
    assert_eq!(mounted.nodes.len(), 4, "two rounds per pass: {:?}", mounted.nodes);
    assert_eq!(closed, Some((true, true)));
    let single = |index: usize| {
        let mut value = slab(0.5, 2, adaptive_of(0.01, 1), 100_000);
        value.load_cases = vec![[pull("pull", [0.0, 0.0, -1.0]), pull("side", [3.0, 0.0, 0.0])][index].clone()];
        fem3d_solve_all_observed(&doc_of(value), &mut |_| true).unwrap().adaptive.unwrap().history
    };
    let (first, second) = (single(0), single(1));
    let worst = first[0].relative_percent.max(second[0].relative_percent);
    assert!((mounted.status.history[0].relative_percent - worst).abs() <= 1e-2 * worst, "{} against {worst}", mounted.status.history[0].relative_percent);
    assert!(first[0].relative_percent != second[0].relative_percent);
    let shown = drive(&two_cases(0), None).0;
    let plain = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_solve(&two_cases(0), "pull").expect("cold solve");
    for displacement in &plain.displacements {
        let index = shown.ids.iter().position(|id| *id == displacement.node_id).expect("the mounted node");
        for axis in 0..3 {
            assert!((shown.scalars[index].displacement[axis] - displacement.values[axis]).abs() <= 1e-6 * displacement.values.iter().fold(1e-12f64, |m, v| m.max(v.abs())), "{} axis {axis}", displacement.node_id);
        }
    }
}

/// 📡️ LAW: the stage the readout names changes across a pass of the mounted loop (meshing, assembly, stiffness, solve, validation, refining) and the next pass starts again, so the Results caption never keeps naming the mesh while the solve runs.
#[test]
fn the_readout_stage_follows_the_stage_cursor_across_a_pass() {
    let (driven, _) = drive(&looped(0.01, 1, 100_000), None);
    let refining = driven.stages.iter().position(|stage| *stage == "fem3d.refining").unwrap_or_else(|| panic!("no refining in {:?}", driven.stages));
    let before = &driven.stages[..refining];
    let at = |name: &str| before.iter().position(|stage| *stage == name).unwrap_or_else(|| panic!("{name} missing in {before:?}"));
    let order = ["fem3d.meshing", "fem3d.assembly", "fem3d.stiffness", "fem3d.statics", "fem3d.validation"];
    assert!(order.windows(2).all(|pair| at(pair[0]) < at(pair[1])), "{before:?}");
    assert!(driven.stages.iter().skip(refining).any(|stage| *stage == "fem3d.meshing"), "the next pass meshes again: {:?}", driven.stages);
}

/// 📬️ LAW: every finished pass is announced the moment it joins the history (the session asks the host for a refresh then), not once at the end: the announcements count 1, 2, 3 passes before the loop is over.
#[test]
fn every_finished_pass_is_announced_as_it_joins_the_history() {
    let (driven, _) = drive(&looped(0.01, 2, 100_000), None);
    assert_eq!(driven.fresh_passes, (1..=driven.status.history.len()).collect::<Vec<_>>(), "{:?}", driven.status);
    assert!(driven.status.history.len() >= 2);
}
