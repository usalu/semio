use super::*;

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect()
}

#[test]
fn weights_and_pixels_match_the_shared_fixture_under_any_grant() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["weights"].as_array().unwrap() {
        let expected: Vec<u32> = case["values"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        assert_eq!(weights(case["sigma"].as_f64().unwrap()), expected);
    }
    for case in fixture["cases"].as_array().unwrap() {
        let number = |name: &str| case[name].as_u64().unwrap() as u32;
        let image = RasterImage { width: number("width"), height: number("height"), pixels: bytes(&case["pixels"]) };
        let sharpening = case["unsharp"].as_object().map_or(Sharpening::None, |u| Sharpening::Unsharp { amount: u["amount"].as_u64().unwrap() as u32, threshold: u["threshold"].as_u64().unwrap() as u8 });
        let selection = case["selection"].is_array().then(|| bytes(&case["selection"]));
        for budget in [1, 5, usize::MAX] {
            let mut job = GaussianJob::new(image.clone(), case["sigma"].as_f64().unwrap(), sharpening, selection.clone()).unwrap();
            while !job.advance(budget).unwrap().done {}
            assert_eq!(job.finish().unwrap().pixels, bytes(&case["expected"]), "{}", case["name"]);
        }
    }
}
