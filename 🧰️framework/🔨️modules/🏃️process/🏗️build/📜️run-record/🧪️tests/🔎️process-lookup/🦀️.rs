//! 🔎️ The run of a process, against the shared lookup vectors.

use super::*;

#[test]
fn the_run_of_a_process_matches_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/process-lookup.json")).unwrap();
    assert_eq!(number(&fixture["toleranceMilliseconds"]), number(&policy()["ownerToleranceMilliseconds"]));
    let runs = std::env::temp_dir().join(format!("rr-lookup-{}-{}", std::process::id(), now()));
    for record in rows(&fixture["records"]) {
        let directory = runs.join(text(&record["id"]));
        fs::create_dir_all(&directory).unwrap();
        #[cfg(windows)]
        write_record(&directory, record).unwrap();
        #[cfg(not(windows))]
        fs::write(directory.join(text(&policy()["recordFile"])), record.to_string()).unwrap();
    }
    for row in rows(&fixture["lookups"]) {
        assert_eq!(run_of_process_in(&runs, number(&row["pid"]) as u32, number(&row["startedMs"])).as_deref(), row["expected"].as_str(), "{row}");
    }
    fs::remove_dir_all(runs).unwrap();
}
