//! 🔤️ The field pattern of `patchFlowWidgets` against the shared name corpus, read by our own pattern matcher.

use super::FIELD_PATTERN;

#[test]
fn the_field_pattern_accepts_and_refuses_the_shared_names() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔤️field-pattern/🔣️.json")).unwrap();
    assert_eq!(law["pattern"].as_str(), Some(FIELD_PATTERN));
    let matcher = semio_framework_schema::PatternMatcher::compile(FIELD_PATTERN).unwrap();
    for (key, expected) in [("accepted", true), ("refused", false)] {
        for name in law[key].as_array().unwrap() {
            assert_eq!(matcher.is_match(name.as_str().unwrap()), expected, "{name}");
        }
    }
}
