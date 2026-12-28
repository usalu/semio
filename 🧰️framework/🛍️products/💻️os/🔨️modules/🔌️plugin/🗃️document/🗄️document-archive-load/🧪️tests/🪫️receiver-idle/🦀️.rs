/// 🪫️ A turn that only paid for the invocation is idle; every other row is not.
#[test]
fn only_a_turn_that_moved_nothing_of_its_own_is_idle() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪫️receiver-idle/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let flag = |name: &str| row[name].as_bool().unwrap();
        assert_eq!(super::idle_turn(flag("moved"), u128::from(row["receiverWork"].as_u64().unwrap()), flag("ready"), flag("interrupted")), flag("idle"), "{row}");
    }
}
