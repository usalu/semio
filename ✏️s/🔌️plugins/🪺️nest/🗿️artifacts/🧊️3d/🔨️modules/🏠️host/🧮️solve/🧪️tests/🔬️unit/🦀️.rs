//! 🧪️ The headless solve against the language-neutral fixture.

use super::*;
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");
const RESULT_SCHEMA: &str = include_str!("../../../🧬️schema/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn document() -> Nest3dSnapshot {
    from_json_str(&fixture()["document"].to_string(), JsonMemberPolicy::Reject).expect("fixture decodes")
}

fn solved() -> Nest3dSolveResult {
    solve(&document(), &mut || false).expect("solves").expect("not cancelled")
}

#[test]
fn everything_is_placed_around_the_pin_without_violations() {
    let result = solved();
    let expected = fixture()["expected"].clone();
    assert_eq!(u64::from(result.metrics.placed_count), expected["placed"].as_u64().expect("placed"));
    assert_eq!(u64::from(result.metrics.used_container_count), expected["usedContainers"].as_u64().expect("containers"));
    assert!(result.unplaced.is_empty() && result.violations.is_empty(), "{result:?}");
    assert!(result.placements.contains(&document().placements[0]));
}

#[test]
fn the_same_document_gives_the_same_result_also_from_a_checkpoint() {
    let mut run = Nest3dSolve::new(&document(), None).expect("prepares");
    for _ in 0..5 {
        run.step(&mut || true);
    }
    let mut resumed = Nest3dSolve::new(&document(), Some(&run.encode())).expect("resumes");
    while !resumed.step(&mut || true) {}
    assert_eq!(resumed.result(), solved());
}

#[test]
fn a_cancelled_solve_has_no_result() {
    assert_eq!(solve(&document(), &mut || true), Ok(None));
}

#[test]
fn the_result_has_the_members_its_schema_names() {
    let result: serde_json::Value = serde_json::from_str(&to_json_string(&solved())).expect("JSON");
    let schema: serde_json::Value = serde_json::from_str(RESULT_SCHEMA).expect("schema");
    for name in schema["required"].as_array().expect("required") {
        assert!(result.get(name.as_str().expect("name")).is_some(), "{name}");
    }
}
