//! 🧭️ App scopes over the language-agnostic `🧫️fixtures/🧭️app-scopes.json` the SQLite oracle in `🟦️.ts` answers too: every interaction has exactly one owner slot, every custom panel tab exactly one slot, and no reference dangles.

use super::*;
use crate::testkit::app_with;

fn owner_of(value: &serde_json::Value) -> InteractionOwner {
    let id = value["id"].as_str().expect("owner id").to_string();
    match value["kind"].as_str().expect("owner kind") {
        "tool" => InteractionOwner::Tool(id),
        _ => InteractionOwner::Utility(id),
    }
}

fn slot_of(value: &serde_json::Value) -> PanelSlot {
    match value["kind"].as_str().expect("slot kind") {
        "tool" => PanelSlot::Tool(value["id"].as_str().expect("slot id").to_string()),
        _ => PanelSlot::Status,
    }
}

fn tool(id: &str) -> ToolDefinition {
    ToolDefinition { id: id.into(), label: LocalizedLabel::data(id), icon_id: "pen-tool".into(), keys: None, run: None }
}

fn ids(value: &serde_json::Value, key: &str) -> Vec<String> {
    value[key].as_array().expect(key).iter().map(|id| id.as_str().expect("id").to_string()).collect()
}

#[semio_framework_async_macros::async_test]
async fn every_case_of_the_shared_fixture_reports_exactly_its_violations() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧭️app-scopes.json")).expect("the app-scopes fixture parses");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(cases.len() >= 10);
    for case in cases {
        let mut definition = app_with(vec![], vec![]).await;
        definition.tools = ids(case, "tools").iter().map(|id| tool(id)).collect();
        definition.utilities = ids(case, "utilities").iter().map(|id| UtilityDefinition::new(id.as_str(), LocalizedLabel::data(id), "hand")).collect();
        definition.interactions = ids(case, "interactions")
            .iter()
            .map(|id| InteractionDefinition {
                id: id.clone(),
                label: LocalizedLabel::data(id),
                granularities: vec![semio_framework_interaction::GranularityDefinition { id: "item".into(), label: LocalizedLabel::data("Item"), icon_id: "circle".into() }],
                hierarchy: HierarchyProvider::Flat,
                hover: HoverSpec::default(),
                selection: SelectionSpec { modes: vec![SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
            })
            .collect();
        definition.panel_tabs = case["panels"]
            .as_array()
            .expect("panels")
            .iter()
            .map(|panel| PanelTabDefinition { kind: PanelTabKind::App(panel["id"].as_str().expect("panel id").into()), label: LocalizedLabel::data("Panel"), group: PanelGroup::Workbench, body_key: Some(panel["bodyKey"].as_str().expect("body key").into()), children: Vec::new() })
            .collect();
        definition.scopes = AppScopes {
            ambient_tools: ids(case, "ambientTools").iter().map(|id| tool(id)).collect(),
            interaction_owners: case["interactionOwners"].as_array().expect("owners").iter().map(|entry| InteractionOwnerDefinition { interaction_id: entry["interactionId"].as_str().expect("interaction id").into(), owner: owner_of(&entry["owner"]) }).collect(),
            panel_slots: case["panelSlots"].as_array().expect("slots").iter().map(|entry| PanelSlotDefinition { panel_tab_id: entry["panelTabId"].as_str().expect("panel id").into(), slot: slot_of(&entry["slot"]) }).collect(),
        };
        let mut expected = ids(case, "violations");
        expected.sort();
        let reported: Vec<String> = definition.scope_violations().iter().map(ToString::to_string).collect();
        assert_eq!(reported, expected, "{}", case["name"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn scopes_round_trip_through_the_value_codec_and_stay_out_of_a_scopeless_descriptor() {
    let mut definition = app_with(vec![], vec![]).await;
    assert!(definition.scopes.is_empty());
    let scopeless = ToValue::to_value(&definition);
    assert!(!format!("{scopeless:?}").contains("scopes"));
    definition.scopes.interaction_owners.push(InteractionOwnerDefinition { interaction_id: "cells".into(), owner: InteractionOwner::Tool("selectCells".into()) });
    definition.scopes.panel_slots.push(PanelSlotDefinition { panel_tab_id: "activity".into(), slot: PanelSlot::Status });
    let decoded = <AppDefinition as FromValue>::from_value(ToValue::to_value(&definition)).expect("the scopes decode");
    assert_eq!(decoded.scopes, definition.scopes);
}
