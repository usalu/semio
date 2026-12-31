use super::{stale, Frontier};
use serde_json::Value;

#[test]
fn postcommit_requires_the_current_uncancelled_frontier() {
    fn frontier(value: &Value) -> Frontier {
        Frontier {
            generation: value["generation"].as_u64().unwrap(),
            revision: [u8::try_from(value["revisionByte"].as_u64().unwrap()).unwrap(); 32],
            incarnation: value["incarnation"].as_u64().unwrap(),
        }
    }

    let fixture: Value = serde_json::from_str(include_str!("🔣️postcommit.json")).unwrap();
    let committed = frontier(&fixture["committed"]);
    for case in fixture["cases"].as_array().unwrap() {
        let cancelled = case["cancelled"].as_bool().unwrap();
        assert_eq!(stale(committed, frontier(&case["current"]), cancelled), case["stale"].as_bool().unwrap(), "{case}");
    }
}
