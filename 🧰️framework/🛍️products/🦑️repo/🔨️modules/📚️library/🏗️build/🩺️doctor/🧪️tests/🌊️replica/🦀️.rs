//! 🧪️ The replica facts equal the TypeScript twin: the fleet reading shaped by the doctor carries the oracle `backlog` facts of the shared fixture, and an empty store answers two empty lists.
//! @see ../../../../🚢️fleet-status/📥️readers/🧪️tests/🧫️fixtures/group-d.json

use super::*;

fn oracle() -> Json { Json::parse(include_str!("../../../🚢️fleet-status/📥️readers/🧪️tests/🧫️fixtures/group-d.json")).expect("fixture") }

#[test]
fn the_facts_equal_the_typescript_twin() {
    let expected = oracle().g("backlog").g("facts").clone();
    let reading = Json::obj().with("backlog", expected.clone()).with("sources", Json::Arr(vec![Json::obj().with("id", Json::str("backlog")).with("ok", Json::Bool(true))]));
    assert_eq!(facts_of(&reading).unwrap().pretty(), expected.pretty());
}

#[test]
fn nothing_over_answers_two_empty_lists() {
    assert_eq!(facts_of(&Json::obj()).unwrap().pretty(), Json::obj().with("over", Json::Arr(vec![])).with("toolOutput", Json::Arr(vec![])).pretty());
}

#[test]
fn a_failed_source_is_its_error() {
    let reading = Json::obj().with("sources", Json::Arr(vec![Json::obj().with("id", Json::str("backlog")).with("ok", Json::Bool(false)).with("error", Json::str("timed out"))]));
    assert_eq!(facts_of(&reading), Err("timed out".to_owned()));
}

#[test]
fn an_empty_store_reads_as_two_empty_lists() {
    let root = std::env::temp_dir().join(format!("dr-replica-{}", std::process::id()));
    std::fs::create_dir_all(root.join("v1").join("origins")).unwrap();
    let ctx = Ctx { root: root.clone(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}), images: Arc::new(crate::repo_cli::doctor::ports::Hdiutil) };
    let input = Input { known: vec![], deadline_ms: crate::repo_cli::session_store::now() + 20_000, requested: None };
    let Ok(Outcome::Sections(rows)) = read(&ctx, &input, &root) else { panic!("the empty store must read") };
    assert_eq!(rows[0].1.pretty(), Json::obj().with("over", Json::Arr(vec![])).with("toolOutput", Json::Arr(vec![])).pretty());
    let _ = std::fs::remove_dir_all(&root);
}
