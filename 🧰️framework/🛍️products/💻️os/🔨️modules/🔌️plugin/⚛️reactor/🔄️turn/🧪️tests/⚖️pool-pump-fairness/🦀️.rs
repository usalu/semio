/// ⚖️ LAW: a reactor executor that holds ready work at every deadline (a run job that never idles) skips the process pool for at most one turn in a row, so a pooled worker step (store initializer admission) cannot starve into its idle ceiling.
#[test]
fn a_saturated_executor_never_starves_the_process_pool() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let mut skipped = 0;
        let actual: Vec<bool> = row["deadline"].as_array().unwrap().iter().map(|deadline| super::pool_pump_due(deadline.as_bool().unwrap(), &mut skipped)).collect();
        let expected: Vec<bool> = row["pumps"].as_array().unwrap().iter().map(|pump| pump.as_bool().unwrap()).collect();
        assert_eq!(actual, expected, "{}", row["id"]);
    }
}
