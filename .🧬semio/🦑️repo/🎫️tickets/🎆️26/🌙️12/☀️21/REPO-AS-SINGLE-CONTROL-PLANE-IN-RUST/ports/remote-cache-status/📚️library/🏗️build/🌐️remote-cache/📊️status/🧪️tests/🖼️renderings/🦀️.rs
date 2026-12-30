//! ⚖️ The shared rendering cases against the native renderings.
use super::*;

#[test]
fn every_tool_renders_as_the_shared_cases_say() {
    let fixture = json::parse_bytes(include_bytes!("🔣️cases.json"), JsonMemberPolicy::Reject).expect("cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let binding = Binding { contract: &case["contract"], token: case["token"].as_bool() == Some(true), signed: case["signed"].as_bool() == Some(true) };
        for (tool, _, _, render) in TOOLS {
            let mut expected = case["renderings"][tool].clone();
            if cfg!(windows) {
                expected = json::parse_bytes(json::to_string(&expected).replace("<tmp>/remote-cache-credentials.sh", "<tmp>\\\\remote-cache-credentials.cmd").as_bytes(), JsonMemberPolicy::Reject).expect("expected");
            }
            assert_eq!(render(&binding), expected, "{} {tool}", case["name"].as_str().unwrap_or_default());
        }
    }
}
