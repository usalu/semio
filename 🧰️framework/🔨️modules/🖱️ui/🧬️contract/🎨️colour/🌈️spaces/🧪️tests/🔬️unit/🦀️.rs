//! 🧪️ Conversions, typed text, kept fields and printing against the shared cases.
use super::*;

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|entry| entry.as_f64().unwrap()).collect()
}

fn near(actual: &[f64], expected: &[f64], tolerance: f64, context: &str) {
    assert_eq!(actual.len(), expected.len(), "{context}");
    for (a, b) in actual.iter().zip(expected) {
        assert!((a - b).abs() <= tolerance, "{context}: {actual:?} != {expected:?}");
    }
}

fn unit(bytes: &[f64]) -> [f64; 3] {
    [bytes[0] / 255.0, bytes[1] / 255.0, bytes[2] / 255.0]
}

fn model(value: &serde_json::Value) -> ColourModel {
    ColourModel::ALL.into_iter().find(|model| Some(model.id()) == value.as_str()).unwrap()
}

#[test]
fn colour_spaces_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["colours"].as_array().unwrap() {
        let rgb = unit(&numbers(&row["rgb"]));
        for space in ColourModel::ALL {
            let expected = numbers(&row[space.id()]);
            let context = format!("{} {}", row["hex"], space.id());
            near(&from_rgb(space, rgb, None), &expected, if space == ColourModel::Oklch { 0.002 } else { 0.001 }, &context);
            let back = to_rgb(space, &expected);
            near(&back.rgb, &rgb, 1e-4, &context);
            assert!(back.in_gamut, "{context}");
        }
    }
    for row in fixture["parse"].as_array().unwrap() {
        let parsed = parse_colour(row["text"].as_str().unwrap());
        if let Some(refusal) = row["refusal"].as_str() {
            assert_eq!(format!("{:?}", parsed.unwrap_err()).to_lowercase(), refusal.to_lowercase(), "{row}");
            continue;
        }
        let parsed = parsed.unwrap();
        assert_eq!(parsed.model, model(&row["model"]), "{row}");
        assert_eq!(parsed.in_gamut, row["inGamut"].as_bool().unwrap(), "{row}");
        near(&parsed.values, &numbers(&row["values"]), 1e-5, &row.to_string());
        near(&parsed.rgb.map(|value| value * 255.0), &numbers(&row["rgb"]), 0.02, &row.to_string());
        near(&[parsed.alpha], &[row["alpha"].as_f64().unwrap()], 1e-6, &row.to_string());
    }
    for row in fixture["keep"].as_array().unwrap() {
        let [r, g, b, _] = semio_ui_contract_components::parse_ui_color_hex(row["hex"].as_str().unwrap()).unwrap();
        near(&from_rgb(model(&row["model"]), [r, g, b], Some(&numbers(&row["previous"]))), &numbers(&row["values"]), 0.001, &row.to_string());
    }
    for row in fixture["format"].as_array().unwrap() {
        let space = model(&row["model"]);
        let text = row["text"].as_str().unwrap();
        assert_eq!(format_colour(space, &numbers(&row["values"]), row["alpha"].as_f64().unwrap()), text);
        let parsed = parse_colour(text).unwrap();
        assert_eq!(format_colour(space, &parsed.values, parsed.alpha), text);
    }
}
