//! 🪟️ XLSX window ownership, bilingual labels and default tabs per dialect and role.

use semio_plugin::AppDefinition;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor;
use semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_viewer;
use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
use semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_viewer;
use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;
use semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_viewer;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use serde_json::Value;
use std::collections::BTreeSet;

type Build = (&'static str, fn() -> AppDefinition, bool);

const BUILDS: [Build; 6] = [
    ("base editor", create_xlsx_editor, true),
    ("strict editor", create_xlsx_strict_editor, true),
    ("transitional editor", create_xlsx_transitional_editor, true),
    ("base viewer", create_xlsx_viewer, false),
    ("strict viewer", create_xlsx_strict_viewer, false),
    ("transitional viewer", create_xlsx_transitional_viewer, false),
];

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn label_of(label: &LocalizedLabel) -> [String; 2] {
    [Locale::En, Locale::De].map(|locale| label.resolve(Terminology::Native, locale).to_string())
}

fn expected_label(row: &Value) -> [&str; 2] {
    [row["label"][0].as_str().unwrap(), row["label"][1].as_str().unwrap()]
}

#[test]
fn window_purposes_and_options_are_localized_in_every_dialect_and_role() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let expected = fixture();
    let windows = expected["windowKinds"].as_array().unwrap();
    let options = expected["windowOptionActions"].as_array().unwrap();
    let purposes: BTreeSet<_> = windows.iter().map(|row| row["purpose"].as_str().unwrap()).collect();
    assert_eq!(purposes.len(), windows.len());

    for (name, build, editable) in BUILDS {
        let app = build();
        let wanted = windows.iter().filter(|row| editable || row["editorOnly"] == false).map(|row| row["id"].as_str().unwrap()).collect::<BTreeSet<_>>();
        let actual = app.window_kinds.iter().map(|window| window.id.as_str()).collect::<BTreeSet<_>>();
        assert_eq!(actual, wanted, "{name}");
        for window in app.window_kinds.iter() {
            let row = windows.iter().find(|row| row["id"] == window.id.as_str()).unwrap();
            assert_eq!(label_of(&window.label), expected_label(row), "{name} {}", window.id);
            let expected_options = options.iter().filter(|row| row["windowKind"] == window.id.as_str()).collect::<Vec<_>>();
            assert_eq!(window.actions.len(), expected_options.len(), "{name} {}", window.id);
            for row in expected_options {
                let id = row["action"].as_str().unwrap();
                let option = window.actions.iter().find(|action| action.id == id).unwrap_or_else(|| panic!("{name} {} lacks {id}", window.id));
                assert_eq!(option.in_palette, row["inPalette"].as_bool().unwrap(), "{name} {id}");
                assert_eq!(row["kind"], "view");
                assert!(matches!(option.kind, semio_plugin::ActionKind::View), "{name} {id}");
                assert_eq!(row["interactiveJob"], "migrated");
                assert!(matches!(option.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated), "{name} {id}");
                assert_eq!(label_of(&option.label), expected_label(row), "{name} {id}");
                assert!(app.actions.iter().all(|action| action.id != id), "{name} {id}");
                assert!(app.commands.iter().all(|command| command.id != id), "{name} {id}");
            }
        }
    }
}

#[test]
fn source_apply_is_localized_and_the_details_tab_opens_first() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let expected = fixture();
    let path = &expected["advancedPath"];
    let command = path["command"].as_str().unwrap();
    let source = path["windowKind"].as_str().unwrap();
    let details = path["defaultWindowKind"].as_str().unwrap();

    for (name, build, editable) in BUILDS {
        let app = build();
        let commands = app.commands.iter().filter(|entry| entry.id == command).collect::<Vec<_>>();
        assert_eq!(commands.len(), usize::from(editable), "{name} {command}");
        if !editable {
            continue;
        }
        assert!(!commands[0].in_palette, "{name} {command}");
        assert_eq!(label_of(&commands[0].label), expected_label(path), "{name} {command}");

        let layout = serde_json::to_value(app.default_layout.as_ref().unwrap()).unwrap();
        let stacks = layout["root"]["children"].as_array().unwrap();
        let tabs = stacks.iter().filter_map(|stack| stack["children"].as_array().map(|tabs| (stack, tabs))).filter(|(_, tabs)| tabs.iter().any(|tab| tab["windowKindId"] == source)).collect::<Vec<_>>();
        let [(stack, tabs)] = tabs.as_slice() else {
            panic!("{name} must have one Source tab stack");
        };
        let kinds = tabs.iter().map(|tab| tab["windowKindId"].as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(kinds, [details, source], "{name}");
        let first = tabs[0]["instanceId"].as_str().unwrap_or(details);
        assert_eq!(stack["activeWindowId"].as_str().unwrap_or(first), first, "{name}");
    }
}
