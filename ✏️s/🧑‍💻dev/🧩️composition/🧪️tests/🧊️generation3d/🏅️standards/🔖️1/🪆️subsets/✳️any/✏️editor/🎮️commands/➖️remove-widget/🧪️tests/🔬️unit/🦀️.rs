use semio_s_artifact_procedural_3d_preview_eval::PreviewEvaluation;
use super::*;
use semio_s_artifact_procedural_3d_add_widget as add_widget;
use semio_s_artifact_procedural_3d_editor_commands::patch_flow_widgets;
use crate::editor_domain::editor_laws::context::{app, dispatch};
use semio_s_artifact_procedural_3d_editor::Generation3dCommand;
use semio_framework_artifact_flow_flow::Widget;
use crate::editor_domain::editor_laws::context;

#[semio_framework_async_macros::async_test]
async fn add_widget_action_appends_widget() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = app().await;
    let before = context::snapshot(&app).host_snapshot.widgets.len();
    dispatch(&mut app, Generation3dCommand::AddWidget(add_widget::AddWidget { kind: "inputNote".into(), neuron_kind: None, format: None, action: None, x: None, y: None, source_widget: None, source_port: None, target_port: None, source_revision: None })).await;
    assert!(context::snapshot(&app).host_snapshot.widgets.len() > before);
}

#[semio_framework_async_macros::async_test]
async fn patch_flow_widgets_edits_slider_value() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = app().await;
    dispatch(&mut app, Generation3dCommand::PatchFlowWidgets(patch_flow_widgets::PatchFlowWidgets { widget_ids: vec!["height".into()], field: "value".into(), value: Some(9.5) })).await;
    let value = context::snapshot(&app).host_snapshot.widgets.iter().find_map(|widget| match widget {
        Widget::InputSlider { id, value, .. } if id == "height" => Some(*value),
        _ => None,
    });
    assert_eq!(value, Some(9.5));
}

#[semio_framework_async_macros::async_test]
async fn patch_flow_widgets_recomputes_preview_geometry() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = app().await;
    let before_fixture = context::snapshot(&app).host_snapshot.clone();
    let mut before_session = FlowEvalSession::new().with_geometry_port(crate::flow_operators::geometry_session().port());
    let build_host = |snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &FlowEvalSession| {
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
        semio_s_artifact_procedural_3d_model::host_with_session(snapshot, session, grant).unwrap_or_else(|(error, mut host)| {
            host.retire_cold();
            panic!("could not attach the evaluation session: {error:?}")
        })
    };
    let mut before_host = build_host(&before_fixture, &before_session);
    before_session.sync(&before_host);
    while before_session.tick_cold(&mut before_host, None) {}
    before_host.retire_cold();
    let before_eval = before_session.eval_json().to_string();
    let config = Generation3dConfig::default();
    crate::flow_operators::resolve_preview_geometry(&before_eval, &before_fixture, &config.lod_mode, &mut before_session);
    let before_meshes = semio_s_artifact_procedural_3d_mode_edit::windows::preview::preview_payload(&PreviewEvaluation::from_json(&before_eval), &before_fixture, &config, Some(&before_session), &Default::default()).meshes_json;

    dispatch(&mut app, Generation3dCommand::PatchFlowWidgets(patch_flow_widgets::PatchFlowWidgets { widget_ids: vec!["height".into()], field: "value".into(), value: Some(9.5) })).await;
    let after_fixture = context::snapshot(&app).host_snapshot.clone();
    let mut after_session = FlowEvalSession::new().with_geometry_port(crate::flow_operators::geometry_session().port());
    let mut after_host = build_host(&after_fixture, &after_session);
    after_session.sync(&after_host);
    while after_session.tick_cold(&mut after_host, None) {}
    after_host.retire_cold();
    let after_eval = after_session.eval_json().to_string();
    crate::flow_operators::resolve_preview_geometry(&after_eval, &after_fixture, &config.lod_mode, &mut after_session);
    let after_meshes = semio_s_artifact_procedural_3d_mode_edit::windows::preview::preview_payload(&PreviewEvaluation::from_json(&after_eval), &after_fixture, &config, Some(&after_session), &Default::default()).meshes_json;

    assert_ne!(before_eval, after_eval, "slider mutation must invalidate the evaluated flow");
    assert_ne!(before_meshes, after_meshes, "slider mutation must change the tessellated preview mesh");
    context::retire_flow_eval_session(after_session);
    context::retire_flow_eval_session(before_session);
    after_fixture.retire_cold();
    before_fixture.retire_cold();
}

#[semio_framework_async_macros::async_test]
async fn remove_widget_action_deletes_by_id() {
    let _serial = crate::editor_domain::editor_laws::serial_execution::lock();
    let mut app = app().await;
    assert!(context::snapshot(&app).host_snapshot.widgets.iter().any(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == "sides"));
    dispatch(&mut app, Generation3dCommand::RemoveWidget(RemoveWidget { widget_id: "sides".into() })).await;
    assert!(!context::snapshot(&app).host_snapshot.widgets.iter().any(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == "sides"));
}
