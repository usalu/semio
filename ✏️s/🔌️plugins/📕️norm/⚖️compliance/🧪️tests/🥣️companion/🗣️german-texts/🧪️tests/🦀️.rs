//! 🧪️ The German texts rule against its shared table. See [`super`].

use super::*;

#[test]
fn the_rule_finds_the_faults_of_the_table() {
    let table: serde_json::Value = serde_json::from_str(TABLE).expect("table");
    let rule = Rule::read();
    for case in table["texts"].as_array().expect("texts") {
        let text = case["text"].as_str().expect("text");
        let names = list(case, "names");
        assert_eq!(rule.faults(text, &names.iter().map(String::as_str).collect::<Vec<_>>()), list(case, "faults"), "{text}");
    }
}
