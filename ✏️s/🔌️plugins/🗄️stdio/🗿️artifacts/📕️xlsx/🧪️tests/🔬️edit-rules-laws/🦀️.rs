//! 🧪️ The xlsx editor mutation rules as an integration target over the artifact's public API.

extern crate semio_os_kernel as protocol;

#[path = "../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧭️edit-rules/🧪️tests/🦀️.rs"]
mod edit_rules_tests;

use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor;
use semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_viewer;
use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
use semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_viewer;
use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;
use semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_viewer;

#[test]
fn workbook_commands_and_grid_actions_are_owned_by_the_same_surfaces_in_every_dialect_and_role() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let workbook: serde_json::Value = serde_json::from_str(include_str!("../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🧫️fixtures/workbook-commands.json")).unwrap();
    let windows: serde_json::Value = serde_json::from_str(include_str!("../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/worksheet-selection.json")).unwrap();
    let builds: [(fn() -> semio_plugin::AppDefinition, bool); 6] = [
        (create_xlsx_editor, true),
        (create_xlsx_strict_editor, true),
        (create_xlsx_transitional_editor, true),
        (create_xlsx_viewer, false),
        (create_xlsx_strict_viewer, false),
        (create_xlsx_transitional_viewer, false),
    ];
    let grid = windows["grid"].as_str().unwrap();
    let navigator = windows["navigator"].as_str().unwrap();
    assert_ne!(grid, navigator);
    let commands = workbook.as_array().unwrap().iter().map(|row| row["action"].as_str().unwrap()).collect::<std::collections::BTreeSet<_>>();
    for (build, editable) in builds {
        let definition = build();
        for id in [grid, navigator] {
            assert_eq!(definition.window_kinds.iter().filter(|window| window.id == id).count(), 1);
        }
        for id in &commands {
            assert_eq!(definition.commands.iter().filter(|command| command.id == *id).count(), if editable { 1 } else { 0 }, "{id}");
            assert!(definition.window_kinds.iter().all(|window| window.actions.iter().all(|action| action.id != *id)), "{id}");
        }
        for id in windows["cellCommands"].as_array().unwrap().iter().map(|command| command.as_str().unwrap()) {
            assert_eq!(definition.commands.iter().filter(|command| command.id == id).count(), if editable { 1 } else { 0 }, "{id}");
            assert!(definition.window_kinds.iter().all(|window| window.actions.iter().all(|action| action.id != id)), "{id}");
        }
        for id in windows["gridOptions"].as_array().unwrap().iter().map(|option| option.as_str().unwrap()) {
            assert!(definition.commands.iter().all(|command| command.id != id), "{id}");
            let owners: Vec<_> = definition.window_kinds.iter()
                .filter(|window| window.actions.iter().any(|action| action.id == id))
                .map(|window| window.id.as_str())
                .collect();
            assert_eq!(owners, vec![grid], "{id}");
        }
    }
}
