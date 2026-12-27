use crate::editor::flow::editor_vocabulary::FLOW_INTERACTION_GRAPH;
use crate::editor::flow::modes::edit::windows::main::options;
use semio_plugin::SurfaceKind;
use semio_plugin::WindowMeasure;
use semio_ui_declaration::ui::NodeGraphScene;
#[allow(unused_imports)]
use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
#[allow(unused_imports)]
use crate::editor::flow::host::{with_host_from_snapshot};
#[allow(unused_imports)]
use crate::editor::flow::editor_vocabulary::{FLOW_GRAPH_EDGE_TARGET_PREFIX, FLOW_GRAPH_HANDLE_TARGET_PREFIX, FLOW_GRAPH_NODE_TARGET_PREFIX, FLOW_PLAY_WINDOW_MAIN};
#[allow(unused_imports)]
use crate::editor::flow::terminology::FlowPlayLabels;
#[allow(unused_imports)]
use crate::FlowSnapshot;
#[allow(unused_imports)]
use flow::{flow_backed_node_graph_extras, FlowEvalSession};
#[allow(unused_imports)]
use semio_os_infinite_directed_presentation::DagHostSnapshot;
#[allow(unused_imports)]
use semio_plugin::scene_surface;
#[allow(unused_imports)]
use semio_plugin::BuiltNode;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use semio_ui_contract::SurfaceKind as ContractSurfaceKind;
#[allow(unused_imports)]
use semio_os_kernel::Viewport2d;
#[allow(unused_imports)] use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphInteractionDomain, NodeGraphNodeRecord, NodeGraphPortRecord};
use crate::editor::flow::modes::edit::windows::main::*;
use crate::editor::flow::unit_tests::context::{flow_app, flow_app_closing, main_window_measures, render as render_body, select_graph};

fn rendered_node_graph_scene(rendered: &str) -> serde_json::Value {
    let scene: NodeGraphScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(rendered).expect("rendered nodeGraph scene");
    serde_json::to_value(scene).expect("nodeGraph scene json")
}

#[semio_framework_async_macros::async_test]
async fn split_endpoint_defaults_port_to_out() {
    assert_eq!(split_endpoint("node@port"), ("node".to_string(), "port".to_string()));
    assert_eq!(split_endpoint("node"), ("node".to_string(), "out".to_string()));
}

#[semio_framework_async_macros::async_test]
async fn renders_node_graph_scene() {
    let mut app = flow_app().await;
    assert!(render_body(&mut app, FLOW_PLAY_BODY_MAIN).await.contains("node-graph"));
}

#[semio_framework_async_macros::async_test]
async fn main_scene_declares_its_scoped_graph_interaction_targets() {
    let mut app = flow_app_closing().await;
    let rendered = render_body(&mut app, FLOW_PLAY_BODY_MAIN).await;
    let scene = rendered_node_graph_scene(&rendered);
    assert_eq!(
        scene["interactionDomain"],
        serde_json::json!({
            "id": "graph",
            "nodeTargetPrefix": "flow-play-document.widget.",
            "edgeTargetPrefix": "flow-play-document.synapse.",
            "handleTargetPrefix": "flow-play-document.handle."
        }),
        "the scene must own the app-specific target mapping used by generic NodeGraph producers"
    );
}

#[semio_framework_async_macros::async_test]
async fn framework_graph_selection_projects_back_to_raw_scene_node_ids() {
    let mut app = flow_app_closing().await;
    select_graph(&mut app, &["add"], &[]).await;
    let selected = app.interaction_state().await;
    assert_eq!(
        selected.selection.get(crate::editor::flow::editor_vocabulary::FLOW_INTERACTION_GRAPH).map(|selection| selection.ids.as_slice()),
        Some([crate::editor::flow::editor_vocabulary::flow_graph_node_target_id("add")].as_slice()),
        "the settled reserved job must publish the app-scoped target before render"
    );
    let rendered = render_body(&mut app, FLOW_PLAY_BODY_MAIN).await;
    let scene = rendered_node_graph_scene(&rendered);
    assert_eq!(scene["selection"], serde_json::json!(["add"]), "the main scene must strip its scoped topology prefix while projecting framework-owned selection");
}

