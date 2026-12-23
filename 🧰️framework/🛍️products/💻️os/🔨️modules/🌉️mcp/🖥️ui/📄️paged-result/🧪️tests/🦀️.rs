//! 🧪️ Paging law; the digests of the fixture were computed independently with Python's `hashlib`.

use super::*;

#[test]
fn a_large_member_is_replaced_and_its_pages_rebuild_it() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let limit = |name: &str| fixture[name].as_u64().unwrap() as usize;
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let results = PagedResults::new(limit("inlineBytes"), limit("pageBytes"), 1 << 20);
        let mut answer = serde_json::json!({ "status": "SUCCEEDED", "payload": case["payload"] });
        results.page_members("sess_a", &mut answer);
        assert_eq!(answer["status"], "SUCCEEDED", "{name}");
        let Some(sha256) = case["sha256"].as_str() else {
            assert_eq!(answer["payload"], case["payload"], "{name}");
            continue;
        };
        let summary = &answer["payload"];
        assert_eq!((&summary["paged"], &summary["sha256"], &summary["totalBytes"], &summary["pageCount"]), (&serde_json::json!(true), &case["sha256"], &case["totalBytes"], &case["pageCount"]), "{name}");
        let count = summary["pageCount"].as_u64().unwrap();
        let text: String = (0..count).map(|page| results.read("sess_a", &format!("{sha256}/{page}")).unwrap()).collect();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), case["payload"], "{name}");
        assert!(results.read("sess_a", &format!("{sha256}/{count}")).is_err(), "{name}");
        assert!(results.read("sess_b", &format!("{sha256}/0")).is_err(), "{name}");
    }
}

#[test]
fn the_oldest_result_leaves_when_the_store_is_full() {
    let results = PagedResults::new(4, 8, 40);
    let summaries: Vec<String> = ["a", "b", "c"].iter().map(|letter| {
        let mut answer = serde_json::json!({ "payload": letter.repeat(16) });
        results.page_members("sess_a", &mut answer);
        answer["payload"]["sha256"].as_str().unwrap().to_string()
    }).collect();
    assert!(results.read("sess_a", &format!("{}/0", summaries[0])).is_err());
    assert!(summaries[1..].iter().all(|sha256| results.read("sess_a", &format!("{sha256}/0")).is_ok()));
}

#[test]
fn an_untrusted_envelope_keeps_its_provenance_and_pages_only_what_is_inside() {
    let results = PagedResults::new(32, 8, 1 << 20);
    let mut answer = serde_json::json!({ "untrusted": { "schema": "envelope", "provenance": { "source": "capability-output", "artifactId": "a-long-artifact-identifier" }, "content": { "entries": ["x".repeat(64)] } } });
    results.page_members("sess_a", &mut answer);
    assert_eq!(answer["untrusted"]["provenance"]["artifactId"], "a-long-artifact-identifier");
    assert_eq!(answer["untrusted"]["content"]["paged"], true);
}
