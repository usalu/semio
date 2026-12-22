//! 🧪️ Every utility has its prompts, and they follow the language-neutral fixture.

use super::*;

const FIXTURE: &str = include_str!("../🗂️fixtures/🔣️.json");

#[test]
fn every_utility_has_a_prompt_of_its_own() {
    let utilities = semio_s_artifact_bim_model_kit::editor::bim::utilities::UTILITIES;
    let missing: Vec<&str> = utilities.iter().map(|row| row.id).filter(|id| step_of(id, 0).is_none()).collect();
    assert!(missing.is_empty(), "utilities without a prompt: {missing:?}");
    let unknown: Vec<&str> = PROMPTS.iter().flat_map(|(ids, _)| ids.iter().copied()).filter(|id| utilities.iter().all(|row| row.id != *id)).collect();
    assert!(unknown.is_empty(), "prompts for no utility: {unknown:?}");
}

#[test]
fn the_prompts_and_shortcuts_follow_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["steps"].as_array().expect("steps") {
        let step = step_of(case["utility"].as_str().expect("utility"), case["stage"].as_u64().expect("stage") as u8).expect("a step");
        assert_eq!((step.prompt)(&BimLabels::NATIVE_EN), case["en"].as_str().expect("en"), "{case}");
        assert_eq!((step.prompt)(&BimLabels::NATIVE_DE), case["de"].as_str().expect("de"), "{case}");
    }
    for pair in fixture["shortcuts"].as_array().expect("shortcuts") {
        assert_eq!(shortcut(pair[0].as_str().expect("keys")), pair[1].as_str().expect("shown"));
    }
}
