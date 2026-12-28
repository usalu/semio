use crate::editor::forms::panels::inspection::*;
use semio_plugin::ArtifactEditor;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn inspection_selection_matches_shared_authoring_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🔣️authoring.json")).unwrap();
    let steps: Vec<crate::FormStep> = semio_framework_pack_json::from_json_str(&fixture["steps"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
        let actual = inspection_model(&steps, &selected);
        let oracle: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&actual)).unwrap();
        assert_eq!(oracle, case["expected"], "{}", case["name"]);
    }
}

#[test]
fn inspection_controls_bind_to_real_typed_commands() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🔣️authoring.json")).unwrap();
    let steps: Vec<crate::FormStep> = semio_framework_pack_json::from_json_str(&fixture["steps"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spec = crate::forms_snapshot_with_state(crate::FORMS_DOCUMENT_SCHEMA.into(), "authoring".into(), "1".into(), Some("Authoring".into()), &steps);
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for case in fixture["cases"].as_array().unwrap() {
        let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
        let node = render(&spec, &Default::default(), &selected, &view, &semio_plugin::TreeWindows::for_body(&view, FORMS_PLAY_BODY_INSPECTION)).unwrap();
        let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        let tree: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(text.contains("forms-play-inspector.title"), "{}", case["name"]);
        assert!(assert_bound_commands(&tree) > 0, "{} must expose authoring commands", case["name"]);
    }
}

fn assert_bound_commands(value: &serde_json::Value) -> usize {
    let mut count = 0;
    if let Some(bindings) = value.get("bindings").and_then(serde_json::Value::as_array) {
        for binding in bindings {
            let action = binding["action"]["name"].as_str().expect("a semantic binding must name its action");
            count += 1;
            let mut args = binding["args"].as_object().cloned().unwrap_or_default();
            if binding["trigger"] == "change" || binding["trigger"] == "commit" { args.insert("value".into(), serde_json::json!("Edited")); }
            let args = crate::editor::forms::unit_tests::context::action_args(&serde_json::Value::Object(args));
            crate::editor::forms::FormsPlayApp::command_from_action(action, &mut Some(args), &mut None).unwrap_or_else(|error| panic!("{action}: {}", error.message));
        }
    }
    match value {
        serde_json::Value::Array(items) => count += items.iter().map(assert_bound_commands).sum::<usize>(),
        serde_json::Value::Object(entries) => count += entries.values().map(assert_bound_commands).sum::<usize>(),
        _ => {}
    }
    count
}

#[test]
fn choice_and_vector_rows_are_titled_by_their_labels() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️row-titles.json")).unwrap();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = crate::editor::forms::terminology::forms_play_labels(&view);
    let question: crate::FormQuestion = semio_framework_pack_json::from_json_str(r#"{"id":"q","label":"Q","kind":"single"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let (stored, label) = (row["stored"].as_str().unwrap(), row["label"].as_str());
        let node = if row["kind"] == "option" {
            controls::option_row(&question, &crate::playbook::PlaybookBlockOption { value: stored.into(), label: label.unwrap().into(), src: None }, labels)
        } else {
            controls::vector_row(&question, &crate::playbook::PlaybookVectorField { key: stored.into(), label: label.map(str::to_string), value: None }, labels)
        }
        .unwrap();
        let tree: serde_json::Value = serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap()).unwrap();
        assert_eq!(tree["component"]["label"], row["title"], "{}", row["name"]);
        assert_eq!(tree["component"]["description"], row["hint"], "{}", row["name"]);
    }
}

