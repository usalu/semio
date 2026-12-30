//! 🧪️ The marks of the shared fixture stay on their nodes through every renumbering.

use super::*;

fn number(value: &serde_json::Value) -> usize {
    value.as_u64().expect("an index") as usize
}

fn shift(value: &serde_json::Value) -> Shift {
    let (kind, at) = value.as_object().and_then(|entries| entries.iter().next()).expect("one shift");
    match kind.as_str() {
        "created" => Shift::Created(number(at)),
        "deleted" => Shift::Deleted(number(at)),
        "moved" => Shift::Moved(number(&at[0]), number(&at[1])),
        _ => Shift::Reordered(at.as_array().expect("order").iter().map(number).collect()),
    }
}

fn indices(value: &serde_json::Value) -> Vec<u32> {
    serde_json::from_value(value.clone()).expect("indices")
}

fn hidden(config: &GltfViewConfig, document: &str, count: usize) -> Vec<u32> {
    Lineage::of(config, document, count).indices(&marks(&config.hidden, document))
}

#[test]
fn marks_stay_on_their_nodes_through_every_renumbering_of_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let document = fixture["document"].as_str().expect("document");
    let mut count = fixture["nodes"].as_array().expect("nodes").len();
    let mut config = GltfViewConfig::default();
    config.hidden = Lineage::of(&config, document, count).marked(&config, &config.hidden, document, &indices(&fixture["hidden"]));
    for edit in fixture["edits"].as_array().expect("edits") {
        let shifts: Vec<Shift> = edit["shifts"].as_array().expect("shifts").iter().map(shift).collect();
        config.nodes = follow(&config, document, count, &shifts).expect("renumbers");
        count = edit["nodes"].as_array().expect("nodes").len();
        assert_eq!(hidden(&config, document, count), indices(&edit["hidden"]), "{edit}");
    }
}

#[test]
fn an_unfollowed_change_marks_nothing_instead_of_other_nodes() {
    let mut config = GltfViewConfig::default();
    config.hidden = Lineage::of(&config, "model", 3).marked(&config, &config.hidden, "model", &[1]);
    assert!(hidden(&config, "model", 2).is_empty());
    assert!(hidden(&config, "other", 3).is_empty());
    config.nodes = follow(&config, "model", 2, &[Shift::Created(2)]).expect("renumbers");
    assert!(hidden(&config, "model", 3).is_empty());
}

#[test]
fn a_large_document_keeps_a_short_lineage() {
    let count = 100_000;
    let mut config = GltfViewConfig::default();
    config.hidden = Lineage::of(&config, "model", count).marked(&config, &config.hidden, "model", &[99_999]);
    let shifts: Vec<Shift> = (0..50_000).rev().map(Shift::Deleted).chain([Shift::Created(50_000)]).collect();
    config.nodes = follow(&config, "model", count, &shifts).expect("renumbers");
    assert_eq!(hidden(&config, "model", 50_001), [49_999]);
    assert!(config.nodes[0].len() < 64, "{}", config.nodes[0]);
}

#[test]
fn runs_read_back_as_written() {
    let ids = [0, 1, 2, 7, 9, 10];
    assert_eq!(encode(ids), "0+3,7,9+2");
    assert_eq!(decode("0+3,7,9+2").collect::<Vec<_>>(), ids);
}
