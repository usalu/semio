//! 🧪️ Language-agnostic classification vectors produced by the TypeScript implementation over synthetic and real package sources.
//! @see ../🧫️fixtures/🔣️.json

use super::{classify_package_source, classify_package_source_disposition, Disposition, Grammar};
use serde_json::Value;

#[test]
fn classification_matches_the_typescript_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let never = || false;
    let mut checked = 0;
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let grammar = Grammar::from_value(&case["grammar"]).unwrap();
        let content = case["content"].as_str().unwrap();
        let decision = classify_package_source(content, &grammar);
        assert_eq!((decision.role.as_str(), decision.evidence.as_str()), (case["role"].as_str().unwrap(), case["evidence"].as_str().unwrap()), "case {index} {}", case["analyzer"]);
        for (validator, role) in case["dispositions"].as_object().unwrap() {
            let disposition = Disposition { validator: validator.clone(), grammar_id: Some(case["analyzer"].as_str().unwrap().to_owned()) };
            assert_eq!(classify_package_source_disposition(content, &disposition, &grammar, &never).as_str(), role.as_str().unwrap(), "case {index} {} {validator}", case["analyzer"]);
        }
        checked += 1;
    }
    assert!(checked > 200);
}
