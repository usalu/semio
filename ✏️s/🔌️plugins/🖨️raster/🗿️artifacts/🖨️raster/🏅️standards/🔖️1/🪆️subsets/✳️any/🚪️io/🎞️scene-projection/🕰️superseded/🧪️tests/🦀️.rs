use super::{Offer, Superseded};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// 🧫️ Replays the language-neutral transfers the TypeScript twin replays too. A reference `<name>.<bytes>` names a text
/// of that many bytes.
#[test]
fn every_case_serves_the_fixture_images() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut superseded = Superseded::default();
        for (at, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let text = |value: &Value| value.as_str().unwrap().to_owned();
            let current: BTreeMap<String, Offer> = step["current"].as_object().unwrap().iter().map(|(slot, reference)| {
                let reference = text(reference);
                let data = "x".repeat(reference.rsplit_once('.').unwrap().1.parse().unwrap()).into();
                (slot.clone(), Offer { reference, data })
            }).collect();
            let asked: BTreeSet<String> = step["asked"].as_array().unwrap().iter().map(text).collect();
            let surface = (text(&step["window"]), "canvas".to_owned());
            let served: Vec<String> = superseded.publish(surface, current, &asked, fixture["budget"].as_u64().unwrap() as usize).into_iter().map(|offer| offer.reference).collect();
            let expected: Vec<String> = step["served"].as_array().unwrap().iter().map(text).collect();
            assert_eq!(served, expected, "{}, step {at}", case["name"]);
        }
    }
}
