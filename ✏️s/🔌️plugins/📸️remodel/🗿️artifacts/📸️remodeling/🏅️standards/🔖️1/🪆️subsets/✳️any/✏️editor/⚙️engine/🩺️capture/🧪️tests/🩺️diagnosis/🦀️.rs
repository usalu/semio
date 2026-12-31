//! ⚖️ Laws of the capture diagnosis.

use crate::editor::remodeling::engine::capture::{CaptureDiagnosis, CaptureFacts, PairGraph};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🩺️capture-diagnosis.json")).expect("capture diagnosis fixture")
}

fn count(value: &serde_json::Value) -> u32 {
    value.as_u64().expect("a count") as u32
}

#[test]
fn every_case_gives_the_reasons_of_the_fixture_most_useful_first() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let facts = &case["facts"];
        let field = |name: &str| count(&facts[name]);
        let diagnosis = CaptureDiagnosis::of(&CaptureFacts {
            accepted: field("accepted"),
            blurred: field("blurred"),
            featured: field("featured"),
            median_keypoints: field("medianKeypoints"),
            bare: field("bare"),
            pairs_tried: field("pairsTried"),
            verified_pairs: field("verifiedPairs"),
            still_pairs: field("stillPairs"),
            contradicting_pairs: field("contradictingPairs"),
            linked: field("linked"),
            groups: field("groups"),
            largest_group: field("largestGroup"),
            placed: field("placed"),
            dark: field("dark"),
            bright: field("bright"),
            mesh: facts["mesh"].as_bool().expect("mesh"),
            filled_share: facts["filledShare"].as_f64().expect("filled share") as f32,
        });
        let found: Vec<serde_json::Value> = diagnosis.reasons.iter().map(|reason| serde_json::json!({ "id": reason.kind.id(), "args": reason.args })).collect();
        assert_eq!(serde_json::Value::Array(found), case["reasons"], "{}", case["name"]);
        assert_eq!(serde_json::json!(diagnosis.weak), case["weak"], "{}", case["name"]);
        assert_eq!(diagnosis.useless, case["useless"].as_bool().unwrap_or(false), "{}", case["name"]);
    }
}

#[test]
fn verified_pairs_group_the_photos_as_the_fixture_says() {
    for case in fixture()["graphs"].as_array().expect("graphs") {
        let pairs = case["pairs"].as_array().expect("pairs").iter().map(|pair| (count(&pair[0]) as usize, count(&pair[1]) as usize, pair[2].as_bool().expect("still")));
        let graph = PairGraph::of(count(&case["photos"]) as usize, pairs);
        let expected = &case["expected"];
        assert_eq!(graph, PairGraph { verified: count(&expected["verified"]), still: count(&expected["still"]), linked: count(&expected["linked"]), groups: count(&expected["groups"]), largest: count(&expected["largest"]) }, "{}", case["name"]);
    }
}
