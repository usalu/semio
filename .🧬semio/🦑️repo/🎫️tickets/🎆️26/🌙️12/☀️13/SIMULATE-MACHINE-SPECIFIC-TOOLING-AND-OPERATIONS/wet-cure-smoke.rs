#[path = "../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️curing/🦀️.rs"]
mod curing;
fn main() {
    use curing::{advance_wet_cure, ConcreteCuringState};
    let state = ConcreteCuringState::default();
    assert_eq!(advance_wet_cure(state, 259200.0, true).unwrap().moist_seconds, 259200.0);
    assert_eq!(advance_wet_cure(state, 604800.0, false).unwrap(), state);
    assert!(advance_wet_cure(state, f64::NAN, true).is_none());
    assert!(advance_wet_cure(state, -1.0, true).is_none());
}
