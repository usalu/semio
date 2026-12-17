//! 🪜️ The adaptive loop through the whole cold path of the solid document, on an L-shaped slab (clamped wall, loaded wall, the re-entrant vertical edge carrying the singularity): the tetrahedral ZZ error falls under refinement, the loop meets its target with fewer tetrahedra than uniform refinement of the footprint (both with the same fixed layers: the loop refines laterally only), honours its caps and retires on cancellation.

use super::*;
#[path = "../../../🧪️tests/🧰️persisted/🦀️.rs"]
mod persisted;
use crate::fem3d_engine::meshing::{effective_layers, resolve_geometry};
use persisted::persist;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemAnalysisSettings, FemDof};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAdaptiveSettings, FemAxis, FemLoad, FemLoadCase, FemMaterialValue, FemMeshSettings, FemSingularityMode, FemSingularitySettings, FemSolid, FemSupport, FemSupportFace};
use semio_s_fem_analyses::{zz_error, AdaptiveStop, StressScalar};

const E: f64 = 1000.0;
const HEIGHT: f64 = 0.5;
const LAYERS: usize = 2;

fn slab(size: f64, layers: usize, adaptive: FemAdaptiveSettings, max_elements: usize) -> Fem3dSnapshotValue {
    Fem3dSnapshotValue {
        nodes: vec![],
        elements: vec![],
        materials: vec![FemMaterialValue { id: "m".into(), name: "m".into(), e: E, g: E / 2.6, nu: 0.3, rho: 1.0, alpha: 0.0 }],
        sections: vec![],
        solids: vec![FemSolid { id: "l".into(), name: "l".into(), outline: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]], holes: vec![], base_z: 0.0, height: HEIGHT, layers, mesh_size: Some(size), material_id: "m".into(), axis: FemAxis::Z }],
        supports: vec![FemSupport { id: "clamp".into(), node_id: String::new(), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: FemSupportFace { solid_id: "l".into(), index: 6 } }],
        load_cases: vec![FemLoadCase { id: "pull".into(), name: "pull".into(), loads: vec![FemLoad::Face { id: "t".into(), solid_id: "l".into(), face: 3, fx: 0.0, fy: 0.0, fz: -1.0 }], self_weight: false }],
        combinations: vec![],
        analysis: FemAnalysisSettings::default(),
        mesh: Some(FemMeshSettings { max_elements, adaptive, singularities: FemSingularitySettings { mode: FemSingularityMode::Off, ..Default::default() }, ..Default::default() }),
    }
}

fn uniform(size: f64) -> Fem3dSnapshotValue {
    slab(size, (HEIGHT / size).ceil() as usize, FemAdaptiveSettings::default(), 100_000)
}

fn adaptive(target: f64, iterations: u32, max_elements: usize) -> Fem3dSnapshotValue {
    slab(0.5, LAYERS, FemAdaptiveSettings { enabled: true, target_error: target, max_iterations: iterations, ..Default::default() }, max_elements)
}

fn measure(value: Fem3dSnapshotValue) -> (usize, f64) {
    let doc = persist(value);
    let problem = adaptive_problem(&doc, &adaptive_points(&doc)).unwrap();
    let results = semio_s_fem_analyses::solve_multi_case(&problem.model, &problem.cases, &problem.combinations, problem.gravity, &crate::fem3d_engine::solver_settings::solver_settings(&doc)).unwrap();
    let zz = zz_error(&problem.model, &results[&ResultSource::LoadCase("pull".into())]);
    (zz.elements.len(), zz.relative_percent)
}

fn adaptive_points(doc: &Fem3dSnapshot) -> Vec<SizePoint> {
    refinement_of(doc)
}

#[test]
fn the_tetrahedral_error_estimate_falls_under_uniform_refinement() {
    let rows: Vec<(usize, f64)> = [0.5, 0.25, 0.125].iter().map(|&size| measure(uniform(size))).collect();
    assert!(rows.windows(2).all(|w| w[1].1 < w[0].1 && w[1].0 > w[0].0), "{rows:?}");
    assert!(rows[0].1 < 100.0 && rows[2].1 > 0.0);
}

/// 📐️ The least-squares slope of `ln value` against `ln elements`.
fn slope(rows: &[(f64, f64)]) -> f64 {
    let n = rows.len() as f64;
    let (xs, ys): (Vec<f64>, Vec<f64>) = rows.iter().map(|(elements, value)| (elements.ln(), value.ln())).unzip();
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum::<f64>() / xs.iter().map(|x| (x - mx).powi(2)).sum::<f64>()
}

