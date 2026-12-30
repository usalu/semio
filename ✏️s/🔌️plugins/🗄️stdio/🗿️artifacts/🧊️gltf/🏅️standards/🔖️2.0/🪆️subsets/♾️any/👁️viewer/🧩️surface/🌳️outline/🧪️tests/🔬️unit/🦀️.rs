//! 🧪️ The outliner rows of the shared fixture.

use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;

#[test]
fn rows_follow_the_hierarchy_inherit_hiding_and_search_by_name() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let snapshot = parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("the fixture document opens");
    let rows = node_rows(&snapshot.document, &[1], &[], semio_ui_locale::Locale::En);
    let shown: Vec<serde_json::Value> = rows.iter().map(|row| serde_json::json!([row.id, row.depth, row.hidden])).collect();
    assert_eq!(serde_json::Value::Array(shown), fixture["rows"]);
    let matches: Vec<String> = search(rows, fixture["query"].as_str().expect("query")).into_iter().map(|row| row.id).collect();
    assert_eq!(serde_json::json!(matches), fixture["matches"]);
}

#[test]
fn ten_thousand_nodes_in_one_chain_flatten_without_recursion_and_a_cycle_ends() {
    let mut snapshot = parse_gltf_document(br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{}]}"#).expect("opens");
    let node = snapshot.document.nodes[0].clone();
    snapshot.document.nodes = vec![node; 10_000];
    (0..10_000).for_each(|index| snapshot.document.nodes[index].children = vec![(index + 1) % 10_000]);
    assert_eq!(node_rows(&snapshot.document, &[], &[], semio_ui_locale::Locale::De).len(), 10_001);
    assert_eq!(node_rows(&snapshot.document, &[], &[0], semio_ui_locale::Locale::De).len(), 2);
}

#[test]
fn a_finding_pointer_names_the_entity_of_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎯️pointed.json")).expect("fixture");
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    for case in fixture["cases"].as_array().expect("cases") {
        let pointer = case[0].as_str().expect("pointer");
        assert_eq!(super::pointed_entity(&snapshot.document, pointer).as_deref(), case[1].as_str(), "{pointer}");
    }
}
