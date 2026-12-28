//! 🧲️ Pane eligibility over the language-agnostic `🧫️fixtures/🧲️pane-eligibility.json` the renderer's `resolveWindowPaneActionsV1` answers too: a History-kind verb and the utility and tool switches are never offered by `resolve_window_actions`, viewers also omit mutations.

use super::*;
use crate::testkit::app_with;
use semio_framework_manifest_actions::{ActionDefinition, ActionKind};

fn kind_of(name: &str) -> ActionKind {
    match name {
        "mutation" => ActionKind::Mutation,
        "history" => ActionKind::History,
        "clipboard" => ActionKind::Clipboard,
        "interaction" => ActionKind::Interaction,
        _ => ActionKind::View,
    }
}

#[semio_framework_async_macros::async_test]
async fn the_pane_offers_exactly_the_eligible_rows_of_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧲️pane-eligibility.json")).expect("the pane-eligibility fixture parses");
    let rows = fixture["rows"].as_array().expect("rows");
    let mut definition = app_with(vec![], vec![]).await;
    definition.actions = rows.iter().map(|row| {
        let id = row["id"].as_str().expect("row id");
        ActionDefinition::new_catalog(id, LocalizedLabel::data(id), kind_of(row["kind"].as_str().expect("row kind"))).with_in_palette(row["inPalette"].as_bool().expect("inPalette"))
    }).collect();
    definition.window_kinds.first_mut().interactions = vec![InteractionRef::new("items")];
    let window = definition.window_kinds.first().clone();
    for role in [AppRole::Editor, AppRole::Viewer] {
        definition.role = role;
        let offered: Vec<&str> = resolve_window_actions(&definition, &window).into_iter().map(|action| action.id.as_str()).collect();
        for row in rows {
            let id = row["id"].as_str().expect("row id");
            let eligible = row["eligible"].as_bool().expect("eligible");
            let expected = if role == AppRole::Viewer { row["viewerEligible"].as_bool().unwrap_or(eligible) } else { eligible };
            assert_eq!(offered.contains(&id), expected, "{role:?} {id}");
        }
    }
}