#[test]
fn numeric_default_control_keeps_authored_integer_text() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let question: crate::FormQuestion = semio_framework_pack_json::from_json_str(r#"{"id":"q","label":"Q","kind":"number","default":9007199254740993}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let node = controls::scalar_row(&question, &["q".into()], "default", &view, &Default::default()).unwrap();
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    assert!(output.contains(r#""value":"9007199254740993""#), "{output}");
    assert!(output.contains(r#""commit":"numberText""#), "{output}");
}

#[test]
fn oversized_choice_text_is_safe_in_the_inspector() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️choice-bounds.json")).unwrap();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = crate::editor::forms::terminology::forms_play_labels(&view);
    for case in fixture["cases"].as_array().unwrap() {
        let value = case["valueUnit"].as_str().unwrap().repeat(case["valueRepeat"].as_u64().unwrap() as usize);
        let label = case["labelUnit"].as_str().unwrap().repeat(case["labelRepeat"].as_u64().unwrap() as usize);
        let option = crate::playbook::PlaybookBlockOption { value: value.clone(), label: label.clone(), src: None };
        let mut question: crate::FormQuestion = semio_framework_pack_json::from_json_str(r#"{"id":"q","label":"Q","kind":"single"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        question.options = Some(vec![option.clone()]);
        let node = controls::option_row(&question, &option, labels).unwrap_or_else(|error| panic!("{}: {}", case["id"], error.message));
        let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        let tree: serde_json::Value = serde_json::from_str(&output).unwrap();
        let id = if case["overflowId"].as_bool().unwrap() { "forms-play-inspector.oversized-option.0".to_owned() } else { format!("forms-play-inspector.option.{value}") };
        assert_eq!(output.contains(&format!("{id}.value.control")), case["valueEditable"].as_bool().unwrap(), "{}", case["id"]);
        assert_eq!(output.contains(&format!("{id}.label.control")), case["labelEditable"].as_bool().unwrap(), "{}", case["id"]);
        if case["valueEditable"].as_bool().unwrap() { assert!(assert_bound_commands(&tree) > 0); }
        else { assert_eq!(assert_bound_commands(&tree), 0); }
        assert_eq!(question.options.as_ref().unwrap()[0].value, value);
        assert_eq!(question.options.as_ref().unwrap()[0].label, label);
        for field in ["default", "score.correct"] {
            let node = controls::scalar_row(&question, &["q".into()], field, &view, &Default::default()).unwrap();
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
        }
        question.kind = "multi".into();
        let node = controls::scalar_row(&question, &["q".into()], "default", &view, &Default::default()).unwrap();
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    }
}

#[test]
fn oversized_choice_image_can_be_replaced_or_removed() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../🧫️fixtures/🔣️image-source.json")).unwrap();
    let question: crate::FormQuestion = serde_json::from_value(fixture["question"].clone()).unwrap();
    let source = fixture["unit"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap() as usize);
    assert!(source.len() > semio_ui_contract::UI_TEXT_MAX_BYTES);
    let option = crate::playbook::PlaybookBlockOption { value: fixture["option"]["value"].as_str().unwrap().into(), label: fixture["option"]["label"].as_str().unwrap().into(), src: Some(source.clone()) };
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let node = controls::option_row(&question, &option, crate::editor::forms::terminology::forms_play_labels(&view)).unwrap();
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    let tree: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert!(output.contains("forms-play-inspector.option.a.src.remove"));
    assert!(output.contains("Image source is set"));
    assert!(assert_bound_commands(&tree) > 0);
    assert_eq!(option.src.as_deref(), Some(source.as_str()));
    let mut image = question.clone();
    image.kind = "image".into();
    image.src = Some(source);
    let node = controls::scalar_row(&image, &["q".into()], "src", &view, &Default::default()).unwrap();
    let output = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    let tree: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert!(output.contains("forms-play-inspector.question.src.remove"));
    assert!(output.contains("forms-play-inspector.question.src.replace"));
    assert!(output.contains("Image source is set"));
    assert!(assert_bound_commands(&tree) > 0);
    for case in fixture["labels"].as_array().unwrap() {
        let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::parse(case["locale"].as_str().unwrap()).unwrap(), semio_ui_locale::Terminology::Native);
        let labels = crate::editor::forms::terminology::forms_play_labels(&view);
        assert_eq!(labels.remove_image.as_str(), case["image"].as_str().unwrap());
        assert_eq!(labels.remove_source.as_str(), case["source"].as_str().unwrap());
        assert_eq!(labels.image_source_set.as_str(), case["present"].as_str().unwrap());
    }
}
