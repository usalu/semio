//! 🧾️ Current values and evaluation errors as the canvas is told them.

use neural_engine::Value;
use semio_framework_value::FromValue;
use semio_os_flow_host_node_facts::*;
use semio_os_infinite_board_dag_model::{dag_function_mode_word, DagPortFacts};

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[test]
fn values_and_errors_match_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["values"].as_array().expect("values") {
        let parsed = semio_framework_pack_json::parse(&case["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json");
        let value = Value::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).expect("value");
        let mut port = DagPortFacts::default();
        flow_port_value(&mut port, Some(&value));
        assert_eq!(port.value.as_deref(), case["text"].as_str(), "{case}");
        assert_eq!(port.value_is_typed_text, case["typed"].as_bool().expect("typed"), "{case}");
        assert_eq!(port.item_count, case["items"].as_u64(), "{case}");
    }
    for case in fixture["errors"].as_array().expect("errors") {
        let found = flow_evaluation_error(case["message"].as_str().expect("message"));
        assert_eq!(found.short, case["short"].as_str().expect("short"));
        assert!(!found.persistent);
    }
    for case in fixture["modes"].as_array().expect("modes") {
        assert_eq!(dag_function_mode_word(case["locale"].as_str().expect("locale"), case["mode"].as_str().expect("mode")), case["word"].as_str().expect("word"), "{case}");
    }
}

#[test]
fn every_node_gets_the_name_the_fixture_expects() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["names"].as_array().expect("names") {
        let sources: Vec<FlowNameSource> = case["nodes"]
            .as_array()
            .expect("nodes")
            .iter()
            .map(|node| FlowNameSource { label: node["label"].as_str().map(str::to_string), word: node["word"].as_str().expect("word").to_string(), inputs: node["inputs"].as_array().expect("inputs").iter().map(|index| index.as_u64().expect("index") as usize).collect() })
            .collect();
        let expected: Vec<&str> = case["expected"].as_array().expect("expected").iter().map(|name| name.as_str().expect("name")).collect();
        assert_eq!(flow_distinct_names(&sources), expected, "{}", case["name"]);
    }
}
