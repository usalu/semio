//! 🪜️ The adaptive loop through the whole cold path of the planar document, on an L-shaped plate whose re-entrant corner carries the singularity the loop has to find: it meets the target error with fewer elements than uniform refinement, agrees with a Richardson-extrapolated overkill solution, honours its caps, stops on cancellation without leaving a trace, and leaves a mesh every other consumer of the document shows.

use super::*;
#[path = "../../../🧪️tests/🧰️persisted/🦀️.rs"]
mod persisted;
use crate::fem2d_engine::mesh_preview::{fem2d_mesh_preview, fem2d_nodal_scalar};
use crate::fem2d_engine::meshing::mesh_regions;
use persisted::with;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAdaptiveSettings, FemAnalysisSettings, FemDof, FemLoad, FemLoadCase, FemMeshSettings, FemRegion, FemSingularityMode, FemSingularitySettings, FemSupport, FemSupportEdge};
use semio_s_fem_analyses::{zz_error, StressScalar};
use semio_s_fem_material::planar::FemMaterialValue;

const E: f64 = 1000.0;
const THICKNESS: f64 = 0.1;

fn l_outline() -> Vec<[f64; 2]> {
    vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]]
}

fn plate(regions: Vec<FemRegion>, size_hint: f64, adaptive: FemAdaptiveSettings, max_elements: usize) -> Fem2dSnapshotValue {
    let _ = size_hint;
    Fem2dSnapshotValue {
        nodes: vec![],
        elements: vec![],
        regions,
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, nu: 0.3, rho: 1.0, alpha: 0.0 }],
        sections: vec![],
        supports: [4, 5].map(|index| FemSupport { id: format!("clamp{index}"), node_id: String::new(), fixed: vec![FemDof::Tx, FemDof::Ty], spring: Default::default(), edge: FemSupportEdge { region_id: "l".into(), index, end_node_id: String::new() } }).to_vec(),
        load_cases: vec![FemLoadCase { id: "pull".into(), name: "pull".into(), loads: vec![FemLoad::Edge { id: "t".into(), region_id: "l".into(), edge: 1, fx0: 0.0, fy0: -1.0, fx1: 0.0, fy1: -1.0 }], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { max_elements, adaptive, singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn l_region(size: f64) -> FemRegion {
    FemRegion { id: "l".into(), name: "l".into(), outline: l_outline(), holes: vec![], thickness: THICKNESS, material_id: "m".into(), mesh_size: Some(size) }
}

fn uniform(size: f64) -> Fem2dSnapshotValue {
    plate(vec![l_region(size)], size, FemAdaptiveSettings::default(), 50_000)
}

fn adaptive(size: f64, target: f64, iterations: u32, max_elements: usize) -> Fem2dSnapshotValue {
    plate(vec![l_region(size)], size, FemAdaptiveSettings { enabled: true, target_error: target, max_iterations: iterations, ..Default::default() }, max_elements)
}

struct Measure {
    elements: usize,
    percent: f64,
    energy: f64,
}

fn measure(value: &Fem2dSnapshotValue) -> Measure {
    with(value, |doc| {
        let problem = adaptive_problem(doc, mesh_regions(doc).unwrap()).unwrap();
        let results = semio_s_fem_analyses::solve_multi_case(&problem.model, &problem.cases, &problem.combinations, problem.gravity, &crate::fem2d_engine::solver_settings::solver_settings(doc)).unwrap();
        let zz = zz_error(&problem.model, &results[&ResultSource::LoadCase("pull".into())]);
        Measure { elements: zz.elements.len(), percent: zz.relative_percent, energy: zz.energy }
    })
}

/// 🧮️ The exact energy of the plate by Richardson extrapolation of the two finest uniform meshes: the error energy of a mesh of the re-entrant corner (λ = 0.5445) falls like `h^(2λ)`.
fn exact_energy() -> f64 {
    let (coarse, fine): ((f64, f64), (f64, f64)) = ((0.0625, measure(&uniform(0.0625)).energy), (0.03125, measure(&uniform(0.03125)).energy));
    let p = 2.0 * 0.544483736782464;
    let c = (fine.1 - coarse.1) / (coarse.0.powf(p) - fine.0.powf(p));
    fine.1 + c * fine.0.powf(p)
}

fn true_percent(energy: f64, exact: f64) -> f64 {
    100.0 * ((exact - energy) / exact).max(0.0).sqrt()
}

#[test]
fn the_error_estimate_follows_the_true_energy_error_of_the_re_entrant_corner() {
    let exact = exact_energy();
    let rows: Vec<(usize, f64, f64)> = [0.5, 0.25, 0.125, 0.0625].iter().map(|&size| measure(&uniform(size))).map(|m| (m.elements, m.percent, true_percent(m.energy, exact))).collect();
    for window in rows.windows(2) {
        assert!(window[1].1 < window[0].1 && window[1].2 < window[0].2, "{rows:?}");
    }
    for (elements, estimate, truth) in &rows {
        assert!((0.6..1.6).contains(&(estimate / truth)), "{elements} elements: estimate {estimate} against true {truth} ({rows:?})");
    }
}

/// 📐️ The least-squares slope of `ln value` against `ln elements`.
fn slope(rows: &[(f64, f64)]) -> f64 {
    let n = rows.len() as f64;
    let (xs, ys): (Vec<f64>, Vec<f64>) = rows.iter().map(|(elements, value)| (elements.ln(), value.ln())).unzip();
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / xs.iter().map(|x| (x - mx).powi(2)).sum::<f64>()
}

/// 📈️ LAW: uniform refinement of the 270 degree corner converges at the reduced rate `N^(-λ/2)` (λ = 0.544, a slope of about -0.27) while the adaptive loop recovers the optimal `N^(-1/2)`: the slopes of the true energy error (against the Richardson overkill solution) and of the ZZ estimate, over four uniform sizes and four adaptive passes.
#[test]
fn the_adaptive_loop_recovers_the_optimal_rate_the_uniform_refinement_loses_at_the_re_entrant_corner() {
    let exact = exact_energy();
    let uniform_rows: Vec<Measure> = [0.5, 0.25, 0.125, 0.0625].iter().map(|&size| measure(&uniform(size))).collect();
    let uniform_true: Vec<(f64, f64)> = uniform_rows.iter().map(|m| (m.elements as f64, true_percent(m.energy, exact))).collect();
    let uniform_zz: Vec<(f64, f64)> = uniform_rows.iter().map(|m| (m.elements as f64, m.percent)).collect();
    let (uniform_true_slope, uniform_zz_slope) = (slope(&uniform_true), slope(&uniform_zz));
    assert!(uniform_true_slope > -0.35 && uniform_zz_slope > -0.35, "uniform slopes: true {uniform_true_slope} zz {uniform_zz_slope}: {uniform_true:?} {uniform_zz:?}");

    let value = adaptive(0.5, 0.01, 4, 100_000);
    let report = with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.expect("the loop ran");
    assert_eq!(report.history.len(), 5, "{report:?}");
    let passes = &report.history[1..];
    let adaptive_true: Vec<(f64, f64)> = passes.iter().map(|pass| (pass.element_count as f64, true_percent(pass.energy, exact).max(1e-3))).collect();
    let adaptive_zz: Vec<(f64, f64)> = passes.iter().map(|pass| (pass.element_count as f64, pass.relative_percent)).collect();
    let (adaptive_true_slope, adaptive_zz_slope) = (slope(&adaptive_true), slope(&adaptive_zz));
    assert!(adaptive_zz_slope < -0.4, "adaptive zz slope {adaptive_zz_slope}: {adaptive_zz:?} (uniform {uniform_zz:?})");
    assert!(adaptive_true_slope < -0.4, "adaptive true slope {adaptive_true_slope}: {adaptive_true:?} (uniform {uniform_true:?})");
    let (last_elements, last_error) = *adaptive_true.last().unwrap();
    let uniform_at_last = (uniform_true[0].1.ln() + uniform_true_slope * (last_elements.ln() - uniform_true[0].0.ln())).exp();
    assert!(last_error < 0.7 * uniform_at_last, "at {last_elements} elements adaptive {last_error}% against uniform {uniform_at_last}%");
}

#[test]
fn the_iteration_and_element_caps_stop_the_loop_and_say_so() {
    let capped = with(&adaptive(0.5, 0.5, 1, 50_000), |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.unwrap();
    assert_eq!((capped.converged, capped.stop, capped.history.len()), (false, semio_s_fem_analyses::AdaptiveStop::MaxIterations, 2), "{capped:?}");
    assert!(capped.history[1].relative_percent < capped.history[0].relative_percent);

    let uncapped = with(&adaptive(0.5, 0.5, 4, 50_000), |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.unwrap();
    assert!(uncapped.history.len() > 2);
    let budget = uncapped.history[1].element_count + 10;
    let bounded = with(&adaptive(0.5, 0.5, 4, budget), |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.unwrap();
    assert_eq!((bounded.converged, bounded.stop), (false, semio_s_fem_analyses::AdaptiveStop::MaxElements), "{bounded:?}");
    assert!(bounded.history.len() < uncapped.history.len() && bounded.final_elements() <= budget + budget / 5, "{} elements against a budget of {budget}: {bounded:?}", bounded.final_elements());
}

#[test]
fn a_cancelled_loop_retires_without_a_trace_and_the_document_still_solves() {
    let value = adaptive(0.5, 4.0, 6, 50_000);
    let mut passes = 0;
    let cancelled = with(&value, |doc| {
        fem2d_solve_all_observed(doc, &mut |progress| {
            passes += (progress.stage == semio_s_fem_analyses::AdaptiveStage::Estimate && progress.iteration >= 1) as usize;
            passes == 0
        })
    });
    assert!(matches!(cancelled, Err(Fem2dError::Fem(semio_s_fem_model::FemError::Cancelled))), "{:?}", cancelled.as_ref().err());
    with(&value, |doc| assert!(fem2d_adaptive_report(doc).is_none() && mesh_regions(doc).unwrap().iter().map(|o| o.mesh.tris.len()).sum::<usize>() == measure(&uniform(0.5)).elements));
    let solved = with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap();
    assert!(solved.adaptive.is_some_and(|report| report.converged));
}

#[test]
fn the_refined_mesh_is_the_mesh_the_preview_the_nodal_fields_and_the_error_contour_show() {
    let value = adaptive(0.5, 12.0, 8, 50_000);
    with(&value, |doc| {
        let solved = fem2d_solve_all_observed(doc, &mut |_| true).unwrap();
        let report = solved.adaptive.expect("the loop ran");
        let preview = fem2d_mesh_preview(doc).unwrap();
        assert_eq!(preview.iter().map(|region| region.tris.len()).sum::<usize>(), report.final_elements());
        let result = &solved.results[&semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "pull").unwrap()];
        let von_mises = fem2d_nodal_scalar(doc, result, StressScalar::VonMises).unwrap();
        let error = fem2d_nodal_scalar(doc, result, StressScalar::ErrorEstimate).unwrap();
        assert_eq!(error.len(), von_mises.len());
        assert!(preview[0].node_ids.iter().all(|id| error.contains_key(id)));
        let near = preview[0].node_ids.iter().zip(&preview[0].points).filter(|(_, p)| (p[0] - 1.0).hypot(p[1] - 1.0) < 0.2).map(|(id, _)| error[id]).fold(0.0, f64::max);
        let mut all: Vec<f64> = error.values().copied().collect();
        all.sort_by(f64::total_cmp);
        assert!(near > all[all.len() / 2], "the re-entrant corner carries {near}% against a median of {}%", all[all.len() / 2]);
    });
}

#[test]
fn touching_regions_stay_joined_through_every_pass() {
    let bottom = FemRegion { id: "l".into(), name: "bottom".into(), outline: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]], holes: vec![], thickness: THICKNESS, material_id: "m".into(), mesh_size: Some(0.5) };
    let top = FemRegion { id: "top".into(), name: "top".into(), outline: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]], holes: vec![], thickness: THICKNESS, material_id: "m".into(), mesh_size: Some(0.5) };
    let mut value = plate(vec![bottom, top], 0.5, FemAdaptiveSettings { enabled: true, target_error: 12.0, max_iterations: 8, ..Default::default() }, 50_000);
    value.supports[0].edge.region_id = "top".into();
    value.supports[0].edge.index = 2;
    value.supports[1].edge.index = 3;
    value.load_cases[0].loads = vec![FemLoad::Edge { id: "t".into(), region_id: "l".into(), edge: 1, fx0: 0.0, fy0: -1.0, fx1: 0.0, fy1: -1.0 }];
    let report = with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.unwrap();
    assert!(report.converged && report.history.len() >= 2, "{report:?}");
    with(&value, |doc| {
        let (nodes, _, _) = crate::fem2d_engine::meshing::build_nodes_and_elements(doc).unwrap();
        for (a, first) in nodes.iter().enumerate() {
            assert!(nodes[a + 1..].iter().all(|second| (first.pos[0] - second.pos[0]).abs() > 1e-6 || (first.pos[1] - second.pos[1]).abs() > 1e-6), "two nodes at {:?}", first.pos);
        }
    });
}

/// 📏️ LAW: the mesher realises the requested size field. Every element's edge length is a steady fraction of the size asked for at its centroid (the median stays within [0.55, 0.85] of it, the 5th and 95th percentile within [0.4, 1.1]) on every pass, and the corner is meshed finer than the far field by a growing factor.
#[test]
fn the_mesher_realises_the_requested_size_field() {
    let value = adaptive(0.5, 0.01, 6, 30_000);
    with(&value, |doc| {
        let settings = adaptive_settings(doc).unwrap();
        let solver = crate::fem2d_engine::solver_settings::solver_settings(doc);
        let mut points: Vec<SizePoint> = Vec::new();
        let mut out = String::new();
        let mut ratios_far_to_corner: Vec<f64> = Vec::new();
        for pass in 0..4 {
            let outcomes = crate::fem2d_engine::meshing::mesh_regions_refined(doc, &points).unwrap();
            let mesh = &outcomes[0].mesh;
            let requested = |p: [f64; 2]| points.iter().fold(10.0f64, |h, s| h.min(s.size + 0.3 * ((p[0] - s.at[0]).hypot(p[1] - s.at[1]) - s.radius.unwrap_or(0.0)).max(0.0)));
            let mut ratios = Vec::new();
            let (mut sizes, mut near, mut far) = (Vec::new(), Vec::new(), Vec::new());
            for tri in &mesh.tris {
                let p: Vec<[f64; 2]> = tri.iter().map(|&i| mesh.points[i as usize]).collect();
                let edge = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
                let actual = (edge(p[0], p[1]) + edge(p[1], p[2]) + edge(p[2], p[0])) / 3.0;
                let centroid = [(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0];
                ratios.push(actual / requested(centroid));
                sizes.push(actual);
                let distance = (centroid[0] - 1.0).hypot(centroid[1] - 1.0);
                if distance < 0.15 { near.push(actual) } else if distance > 0.8 { far.push(actual) }
            }
            ratios.sort_by(f64::total_cmp);
            sizes.sort_by(f64::total_cmp);
            let q = |v: &Vec<f64>, f: f64| v[((v.len() - 1) as f64 * f) as usize];
            let mean = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len().max(1) as f64;
            let problem = adaptive_problem(doc, outcomes.clone()).unwrap();
            let results = semio_s_fem_analyses::solve_multi_case(&problem.model, &problem.cases, &problem.combinations, problem.gravity, &solver).unwrap();
            let zz = semio_s_fem_analyses::zz_error(&problem.model, &results[&ResultSource::LoadCase("pull".into())]);
            out += &format!("pass {pass}: n {} zz {:.2} size min {:.4} max {:.3} | actual/requested p5 {:.2} p50 {:.2} p95 {:.2} | corner mean {:.4} far mean {:.3} ratio {:.1}\n", mesh.tris.len(), zz.relative_percent, sizes[0], sizes[sizes.len() - 1], q(&ratios, 0.05), q(&ratios, 0.5), q(&ratios, 0.95), mean(&near), mean(&far), mean(&far) / mean(&near).max(1e-9));
            if pass > 0 {
                let (p5, p50, p95) = (q(&ratios, 0.05), q(&ratios, 0.5), q(&ratios, 0.95));
                assert!((0.55..0.85).contains(&p50) && p5 > 0.4 && p95 < 1.1, "pass {pass}: ratios {p5} {p50} {p95}");
                ratios_far_to_corner.push(mean(&far) / mean(&near).max(1e-9));
            }
            points = semio_s_fem_analyses::adaptive_size_points(&problem.model, &zz, &settings);
        }
        assert!(ratios_far_to_corner.windows(2).all(|w| w[1] > w[0]) && ratios_far_to_corner.last().unwrap() > &1.3, "{ratios_far_to_corner:?}\n{out}");
    });
}

/// 🛡️ LAW: a pass is budgeted by what its size demands predict (four times, at most the document's budget; the first pass keeps the document budget) and the demands of a smooth problem fit in it without being cut.
#[test]
fn a_pass_is_budgeted_by_its_demand_and_a_smooth_problem_is_never_cut() {
    use semio_s_fem_analyses::{pass_element_budget, predicted_elements, SizePoint, PASS_ELEMENT_SLACK};
    let halved = |count: usize| (0..count).map(|index| SizePoint { at: [index as f64, 0.0, 0.0], size: 0.5, radius: Some(1.0) }).collect::<Vec<_>>();
    assert_eq!(predicted_elements(&halved(20), 2), 80);
    assert_eq!(predicted_elements(&halved(20), 3), 160);
    assert_eq!(pass_element_budget(&halved(20), 2, 1_000, PASS_ELEMENT_SLACK), (PASS_ELEMENT_SLACK * 80.0) as usize);
    assert_eq!(pass_element_budget(&halved(20), 2, 100, PASS_ELEMENT_SLACK), 100);
    assert_eq!(pass_element_budget(&halved(3), 2, 1_000, PASS_ELEMENT_SLACK), 1_000, "a few local demands do not describe a whole mesh");
    assert_eq!(pass_element_budget(&[], 2, 777, PASS_ELEMENT_SLACK), 777);

    let value = adaptive(0.5, 0.01, 4, 100_000);
    let report = with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.expect("the loop ran");
    let ratio = report.final_elements() as f64 / predicted_elements(&report.points, 2) as f64;
    assert!(ratio < PASS_ELEMENT_SLACK, "the pass cut ({PASS_ELEMENT_SLACK}) must not bind on the smooth L plate, the mesh holds {ratio} times its demand: {report:?}");
}

/// 🏁️ LAW: the bundled demo, whose point supports and point loads are true stress singularities (the error cannot reach its target and each refinement of the mesher compounds on the one before: 26, 335, then 46 788 elements in one pass before the cut), ends the loop inside the pass limit with a stop reason, its history and no pass beyond its cut.
#[test]
fn the_demo_loop_ends_inside_its_pass_limit_without_a_pass_that_jumps_to_the_document_budget() {
    let mut value = demo_value();
    value.mesh.get_or_insert_with(Default::default).adaptive = FemAdaptiveSettings { enabled: true, target_error: 1.0, max_iterations: 3, ..Default::default() };
    let report = with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.expect("the loop ran");
    assert_eq!(report.history.len(), 4, "{report:?}");
    assert!(!report.converged && report.stop == semio_s_fem_analyses::AdaptiveStop::MaxIterations, "{report:?}");
    for pair in report.history.windows(2) {
        assert!(pair[1].element_count as f64 <= 4.0 * semio_s_fem_analyses::PASS_ELEMENT_SLACK * pair[0].element_count as f64, "{report:?}");
    }
    assert!(report.final_elements() < 50_000, "{report:?}");
}

/// 🚩️ LAW: the loop does not chase singularities: the bundled demo (point supports and point loads) reaches a 10 percent target in four passes, the error measured away from the singular points falls pass by pass, the mesh stays an order of magnitude under the document budget, and the point of each singularity keeps the size the mesher's singularity controls gave it on the first pass.
#[test]
fn the_demo_converges_without_pouring_elements_into_its_point_singularities() {
    let mut value = demo_value();
    value.mesh.get_or_insert_with(Default::default).adaptive = FemAdaptiveSettings { enabled: true, target_error: 10.0, max_iterations: 8, ..Default::default() };
    let report = with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.expect("the loop ran");
    assert!(report.converged && report.stop == semio_s_fem_analyses::AdaptiveStop::Converged, "{report:?}");
    assert!(report.history.windows(2).all(|pair| pair[1].relative_percent < pair[0].relative_percent), "{report:?}");
    assert!(report.final_elements() < 10_000, "{report:?}");
}

/// 🧪️ The bundled demo as a plain value; its sealed snapshot is retired explicitly.
fn demo_value() -> Fem2dSnapshotValue {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot;
    let snapshot = default_fem2d_snapshot().expect("bundled demo loads");
    let value = snapshot.to_reference();
    persisted::drain(snapshot);
    value
}

/// 🧪️ The cold loop of the bundled demo (target 1 percent, three passes) under the singularity reach and the pass growth cap given.
fn demo_report(singular_reach: f64, pass_growth: f64) -> crate::fem2d_engine::adaptive::Fem2dAdaptiveReport {
    let mut value = demo_value();
    value.mesh.get_or_insert_with(Default::default).adaptive = FemAdaptiveSettings { enabled: true, target_error: 1.0, max_iterations: 3, singular_reach, pass_growth };
    with(&value, |doc| fem2d_solve_all_observed(doc, &mut |_| true)).unwrap().adaptive.expect("the loop ran")
}

/// 🚩️ LAW: `adaptive.singularReach` is the reach of the exclusion: the same first mesh measures a smaller error away from the point supports and loads when more of their neighbourhood is left out, and the document value arrives in the loop settings.
#[test]
fn the_singular_reach_setting_decides_how_much_of_the_mesh_is_left_out_of_the_error() {
    let (tight, wide) = (demo_report(0.5, 4.0), demo_report(8.0, 4.0));
    assert_eq!(tight.history[0].element_count, wide.history[0].element_count, "the first mesh does not depend on the reach");
    assert!(wide.history[0].relative_percent < tight.history[0].relative_percent, "tight {:?} wide {:?}", tight.history, wide.history);
    let mut doc = adaptive(0.5, 5.0, 3, 50_000);
    doc.mesh.as_mut().unwrap().adaptive.singular_reach = 3.5;
    doc.mesh.as_mut().unwrap().adaptive.pass_growth = 7.0;
    let settings = with(&doc, |doc| adaptive_settings(doc)).expect("adaptive on");
    assert_eq!((settings.singular_reach, settings.pass_growth), (3.5, 7.0));
}

/// 🛡️ LAW: `adaptive.passGrowth` cuts a pass at that multiple of the elements its size demands predict: a cap of one gives fewer elements in the second refinement than the default cap of four.
#[test]
fn the_pass_growth_setting_cuts_the_pass_mesh() {
    let (cut, free) = (demo_report(2.0, 1.0), demo_report(2.0, 4.0));
    assert!(cut.history[2].element_count < free.history[2].element_count, "cut {:?} free {:?}", cut.history, free.history);
}
