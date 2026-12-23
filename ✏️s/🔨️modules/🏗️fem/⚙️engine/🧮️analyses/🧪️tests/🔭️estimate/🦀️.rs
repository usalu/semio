//! 🔭️ The Zienkiewicz-Zhu estimate of thermally loaded models (mechanical stress `D(ε − ε₀)`), as a resumable cancellable job and over several load cases.

use super::tet10::block;
use super::*;
use semio_s_fem_elements2d::PlaneKind;
use semio_s_fem_model::ThermalStrain;

const STRAIN: f64 = 1.0e-3;

fn thermal_of(model: &AnalysisModel) -> Vec<ThermalStrain> {
    model.elements.iter().map(|element| ThermalStrain { element_id: element.id().to_string(), strain: STRAIN }).collect()
}

fn free_expansion(model: &AnalysisModel) -> Vec<NodeDisplacement> {
    model.nodes.iter().map(|node| NodeDisplacement { node_id: node.id.clone(), values: [STRAIN * node.pos[0], STRAIN * node.pos[1], STRAIN * node.pos[2], 0.0, 0.0, 0.0] }).collect()
}

fn bumpy(model: &AnalysisModel) -> Vec<NodeDisplacement> {
    model.nodes.iter().map(|node| {
        let [x, y, z] = node.pos;
        NodeDisplacement { node_id: node.id.clone(), values: [STRAIN * (x * y + 0.3 * z * x), STRAIN * (0.5 * x * x - y * z), STRAIN * (x * z + 0.2 * y * y), 0.0, 0.0, 0.0] }
    }).collect()
}

fn tri3() -> AnalysisModel {
    plate(4, 2, 2.0, 1.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, 0.0]), Fix::Clamped).model
}

fn tri6() -> AnalysisModel {
    plate(3, 2, 2.0, 1.0, true, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, 0.0]), Fix::Clamped).model
}

fn tet4() -> AnalysisModel {
    block([2, 1, 1], [2.0, 1.0, 1.0], false, 0.0, |lattice| if lattice == [2, 1, 1] { [0.07, -0.05, 0.04] } else { [0.0; 3] }).model
}

fn tet10() -> AnalysisModel {
    block([2, 1, 1], [2.0, 1.0, 1.0], true, 0.0, |lattice| if lattice == [2, 1, 1] { [0.07, -0.05, 0.04] } else { [0.0; 3] }).model
}

fn builders() -> [(&'static str, fn() -> AnalysisModel); 4] {
    [("Tri3", tri3), ("Tri6", tri6), ("Tet4", tet4), ("Tet10", tet10)]
}

fn assert_zz_matches(error: &ZzError, expected: &serde_json::Value) {
    assert!(relative(error.energy, number(&expected["energy"])) < 1e-7, "energy {}", error.energy);
    assert!(relative(error.error_squared, number(&expected["errorSquared"])) < 1e-7, "error {}", error.error_squared);
    assert!(relative(error.relative_percent, number(&expected["relativePercent"])) < 1e-7, "percent {}", error.relative_percent);
    let (eta, energy) = (expected["eta"].as_array().unwrap(), expected["elementEnergy"].as_array().unwrap());
    assert_eq!(error.elements.len(), eta.len());
    for ((element, eta), energy) in error.elements.iter().zip(eta).zip(energy) {
        assert!((element.eta - number(eta)).abs() < 1e-7 * (1e-3 + number(eta)), "{} eta {}", element.element_id, element.eta);
        assert!(relative(element.energy, number(energy)) < 1e-7, "{} energy {}", element.element_id, element.energy);
    }
}

// #region 🔖️FreeExpansion
/// 🌡️ LAW: a body that expands freely under a uniform temperature change is stress free, so its estimated error and energy vanish; with the total strain read as stress (no thermal strain given) the same field shows a large energy.
#[test]
fn free_thermal_expansion_has_no_estimated_error_for_tri3_tri6_tet4_and_tet10() {
    for (name, build) in builders() {
        let model = build();
        let field = free_expansion(&model);
        let mechanical = zz_error_of_displacements(&model, &field, &thermal_of(&model));
        assert!(!mechanical.elements.is_empty(), "{name}");
        assert!(mechanical.energy.abs() < 1e-14 && mechanical.error_squared < 1e-20, "{name}: energy {} error {}", mechanical.energy, mechanical.error_squared);
        assert!(mechanical.elements.iter().all(|element| element.eta < 1e-10), "{name}");
        let total = zz_error_of_displacements(&model, &field, &[]);
        assert!(total.energy > 1e-6, "{name}: the total-strain stress of a free expansion carries energy, got {}", total.energy);
    }
}
// #endregion 🔖️FreeExpansion

// #region 🔖️ConstrainedOracle
fn thermal_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🪜️adaptive/🌡️thermal.json")).expect("thermal fixture")
}