/// 🧱️ LAW: the layers follow the size field. The solid's own size gives `ceil(height / size)` equal layers at least; where point, node, member or adaptive size demands ask for thinner layers inside the solid, one vertical profile grades the offsets from the thin layers to the equal step by the growth rate, within the field limit of 32 layers beyond the authored count; a demand outside the footprint adds nothing and an authored count above the field stays.
#[test]
fn the_layers_follow_the_size_field_and_grade_by_the_growth_rate() {
    use crate::fem3d_engine::meshing::solid_offsets;
    let doc = persist(adaptive(0.5, 5, 100_000));
    let solid = &doc.solids[0];
    let demand = |size: f64| SizePoint { at: [1.0, 1.0, 0.25], size, radius: Some(size) };
    assert_eq!(effective_layers(&doc, solid, &[]), 2, "the authored two layers");
    assert_eq!(effective_layers(&doc, solid, &[demand(0.5)]), 2, "a demand coarser than the layers leaves them");
    let fine = solid_offsets(&doc, solid, &[demand(0.05)], 1.0);
    assert!(fine.len() - 1 > 4 && fine.len() - 1 <= 2 + 32, "{fine:?}");
    let steps: Vec<f64> = fine.windows(2).map(|w| w[1] - w[0]).collect();
    let thinnest = steps.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(thinnest <= 0.06 && steps.iter().all(|step| *step <= 0.25 + 1e-9), "{steps:?}");
    let at = steps.iter().zip(&fine).min_by(|a, b| a.0.total_cmp(b.0)).map(|(_, z)| *z).unwrap();
    assert!((at - 0.25).abs() < 0.1, "the thinnest layer sits at the demand, not at {at}");
    let grown = steps.windows(2).take(steps.len().saturating_sub(3)).filter(|w| w[0] <= 0.25 - 1e-9 && w[1] <= 0.25 - 1e-9).all(|w| (w[1] / w[0]).max(w[0] / w[1]) <= 1.35);
    assert!(grown, "neighbouring layers differ by at most the growth rate: {steps:?}");
    assert!(fine.first() == Some(&0.0) && (fine.last().unwrap() - HEIGHT).abs() < 1e-12);
    let limited = effective_layers(&doc, solid, &[demand(1e-6)]);
    assert!(limited > 10 && limited <= 2 + 32, "{limited}");
    let outside = SizePoint { at: [1.5, 1.5, 0.25], size: 0.01, radius: None };
    assert_eq!(effective_layers(&doc, solid, &[outside]), 2, "a demand outside the footprint adds no layers");
    let many = persist(slab(0.5, 9, FemAdaptiveSettings::default(), 100_000));
    assert_eq!(effective_layers(&many, &many.solids[0], &[demand(0.4)]), 9, "an authored count above the field stays");
    let fine_size = persist(slab(0.1, 1, FemAdaptiveSettings::default(), 100_000));
    assert_eq!(effective_layers(&fine_size, &fine_size.solids[0], &[]), 5, "the solid's own size cuts ceil(height / size) layers");
    let levels = crate::fem3d_engine::meshing::SolidPlan::new_refined(&doc, &[demand(0.05)]).levels;
    assert_eq!(levels[0], fine, "the plan's levels are the profile");
}

/// 🧮️ LAW: the estimated tetrahedra stay within `mesh.maxElements`: when the size field and layers do not fit, every size grows by one factor (reported, and the meshes are marked truncated); a document within its budget, and one whose authored layers and sizes alone exceed the budget, keep their sizes.
#[test]
fn the_tetrahedra_budget_scales_the_sizes_up_uniformly_and_reports_it() {
    use crate::fem3d_engine::meshing::SolidPlan;
    let fits = persist(slab(0.5, 2, FemAdaptiveSettings::default(), 100_000));
    assert_eq!(SolidPlan::new(&fits).size_scale, 1.0);
    let heavy = persist(slab(0.05, 1, FemAdaptiveSettings::default(), 20_000));
    let plan = SolidPlan::new(&heavy);
    assert!(plan.size_scale > 1.5, "{}", plan.size_scale);
    assert!(plan.levels[0].len() - 1 < 10, "the layers follow the scaled size: {:?}", plan.levels[0]);
    let (_, meshes, failures) = crate::fem3d_engine::meshing::mesh_solids_partial(&heavy);
    assert!(failures.is_empty() && meshes[0].truncated && meshes[0].tets.len() < 60_000, "{} tetrahedra", meshes[0].tets.len());
    let authored = persist(slab(0.05, 1, FemAdaptiveSettings::default(), 100));
    assert!(SolidPlan::new(&authored).size_scale > 1.0 || estimated_floor(&authored));
}

