use super::*;

#[test]
fn shared_claim_journal_and_path_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["agents"].as_array().unwrap() {
        assert_eq!(json!(valid_name(row["agent"].as_str().unwrap(), 40)), row["valid"]);
    }
    for row in fixture["paths"].as_array().unwrap() {
        let input = row["input"].as_str().unwrap();
        match normalize(input) {
            Ok(path) => assert_eq!(json!(path), row["path"], "{input:?}"),
            Err(_) => {
                assert!(!cfg!(any(target_os = "macos", windows)));
                assert_eq!(input, "e\u{301}.txt");
            }
        }
    }
    for row in fixture["scenarios"].as_array().unwrap() {
        let events: Vec<_> = row["events"].as_array().unwrap().iter().map(|event| Event::parse(event).unwrap().unwrap()).collect();
        let state = fold(&events, row["nowMs"].as_u64().unwrap());
        let claims: Vec<_> = state.claims.iter().map(|claim| json!({"path":claim.path,"agent":claim.agent,"sinceMs":claim.since,"atMs":claim.at})).collect();
        assert_eq!(json!(claims), row["claims"], "{}", row["name"]);
        assert_eq!(json!(state.conflicts), row["conflicts"], "{}", row["name"]);
        for query in row["queries"].as_array().unwrap() {
            let agent = query["agent"].as_str().unwrap();
            let mut actual = verdict(&state, agent, query["path"].as_str().unwrap());
            actual["agent"] = json!(agent);
            assert_eq!(actual, *query, "{}", row["name"]);
        }
    }
}
