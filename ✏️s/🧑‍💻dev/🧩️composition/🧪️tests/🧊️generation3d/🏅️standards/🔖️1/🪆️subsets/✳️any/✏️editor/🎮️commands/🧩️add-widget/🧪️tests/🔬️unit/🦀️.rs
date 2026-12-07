use super::*;
use crate::editor_domain::editor_laws::context;
use semio_framework_test_fixtures::repo_text;
use semio_s_artifact_procedural_3d_editor::Generation3dCommand;
use semio_plugin::{ArtifactEditor, PluginApp};

fn fixture() -> serde_json::Value {
    serde_json::from_str(repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧩️add-widget/🧪️tests/🧫️fixtures/🔣️.json")).expect("creation fixture")
}

fn payload(value: &serde_json::Value) -> AddWidget {
    AddWidget {
        kind: value["kind"].as_str().unwrap().into(),
        neuron_kind: value["neuronKind"].as_str().map(String::from),
        format: value["format"].as_str().map(String::from),
        action: value["action"].as_str().map(String::from),
        x: value["x"].as_f64(),
        y: value["y"].as_f64(),
        source_widget: value["sourceWidget"].as_str().map(String::from),
        source_port: value["sourcePort"].as_str().map(String::from),
        target_port: value["targetPort"].as_str().map(String::from),
        source_revision: value["sourceRevision"].as_str().map(String::from),
    }
}



#[semio_framework_async_macros::async_test]
async fn catalogue_descriptors_survive_action_decode_and_retained_publication() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = context::app().await;
    for value in fixture()["valid"].as_array().unwrap() {
        let args: semio_framework_value::DslValue = value.clone().into();
        let before = context::snapshot(&app).host_snapshot.widgets.len();
        let command = semio_s_artifact_procedural_3d_editor::Generation3dPlayApp::command_from_action("addWidget", &mut Some((args).clone()), &mut None).expect("command");
        let Generation3dCommand::AddWidget(decoded) = &command else { panic!("add widget command") };
        assert_eq!(decoded, &payload(value));
        context::dispatch(&mut app, command).await;
        let after = context::snapshot(&app);
        assert_eq!(after.host_snapshot.widgets.len(), before + 1);
        let widget = after.host_snapshot.widgets.last().unwrap();
        match widget {
            semio_framework_artifact_flow_flow::Widget::Neuron { neuron_kind, .. } => assert_eq!(neuron_kind, value["neuronKind"].as_str().unwrap()),
            semio_framework_artifact_flow_flow::Widget::OutputExport { format, .. } => assert_eq!(format, value["format"].as_str().unwrap()),
            semio_framework_artifact_flow_flow::Widget::OutputAction { action, .. } => assert_eq!(action, value["action"].as_str().unwrap()),
            _ => {}
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn rejected_creation_returns_a_fault_and_leaves_the_document_unchanged() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = context::app().await;
    let before = context::snapshot(&app);
    let cases = fixture();
    for value in cases["invalid"].as_array().unwrap().iter().chain(cases["unsupportedOperators"].as_array().unwrap()) {
        let args: semio_framework_value::DslValue = value.clone().into();
        let command = semio_s_artifact_procedural_3d_editor::Generation3dPlayApp::command_from_action("addWidget", &mut Some((args).clone()), &mut None).expect("decoded");
        let admission = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &semio_plugin::artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        let code = match admission {
            Err(failure) => failure.plain_refusal().expect("creation refusal is a plain fault").code.0.clone(),
            Ok(_) => semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.err().expect("creation must fail").plain_refusal().expect("creation refusal is a plain fault").code.0.clone(),
        };
        assert_eq!(code, fixture()["faultCode"].as_str().unwrap());
        assert_eq!(context::snapshot(&app), before);
    }
}

#[semio_framework_async_macros::async_test]
async fn repeated_automatic_additions_have_separated_rendered_rectangles() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = context::app().await;
    for _ in 0..3 {
        context::dispatch(&mut app, Generation3dCommand::AddWidget(payload(&serde_json::json!({"kind":"inputNote"})))).await;
    }
    let snapshot = context::snapshot(&app);
    with_host(&snapshot.host_snapshot, |host| {
        let nodes = &host.dag.graph.host_snapshot.nodes;
        for node in nodes.iter().rev().take(3) {
            for other in nodes.iter().filter(|other| other.id != node.id) {
                assert!((node.x - other.x).abs() >= (node.width + other.width) / 2.0 + AUTOMATIC_GAP || (node.y - other.y).abs() >= (node.height + other.height) / 2.0 + AUTOMATIC_GAP, "{} overlaps {}", node.id, other.id);
            }
        }
    }).expect("the evaluation host binds its snapshot");
}

#[semio_framework_async_macros::async_test]
async fn automatic_addition_undo_redo_restores_both_content_and_position() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = context::app().await;
    let before = context::snapshot(&app);
    context::dispatch(&mut app, Generation3dCommand::AddWidget(payload(&serde_json::json!({"kind":"inputNote"})))).await;
    let after = context::snapshot(&app);
    assert_eq!(after.host_snapshot.widgets.len(), before.host_snapshot.widgets.len() + 1);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "undo", 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(context::snapshot(&app), before);
    semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, "redo", 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(context::snapshot(&app), after);
}