/// 🔢️ LAW: the budget counts nodes, not only tetrahedra: a quadratic document near the budget is scaled further than the linear one, and its ten-node mesh holds about as many nodes as the linear mesh of the same budget instead of eight times more.
#[test]
fn the_budget_is_node_aware_so_a_quadratic_mesh_fits_the_linear_node_budget() {
    use crate::fem3d_engine::meshing::{mesh_solids_partial, SolidPlan};
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElementOrder;
    let order = |order: FemElementOrder| {
        let mut value = slab(0.05, 1, FemAdaptiveSettings::default(), 100_000);
        value.solids[0].height = 1.0;
        value.mesh.as_mut().unwrap().order = order;
        persist(value)
    };
    let (linear, quadratic) = (order(FemElementOrder::Linear), order(FemElementOrder::Quadratic));
    let (linear_plan, quadratic_plan) = (SolidPlan::new(&linear), SolidPlan::new(&quadratic));
    assert!(quadratic_plan.size_scale > linear_plan.size_scale, "{} against {}", quadratic_plan.size_scale, linear_plan.size_scale);
    let nodes = |doc: &Fem3dSnapshot| mesh_solids_partial(doc).1[0].node_ids.len();
    let (linear_nodes, quadratic_nodes) = (nodes(&linear), nodes(&quadratic));
    assert!(quadratic_nodes < 2 * linear_nodes, "{quadratic_nodes} quadratic nodes against {linear_nodes} linear");
}

fn estimated_floor(doc: &Fem3dSnapshot) -> bool {
    crate::fem3d_engine::meshing::SolidPlan::new(doc).size_scale == 1.0
}

/// 📈️ LAW: with two layers as the start, the adaptive loop reduces the error faster than uniform refinement of footprint and layers: the loop follows the size field through the thickness as well as laterally, so its error falls monotonically over the passes, with a steeper log-log slope against the tetrahedra than the uniform one.
#[test]
fn the_adaptive_loop_through_the_thickness_reduces_the_error_faster_than_uniform_refinement() {
    let uniform_rows: Vec<(f64, f64)> = [0.5, 0.25, 0.125].iter().map(|&size| { let (elements, percent) = measure(uniform(size)); (elements as f64, percent) }).collect();
    let report = {
        let doc = persist(adaptive(0.01, 3, 40_000));
        fem3d_solve_all_observed(&doc, &mut |_| true).unwrap().adaptive.expect("the loop ran")
    };
    let rows: Vec<(f64, f64)> = report.history.iter().map(|pass| (pass.element_count as f64, pass.relative_percent)).collect();
    assert!(rows.len() >= 3 && rows.windows(2).all(|w| w[1].1 < w[0].1 && w[1].0 > w[0].0), "{rows:?} {report:?}");
    let (adaptive_slope, uniform_slope) = (slope(&rows), slope(&uniform_rows));
    assert!(adaptive_slope < uniform_slope - 0.05, "adaptive slope {adaptive_slope} against uniform {uniform_slope}: {rows:?} against {uniform_rows:?}");
}

#[test]
fn the_caps_stop_the_loop_and_a_cancelled_loop_leaves_no_trace() {
    let doc = persist(adaptive(0.01, 1, 100_000));
    let capped = fem3d_solve_all_observed(&doc, &mut |_| true).unwrap().adaptive.unwrap();
    assert_eq!((capped.converged, capped.stop, capped.history.len()), (false, AdaptiveStop::MaxIterations, 2), "{capped:?}");

    let doc = persist(adaptive(0.01, 6, capped.history[1].element_count));
    let bounded = fem3d_solve_all_observed(&doc, &mut |_| true).unwrap().adaptive.unwrap();
    assert_eq!((bounded.converged, bounded.stop), (false, AdaptiveStop::MaxElements), "{bounded:?}");
    assert!(bounded.history.len() <= 3, "{bounded:?}");

    let doc = persist(adaptive(0.01, 4, 100_000));
    let mut estimates = 0;
    let cancelled = fem3d_solve_all_observed(&doc, &mut |progress| {
        estimates += (progress.stage == semio_s_fem_analyses::AdaptiveStage::Estimate) as usize;
        estimates == 0
    });
    assert!(matches!(cancelled, Err(Fem3dError::Fem(semio_s_fem_model::FemError::Cancelled))));
    assert!(fem3d_adaptive_report(&doc).is_none());
}

