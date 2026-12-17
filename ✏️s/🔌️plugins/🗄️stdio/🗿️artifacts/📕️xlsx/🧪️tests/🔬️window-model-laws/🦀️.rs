//! 🪟️ The XLSX window model laws: one purpose per window kind (or a dispositioned exception), the worksheet pin is a window option and never a command, the raw source Apply is a documented advanced path, and every declared label speaks English and German. The expectations live in the language-agnostic `🔣️.json` next to this file; `SEMIO_XLSX_WINDOW_MODEL_RECORD=<file>` writes the observed model for a review.

use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor;
use semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_viewer;
use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
use semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_viewer;
use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;
use semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_viewer;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use serde_json::{json, Value};
use std::collections::BTreeSet;

const FIXTURE: &str = include_str!("🔣️.json");

type Build = (&'static str, fn() -> semio_plugin::AppDefinition, bool);

fn builds() -> [Build; 6] {
    [
        ("base editor", create_xlsx_editor, true),
        ("strict editor", create_xlsx_strict_editor, true),
        ("transitional editor", create_xlsx_transitional_editor, true),
        ("base viewer", create_xlsx_viewer, false),
        ("strict viewer", create_xlsx_strict_viewer, false),
        ("transitional viewer", create_xlsx_transitional_viewer, false),
    ]
}

fn spelled(label: &LocalizedLabel) -> (String, String) {
    (label.resolve(Terminology::Native, Locale::En).to_string(), label.resolve(Terminology::Native, Locale::De).to_string())
}

/// 🔎️ Everything the laws read of one definition: window kinds with their owned actions, app actions, commands, labels and the stacks of the default layout.
fn observe(definition: &semio_plugin::AppDefinition) -> Value {
    let mut labels = vec![json!({"scope": "app", "id": definition.id, "label": spelled(&definition.label)})];
    let mut push = |scope: &str, id: &str, label: &LocalizedLabel| labels.push(json!({"scope": scope, "id": id, "label": spelled(label)}));
    definition.modes.iter().for_each(|mode| push("mode", &mode.id, &mode.label));
    definition.window_kinds.iter().for_each(|window| {
        push("windowKind", &window.id, &window.label);
        window.actions.iter().for_each(|action| push("windowAction", &format!("{}/{}", window.id, action.id), &action.label));
    });
    definition.actions.iter().for_each(|action| push("action", &action.id, &action.label));
    definition.commands.iter().for_each(|command| push("command", &command.id, &command.label));
    definition.tools.iter().chain(definition.scopes.ambient_tools.iter()).for_each(|tool| push("tool", &tool.id, &tool.label));
    definition.utilities.iter().for_each(|utility| push("utility", &utility.id, &utility.label));
    definition.interactions.iter().for_each(|interaction| {
        push("interaction", &interaction.id, &interaction.label);
        interaction.granularities.iter().for_each(|granularity| push("granularity", &format!("{}/{}", interaction.id, granularity.id), &granularity.label));
    });
    let window_kinds: Vec<Value> = definition.window_kinds.iter().map(|window| json!({
        "id": window.id,
        "bodyKey": window.body_key,
        "interactions": window.interactions.iter().map(|reference| serde_json::to_value(reference).unwrap()).collect::<Vec<_>>(),
        "actions": window.actions.iter().map(|action| json!({"id": action.id, "kind": format!("{:?}", action.kind), "inPalette": action.in_palette})).collect::<Vec<_>>(),
    })).collect();
    json!({
        "windowKinds": window_kinds,
        "appActions": definition.actions.iter().map(|action| action.id.clone()).collect::<Vec<_>>(),
        "commands": definition.commands.iter().map(|command| json!({"id": command.id, "inPalette": command.in_palette})).collect::<Vec<_>>(),
        "layout": serde_json::to_value(&definition.default_layout).unwrap(),
        "labels": labels,
    })
}

fn observed_all() -> Vec<(&'static str, bool, Value)> {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    builds().into_iter().map(|(name, build, editable)| (name, editable, observe(&build()))).collect()
}

fn fixture() -> Value {
    serde_json::from_str(FIXTURE).expect("a third-party JSON parser reads the window model fixture")
}

fn ids<'a>(rows: &'a [Value], key: &str) -> BTreeSet<&'a str> {
    rows.iter().map(|row| row[key].as_str().expect("a string id")).collect()
}

