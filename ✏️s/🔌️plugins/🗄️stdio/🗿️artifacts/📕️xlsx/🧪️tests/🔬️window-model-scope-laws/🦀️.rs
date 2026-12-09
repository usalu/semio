//! 🧭️ Every XLSX interaction domain and custom panel tab fills exactly one window-model slot, in every dialect and role, as declared by the language-agnostic `🔣️.json` next to this file.

use semio_plugin::{InteractionOwner, PanelSlot};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor;
use semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_viewer;
use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
use semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_viewer;
use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;
use semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_viewer;

fn owner(value: &serde_json::Value) -> InteractionOwner {
    let id = value["id"].as_str().unwrap().to_string();
    match value["kind"].as_str().unwrap() {
        "tool" => InteractionOwner::Tool(id),
        _ => InteractionOwner::Utility(id),
    }
}

fn slot(value: &serde_json::Value) -> PanelSlot {
    match value["kind"].as_str().unwrap() {
        "tool" => PanelSlot::Tool(value["id"].as_str().unwrap().to_string()),
        _ => PanelSlot::Status,
    }
}

#[test]
fn every_dialect_and_role_declares_each_interaction_and_panel_in_exactly_one_slot() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let expected: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let builds: [(&str, fn() -> semio_plugin::AppDefinition, bool); 6] = [
        ("base editor", create_xlsx_editor, true),
        ("strict editor", create_xlsx_strict_editor, true),
        ("transitional editor", create_xlsx_transitional_editor, true),
        ("base viewer", create_xlsx_viewer, false),
        ("strict viewer", create_xlsx_strict_viewer, false),
        ("transitional viewer", create_xlsx_transitional_viewer, false),
    ];
    for (name, build, editable) in builds {
        let definition = build();
        assert_eq!(definition.scope_violations(), Vec::new(), "{name}");
        for row in expected["interactionOwners"].as_array().unwrap() {
            let id = row["interaction"].as_str().unwrap();
            let present = definition.interactions.iter().any(|interaction| interaction.id == id);
            let owners: Vec<_> = definition.scopes.interaction_owners.iter().filter(|entry| entry.interaction_id == id).map(|entry| entry.owner.clone()).collect();
            if row["editorOnly"].as_bool().unwrap() && !editable {
                assert!(!present && owners.is_empty(), "{name} {id}");
            } else {
                assert!(present, "{name} {id}");
                assert_eq!(owners, vec![owner(&row["owner"])], "{name} {id}");
            }
        }
        for row in expected["panelSlots"].as_array().unwrap() {
            let id = row["panel"].as_str().unwrap();
            let present = definition.panel_tabs.iter().any(|tab| tab.id() == id);
            let slots: Vec<_> = definition.scopes.panel_slots.iter().filter(|entry| entry.panel_tab_id == id).map(|entry| entry.slot.clone()).collect();
            if row["editorOnly"].as_bool().unwrap() && !editable {
                assert!(!present && slots.is_empty(), "{name} {id}");
            } else {
                assert!(present, "{name} {id}");
                assert_eq!(slots, vec![slot(&row["slot"])], "{name} {id}");
            }
        }
        for id in expected["ambientTools"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()) {
            let used = definition.scopes.ambient_tools.iter().any(|tool| tool.id == id);
            let editor_only = expected["interactionOwners"].as_array().unwrap().iter().any(|row| row["owner"]["id"] == id && row["editorOnly"].as_bool().unwrap());
            assert_eq!(used, editable || !editor_only, "{name} {id}");
            assert!(definition.modes.iter().all(|mode| mode.tools.iter().all(|tool| tool.as_str() != id)), "{name} {id} is ambient, so no mode lists it");
            assert!(definition.tools.iter().all(|tool| tool.id != id), "{name} {id}");
        }
    }
}
