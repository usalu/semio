//! 🧪️ The shared content vectors: wire round trip and every refusal code.
use super::*;

const FIXTURES: &str = include_str!("../../../🖼️content-render/🧪️tests/🧫️fixtures/🔣️.json");

fn parse(value: &serde_json::Value) -> RasterLayerContent {
    let wire = value.to_string();
    semio_framework_pack_json::from_json_str(&wire, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{wire}: {error}"))
}

#[test]
fn every_vector_round_trips_and_is_admitted() {
    let fixtures: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    for row in fixtures["renders"].as_array().unwrap() {
        let content = parse(&row["content"]);
        content.validate().unwrap_or_else(|fault| panic!("{}: {fault}", row["id"]));
        let written: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&content)).unwrap();
        assert_eq!(parse(&written), content, "{}", row["id"]);
    }
}

#[test]
fn every_refusal_vector_names_its_code() {
    let fixtures: serde_json::Value = serde_json::from_str(FIXTURES).unwrap();
    for row in fixtures["refusals"].as_array().unwrap() {
        assert_eq!(parse(&row["content"]).validate().map_err(RasterContentFault::code), Err(row["code"].as_str().unwrap()), "{}", row["id"]);
    }
}