fn stacks_containing<'a>(node: &'a Value, kind: &str, found: &mut Vec<&'a Value>) {
    match node {
        Value::Object(map) => {
            if map.get("children").and_then(Value::as_array).is_some_and(|children| children.iter().any(|child| child["windowKindId"] == kind)) { found.push(node) }
            map.values().for_each(|value| stacks_containing(value, kind, found));
        }
        Value::Array(items) => items.iter().for_each(|item| stacks_containing(item, kind, found)),
        _ => {}
    }
}

#[test]
fn the_observed_model_can_be_recorded_for_review() {
    let Some(path) = std::env::var_os("SEMIO_XLSX_WINDOW_MODEL_RECORD") else { return };
    let model: serde_json::Map<String, Value> = observed_all().into_iter().map(|(name, _, value)| (name.to_string(), value)).collect();
    std::fs::write(path, serde_json::to_string_pretty(&Value::Object(model)).unwrap()).unwrap();
}

#[test]
fn every_window_kind_has_exactly_one_declared_purpose_or_a_dispositioned_exception() {
    let expected = fixture();
    let purposes = expected["windowKinds"].as_array().unwrap();
    assert_eq!(purposes.iter().map(|row| row["purpose"].as_str().unwrap()).collect::<BTreeSet<_>>().len(), purposes.len(), "purposes are distinct, so no two window kinds share one");
    for row in purposes {
        assert!(!row["purpose"].as_str().unwrap().is_empty(), "{row}");
        if let Some(exception) = row.get("exception") {
            for key in ["audit", "severity", "reason"] { assert!(!exception[key].as_str().unwrap_or("").is_empty(), "the exception of {} names its {key}", row["id"]) }
        }
    }
    for (name, editable, model) in observed_all() {
        let declared = model["windowKinds"].as_array().unwrap();
        let declared_ids = ids(declared, "id");
        let known = ids(purposes, "id");
        assert!(declared_ids.is_subset(&known), "{name} declares a window kind with no purpose: {:?}", declared_ids.difference(&known).collect::<Vec<_>>());
        let required: BTreeSet<&str> = purposes.iter().filter(|row| !row["editorOnly"].as_bool().unwrap() || editable).map(|row| row["id"].as_str().unwrap()).collect();
        assert_eq!(declared_ids.iter().filter(|id| required.contains(*id)).count(), required.len(), "{name} lacks window kinds {:?}", required.difference(&declared_ids).collect::<Vec<_>>());
        if !editable {
            for row in purposes.iter().filter(|row| row["editorOnly"].as_bool().unwrap()) { assert!(!declared_ids.contains(row["id"].as_str().unwrap()), "{name} {}", row["id"]) }
        }
        for window in declared {
            let row = purposes.iter().find(|row| row["id"] == window["id"]).unwrap();
            let allowed: BTreeSet<&str> = row["ownedActions"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
            let owned: BTreeSet<&str> = window["actions"].as_array().unwrap().iter().map(|action| action["id"].as_str().unwrap()).collect();
            assert!(owned.is_subset(&allowed), "{name} {} owns actions beyond its purpose: {:?}", window["id"], owned.difference(&allowed).collect::<Vec<_>>());
        }
    }
}

#[test]
fn the_worksheet_pin_is_a_window_option_and_never_a_palette_command() {
    let expected = fixture();
    for option in expected["windowOptionActions"].as_array().unwrap() {
        let (action, owner) = (option["action"].as_str().unwrap(), option["windowKind"].as_str().unwrap());
        for (name, editable, model) in observed_all() {
            assert!(!model["appActions"].as_array().unwrap().iter().any(|id| id == action), "{name}: {action} is declared by no app roster");
            assert!(!model["commands"].as_array().unwrap().iter().any(|command| command["id"] == action), "{name}: {action} is no command");
            let owners: Vec<&str> = model["windowKinds"].as_array().unwrap().iter().filter(|window| window["actions"].as_array().unwrap().iter().any(|candidate| candidate["id"] == action)).map(|window| window["id"].as_str().unwrap()).collect();
            if editable {
                assert_eq!(owners, [owner], "{name}: exactly the {owner} window kind owns {action}");
                let declared = model["windowKinds"].as_array().unwrap().iter().find(|window| window["id"] == owner).unwrap()["actions"].as_array().unwrap().iter().find(|candidate| candidate["id"] == action).unwrap().clone();
                assert_eq!(declared["inPalette"], option["inPalette"], "{name}: {action} stays out of the command palette");
            } else {
                assert!(owners.is_empty(), "{name}: a read-only viewer owns no worksheet pin writer");
            }
        }
    }
}

#[test]
fn raw_source_apply_is_a_documented_advanced_path_of_the_editors_only() {
    let expected = fixture();
    let path = &expected["advancedPath"];
    assert!(!path["documentation"].as_str().unwrap().is_empty() && !path["audit"].as_str().unwrap().is_empty());
    let (window, command, after) = (path["windowKind"].as_str().unwrap(), path["command"].as_str().unwrap(), path["afterWindowKind"].as_str().unwrap());
    for (name, editable, model) in observed_all() {
        let declared = model["commands"].as_array().unwrap().iter().filter(|candidate| candidate["id"] == command).collect::<Vec<_>>();
        let present = model["windowKinds"].as_array().unwrap().iter().any(|candidate| candidate["id"] == window);
        if !editable {
            assert!(declared.is_empty(), "{name}: a viewer declares no {command}");
            continue;
        }
        assert!(present, "{name}: the source window exists");
        assert_eq!(declared.len(), 1, "{name}: exactly one {command}");
        assert_eq!(declared[0]["inPalette"], false, "{name}: {command} is no palette command; only the source window applies it");
        let mut stacks = Vec::new();
        stacks_containing(&model["layout"], window, &mut stacks);
        assert_eq!(stacks.len(), 1, "{name}: the source window sits in exactly one stack");
        let tabs: Vec<&str> = stacks[0]["children"].as_array().unwrap().iter().map(|child| child["windowKindId"].as_str().unwrap()).collect();
        let (source, details) = (tabs.iter().position(|kind| *kind == window).unwrap(), tabs.iter().position(|kind| *kind == after).expect("the details window shares the stack"));
        assert!(details < source, "{name}: the source tab sits behind details ({tabs:?})");
        assert_ne!(stacks[0]["activeWindowId"].as_str(), Some(window), "{name}: the source window is never the one a stack opens on");
    }
}

#[test]
fn every_declared_label_speaks_english_and_german() {
    let expected = fixture();
    let identical: BTreeSet<&str> = expected["identicalInBothLanguages"].as_array().unwrap().iter().map(|text| text.as_str().unwrap()).collect();
    let pinned = expected["labels"].as_array().unwrap();
    for (name, _, model) in observed_all() {
        for label in model["labels"].as_array().unwrap() {
            let (scope, id) = (label["scope"].as_str().unwrap(), label["id"].as_str().unwrap());
            let (en, de) = (label["label"][0].as_str().unwrap(), label["label"][1].as_str().unwrap());
            assert!(!en.trim().is_empty() && !de.trim().is_empty(), "{name} {scope} {id}: a label needs English and German text");
            assert!(en != de || identical.contains(en), "{name} {scope} {id}: {en:?} has no German translation");
        }
        for pin in pinned {
            let found = model["labels"].as_array().unwrap().iter().find(|label| label["scope"] == pin["scope"] && label["id"] == pin["id"]);
            if let Some(found) = found { assert_eq!((found["label"][0].as_str().unwrap(), found["label"][1].as_str().unwrap()), (pin["en"].as_str().unwrap(), pin["de"].as_str().unwrap()), "{name} {} {}", pin["scope"], pin["id"]) }
            else { assert!(pin["editorOnly"].as_bool().unwrap_or(false) || pin["optionalInViewer"].as_bool().unwrap_or(false), "{name} declares no {} {}", pin["scope"], pin["id"]) }
        }
    }
}
