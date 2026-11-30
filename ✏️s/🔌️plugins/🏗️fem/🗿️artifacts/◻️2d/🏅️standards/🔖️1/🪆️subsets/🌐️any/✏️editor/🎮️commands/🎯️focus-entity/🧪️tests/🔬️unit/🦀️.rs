use super::*;
use semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model as model_window;
use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results as results_window;
use semio_plugin::HistoryView;
use semio_plugin::ViewModel;
use semio_plugin::ViewWindowInstance;
use pack::snapshot::ArtifactDsl;

fn demo() -> semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring {
    semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("the bundled demo fixture parses"))
}

fn addressed(kind: &str) -> ViewModel {
    ViewModel { window_id: Some("w".into()), window_instances: vec![ViewWindowInstance { id: "w".into(), window_kind_id: kind.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

fn focus(doc: &Fem2dSnapshot, kind: &str, id: &str) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let history = HistoryView::empty();
    let view = ArtifactView::new(doc, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    handle_window(&FocusEntity { id: id.into() }, &view, &cfg, &addressed(kind))
}

#[semio_framework_async_macros::async_test]
async fn focus_entity_writes_one_window_config_row_for_every_addressable_kind() {
    let doc = demo();
    for id in ["scope:1:4:node5:ridge", "scope:1:7:element2:e3", "scope:1:7:support2:s1", "scope:1:4:load4:live2:l6", "scope:1:6:region2:r1"] {
        let emit = focus(&doc, model_window::WINDOW_KIND_ID, id).expect("focus");
        assert!(emit.artifact_mutations.is_empty(), "framing the camera is never a document mutation ({id})");
        assert_eq!(emit.window_config_mutations.len(), 1, "focusEntity writes exactly one window-config row ({id})");
        assert_eq!(emit.window_config_mutations[0].window_kind_id(), model_window::WINDOW_KIND_ID);
        assert_eq!(emit.window_config_mutations[0].window_id(), "w");
    }
}

#[semio_framework_async_macros::async_test]
async fn focus_entity_frames_the_addressed_window_whichever_canvas_it_is() {
    let doc = demo();
    let emit = focus(&doc, results_window::WINDOW_KIND_ID, "scope:1:4:node5:ridge").expect("focus in results");
    assert_eq!(emit.window_config_mutations[0].window_kind_id(), results_window::WINDOW_KIND_ID);
}

#[semio_framework_async_macros::async_test]
async fn focus_entity_refuses_an_unknown_entity_and_an_unaddressed_window() {
    let doc = demo();
    assert!(focus(&doc, model_window::WINDOW_KIND_ID, "not-an-entity").is_err(), "an unaddressable entity must fault rather than silently move the camera");
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    assert!(handle_window(&FocusEntity { id: "ridge".into() }, &view, &cfg, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).is_err());
    assert!(handle(&FocusEntity { id: "ridge".into() }, &view, &cfg).is_err(), "the doc-scoped route always refuses");
}

/// 🎯️ LAW: a panel button has no window of its own, so Focus addresses the pane the user last touched
/// and re-centres that pane's camera on the entity, instead of faulting with "window-required".
#[semio_framework_async_macros::async_test]
async fn focus_entity_from_a_panel_recentres_the_focused_pane() {
    let doc = demo();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let panel = ViewModel { window_id: None, focused_window_id: Some("w".into()), ..addressed(model_window::WINDOW_KIND_ID) };
    let emit = handle_window(&FocusEntity { id: "scope:1:7:element2:e3".into() }, &view, &cfg, &panel).expect("panel focus");
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "w");
    assert_eq!(emit.window_config_mutations[0].window_kind_id(), model_window::WINDOW_KIND_ID);
}

/// 🎯️ LAW: a session nobody has touched has no focused pane (or only a stale kind id), so a panel's Focus falls back to the first Model window instead of doing nothing.
#[semio_framework_async_macros::async_test]
async fn focus_entity_without_a_touched_pane_frames_the_model_window() {
    let doc = demo();
    let history = HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let instances = vec![
        ViewWindowInstance { id: "r".into(), window_kind_id: results_window::WINDOW_KIND_ID.into() },
        ViewWindowInstance { id: "m".into(), window_kind_id: model_window::WINDOW_KIND_ID.into() },
    ];
    for focused in [None, Some(model_window::WINDOW_KIND_ID.to_string())] {
        let untouched = ViewModel { window_id: None, focused_window_id: focused, window_instances: instances.clone(), ..addressed(model_window::WINDOW_KIND_ID) };
        let emit = handle_window(&FocusEntity { id: "scope:1:4:node5:ridge".into() }, &view, &cfg, &untouched).expect("fallback focus");
        assert_eq!(emit.window_config_mutations[0].window_id(), "m");
    }
    let stale = ViewModel { window_id: Some("gone".into()), ..addressed(model_window::WINDOW_KIND_ID) };
    assert!(handle_window(&FocusEntity { id: "scope:1:4:node5:ridge".into() }, &view, &cfg, &stale).is_err(), "an explicit stale window is still refused");
}
