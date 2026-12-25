use crate::forms_config::FormsConfig;
use crate::FormsSnapshot;
use semio_plugin::SurfaceKind;
use crate::editor::forms::modes::blueprint::windows::builder::*;
use semio_framework_test_fixtures::fixture_text;

#[semio_framework_async_macros::async_test]
async fn block_list_gestures_reach_mounted_document_commands() {
    use crate::editor::forms::{unit_tests::context, FormsCommand, FormsPlayApp};
    use semio_plugin::{artifact_app_laws, ArtifactEditor, PluginApp, ViewModel, ViewWindowInstance};

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🎭️modes/📝️blueprint/🪟️windows/🧱️builder/🧪️tests/🧫️fixtures/🔣️actions.json")).unwrap();
    let steps: Vec<crate::FormStep> = serde_json::from_value(fixture["initial"]["steps"].clone()).unwrap();
    let initial = crate::forms_snapshot_with_state(crate::FORMS_DOCUMENT_SCHEMA.into(), "gestures".into(), "1".into(), None, &steps);
    let mut app = context::forms_app().await;
    context::dispatch(&mut app, FormsCommand::SetSpecJson(crate::editor::forms::commands::set_spec_json::SetSpecJson {
        json: semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&initial)),
    })).await;
    let definition = crate::editor::forms::create_forms_app();
    let view = ViewModel {
        active_mode_id: Some(definition.default_mode_id.clone()),
        window_id: Some("design-test".into()),
        window_instances: vec![ViewWindowInstance { id: "design-test".into(), window_kind_id: FORMS_PLAY_WINDOW_BLUEPRINT.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    for case in fixture["actions"].as_array().unwrap() {
        let action = case["action"].as_str().unwrap();
        let args = context::action_args(&case["args"]);
        let command = FormsPlayApp::command_from_action(action, &mut Some(args.clone()), &mut None).expect("scene gesture decodes");
        assert_eq!(command.command_id(), action, "scene and retained command must share one identity");
        let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), ..artifact_app_laws::meta("local") };
        context::dispatch_command_verb(&mut app, action, Some(args), &meta).await.expect("manifest admits scene gesture");
        context::settle(&mut app).await;
        let snapshot = app.snapshot().unwrap();
        let projected = semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&snapshot.definition));
        let oracle = serde_json::json!({ "steps": snapshot.definition.steps });
        assert_eq!(serde_json::from_str::<serde_json::Value>(&projected).unwrap(), oracle, "independent JSON serializer");
        let kinds: Vec<Vec<&str>> = snapshot.definition.steps.iter().map(|step| step.blocks.iter().map(|question| question.kind.as_str()).collect()).collect();
        assert_eq!(serde_json::to_value(kinds).unwrap(), case["kinds"], "{action} durable effect");
    }
}

#[semio_framework_async_macros::async_test]
async fn renders_blueprint_builder_cards() {
    let spec = FormsSnapshot::default();
    let config = FormsConfig::default();
    let node = render(&spec, &config, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &[], &Default::default()).expect("blueprint surface");
    let semio_ui_contract::Component::Surface(props) = node.component else { panic!("blueprint must render a semantic surface") };
    let scene: semio_ui_scene::BlockListScene = semio_ui_scene::decode(&props).expect("block-list payload");
    let expected = crate::as_playbook_spec(&spec);
    assert_eq!(scene.steps.len(),expected.steps.len());
    for (actual,expected) in scene.steps.iter().zip(&expected.steps) {
        assert_eq!((&actual.id,&actual.title,&actual.description),(&expected.id,&expected.title,&expected.description));
        assert_eq!(actual.blocks.len(),expected.blocks.len());
        for (actual,expected) in actual.blocks.iter().zip(&expected.blocks) { assert_eq!((&actual.id,&actual.label,&actual.kind),(&expected.id,&expected.label,&expected.kind)); }
    }
    assert!(scene.selected_id.is_none());
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_block_list_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, FORMS_PLAY_BODY_BLUEPRINT);
    assert!(matches!(definition.surface_kind, SurfaceKind::BlockList));
}

#[test]
fn blueprint_cards_publish_exact_forms_selection_targets() {
    let spec = crate::standards::v1::subsets::any::io::text::snapshot::default_example_spec();
    let node = render(&spec, &FormsConfig::default(), &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &["name".to_string()], &Default::default()).unwrap();
    let semio_ui_contract::Component::Surface(props) = node.component else { panic!("blueprint surface") };
    let scene: semio_ui_scene::BlockListScene = semio_ui_scene::decode(&props).unwrap();
    assert_eq!(scene.domain_id.as_deref(), Some(crate::editor::forms::support::FORMS_INTERACTION_FIELDS));
    let steps: serde_json::Value = serde_json::to_value(&scene.steps).unwrap();
    assert_eq!(steps[0]["target"], serde_json::json!({ "granularity": "section", "id": "step:contact" }));
    assert_eq!(steps[0]["blocks"][0]["target"], serde_json::json!({ "granularity": "field", "id": "name" }));
    assert_eq!(scene.selected_id.as_deref(), Some("name"));
}

#[semio_framework_async_macros::async_test]
async fn only_the_requested_rows_are_delivered_with_their_badges_and_previews() {
    let spec = crate::standards::v1::subsets::any::io::text::snapshot::default_example_spec();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    let window = transient::FormsBuilderWindowTransient::showing(2, 1);
    let node = render(&spec, &FormsConfig::default(), &view, &[], &window).unwrap();
    let semio_ui_contract::Component::Surface(props) = node.component else { panic!("blueprint surface") };
    let scene: semio_ui_scene::BlockListScene = semio_ui_scene::decode(&props).unwrap();
    assert_eq!(scene.steps.iter().map(|step| step.blocks.len()).sum::<usize>(), 1);
    assert_eq!(scene.steps[0].block_offset, Some(1));
    assert_eq!(scene.steps[0].block_count, Some(spec.definition.steps[0].blocks.len() as u32));
    assert!(scene.steps[0].blocks[0].preview.is_some());
    assert!(scene.commands.iter().flatten().any(|command| command == "moveBlocks"));
    assert!(scene.palette.iter().all(|entry| entry.group.is_some()));
}

#[test]
fn every_block_list_host_event_becomes_its_forms_command() {
    use semio_plugin::ArtifactEditor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️events.json")).unwrap();
    for event in fixture["events"].as_array().unwrap() {
        let action = event["action"].as_str().unwrap();
        let mut args = Some(semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&event["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let command = crate::editor::forms::FormsPlayApp::command_from_action(action, &mut args, &mut None).unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        assert_eq!(command.command_id(), action);
    }
}
