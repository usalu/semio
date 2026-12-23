use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
#[allow(unused_imports)]
use crate::editor::flow::terminology::FlowPlayLabels;
#[allow(unused_imports)]
use semio_ui_contract::Label;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::PluginAssemblyError;
#[allow(unused_imports)]
use semio_plugin::TreeWindows;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;
use crate::editor::flow::panels::inspection::*;
use crate::editor::flow::unit_tests::context::{flow_app, render as render_body};
use crate::editor::flow::FLOW_PLAY_BODY_INSPECTOR as BODY_INSPECTOR;

#[semio_framework_async_macros::async_test]
async fn empty_inspector_no_longer_shows_canvas_settings() {
    let mut app = flow_app().await;
    let json = render_body(&mut app, BODY_INSPECTOR).await;
    assert!(!json.contains("flow-play-inspector.lod-mode"));
    assert!(json.contains("flow-play-inspector.empty"));
}

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_inspection_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert_eq!(definition.body_key.as_deref(), Some(FLOW_PLAY_BODY_INSPECTOR));
}

#[semio_framework_async_macros::async_test]
async fn inspector_tracks_graph_selection() {
    use crate::editor::flow::unit_tests::context::{composed_scene, flow_app_with_registry, select_graph};
    let mut app = flow_app_with_registry().await;
    let scene = composed_scene(&app.0).await;
    let id = crate::schema::widget_id(scene.widgets.first().expect("genesis node")).to_string();
    select_graph(&mut app, &[&id], &[]).await;
    let selected = render_body(&mut app, BODY_INSPECTOR).await;
    assert!(selected.contains(&id), "selected node must be shown: {selected}");
    assert!(!selected.contains("flow-play-inspector.empty"));
    select_graph(&mut app, &[], &[]).await;
    let empty = render_body(&mut app, BODY_INSPECTOR).await;
    assert!(empty.contains("flow-play-inspector.empty"));
}
