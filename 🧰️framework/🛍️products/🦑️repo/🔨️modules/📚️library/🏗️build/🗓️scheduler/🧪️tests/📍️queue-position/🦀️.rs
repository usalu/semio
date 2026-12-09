use super::*;

#[test]
fn every_queued_ticket_of_one_shared_owner_has_its_position() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for (ticket, position) in fixture["positions"].as_object().unwrap() {
        assert_eq!(ticket_position(&fixture["state"], ticket, fixture["at"].as_u64().unwrap()), position.as_u64().map(|value| value as usize), "{ticket}");
    }
}
