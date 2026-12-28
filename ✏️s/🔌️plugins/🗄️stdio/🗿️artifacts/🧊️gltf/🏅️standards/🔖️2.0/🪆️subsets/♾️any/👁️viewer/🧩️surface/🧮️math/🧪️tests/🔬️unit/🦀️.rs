//! 🧪️ Transform math against the matrices, quaternions and angles three.js computed for the same inputs.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the reference fixture parses")
}

fn numbers<const N: usize>(value: &serde_json::Value) -> [f64; N] {
    std::array::from_fn(|at| value[at].as_f64().expect("a number"))
}

fn close(left: &[f64], right: &[f64]) {
    assert!(left.iter().zip(right).all(|(a, b)| (a - b).abs() < 1e-9), "{left:?} != {right:?}");
}

#[test]
fn composition_inversion_multiplication_and_angles_agree_with_three() {
    let fixture = fixture();
    let parent: Matrix = numbers(&fixture["parent"]);
    for case in fixture["cases"].as_array().expect("cases") {
        let (translation, scale): ([f64; 3], [f64; 3]) = (numbers(&case["translation"]), numbers(&case["scale"]));
        let rotation = quaternion_of_euler(numbers(&case["euler"]));
        close(&rotation, &numbers::<4>(&case["quaternion"]));
        let matrix = compose(translation, rotation, scale);
        close(&matrix, &numbers::<16>(&case["matrix"]));
        close(&invert_affine(&matrix).expect("invertible"), &numbers::<16>(&case["inverse"]));
        close(&multiply(&parent, &matrix), &numbers::<16>(&case["underParent"]));
        close(&euler_of(rotation), &numbers::<3>(&case["eulerBack"]));
        let (t, r, s) = decompose(&matrix);
        close(&compose(t, r, s), &matrix);
    }
}

#[test]
fn a_singular_matrix_has_no_inverse() {
    assert!(invert_affine(&compose([0.0; 3], [0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 1.0])).is_none());
}
