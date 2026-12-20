use super::*;

#[test]
fn physical_charges_preserve_the_decision_and_exclude_simulated_grants() {
    let fixture: Value = serde_json::from_str(include_str!("physical-charges.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = &build["hostCapacity"];
    let now = fixture["now"].as_f64().unwrap();
    let host = json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":16384,"availableMegabytes":11000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":1000,"openFilesMaximum":245760,"attachedImages":null});
    for case in fixture["cases"].as_array().unwrap() {
        let ledger = case["ledger"].as_array().unwrap();
        let waiters = case["waiters"].as_array().cloned().unwrap_or_default();
        let plain = evaluate(policy, &host, ledger, &waiters, now, &|| false).unwrap();
        let mut detailed = evaluate_in(policy, &host, ledger, &waiters, EvaluationContext { now, cancelled: &|| false, charges: true }).unwrap();
        let charges = detailed.as_object_mut().unwrap().remove("grantCharges").unwrap();
        assert_eq!(plain, detailed, "{}", case["name"]);
        let rows = charges["rows"].as_array().unwrap();
        let ids: Vec<_> = rows.iter().map(|row|row["id"].as_str().unwrap()).collect();
        let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|row|row.as_str().unwrap()).collect();
        assert_eq!(ids, expected, "{}", case["name"]);
        assert_eq!(charges["activeCount"], rows.len());
        assert_eq!(charges["truncated"], false);
        assert_eq!(charges["committedMegabytes"].as_f64().unwrap(), rows.iter().map(|row|row["committedMegabytes"].as_f64().unwrap()).sum::<f64>());
        assert_eq!(charges["unrealizedMegabytes"].as_f64().unwrap(), rows.iter().map(|row|row["unrealizedMegabytes"].as_f64().unwrap()).sum::<f64>());
    }
    let cap = CONTRACT["definitions"]["StatusReader"]["const"]["maximumRosterEntries"].as_u64().unwrap() as usize;
    let oversized = vec![json!({"id":"overflow"}); cap + 1];
    assert!(evaluate_in(policy, &host, &oversized, &[], EvaluationContext { now, cancelled: &|| false, charges: true }).is_none());
    assert!(evaluate_in(policy, &host, &[], &[], EvaluationContext { now, cancelled: &|| true, charges: true }).is_none());
}
