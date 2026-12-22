//! 🔬️ The view session laws over the language-agnostic fixture, with the JSON Schema validator as the oracle of the tool shapes.

use crate::view::session::{apply_view_change, default_view, page_verbs};
use semio_os_mcp_schema::schema::{compile_validator, validate, view_apply_input_schema, view_apply_output_schema, view_get_input_schema, view_get_output_schema};
use serde_json::{Value, json};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/view-session.json")).expect("fixture")
}

fn accepts(schema: Value, instance: &Value) -> bool {
    validate(&compile_validator(&schema).expect("schema compiles"), instance).is_ok()
}

#[test]
fn the_default_view_is_the_one_a_shell_opens_first_and_a_real_view_model() {
    let fixture = fixture();
    let view = default_view(&fixture["app"], "de", "native");
    assert_eq!(view, fixture["defaultView"]);
    serde_json::from_value::<semio_framework::ViewModel>(view).expect("the default view decodes as a view model");
}

#[test]
fn host_owned_changes_apply_as_the_fixture_says_or_refuse_whole() {
    let fixture = fixture();
    let view = default_view(&fixture["app"], "de", "native");
    for row in fixture["changes"].as_array().expect("changes") {
        match apply_view_change(&fixture["app"], &view, &row["change"]) {
            Ok((next, changed)) => {
                assert_eq!(json!(changed), row["changed"], "{}", row["id"]);
                for (key, expected) in row["expect"].as_object().expect("expect") {
                    assert_eq!(&next[key], expected, "{} {key}", row["id"]);
                }
            }
            Err(message) => assert!(message.contains(row["error"].as_str().unwrap_or("<no error expected>")), "{}: {message}", row["id"]),
        }
    }
}

#[test]
fn verbs_page_without_silent_truncation() {
    let fixture = fixture();
    let verbs = fixture["verbs"].as_array().expect("verbs");
    for row in fixture["pages"].as_array().expect("pages") {
        let page = page_verbs(verbs, row["query"].as_str(), row["cursor"].as_str(), usize::try_from(row["limit"].as_u64().expect("limit")).expect("limit"));
        let ids: Vec<&Value> = page["items"].as_array().expect("items").iter().map(|verb| &verb["verbId"]).collect();
        assert_eq!(json!(ids), row["items"], "{}", row["id"]);
        assert_eq!((&page["total"], &page["nextCursor"]), (&row["total"], &row["nextCursor"]), "{}", row["id"]);
    }
}

#[test]
fn the_tool_shapes_accept_what_the_tools_take_and_answer() {
    assert!(accepts(view_get_input_schema(), &json!({ "artifactRef": "doc", "locale": "en", "facets": ["selection", "verbs"], "cursor": "50", "limit": 200 })));
    assert!(!accepts(view_get_input_schema(), &json!({ "artifactRef": "doc" })), "no default language");
    assert!(!accepts(view_get_input_schema(), &json!({ "artifactRef": "doc", "locale": "en", "limit": 201 })));
    assert!(accepts(view_apply_input_schema(), &json!({ "artifactRef": "doc", "locale": "de", "tool": null, "verbId": "a.b.c", "input": {} })));
    assert!(!accepts(view_apply_input_schema(), &json!({ "artifactRef": "doc", "locale": "de", "selection": [] })));
    assert!(accepts(view_get_output_schema(), &json!({ "artifactRef": "doc", "pluginId": "p", "appId": "a", "verbs": page_verbs(&[], None, None, 1) })));
    assert!(accepts(view_apply_output_schema(), &json!({ "artifactRef": "doc", "view": {}, "changed": ["tool"], "audience": null, "invocation": null })));
}
