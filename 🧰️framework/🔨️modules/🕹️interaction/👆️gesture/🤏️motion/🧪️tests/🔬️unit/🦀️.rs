//! 🧪️ Two-finger motions against the shared cases.
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn read<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn near(actual: &[f64], expected: &[f64], name: &Value) {
    assert!(actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{name}: {actual:?} {expected:?}");
}

#[test]
fn shared_motions() {
    for row in fixture()["motions"].as_array().unwrap() {
        let from: [[f64; 2]; 2] = read(&row["from"]);
        let last = PinchMotion { scale: read(&row["lastScale"]), turn: read(&row["lastTurn"]), ..PinchMotion::start(from) };
        let motion = pinch_motion(from, read(&row["to"]), &last, read(&row["deadZone"]));
        near(&motion.midpoint, &read::<[f64; 2]>(&row["midpoint"]), &row["name"]);
        near(&[motion.scale, motion.turn, motion.rotation], &[read(&row["scale"]), read(&row["turn"]), read(&row["rotation"])], &row["name"]);
        near(&motion.matrix, &read::<[f64; 6]>(&row["matrix"]), &row["name"]);
    }
}

#[test]
fn turns_add_up_over_several_samples() {
    let from = [[0.0, 0.0], [10.0, 0.0]];
    for row in fixture()["sequences"].as_array().unwrap() {
        let (angles, turns, rotations): (Vec<f64>, Vec<f64>, Vec<f64>) = (read(&row["angles"]), read(&row["turns"]), read(&row["rotations"]));
        let dead_zone: f64 = read(&row["deadZone"]);
        let mut motion = PinchMotion::start(from);
        for at in 0..angles.len() {
            let (sin, cos) = angles[at].to_radians().sin_cos();
            let (x, y) = (5.0 * cos, 5.0 * sin);
            motion = pinch_motion(from, [[5.0 - x, -y], [5.0 + x, y]], &motion, dead_zone.to_radians());
            near(&[motion.turn, motion.rotation], &[turns[at].to_radians(), rotations[at].to_radians()], &row["name"]);
        }
    }
}

#[test]
fn view_steps_multiply_to_the_motion() {
    for row in fixture()["moves"].as_array().unwrap() {
        let from: [[f64; 2]; 2] = read(&row["from"]);
        let samples: Vec<[[f64; 2]; 2]> = read(&row["samples"]);
        let (mut motion, mut total) = (PinchMotion::start(from), IDENTITY);
        for (at, sample) in samples.into_iter().enumerate() {
            let next = pinch_motion(from, sample, &motion, read(&row["deadZone"]));
            let step = pinch_view_move(&motion, &next);
            let expected = &row["steps"][at];
            near(&step.matrix, &read::<[f64; 6]>(&expected["matrix"]), &row["name"]);
            near(&step.from, &read::<[f64; 2]>(&expected["from"]), &row["name"]);
            near(&step.to, &read::<[f64; 2]>(&expected["to"]), &row["name"]);
            total = product(step.matrix, total);
            motion = next;
        }
        near(&total, &read::<[f64; 6]>(&row["total"]), &row["name"]);
    }
}

#[test]
fn both_targets_under_a_turned_and_zoomed_view() {
    for row in fixture()["targets"].as_array().unwrap() {
        let from: [[f64; 2]; 2] = read(&row["from"]);
        let view: [f64; 6] = read(&row["view"]);
        let start = PinchMotion::start(from);
        let motion = pinch_motion(from, read(&row["to"]), &start, 0.0);
        near(&pinch_document_matrix(view, motion.matrix).unwrap(), &read::<[f64; 6]>(&row["document"]), &row["name"]);
        near(&pinch_view_move(&start, &motion).matrix, &read::<[f64; 6]>(&row["step"]), &row["name"]);
        near(&product(motion.matrix, view), &read::<[f64; 6]>(&row["nextView"]), &row["name"]);
    }
}

#[test]
fn keeps_the_last_motion_and_never_turns_singular() {
    let from = [[0.0, 0.0], [10.0, 0.0]];
    let last = pinch_motion(from, [[0.0, 0.0], [20.0, 0.0]], &PinchMotion::start(from), ROTATION_DEAD_ZONE);
    assert_eq!(pinch_motion(from, [[0.0, 0.0], [f64::NAN, 2.0]], &last, 0.0), last);
    assert_eq!(pinch_motion(from, [[4.0, 4.0], [4.0, 4.0]], &last, ROTATION_DEAD_ZONE).scale, 2.0);
    assert_eq!(pinch_document_matrix([0.0; 6], last.matrix), None);
}
