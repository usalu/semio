use super::{inspected, render, toggled_restriction, Wfc2dInspected};
use crate::editor::wfc2d::collapse_view::collapse_view;
use crate::editor::wfc2d::transient::Wfc2dTransient;
use crate::Wfc2dSnapshot;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔍️inspection.json")).unwrap()
}

fn document() -> Wfc2dSnapshot {
    semio_framework_pack_json::from_json_str(&fixture()["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn ids(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_selection_names_one_subject_with_slots_first() {
    let document = document();
    for case in fixture()["subjects"].as_array().unwrap() {
        let found = match inspected(&document, &ids(&case["selection"])) {
            Wfc2dInspected::Nothing => serde_json::json!(["nothing"]),
            Wfc2dInspected::Slots(slots) => std::iter::once("slots".to_string()).chain(slots).collect(),
            Wfc2dInspected::Edge(id) => serde_json::json!(["edge", id]),
            Wfc2dInspected::Tile(id) => serde_json::json!(["tile", id]),
            Wfc2dInspected::Rule(id) => serde_json::json!(["rule", id]),
        };
        assert_eq!(found, case["subject"], "{}", case["selection"]);
    }
}

#[test]
fn excluding_and_allowing_a_tile_follow_the_portable_rows() {
    let document = document();
    for case in fixture()["toggles"].as_array().unwrap() {
        let (allowed, next) = toggled_restriction(&document, &ids(&case["ids"]), case["tile"].as_str().unwrap());
        assert_eq!(allowed, case["allowed"].as_bool().unwrap(), "{case}");
        assert_eq!(next, ids(&case["next"]), "{case}");
    }
}

#[test]
fn every_subject_renders_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = document();
    let view = collapse_view(&document, &Wfc2dTransient::default(), None);
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        for case in fixture()["subjects"].as_array().unwrap() {
            let view_model = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let tree = render(&document, &view, None, false, &ids(&case["selection"]), &view_model).unwrap_or_else(|error| panic!("{}: {error:?}", case["selection"]));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap();
        }
    }
}

fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"] == key {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find(child, key))
}

fn has_text(value: &serde_json::Value, matches: &dyn Fn(&str) -> bool) -> bool {
    match value {
        serde_json::Value::String(text) => matches(text),
        serde_json::Value::Array(values) => values.iter().any(|value| has_text(value, matches)),
        serde_json::Value::Object(values) => values.values().any(|value| has_text(value, matches)),
        _ => false,
    }
}

#[test]
fn a_neighbour_row_selects_that_slot_through_the_framework_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = document();
    let view = collapse_view(&document, &Wfc2dTransient::default(), None);
    let view_model = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let expected = &fixture()["neighbourRows"];
    let tree = render(&document, &view, None, false, &ids(&expected["selection"]), &view_model).unwrap();
    let tree: serde_json::Value = serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap()).unwrap();
    for row in expected["rows"].as_array().unwrap() {
        let key = format!("wfc-wfc2d-inspector.neighbour.{}", row["edge"].as_str().unwrap());
        let node = find(&tree, &key).unwrap_or_else(|| panic!("no row {key}"));
        let picked = format!("\"id\":\"{}\"", row["selects"].as_str().unwrap());
        assert!(has_text(&node["component"], &|text| text == semio_plugin::INTERACTION_SELECT_ACTION_ID), "{key}: {node}");
        assert!(has_text(&node["component"], &|text| text.contains(&picked)), "{key}: {node}");
    }
}
