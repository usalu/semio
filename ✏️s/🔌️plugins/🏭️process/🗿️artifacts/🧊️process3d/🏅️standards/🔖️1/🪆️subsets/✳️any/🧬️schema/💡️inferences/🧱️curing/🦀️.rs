//! 🧱️ Concrete wet-curing state, independent of geometry.

/// 💧️ Recorded time for which this concrete was kept wet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConcreteCuringState {
    pub moist_seconds: f64,
}

/// 📐️ Tests a centered axis-aligned blanket against the input footprint.
pub fn covers_aligned_footprint(input_center: [f64; 2], input_extent: [f64; 2], blanket_center: [f64; 2], blanket_extent: [f64; 2]) -> bool {
    input_center.into_iter().chain(input_extent).chain(blanket_center).chain(blanket_extent).all(f64::is_finite)
        && input_extent.into_iter().chain(blanket_extent).all(|value| value > 0.0)
        && (0..2).all(|axis| (input_center[axis] - blanket_center[axis]).abs() + input_extent[axis] / 2.0 <= blanket_extent[axis] / 2.0)
}

/// ⏱️ Applies an enabled wet-curing duration without inferring strength or changing geometry.
pub fn advance_wet_cure(state: ConcreteCuringState, duration_seconds: f64, enabled: bool) -> Option<ConcreteCuringState> {
    if !state.moist_seconds.is_finite() || state.moist_seconds < 0.0 || !duration_seconds.is_finite() || duration_seconds <= 0.0 {
        return None;
    }
    let moist_seconds = state.moist_seconds + if enabled { duration_seconds } else { 0.0 };
    moist_seconds.is_finite().then_some(ConcreteCuringState { moist_seconds })
}

/// 🎞️ An authored wet-curing duration and its enabled state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WetCureStep {
    pub index: usize,
    pub duration_seconds: f64,
    pub enabled: bool,
}

/// ⏮️ Folds one piece lineage before the document replay cursor, preserving the initial state.
pub fn replay_lineage_wet_curing(initial: ConcreteCuringState, steps: &[WetCureStep], cursor: usize) -> Option<ConcreteCuringState> {
    steps.iter().filter(|step| step.index < cursor).try_fold(initial, |state, step| advance_wet_cure(state, step.duration_seconds, step.enabled))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wet_curing_cases_accumulate_time() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️cases/wet-cure.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            if !case["coverageAccepted"].as_bool().unwrap() { continue; }
            let state = advance_wet_cure(ConcreteCuringState::default(), case["durationSeconds"].as_f64().unwrap(), case["enabled"].as_bool().unwrap()).unwrap();
            assert_eq!(state.moist_seconds, case["expectedMoistCuringSeconds"].as_f64().unwrap(), "{case}");
        }
        assert_eq!(advance_wet_cure(ConcreteCuringState { moist_seconds: 259200.0 }, 345600.0, true).unwrap().moist_seconds, 604800.0);
        let steps: Vec<WetCureStep> = fixture["timeline"]["steps"].as_array().unwrap().iter().map(|step| WetCureStep { index: step["index"].as_u64().unwrap() as usize, duration_seconds: step["durationSeconds"].as_f64().unwrap(), enabled: step["enabled"].as_bool().unwrap() }).collect();
        for cursor in fixture["timeline"]["cursors"].as_array().unwrap() {
            assert_eq!(replay_lineage_wet_curing(ConcreteCuringState::default(), &steps, cursor["index"].as_u64().unwrap() as usize).unwrap().moist_seconds, cursor["expectedMoistCuringSeconds"].as_f64().unwrap());
        }
        assert!(covers_aligned_footprint([0.0, 0.0], [1.0, 1.0], [0.0, 0.0], [2.0, 2.0]));
        assert!(!covers_aligned_footprint([0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [2.0, 2.0]));
        assert!(advance_wet_cure(ConcreteCuringState::default(), f64::NAN, true).is_none());
        assert!(advance_wet_cure(ConcreteCuringState::default(), 0.0, true).is_none());
        assert!(advance_wet_cure(ConcreteCuringState { moist_seconds: -1.0 }, 1.0, true).is_none());
        assert!(advance_wet_cure(ConcreteCuringState { moist_seconds: f64::MAX }, f64::MAX, true).is_none());
    }
}