#[semio_framework_async_macros::async_test]
async fn window_measures_surface_lod_proximity_and_grid() {
    let mut app = flow_app().await;
    let measures = main_window_measures(&mut app).await;
    assert_eq!(measures.len(), 3);
    assert!(measures.iter().any(|measure| matches!(measure, WindowMeasure::Slider { id, .. } if id == "flow-play-measures.proximity")));
    assert!(measures.iter().any(|measure| matches!(measure, WindowMeasure::Group { id, .. } if id == "flow-play-measures.grid")));
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_node_graph_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, FLOW_PLAY_BODY_MAIN);
    assert!(matches!(definition.surface_kind, SurfaceKind::NodeGraph));
    assert!(definition.options.measures.is_empty(), "measures are config-derived per frame, never frozen into the manifest");
}

#[semio_framework_async_macros::async_test]
async fn preview_outline_paging_stays_in_its_addressed_window_and_preserves_graph_selection() {
    use crate::editor::flow::FlowCommand;
    use semio_s_artifact_flow_flow_editor_retained::set_preview_outline_page;
    use crate::editor::flow::modes::edit::windows::main::transient::FlowShapePreviewWindowTransientOwner;
    use semio_plugin::{artifact_app_laws, ActionMeta, PluginApp, ViewModel, ViewWindowInstance, WindowTransientOwner};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../\u{1f441}\uFE0Fpreview/\u{1f333}\uFE0Foutline/\u{1f4c4}\uFE0Fpaging.json")).unwrap();
    let mut app = flow_app_closing().await;
    select_graph(&mut app, &["add"], &[]).await;
    let graph = crate::editor::flow::editor_vocabulary::FLOW_INTERACTION_GRAPH;
    let selected = app.interaction_state().await.selection.get(graph).unwrap().ids.clone();
    assert_eq!(selected, vec![crate::editor::flow::editor_vocabulary::flow_graph_node_target_id("add")]);
    let before = app.document_pack().await.expect("initial document");
    let view = ViewModel {
        window_instances: ["left", "right"].into_iter().map(|id| ViewWindowInstance { id: id.into(), window_kind_id: FlowShapePreviewWindowTransientOwner::WINDOW_KIND_ID.into() }).collect(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let instance_id = artifact_app_laws::meta("local").instance_id;
    for row in fixture["windowSequence"].as_array().unwrap() {
        let window = view.for_window_instance(row["window"].as_str().unwrap()).unwrap();
        let command = FlowCommand::SetPreviewOutlinePage(set_preview_outline_page::SetPreviewOutlinePage {
            anchor: row["anchor"].as_str().unwrap().into(),
            offset: row["offset"].as_u64().unwrap(),
        });
        let meta = ActionMeta { instance_id, view_state: Some(std::sync::Arc::new(window)), ..artifact_app_laws::meta("local") };
        artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("retained page command admitted");
        let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app.0, instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("retained page command settled");
        assert_eq!(receipt.lanes.iter().filter(|lane| **lane == semio_plugin::app::TypedOperationResultLane::WindowTransient).count(), 1);
        assert_eq!(app.interaction_state().await.selection.get(graph).unwrap().ids, selected);
    }
    for id in ["left", "right"] {
        let window = view.for_window_instance(id).unwrap();
        let state = app.window_transient_snapshot(&window).expect("window snapshot").and_then(|snapshot| snapshot.get::<FlowShapePreviewWindowTransientOwner>().cloned()).expect("preview transient");
        assert_eq!(state.preview_outline_anchor, fixture["windowExpected"][id]["anchor"].as_str().unwrap());
        assert_eq!(state.preview_outline_offset, fixture["windowExpected"][id]["offset"].as_u64().unwrap());
    }
    let after = app.document_pack().await.expect("final document");
    assert_eq!((before.pack, before.spr), (after.pack, after.spr));
}
