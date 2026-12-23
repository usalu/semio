use super::*;
use crate::schema::snapshot::{Slot3d, SlotEdge};

#[test]
fn the_language_agnostic_vector_names_every_neighbourhood() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🕸️within.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let set = |value: &serde_json::Value| value.as_array().unwrap().iter().map(text).collect::<BTreeSet<_>>();
    let mut document = crate::examples::two_room_corridor::snapshot();
    let template = document.slots[0].clone();
    document.slots = law["slots"].as_array().unwrap().iter().map(|id| Slot3d { id: text(id), ..template.clone() }).collect();
    document.edges = law["edges"].as_array().unwrap().iter().enumerate().map(|(index, pair)| SlotEdge { id: format!("edge-{index}"), from_slot_id: text(&pair[0]), to_slot_id: text(&pair[1]), relation: "adjacent".into() }).collect();
    for case in law["cases"].as_array().unwrap() {
        let depth = case["depth"].as_u64().map(|depth| depth as u32);
        assert_eq!(within(&document, &set(&case["seeds"]), depth), set(&case["expected"]), "{case}");
    }
}
