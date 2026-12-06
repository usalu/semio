use super::*;

#[test]
fn loss_keeps_pause_evidence_on_terminal_row() {
    let fixture: Value = serde_json::from_str(include_str!("../⏸️pause/handover.json")).unwrap();
    let loss = &fixture["loss"];
    let request = json!({"id":"runner","agent":"test","workspace":"root","class":"plan","priority":"interactive","depth":0,"key":"runner","estimate":{"class":"plan","floorMegabytes":1,"limitMegabytes":1}});
    let mut state = json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
    apply(policy(), &mut state, &json!({"type":"submitted","at":loss["lastSeenMs"],"jobId":"runner","request":request})).unwrap();
    apply(policy(), &mut state, &json!({"type":"started","at":loss["lastSeenMs"],"jobId":"runner","runner":"runner","reserveMegabytes":1})).unwrap();
    apply(policy(), &mut state, &json!({"type":"lost","at":loss["atMs"],"ticket":"runner","pauseEvidence":loss["evidence"]})).unwrap();
    assert_eq!(state["finished"][0]["exit"], loss["exit"]);
    assert_eq!(state["finished"][0]["reason"], loss["reason"]);
}

#[test]
fn replay_distinguishes_unfinished_appends_from_corrupt_complete_history() {
    use std::{env, fs, path::PathBuf};
    use semio_framework_repo_cli::repo_cli::test_seam::scheduler::store::load;

    let base = PathBuf::from(env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("ticket test directory"));
    let root = base.join(format!("scheduler-journal-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("journal.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let file = root.join("log.ndjson");
        let bytes = case["journal"].as_str().unwrap().as_bytes();
        fs::write(&file, bytes).unwrap();
        assert_eq!(load(&root).is_some(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        assert_eq!(fs::read(file).unwrap(), bytes);
    }
    fs::remove_dir_all(root).unwrap();
}