fn heated(entry: &serde_json::Value, prefix: &str) -> Vec<ThermalStrain> {
    entry["heated"].as_array().unwrap().iter().map(|k| ThermalStrain { element_id: format!("{prefix}{}", k.as_u64().unwrap()), strain: entry["strain"].as_f64().unwrap() }).collect()
}

fn solved_with(model: &AnalysisModel, thermal: Vec<ThermalStrain>) -> StaticResult {
    let case = LoadCase { id: "heat".into(), nodal_loads: vec![], member_loads: vec![], self_weight: false, thermal, prescribed: vec![] };
    solve_multi_case(model, &[case], &[], [0.0; 3], &SolverSettings::default()).unwrap().remove(&ResultSource::LoadCase("heat".into())).unwrap()
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().unwrap()
}

/// 🌡️ LAW: the estimate of a bar clamped at both ends and heated on its left half (a Tri3 plane-stress bar and a Tet4 bar) equals the independent numpy/scipy oracle (`ws27-thermal-oracle.py`, fixture `🌡️thermal.json`) to 1e-7 — through the factorised solve's result and through the displacement field alone — and differs from the total-strain stress.
#[test]
fn the_estimate_of_a_constrained_thermal_bar_matches_the_numpy_oracle() {
    let fixture = thermal_fixture();
    let bar = &fixture["triBar"];
    let nodes: Vec<Node> = bar["nodes"].as_array().unwrap().iter().enumerate().map(|(k, p)| Node { id: format!("n{k}"), pos: [number(&p[0]), number(&p[1]), 0.0] }).collect();
    let elements: Vec<Elements> = bar["tris"].as_array().unwrap().iter().enumerate().map(|(k, t)| Tri3Cst { id: format!("t{k}"), nodes: [0, 1, 2].map(|c| format!("n{}", t[c].as_u64().unwrap())), e: number(&bar["e"]), nu: number(&bar["nu"]), thickness: number(&bar["thickness"]), kind: PlaneKind::Stress, density: 0.0 }.into()).collect();
    let mut fixed: std::collections::BTreeMap<u64, Vec<Dof>> = Default::default();
    for entry in bar["fixed"].as_array().unwrap() {
        fixed.entry(entry[0].as_u64().unwrap()).or_default().push(if entry[1].as_u64() == Some(0) { Dof::Tx } else { Dof::Ty });
    }
    let supports = fixed.into_iter().map(|(node, fixed)| Support { node_id: format!("n{node}"), fixed }).collect();
    let model = AnalysisModel { nodes, elements, supports };
    let thermal = heated(bar, "t");
    let result = solved_with(&model, thermal.clone());
    assert!(relative(result.displacements.iter().flat_map(|d| d.values).fold(0.0f64, |a, b| a.max(b.abs())), number(&bar["maxDisplacement"])) < 1e-8);
    assert_zz_matches(&zz_error(&model, &result), &bar["expected"]);
    let alone = zz_error_of_displacements(&model, &result.displacements, &thermal);
    assert_zz_matches(&alone, &bar["expected"]);
    let total = zz_error_of_displacements(&model, &result.displacements, &[]);
    assert!(relative(total.relative_percent, number(&bar["totalStrainPercent"])) < 1e-7);
    assert!((total.relative_percent - alone.relative_percent).abs() > 1.0, "{} against {}", total.relative_percent, alone.relative_percent);

    let bar = &fixture["tetBar"];
    let nodes: Vec<Node> = bar["nodes"].as_array().unwrap().iter().enumerate().map(|(k, p)| Node { id: format!("n{k}"), pos: [number(&p[0]), number(&p[1]), number(&p[2])] }).collect();
    let elements: Vec<Elements> = bar["tets"].as_array().unwrap().iter().enumerate().map(|(k, t)| semio_s_fem_elements3d::Tet4 { id: format!("c{k}"), nodes: [0, 1, 2, 3].map(|c| format!("n{}", t[c].as_u64().unwrap())), e: number(&bar["e"]), nu: number(&bar["nu"]), density: 0.0 }.into()).collect();
    let supports = bar["fixed"].as_array().unwrap().iter().map(|n| Support { node_id: format!("n{}", n.as_u64().unwrap()), fixed: vec![Dof::Tx, Dof::Ty, Dof::Tz] }).collect();
    let model = AnalysisModel { nodes, elements, supports };
    let thermal = heated(bar, "c");
    let result = solved_with(&model, thermal.clone());
    assert!(relative(result.displacements.iter().flat_map(|d| d.values).fold(0.0f64, |a, b| a.max(b.abs())), number(&bar["maxDisplacement"])) < 1e-8);
    assert_zz_matches(&zz_error(&model, &result), &bar["expected"]);
    let alone = zz_error_of_displacements(&model, &result.displacements, &thermal);
    assert_zz_matches(&alone, &bar["expected"]);
    let total = zz_error_of_displacements(&model, &result.displacements, &[]);
    assert!((total.relative_percent - alone.relative_percent).abs() > 1.0, "{} against {}", total.relative_percent, alone.relative_percent);
}
// #endregion 🔖️ConstrainedOracle