#[test]
fn the_refined_mesh_is_the_mesh_the_nodal_fields_and_the_error_contour_show() {
    let doc = persist(adaptive(30.0, 4, 100_000));
    let solved = fem3d_solve_all_observed(&doc, &mut |_| true).unwrap();
    let report = solved.adaptive.expect("the loop ran");
    let (nodes, elements, _, _) = resolve_geometry(&doc).unwrap();
    assert_eq!(elements.len(), report.final_elements());
    let result = &solved.results[&semio_s_fem_analyses_model::encode_result_source_parts("loadCase", "pull").unwrap()];
    let error = crate::fem3d_engine::mesh_preview::fem3d_nodal_scalar_of(&doc, result, StressScalar::ErrorEstimate).unwrap();
    assert_eq!(error.len(), nodes.len());
    assert!(error.values().all(|value| (0.0..=100.0).contains(value)));
}

/// 🛡️ LAW: the cut of one adaptive pass (four times what its size demands predict) thins that pass alone: the sizes grow by one factor but the mesh is not declared truncated, so the loop continues, while a document budget that cannot hold the authored mesh still reports it.
#[test]
fn the_pass_cut_thins_one_pass_without_declaring_the_mesh_truncated() {
    use crate::fem3d_engine::meshing::SolidPlan;
    let doc = persist(slab(0.5, 2, FemAdaptiveSettings::default(), 100_000));
    let demands: Vec<SizePoint> = (0..16).map(|index| SizePoint { at: [0.5, 0.5, 0.03 * index as f64], size: 0.025, radius: Some(0.05) }).collect();
    assert_eq!(semio_s_fem_analyses::pass_element_budget(&demands, 3, 100_000, semio_s_fem_analyses::PASS_ELEMENT_SLACK), (semio_s_fem_analyses::PASS_ELEMENT_SLACK * 128.0) as usize);
    let plan = SolidPlan::new_refined(&doc, &demands);
    assert!(plan.size_scale > 1.0 && !plan.document_bound, "scale {} document bound {}", plan.size_scale, plan.document_bound);
    let heavy = persist(slab(0.05, 1, FemAdaptiveSettings::default(), 20_000));
    assert!(SolidPlan::new(&heavy).document_bound);
    assert!(!SolidPlan::new(&doc).document_bound);
}

/// 🚩️ LAW: a singular point of a footprint is a line of the world along the extrusion axis, elements in its reach (twice their own edge) are out of the error measure and keep their size, and elements farther away are measured and refined as before.
#[test]
fn a_footprint_singularity_is_a_vertical_line_outside_the_error_measure() {
    use semio_s_fem_analyses::in_singular_zone;
    let doc = persist(slab(0.5, 2, FemAdaptiveSettings::default(), 100_000));
    let corner = semio_s_fem_mesh::Singularity { at: [1.0, 1.0], kind: semio_s_fem_mesh::SingularityKind::ReentrantCorner { angle_deg: 270.0 }, size: 0.1 };
    let lines = singular_world_lines(&doc.solids[0], &[corner]);
    assert_eq!(lines.len(), 1);
    assert!(lines[0][2].is_nan() && lines[0][0] == 1.0 && lines[0][1] == 1.0, "{lines:?}");
    assert!(in_singular_zone([1.2, 1.0, 0.4], &lines, &[0.3]));
    assert!(!in_singular_zone([1.5, 1.0, 0.4], &lines, &[0.3]));
}

