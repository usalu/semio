use super::*;

fn bytes(value: &serde_json::Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect()
}

#[test]
fn decontaminated_pixels_match_the_shared_fixture_under_any_grant() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let number = |name: &str| case[name].as_u64().unwrap() as u32;
        let image = RasterImage { width: number("width"), height: number("height"), pixels: bytes(&case["pixels"]) };
        for budget in [1, 7, usize::MAX] {
            let mut job = DecontaminateJob::new(image.clone(), bytes(&case["coverage"]), number("radius")).unwrap();
            while !job.advance(budget).unwrap().done {}
            assert_eq!(job.finish().unwrap().pixels, bytes(&case["expected"]), "{}", case["name"]);
        }
    }
}
