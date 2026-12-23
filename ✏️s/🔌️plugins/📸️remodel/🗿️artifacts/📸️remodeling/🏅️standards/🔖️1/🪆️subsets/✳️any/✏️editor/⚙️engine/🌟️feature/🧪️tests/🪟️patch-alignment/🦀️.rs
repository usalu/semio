//! 🪟️ Language-neutral law of the patch alignment: views of one analytic texture with known positions.

use super::{AlignmentPatch, ImageGray};

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().expect("array").iter().map(|entry| entry.as_f64().expect("number")).collect()
}

fn view(law: &serde_json::Value, matrix: &[f64], translation: &[f64], gain: f64, bias: f64) -> ImageGray {
    let (width, height) = (law["width"].as_u64().expect("width") as u32, law["height"].as_u64().expect("height") as u32);
    let waves: Vec<Vec<f64>> = law["texture"].as_array().expect("texture").iter().map(numbers).collect();
    let data = (0..height)
        .flat_map(|y| (0..width).map(move |x| (f64::from(x), f64::from(y))))
        .map(|(x, y)| {
            let (px, py) = (x - translation[0], y - translation[1]);
            let (qx, qy) = (matrix[0] * px + matrix[1] * py, matrix[2] * px + matrix[3] * py);
            (gain * (0.5 + waves.iter().map(|wave| wave[0] * (wave[1] * qx + wave[2] * qy + wave[3]).sin()).sum::<f64>()) + bias) as f32
        })
        .collect();
    ImageGray { width, height, data }
}

#[test]
fn a_patch_is_found_again_at_the_known_subpixel_position_of_every_view() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪟️patch-alignment.json")).expect("fixture");
    let reference = numbers(&law["reference"]);
    let patch = AlignmentPatch::sample(&view(&law, &[1.0, 0.0, 0.0, 1.0], &[0.0, 0.0], 1.0, 0.0), [reference[0] as f32, reference[1] as f32]);
    for case in law["views"].as_array().expect("views") {
        let name = case["name"].as_str().expect("name");
        let image = view(&law, &numbers(&case["matrix"]), &numbers(&case["translation"]), case["gain"].as_f64().expect("gain"), case["bias"].as_f64().expect("bias"));
        let start = numbers(&case["start"]);
        let found = patch.align(&image, [start[0] as f32, start[1] as f32], law["reach"].as_f64().expect("reach") as f32);
        if case["expected"] == "rejected" {
            assert_eq!(found, None, "{name}");
            continue;
        }
        let expected = numbers(&case["expected"]);
        let found = found.unwrap_or_else(|| panic!("{name}: rejected"));
        let error = (f64::from(found[0]) - expected[0]).hypot(f64::from(found[1]) - expected[1]);
        assert!(error <= law["tolerancePx"].as_f64().expect("tolerance"), "{name}: {found:?} misses {expected:?} by {error} px");
    }
}
