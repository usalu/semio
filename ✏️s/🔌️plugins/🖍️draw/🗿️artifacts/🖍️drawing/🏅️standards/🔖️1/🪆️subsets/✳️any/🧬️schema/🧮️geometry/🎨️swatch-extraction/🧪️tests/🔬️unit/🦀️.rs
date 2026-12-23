//! 🧪️ Swatch extraction against the shared cases.
use super::*;

#[test]
fn swatches_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let color = |value: &serde_json::Value| -> [f64; 4] { std::array::from_fn(|at| value[at].as_f64().unwrap()) };
    let colors = |value: &serde_json::Value| value.as_array().unwrap().iter().map(color).collect::<Vec<_>>();
    let layers: Vec<Painted> = fixture["layers"].as_array().unwrap().iter().map(|layer| Painted { fills: colors(&layer["fills"]), stroke: layer["stroke"].as_array().map(|_| color(&layer["stroke"])) }).collect();
    for row in fixture["cases"].as_array().unwrap() {
        assert_eq!(extract_swatches(&layers, &colors(&row["kept"]), row["capacity"].as_u64().unwrap() as usize), colors(&row["swatches"]), "{row}");
    }
}
