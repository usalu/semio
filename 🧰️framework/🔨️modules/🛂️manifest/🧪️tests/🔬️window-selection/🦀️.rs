//! 🎯️ Window selection over the language-agnostic `🧫️fixtures/🎯️window-selection.json` the renderer's `resolveWindowActions` answers too: a window kind that declares no interaction domain has no selection and is offered none of the six framework interaction verbs.

use super::*;
use crate::testkit::app_with;
use semio_framework_manifest_actions::{ActionDefinition, ActionKind};

fn kind_of(name: &str) -> ActionKind {
    match name {
        "interaction" => ActionKind::Interaction,
        "clipboard" => ActionKind::Clipboard,
        _ => ActionKind::View,
    }
}

fn actions(rows: &serde_json::Value) -> Vec<ActionDefinition> {
    rows.as_array().expect("action rows").iter().map(|row| ActionDefinition::new_catalog(row["id"].as_str().expect("id"), LocalizedLabel::data("Row"), kind_of(row["kind"].as_str().expect("kind")))).collect()
}

#[semio_framework_async_macros::async_test]
async fn a_window_kind_without_interactions_is_offered_no_interaction_verb() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎯️window-selection.json")).expect("the window-selection fixture parses");
    let mut app = app_with(vec![], vec![]).await;
    let template = app.window_kinds.first().clone();
    let kinds: Vec<WindowKindDefinition> = fixture["app"]["windowKinds"].as_array().expect("window kinds").iter().map(|row| WindowKindDefinition {
        id: row["id"].as_str().expect("id").into(),
        actions: actions(&row["actions"]),
        interactions: row["interactions"].as_array().expect("interactions").iter().map(|id| InteractionRef::new(id.as_str().expect("interaction id"))).collect(),
        ..template.clone()
    }).collect();
    let mut kinds = kinds.into_iter();
    app.window_kinds = WindowKinds::new(kinds.next().expect("a first window kind"), kinds.collect());
    app.actions = actions(&fixture["app"]["actions"]);
    for window in app.window_kinds.iter() {
        let offered: Vec<&str> = window_kind_actions(&app, window).into_iter().map(|action| action.id.as_str()).collect();
        let mut expected: Vec<&str> = fixture["offered"][window.id.as_str()].as_array().expect("offered").iter().map(|id| id.as_str().expect("id")).collect();
        let mut sorted = offered.clone();
        sorted.sort_unstable();
        expected.sort_unstable();
        assert_eq!(sorted, expected, "{} offers", window.id);
        for id in app.actions.iter().chain(app.window_kinds.iter().flat_map(|kind| kind.actions.iter())).map(|action| action.id.as_str()).chain(["unknownAction"]) {
            let resolved = window_kind_action(&app, window, id);
            let listed = window_kind_actions(&app, window).into_iter().find(|action| action.id == id);
            assert_eq!(resolved.map(std::ptr::from_ref), listed.map(std::ptr::from_ref), "{} resolves {id}", window.id);
            assert_eq!(resolved.is_some(), expected.contains(&id), "{} accepts {id}", window.id);
        }
        assert_eq!(window_kind_has_selection(window), fixture["hasSelection"][window.id.as_str()].as_bool().expect("hasSelection"), "{} has selection", window.id);
        assert_eq!(resolve_window_actions(&app, window).len(), offered.len(), "{} panel", window.id);
    }
    for verb in fixture["verbs"].as_array().expect("verbs") {
        assert!(semio_framework_manifest_actions::InteractionVerb::of_action(verb.as_str().expect("verb")).is_some(), "{verb} is a framework interaction verb");
    }
}
