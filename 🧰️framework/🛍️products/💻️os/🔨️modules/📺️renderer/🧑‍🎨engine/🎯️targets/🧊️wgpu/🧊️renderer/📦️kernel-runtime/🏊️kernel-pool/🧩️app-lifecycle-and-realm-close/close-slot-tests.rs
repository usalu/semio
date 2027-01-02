use super::*;

#[test]
fn close_slot_admission_keeps_live_actors_when_capacity_is_full() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("close-slot.fixture.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut instances = std::collections::HashMap::new();
        if case["present"].as_bool().unwrap() { instances.insert(7, ActorId(19)); }
        let slots: Vec<Option<u8>> = case["slots"].as_array().unwrap().iter().map(|full| full.as_bool().unwrap().then_some(1)).collect();
        let result = take_close_slot(&mut instances, &slots, 7);
        match case["outcome"].as_str().unwrap() {
            "blocked" => assert_eq!(result, Err(())),
            "absent" => assert_eq!(result, Ok(None)),
            "claimed" => assert_eq!(result, Ok(Some((ActorId(19), case["index"].as_u64().unwrap() as usize)))),
            _ => panic!("unknown close admission outcome"),
        }
        assert_eq!(instances.contains_key(&7), case["retained"].as_bool().unwrap());
    }
}
