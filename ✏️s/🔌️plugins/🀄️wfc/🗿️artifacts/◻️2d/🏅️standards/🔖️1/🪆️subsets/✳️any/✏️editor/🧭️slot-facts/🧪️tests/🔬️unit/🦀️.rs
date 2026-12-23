//! 🧪️ The slot facts against the language-agnostic fixture `🧫️fixtures/🧭️slot-facts.json`, which `🟦️.ts` checks with an independent implementation.

use super::*;

fn strings(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("list").iter().map(|item| item.as_str().expect("string").to_string()).collect()
}

fn fixture() -> (serde_json::Value, Wfc2dSnapshot) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧭️slot-facts.json")).expect("fixture");
    let document = semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("document");
    (fixture, document)
}

#[test]
fn slot_facts_match_the_portable_fixture() {
    let (fixture, document) = fixture();
    for case in fixture["compatible"].as_array().unwrap() {
        assert_eq!(compatible(&document, case["relation"].as_str().unwrap(), case["a"].as_str().unwrap(), case["b"].as_str().unwrap()), case["expected"].as_bool().unwrap(), "{case}");
    }
    for (id, expected) in fixture["authored"].as_object().unwrap() {
        let slot = document.slots.iter().find(|slot| slot.id == *id).unwrap();
        assert_eq!(authored_candidates(&document, slot), strings(expected), "{id}");
    }
    for (id, expected) in fixture["neighbours"].as_object().unwrap() {
        let found: Vec<Vec<String>> = neighbours(&document, id).into_iter().map(|row| vec![row.edge_id, row.relation, row.slot_id]).collect();
        assert_eq!(found, expected.as_array().unwrap().iter().map(strings).collect::<Vec<_>>(), "{id}");
    }
    for case in fixture["withNeighbours"].as_array().unwrap() {
        assert_eq!(with_neighbours(&document, &strings(&case["selected"])), strings(&case["expected"]), "{case}");
    }
    for case in fixture["connected"].as_array().unwrap() {
        assert_eq!(connected(&document, &strings(&case["selected"])), strings(&case["expected"]), "{case}");
    }
    for case in fixture["supported"].as_array().unwrap() {
        assert_eq!(supported(&document, case["relation"].as_str().unwrap(), &strings(&case["mine"]), &strings(&case["theirs"])), strings(&case["expected"]), "{case}");
    }
}

#[test]
fn shared_values_need_every_item_to_agree() {
    assert_eq!(shared([1, 1]), Some(1));
    assert_eq!(shared([1, 2]), None);
    assert_eq!(shared(Vec::<u8>::new()), None);
}
