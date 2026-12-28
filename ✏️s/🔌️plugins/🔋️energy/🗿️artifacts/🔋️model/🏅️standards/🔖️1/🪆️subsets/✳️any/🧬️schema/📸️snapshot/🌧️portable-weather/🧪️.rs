//! 🧪️ Portable weather retains the fixture link and UTF-8 source together.
use crate::state::tests::{drain, receive};
use crate::snapshot::portable_weather::SealedPortableWeather;
use semio_framework_value::ToValue;

#[test]
fn source_and_exact_pin_survive_owned_receiving() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️.json")).unwrap();
    let document = serde_json::json!({"link": law["link"], "source": law["source"]});
    let held = receive::<SealedPortableWeather>(&document);
    assert_eq!(held.get().source.retained_chunks().iter().map(|chunk| chunk.len()).sum::<usize>(), law["utf8Bytes"].as_u64().unwrap() as usize);
    crate::state::tests::assert_portable_value(held.get().to_value(), &document);
    assert!(held.get().is_capture_eligible());
    drain(held);
    for case in law["cases"].as_array().unwrap() {
        let mut candidate = document.clone();
        candidate["link"]["pin"] = case["pin"].clone();
        let held = receive::<SealedPortableWeather>(&candidate);
        assert_eq!(held.get().is_capture_eligible(), case["eligible"].as_bool().unwrap());
        drain(held);
    }
    let mut wrong_dialect = document.clone();
    wrong_dialect["link"]["target"]["dialect"]["standard"] = "v1".into();
    let held = receive::<SealedPortableWeather>(&wrong_dialect);
    assert!(!held.get().is_capture_eligible());
    drain(held);
}
