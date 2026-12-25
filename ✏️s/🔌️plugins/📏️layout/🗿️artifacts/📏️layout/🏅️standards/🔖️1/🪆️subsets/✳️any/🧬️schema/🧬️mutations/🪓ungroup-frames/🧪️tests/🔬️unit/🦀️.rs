use protocol::{ColdMutation as _, Mutation as _};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

fn witness(name: &str) -> (semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot, LayoutMutation) {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧺️groups/🔣️.json")).expect("group corpus");
    let case = corpus["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).expect("named case");
    semio_s_artifact_layout_layout_mutations::text::bridge_decode_pair(&case["before"].to_string(), &case["mutation"].to_string()).expect("decodable case")
}

#[test]
fn ungrouping_is_undone_by_regrouping() {
    let (base, mutation) = witness("ungroup an enclosing group keeps the inner group");
    assert!(matches!(mutation, LayoutMutation::UngroupFrames(_)));
    let next = protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).expect("forward");
    assert_ne!(next, base);
    let mut restored = next;
    for undo in mutation.inverse(&base).expect("inverse").into_iter().rev() {
        restored = protocol::apply_diff_cold(undo.diff(&restored).diff(), &restored).expect("undo");
    }
    assert_eq!(restored, base);
}
