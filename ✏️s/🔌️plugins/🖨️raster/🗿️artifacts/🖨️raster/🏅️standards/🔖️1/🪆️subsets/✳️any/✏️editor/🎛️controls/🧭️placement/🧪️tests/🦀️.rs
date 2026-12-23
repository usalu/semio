//! 🧪️ The shared placement rows.
use super::{pinned, pivot_point, proportional, skewed_vertically, Affine};
use serde_json::Value;

#[test]
fn shared_placement_rows_solve_as_recorded() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let affine = |value: &Value| -> Affine { std::array::from_fn(|at| value[at].as_f64().expect("a number")) };
    let previous = affine(&fixture["previous"]);
    let side = |key: &str| fixture["layer"][key].as_f64().expect("a side");
    for row in fixture["cases"].as_array().expect("cases") {
        let next = match row["degrees"].as_f64() {
            Some(degrees) => skewed_vertically(previous, degrees).expect("a skew"),
            None => affine(&row["next"]),
        };
        let linear = if row["keep"].as_bool() == Some(true) { proportional(previous, next, row["field"].as_str().expect("field")) } else { next };
        let pivot = pivot_point(row["pivot"].as_str().expect("pivot"), side("width"), side("height")).expect("a preset");
        for (actual, expected) in pinned(previous, linear, pivot).into_iter().zip(affine(&row["expected"])) {
            assert!((actual - expected).abs() < 1e-6, "{}: {actual} {expected}", row["name"]);
        }
    }
}