// #region 🔖️Job
/// 🔭️ LAW: the chunked estimate equals the one-shot estimate bit for bit whatever the chunk size, for every continuum element kind and with thermal strains on half the elements, and its progress never decreases, never exceeds the total and reaches it exactly at the end.
#[test]
fn the_chunked_estimate_equals_the_one_shot_estimate_bit_for_bit_with_monotone_progress() {
    for (name, build) in builders() {
        let model = build();
        let thermal: Vec<ThermalStrain> = thermal_of(&model).into_iter().step_by(2).collect();
        let expected = zz_error_of_displacements(&model, &bumpy(&model), &thermal);
        assert!(expected.error_squared > 0.0, "{name}");
        for budget in [1, 2, 5, 1000, usize::MAX] {
            let model = build();
            let field = bumpy(&model);
            let mut job = EstimateJob::new(model, field, &thermal);
            let mut last = job.progress();
            assert_eq!((last.done, last.phase), (0, EstimatePhase::Recover));
            let mut steps = 0;
            while !job.is_done() {
                let progress = job.step(budget).unwrap();
                assert!(progress.done >= last.done && progress.done <= progress.total && progress.total == last.total, "{name} {budget}");
                last = progress;
                steps += 1;
            }
            assert_eq!(last.done, last.total, "{name}");
            assert_eq!(steps, if budget == usize::MAX || budget >= last.total { 1 } else { last.total.div_ceil(budget) }, "{name} {budget}");
            assert_eq!(job.step(1).unwrap().phase, EstimatePhase::Done);
            assert_eq!(job.finish().unwrap().1, expected, "{name} {budget}");
        }
    }
}

