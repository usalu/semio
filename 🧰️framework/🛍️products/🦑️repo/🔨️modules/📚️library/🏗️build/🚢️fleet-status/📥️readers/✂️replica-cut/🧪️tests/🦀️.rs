use super::*;

const CASES: &str = include_str!("../../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🧪️cases.json");

#[test]
fn every_shared_case_is_served_or_refused_as_authored() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    for row in cases["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let served = served(&row["record"].to_string(), row["now"].as_u64().unwrap());
        match (&row["served"], served) {
            (Value::Null, None) => {}
            (expected, Some(record)) => assert_eq!(&record["cursors"], expected, "{name}"),
            (_, None) => panic!("{name}: the record was refused"),
        }
    }
}

#[test]
fn the_stream_is_one_cut_then_complete_and_a_missing_file_fails() {
    let directory = std::env::temp_dir().join(format!("semio-replica-cut-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join(".cache").join("f")).unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    assert!(collect(&directory, 1_000, send).is_err());
    fs::write(directory.join(".cache").join("f").join("replica-cut.json"), json!({"version":1,"origin":"g1-m03","wallMs":990,"cursors":{"g1-m02":{"segment":1,"bytes":2}}}).to_string()).unwrap();
    let (send, receive_ok) = std::sync::mpsc::channel();
    collect(&directory, 1_000, send).unwrap();
    let frames: Vec<Value> = receive_ok.try_iter().collect();
    assert_eq!(frames.len(), 2);
    assert_eq!((frames[0]["type"].as_str(), frames[0]["cursors"]["g1-m02"]["bytes"].as_u64()), (Some("cut"), Some(2)));
    assert_eq!(frames[1], json!({"type":"complete","complete":true}));
    assert!(receive.try_iter().next().is_none());
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn a_schema_that_does_not_carry_the_cut_binds_nothing_and_serves_nothing() {
    assert!(bind(&json!({"definitions": {}})).is_none());
    assert!(bind(&json!({"definitions": {"ReplicaCutPolicy": {"const": {"fileName": "replica-cut.json"}}}})).is_none());
    assert!(bind(&SCHEMA).is_some());
}
