use super::*;

#[test]
fn context_menu_groups_follow_the_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🖱️menu/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let selection = &case["selection"];
        let flag = |key: &str| selection[key].as_bool().unwrap();
        let eligibility = SelectionActionEligibility {
            count: selection["count"].as_u64().unwrap() as usize,
            locked: flag("locked"),
            same_parent: flag("sameParent"),
            convertible_shapes: flag("convertibleShapes"),
            ungroupable_groups: flag("ungroupableGroups"),
            complete: flag("complete"),
            arrangement_count: selection["arrangementCount"].as_u64().unwrap() as usize,
            arrangeable: flag("arrangeable"),
            geometric: flag("geometric"),
            boolean_combinable: selection["booleanCombinable"].as_bool().unwrap_or(false),
            paths: flag("paths"),
            outlinable: selection["outlinable"].as_bool().unwrap_or(false),
            booleans: selection["booleans"].as_bool().unwrap_or(false),
            attachable: selection["attachable"].as_bool().unwrap_or(false),
            detachable: selection["detachable"].as_bool().unwrap_or(false),
            maskable: selection["maskable"].as_bool().unwrap_or(false),
            masked: selection["masked"].as_bool().unwrap_or(false),
            replaceable_image: selection["replaceableImage"].as_bool().unwrap_or(false),
        };
        let expected: Vec<Vec<String>> = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(menu_groups(&eligibility, case["owns"].as_bool().unwrap()), expected, "{}", case["name"]);
    }
}