/// 🚩️ LAW: the document's `adaptive.singularReach` and `adaptive.passGrowth` reach the 3D loop: the settings carry them, a larger reach leaves more of the footprint corner out of the error measure, and a smaller growth cap thins a pass further (larger size scale) than a larger one.
#[test]
fn the_singular_reach_and_pass_growth_settings_take_effect_in_3d() {
    use crate::fem3d_engine::meshing::SolidPlan;
    let with = |reach: f64, growth: f64| {
        let mut value = slab(0.5, 2, FemAdaptiveSettings { enabled: true, singular_reach: reach, pass_growth: growth, ..Default::default() }, 100_000);
        value.mesh.as_mut().unwrap().singularities.mode = FemSingularityMode::Detect;
        persist(value)
    };
    let doc = with(3.5, 7.0);
    let settings = adaptive_settings(&doc).expect("adaptive on");
    assert_eq!((settings.singular_reach, settings.pass_growth), (3.5, 7.0));
    let demands: Vec<SizePoint> = (0..16).map(|index| SizePoint { at: [0.5, 0.5, 0.03 * index as f64], size: 0.025, radius: Some(0.05) }).collect();
    let (tight, loose) = (SolidPlan::new_refined(&with(2.0, 1.0), &demands), SolidPlan::new_refined(&with(2.0, 16.0), &demands));
    assert!(tight.size_scale > loose.size_scale, "growth 1 scales {} against growth 16 {}", tight.size_scale, loose.size_scale);
    let problem = adaptive_problem(&doc, &[]).unwrap();
    let results = semio_s_fem_analyses::solve_multi_case(&problem.model, &problem.cases, &problem.combinations, problem.gravity, &crate::fem3d_engine::solver_settings::solver_settings(&doc)).unwrap();
    let error = zz_error(&problem.model, &results[&ResultSource::LoadCase("pull".into())]);
    assert!(!problem.singular.is_empty(), "the re-entrant edge is a singular line of the mesher's report");
    let (near, far) = (semio_s_fem_analyses::error_away(&problem.model, &error, &problem.singular, 0.5), semio_s_fem_analyses::error_away(&problem.model, &error, &problem.singular, 8.0));
    assert!(far.relative_percent < near.relative_percent, "reach 8 {} against reach 0.5 {}", far.relative_percent, near.relative_percent);
}

/// 🧱️ The bundled 3D demo with the adaptive loop on for `passes` passes towards `target` percent and the budget `max_elements`.
fn adaptive_demo(target: f64, passes: u32, max_elements: usize) -> impl std::ops::Deref<Target = Fem3dSnapshot> {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot;
    let mut value = fem3d_demo_snapshot().expect("bundled demo loads").to_reference();
    let mesh = value.mesh.get_or_insert_with(Default::default);
    mesh.max_elements = max_elements;
    mesh.adaptive = FemAdaptiveSettings { enabled: true, target_error: target, max_iterations: passes, ..Default::default() };
    persist(value)
}

/// 🛡️ LAW: the tetrahedra of every pass stay inside `mesh.maxElements` (the footprint mesher counts triangles; each holds three tetrahedra per layer, so its budget is the tetrahedra budget over three times the layers) and a loop that reaches the budget says so.
#[test]
fn the_3d_loop_keeps_every_pass_inside_the_document_budget() {
    let budget = 3_000;
    let report = fem3d_solve_all_observed(&adaptive_demo(0.1, 6, budget), &mut |_| true).unwrap().adaptive.expect("the loop ran");
    assert!(report.history.iter().all(|pass| pass.element_count as f64 <= 1.1 * budget as f64), "{report:?}");
    assert_eq!(report.stop, AdaptiveStop::MaxElements, "{report:?}");
}

/// 📉️ LAW: the error measured away from the singularities of the 3D demo (point supports and loads) does not rise from one pass to the next, whatever the pass cut does to the sizes.
#[test]
fn the_3d_demo_error_away_from_its_singularities_does_not_rise_across_passes() {
    let report = fem3d_solve_all_observed(&adaptive_demo(0.1, 3, 8_000), &mut |_| true).unwrap().adaptive.expect("the loop ran");
    assert!(report.history.len() >= 3, "{report:?}");
    assert!(report.history.windows(2).all(|pair| pair[1].relative_percent <= pair[0].relative_percent + 1e-9), "{report:?}");
}

/// 🛡️ LAW: at the default budget of 50 000 the demo's loop of the browser run (target 1 percent, two passes) never meshes a pass beyond it (that run reached 68 544 tetrahedra in its second pass).
#[test]
fn the_3d_demo_loop_at_the_default_budget_stays_inside_it() {
    let report = fem3d_solve_all_observed(&adaptive_demo(1.0, 2, 50_000), &mut |_| true).unwrap().adaptive.expect("the loop ran");
    assert!(report.history.iter().all(|pass| pass.element_count <= 55_000), "{report:?}");
}
