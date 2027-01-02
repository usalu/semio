use super::*;

#[test]
fn host_binding_is_exact_to_ticket_source_and_live_positive_lease() {
    use semio_framework_value::retained_clone::OriginalSourceTurnIssuer;
    let law: serde_json::Value = serde_json::from_str(include_str!("native-range-host-binding.json")).unwrap();
    let first = OriginalSourceTurnIssuer::new().issue().unwrap().identity();
    let other = OriginalSourceTurnIssuer::new().issue().unwrap().identity();
    let expected = RangeTicket::fixture(1, 9);
    for row in law["cases"].as_array().unwrap() {
        let ticket = match row["ticket"].as_str().unwrap() {
            "same" => expected,
            "slot" => RangeTicket::fixture(2, 9),
            "generation" => RangeTicket::fixture(1, 10),
            _ => panic!("fixture ticket"),
        };
        let source = |key: &str| match row[key].as_str().unwrap() {
            "same" => Some(first),
            "other" => Some(other),
            "none" => None,
            _ => panic!("fixture source"),
        };
        assert_eq!(host_binding_matches(expected, ticket, source("registered"), first, source("effect"), row["positive"].as_bool().unwrap()), row["valid"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn membership_lease_identity_rejects_reused_slot_generation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-membership-identity.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let identity = |slot: &str, generation: &str| NativeRangeLeaseIdentity(RangeTicket::fixture(row[slot].as_u64().unwrap() as usize, row[generation].as_u64().unwrap()));
        assert_eq!(identity("slot", "generation") == identity("otherSlot", "otherGeneration"), row["equal"].as_bool().unwrap());
    }
}