/// 🛑️ LAW: cancelling in the middle of the estimate (in every phase) leaves nothing: later steps report the cancellation and no estimate is produced.
#[test]
fn cancelling_the_estimate_between_chunks_leaves_nothing_in_every_phase() {
    for (name, build) in builders() {
        let units = build().elements.len();
        for stop in [0, units / 2, units, units + units / 2, 2 * units, 3 * units - 1] {
            let model = build();
            let field = bumpy(&model);
            let mut job = EstimateJob::new(model, field, &[]);
            if stop > 0 {
                let progress = job.step(stop).unwrap();
                assert!(progress.done >= stop.min(progress.total), "{name}");
            }
            assert!(!job.is_done(), "{name} {stop}");
            job.cancel();
            assert_eq!(job.step(1), Err(EstimateCancelled), "{name} {stop}");
            assert!(job.finish().is_none(), "{name} {stop}");
        }
    }
}
// #endregion 🔖️Job

// #region 🔖️Envelope
fn indicator(id: &str, eta: f64) -> ZzElementError {
    ZzElementError { element_id: id.into(), eta, energy: 10.0, measure: 1.0 }
}

/// 🔀️ LAW: the envelope of several load cases takes the largest indicator of every element and the totals of the worst case.
#[test]
fn the_envelope_takes_the_largest_indicator_of_every_element_and_the_totals_of_the_worst_case() {
    let worst = ZzError { elements: vec![indicator("a", 1.0), indicator("b", 3.0)], energy: 20.0, error_squared: 10.0, relative_percent: 40.0 };
    let other = ZzError { elements: vec![indicator("a", 2.0), indicator("b", 1.0), indicator("c", 4.0)], energy: 30.0, error_squared: 5.0, relative_percent: 20.0 };
    for errors in [[&worst, &other], [&other, &worst]] {
        let envelope = zz_envelope(&errors);
        let eta: std::collections::BTreeMap<&str, f64> = envelope.elements.iter().map(|element| (element.element_id.as_str(), element.eta)).collect();
        assert_eq!(eta, [("a", 2.0), ("b", 3.0), ("c", 4.0)].into_iter().collect());
        assert_eq!((envelope.energy, envelope.error_squared, envelope.relative_percent), (20.0, 10.0, 40.0));
    }
    assert!(zz_envelope(&[]).elements.is_empty());
    assert_eq!(zz_envelope(&[&worst]), worst);
}

/// 🔀️ LAW: a loop over two load cases refines on the envelope: one size point per element and a case that is itself under the target does not stop the loop while another is above it.
#[test]
fn the_adaptive_decision_refines_on_the_envelope_of_all_load_cases() {
    let down = plate(4, 2, 2.0, 1.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([0.0, -1.0]), Fix::Clamped);
    let along = plate(4, 2, 2.0, 1.0, false, PlaneKind::Stress, E, NU, Traction::Uniform([1.0, 0.0]), Fix::Clamped);
    let (a, b) = (zz_error(&down.model, &solve_plate(&down, &SolverSettings::default()).unwrap()), zz_error(&along.model, &solve_plate(&along, &SolverSettings::default()).unwrap()));
    assert!(a.relative_percent != b.relative_percent);
    let settings = AdaptiveSettings { target_percent: 1.0, ..Default::default() };
    let both = adaptive_decision(&settings, 0, &down.model, false, &[&a, &b]);
    assert_eq!(both.stop, None);
    assert_eq!(both.fresh.len(), down.model.elements.len());
    assert_eq!(both.fresh, adaptive_size_points(&down.model, &zz_envelope(&[&a, &b]), &settings));
    let lenient = AdaptiveSettings { target_percent: a.relative_percent.max(b.relative_percent) - 1e-9, ..Default::default() };
    let worst = adaptive_decision(&lenient, 0, &down.model, false, &[&a, &b]);
    assert_eq!(worst.relative_percent, a.relative_percent.max(b.relative_percent));
    assert_eq!(adaptive_decision(&AdaptiveSettings { target_percent: 100.0, ..Default::default() }, 0, &down.model, false, &[&a, &b]).stop, Some(AdaptiveStop::Converged));
}
// #endregion 🔖️Envelope
