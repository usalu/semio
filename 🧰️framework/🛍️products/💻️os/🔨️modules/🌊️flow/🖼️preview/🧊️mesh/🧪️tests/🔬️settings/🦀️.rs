use super::*;
use semio_framework_pack_json::JsonMemberPolicy;

#[test]
fn display_and_quality_settings_follow_the_shared_cases() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../🧫️fixtures/🎚️settings/🔣️.json"), JsonMemberPolicy::Reject).unwrap();
    let text = |value: &semio_framework_pack_json::Value, key: &str| value.get(key).unwrap().as_str().unwrap().to_string();
    for case in fixture.get("displays").unwrap().as_array().unwrap() {
        assert_eq!(preview_show_mode(&text(case, "setting")), text(case, "showMode"));
    }
    for case in fixture.get("qualities").unwrap().as_array().unwrap() {
        let expected = fixture.get("tolerances").unwrap().get(&text(case, "detail")).unwrap().as_f64().unwrap();
        assert_eq!(preview_quality_tolerance(&text(case, "setting"), case.get("moving").unwrap().as_bool().unwrap()), expected);
    }
}
