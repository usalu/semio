use super::*;

#[test]
fn claimed_publication_and_retirement_exclude_each_other_and_retry() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("claimed-gate.json")).unwrap();
    for row in rows {
        let guard = CLAIMED_CELL_GATE.lock().unwrap_or_else(|error| error.into_inner());
        let attempt = std::thread::spawn(|| claimed_cell_gate().is_some()).join().unwrap();
        assert_eq!(if attempt { "admit" } else { "retry" }, row["whileHeld"].as_str().unwrap());
        drop(guard);
        let mut acquired = None;
        for _ in 0..10_000 { if let Some(guard) = claimed_cell_gate() { acquired = Some(guard); break; } std::thread::yield_now(); }
        assert_eq!(if acquired.is_some() { "admit" } else { "retry" }, row["afterRelease"].as_str().unwrap());
        drop(acquired);
    }
}
