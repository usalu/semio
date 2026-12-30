//! 🧪️ The shared cases of the status summary.

use super::*;

#[test]
fn every_case_is_judged_as_the_fixture_says() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("cases");
    let (now, fresh) = (fixture["now"].as_u64().expect("now"), fixture["freshMilliseconds"].as_u64().expect("fresh"));
    for case in fixture["cases"].as_array().expect("cases") {
        let text = case["text"].as_str().map(str::as_bytes).map(Ok);
        let found = judge(text, case["daemon"] == true, now, fresh);
        assert_eq!((found.source, found.age_seconds), (case["source"].as_str().expect("source"), case["ageSeconds"].as_u64()), "{}", case["id"]);
        assert_eq!((found.store_age_seconds, found.store_stale), (case["storeAgeSeconds"].as_u64(), case["storeStale"] == true), "{}", case["id"]);
    }
}

#[test]
fn a_written_summary_is_read_back_and_an_oversized_one_is_broken() {
    let root = std::env::temp_dir().join(format!("replica-summary-{}", std::process::id()));
    fs::create_dir_all(root.join(".cache").join("f")).expect("scratch");
    assert_eq!(read(&root, false, 1).source, "none");
    write(&root, &json!({"version": 1, "wallMs": 1000, "files": 1, "incoming": 0, "incomingBytes": 0})).expect("write");
    assert_eq!((read(&root, false, 61_000).source, read(&root, false, 61_000).age_seconds), ("summary", Some(60)));
    fs::write(file(&root), vec![b' '; MAXIMUM_BYTES as usize + 1]).expect("oversize");
    assert_eq!(read(&root, true, 1).source, "broken");
    let _ = fs::remove_dir_all(root);
}
