//! ⌨️ Neutral shortcut-catalogue cases, shared with `🟦️.ts`.

use super::*;

#[semio_framework_async_macros::async_test]
async fn addressed_activations_keep_the_dispatched_override_key() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/addressed-activation.json")).unwrap();
    let app = crate::testkit::app_with(Vec::new(), Vec::new()).await;
    for row in rows.as_array().unwrap() {
        let action = row["action"].as_str().unwrap();
        let args = DslValue::object(row["args"].as_object().unwrap().iter().map(|(key, value)| (key.clone(), DslValue::String(value.as_str().unwrap().to_string()))));
        let shortcut = action_row(&app, action, Some(&args), "p");
        assert_eq!(shortcut.control_id, row["expected"].as_str().unwrap());
        assert_eq!(shortcut.control_id, keybinding_control_id(action, Some(&args)));
    }
}

#[test]
fn control_ids_chords_and_conflicts_follow_the_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    for row in fixture["controlIds"].as_array().unwrap() {
        let args = row["args"].as_object().map(|args| DslValue::object(args.iter().map(|(name, value)| (name.clone(), value.as_str().map_or_else(|| DslValue::float(0.0), |value| DslValue::String(value.to_string()))))));
        assert_eq!(keybinding_control_id(&text(&row["action"]), args.as_ref()), text(&row["expected"]));
    }
    for row in fixture["chords"].as_array().unwrap() {
        assert_eq!(canonical_shortcut_chord(&text(&row["chord"]), row["apple"].as_bool().unwrap()), text(&row["expected"]));
    }
    let listed: Vec<ShortcutRow> = fixture["overview"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let topic = match row["topic"].as_str().unwrap() {
                "tools" => ShortcutTopic::Tools,
                "edit" => ShortcutTopic::Edit,
                "view" => ShortcutTopic::View,
                _ => ShortcutTopic::Application,
            };
            ShortcutRow { control_id: text(&row["controlId"]), label: LocalizedLabel::native(row["en"].as_str().unwrap(), row["de"].as_str().unwrap()), keys: text(&row["keys"]), topic, scope: ShortcutScope::App, yields: false, contexts: BTreeSet::new() }
        })
        .collect();
    for case in fixture["overview"]["cases"].as_array().unwrap() {
        let locale = if case["locale"] == "de" { Locale::De } else { Locale::En };
        let found: Vec<serde_json::Value> = shortcut_overview(&listed, &text(&case["query"]), Terminology::Native, locale)
            .into_iter()
            .map(|(topic, rows)| serde_json::json!([format!("{topic:?}").to_lowercase(), rows.iter().map(|row| row.control_id.clone()).collect::<Vec<_>>()]))
            .collect();
        assert_eq!(serde_json::Value::Array(found), case["expected"], "{}", case["query"]);
    }
    for case in fixture["conflicts"].as_array().unwrap() {
        let rows: Vec<ShortcutRow> = case["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| ShortcutRow {
                control_id: text(&row["controlId"]),
                label: LocalizedLabel::data(text(&row["controlId"])),
                keys: text(&row["keys"]),
                topic: ShortcutTopic::Edit,
                scope: if row["scope"] == "shell" { ShortcutScope::Shell } else { ShortcutScope::App },
                yields: row["yields"].as_bool().unwrap_or(false),
                contexts: row["contexts"].as_array().into_iter().flatten().map(text).collect(),
            })
            .collect();
        let found: Vec<serde_json::Value> = shortcut_conflicts(&rows, case["apple"].as_bool().unwrap()).into_iter().map(|conflict| serde_json::json!({ "chord": conflict.chord, "first": conflict.first, "second": conflict.second })).collect();
        assert_eq!(serde_json::Value::Array(found), case["expected"], "{}", case["name"]);
    }
}

#[test]
fn an_apps_declared_find_and_the_shell_chord_that_yields_to_it_follow_the_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    for row in fixture["appFind"]["declarations"].as_array().unwrap() {
        let args = DslValue::object(row["args"].as_object().unwrap().iter().map(|(name, value)| (name.clone(), DslValue::String(text(value)))));
        let expected = row["expected"].as_object().map(|expected| {
            if expected.contains_key("panelTabId") {
                AppFind::Panel { panel_tab_id: text(&expected["panelTabId"]), field_key: text(&expected["fieldKey"]) }
            } else {
                AppFind::Tool { tool_id: text(&expected["toolId"]), window_kind_id: text(&expected["windowKindId"]), input_id_prefix: text(&expected["inputIdPrefix"]) }
            }
        });
        assert_eq!(app_find(&text(&row["action"]), Some(&args)), expected);
    }
    let map = |value: &serde_json::Value| value.as_object().unwrap().iter().map(|(name, keys)| (name.clone(), text(keys))).collect::<BTreeMap<_, _>>();
    for row in fixture["appFind"]["overrides"].as_array().unwrap() {
        assert_eq!(shell_overrides_for_app(map(&row["user"]), row["declaresFind"].as_bool().unwrap()), map(&row["expected"]));
    }
}
