use super::*;

#[test]
fn the_rerun_rule_follows_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(fixture["limit"].as_u64(), Some(u64::from(RERUN_LIMIT)));
    assert_eq!(fixture["capacity"].as_u64(), Some(HELD_CAPACITY as u64));
    assert_eq!(fixture["bytes"].as_u64(), Some(HELD_BYTES as u64));
    for case in fixture["cases"].as_array().unwrap() {
        let mut ledger = RerunLedger::<()>::default();
        for step in case["steps"].as_array().unwrap() {
            let event = &step["event"];
            let number = |at: usize| event[at].as_u64().unwrap();
            let unconfirmed = |held: Vec<Held<()>>| held.into_iter().map(|held| format!("unconfirmed:{}", held.operation)).collect::<Vec<_>>();
            let told = match event[0].as_str().unwrap() {
                "hold" => unconfirmed(ledger.hold(number(1), number(2) as u32, number(3) as usize, ())),
                "dispatch" => {
                    ledger.dispatched(event[1].as_str().unwrap());
                    Vec::new()
                }
                "settle" => ledger
                    .settle(number(1), event[2].as_str())
                    .map(|verdict| match verdict {
                        Verdict::Confirmed(held) => format!("confirmed:{}", held.operation),
                        Verdict::Rerun(held) => format!("rerun:{}:{}", held.operation, held.attempt),
                        Verdict::Refused(held) => format!("refused:{}", held.operation),
                    })
                    .into_iter()
                    .collect(),
                _ => unconfirmed(ledger.close()),
            };
            assert_eq!(serde_json::json!(told), step["expect"], "{}", case["name"]);
        }
    }
}

#[test]
fn reused_operation_does_not_consume_a_different_generation() {
    let mut ledger = RerunLedger::<(), (u64, u64)>::default();
    ledger.hold((7, 2), 0, 1, ());
    assert!(ledger.settle((7, 1), None).is_none());
    assert!(matches!(ledger.settle((7, 2), None), Some(Verdict::Confirmed(_))));
}
