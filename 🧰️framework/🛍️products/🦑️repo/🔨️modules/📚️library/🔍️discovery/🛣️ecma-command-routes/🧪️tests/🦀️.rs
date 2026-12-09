//! 🧪️ Router verdicts of the TypeScript `ecmaCommandRouterModule` replayed over the ECMAScript oracle fixture (real routers, mutants and synthetic cases).
//! @see ../../../../../../../../🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🧫️fixtures/🔣️.json

use super::command_router_module;
use serde_json::Value;
use std::path::Path;

fn replay(cases: &[Value]) -> Vec<String> {
    let never = || false;
    cases.iter().filter_map(|case| {
        let (name, content) = (case["name"].as_str().unwrap(), case["content"].as_str().unwrap());
        let max = case["max"].as_u64().unwrap() as usize;
        (command_router_module(content, max, &never) != case["router"].as_bool().unwrap()).then(|| name.to_owned())
    }).collect()
}

#[test]
fn router_verdicts_match_the_typescript_oracle() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../../🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🧫️fixtures/🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(&text).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.iter().any(|case| case["router"] == true) && cases.iter().any(|case| case["router"] == false));
    let failures = replay(cases);
    assert!(failures.is_empty(), "{} of {} differ: {:?}", failures.len(), cases.len(), &failures[..failures.len().min(15)]);
}

#[test]
fn cancellation_yields_no_router() {
    let always = || true;
    assert!(!command_router_module("const a = 1;", 32, &always));
}

#[test]
#[ignore = "set SEMIO_ECMA_FULL to the oracle full-corpus JSON"]
fn full_corpus_router_verdicts_match_the_typescript_oracle() {
    let path = std::env::var("SEMIO_ECMA_FULL").expect("SEMIO_ECMA_FULL");
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let failures = replay(cases);
    assert!(failures.is_empty(), "{} of {} differ: {:?}", failures.len(), cases.len(), &failures[..failures.len().min(30)]);
}
