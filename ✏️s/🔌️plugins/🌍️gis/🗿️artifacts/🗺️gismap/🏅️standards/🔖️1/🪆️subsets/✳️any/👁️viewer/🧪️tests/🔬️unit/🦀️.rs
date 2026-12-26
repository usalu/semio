use crate::viewer::gismap::modes::view;
use crate::viewer::gismap::modes::view::windows::map;
use crate::standards::v1::subsets::any::map_composition::GisMapMembers;
use crate::GISMAP_DIALECT;
use semio_plugin::{ArtifactToolPublicationLane, ArtifactViewer, PluginApp as _, Viewer, ViewerApp};
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::io::text::snapshot::default_document;
#[allow(unused_imports)]
use crate::{GisMapSnapshot, GIS_MAP_SCHEMA};
#[allow(unused_imports)]
use semio_framework::kernel::UiDirtyScope;
#[allow(unused_imports)]
use semio_plugin::{retained_command::ArtifactRetainedCommandJob, retained_command::ArtifactRetainedCommandPayload, retained_command::BoundedArtifactCommandWork};
#[allow(unused_imports)]
use {semio_plugin::AppOperationContext, semio_plugin::ArtifactOwnedToolJobRequest, semio_plugin::ArtifactToolFactoryRegistry, semio_plugin::ArtifactToolPublicationContract, semio_plugin::ArtifactView, semio_plugin::ConfigView, semio_framework_artifact_reference::Dialect, semio_plugin::Emit, semio_plugin::Fault, semio_plugin::FaultCode, semio_plugin::FaultOrigin, semio_plugin::HistoryView, semio_plugin::InteractiveJobClassification, semio_plugin::NoConfig, semio_plugin::NoConfigMutation, semio_plugin::NoDraftMutation, semio_plugin::NoPresence, semio_plugin::NoPresenceMutation, semio_plugin::NoTransient, semio_plugin::NoTransientMutation, semio_plugin::ToolExecutionContract, semio_plugin::ToolFactoryKey, semio_plugin::ToolJobFactoryError, semio_plugin::ViewEmit};
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::viewer::gismap::{GIS_MAP_VIEW_TOOL_IDS, command_from_action, GisMapViewCommandJobFactory};
use crate::viewer::gismap::*;

type GisViewerApp = semio_plugin::VcsArtifactApp<ViewerApp<GisMapViewer>, GisMapMembers>;

/// 🧹️ Owning guard that drains the exact close ladder before `ArtifactStore` drop asserts.
/// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
struct GisViewerTestApp(GisViewerApp, semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for GisViewerTestApp {
    type Target = GisViewerApp;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for GisViewerTestApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for GisViewerTestApp {
    fn drop(&mut self) {
        if std::thread::panicking() || self.0.close_terminal_is_empty() {
            return;
        }
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
    }
}

/// 🧬️ Builds the real registered viewer fixture and binds the instance addressed by `meta`.
async fn viewer_app() -> GisViewerTestApp {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let app = semio_plugin::artifact_app_laws::new_registered_app_with_members::<ViewerApp<GisMapViewer>, GisMapMembers, _>(async { semio_plugin::App { definition: create_gismap_viewer(), examples: Vec::new() } }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    GisViewerTestApp(app, scope)
}

#[semio_framework_async_macros::async_test]
async fn create_gismap_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_gismap_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, GISMAP_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<GisMapViewer as ArtifactViewer>::DIALECT, GISMAP_DIALECT);
}

//#region 🧭️ViewerCamera
fn emit(command: &GisMapViewCommand, view: Option<&semio_plugin::ViewModel>) -> Result<semio_plugin::Emit<crate::standards::v1::subsets::any::schema::mutations::GisMapMutation, semio_plugin::NoConfigMutation, semio_plugin::NoDraftMutation>, semio_plugin::Fault> {
    view_emit(command, &GisMapSnapshot::default(), &map::config::GisMapViewerWindowConfig::default(), &[], view)
}

fn map_view(window_kind_id: &str) -> semio_plugin::ViewModel {
    semio_plugin::ViewModel { window_id: Some("map-1".into()), window_instances: vec![semio_framework::ViewWindowInstance { id: "map-1".into(), window_kind_id: window_kind_id.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// ⚖️ LAW: the read-only surface declares and owns the host's camera verb — undeclared, the shell
/// dropped every pan with `no window kind declares it` (S15, session 11).
#[semio_framework_async_macros::async_test]
async fn the_viewer_declares_and_owns_the_camera_verb() {
    let def = create_gismap_viewer();
    let window = def.window_kinds.iter().find(|window| window.id == map::WINDOW_KIND_ID).expect("the map window is declared");
    assert!(window.actions.iter().any(|action| action.id == map::SET_CAMERA_ACTION_ID), "{:?}", window.actions.iter().map(|action| action.id.as_str()).collect::<Vec<_>>());
    assert!(GIS_MAP_VIEW_TOOL_IDS.iter().all(|id| window.actions.iter().any(|action| action.id == *id)));
    assert_eq!(<GisMapViewCommand as protocol::OpBinary>::TOOL_JOB_IDS, GIS_MAP_VIEW_TOOL_IDS);
    for window in &def.window_kinds {
        for action in semio_framework::window_kind_actions(&def, window) {
            assert!(!matches!(action.kind, semio_plugin::ActionKind::Mutation), "viewer window {} declares the mutating action {}", window.id, action.id);
        }
    }
}

/// 📷️ LAW: the camera route joins its exact registered factory. A registry-backed viewer PANICS at
/// construction (`interactive-job.catalog-authority` / `-incomplete`) whenever the roster, the
/// publication contract, the `Migrated` classification and `TOOL_JOB_IDS` disagree, and every
/// declared lane is a window-config lane.
#[semio_framework_async_macros::async_test]
async fn the_camera_route_joins_its_exact_retained_factory_on_the_window_config_lane() {
    use semio_plugin::{ArtifactOwnedToolJobFactory, PluginApp};
    let contracts = <GisMapViewCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS;
    assert_eq!(contracts.iter().map(|contract| contract.tool_id).collect::<Vec<_>>(), GIS_MAP_VIEW_TOOL_IDS);
    assert!(contracts.iter().all(|contract| contract.lanes == [ArtifactToolPublicationLane::WindowConfig]), "a viewer may never name the artifact lane");
    let mut app = viewer_app().await;
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    assert!(app.close_terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_camera_gesture_becomes_an_addressed_window_config_write_and_nothing_else() {
    let command = GisMapViewCommand::SetCamera { camera: "{\"x\":1250.5,\"y\":-830.25,\"zoom\":3.5}".into() };
    let emit = emit(&command, Some(&map_view(map::WINDOW_KIND_ID))).expect("the camera is admissible");
    assert_eq!(emit.window_config_mutations.len(), 1, "one addressed window-config write");
    assert!(emit.artifact_mutations.is_empty(), "a viewer NEVER emits a document mutation");
    assert!(emit.config_mutations.is_empty());
    assert!(emit.effects.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_camera_gesture_without_a_concrete_map_window_is_refused_rather_than_written_anywhere() {
    let command = GisMapViewCommand::SetCamera { camera: "{\"x\":1.0,\"y\":1.0,\"zoom\":1.0}".into() };
    assert!(emit(&command, None).is_err(), "a camera is addressed at ONE window instance");
    assert!(emit(&command, Some(&map_view("gis2d-view-other"))).is_err(), "a camera addressed at another window kind must not write the map pane");
    assert!(emit(&GisMapViewCommand::default(), Some(&map_view(map::WINDOW_KIND_ID))).is_err(), "an empty camera is a refusal, never a silent no-op");
    assert!(emit(&GisMapViewCommand::SetCamera { camera: "{\"x\":1.0,\"y\":1.0,\"zoom\":0.0}".into() }, Some(&map_view(map::WINDOW_KIND_ID))).is_err(), "a zero zoom is not a camera");
}

/// 🌉️ LAW: the args bridge takes the host's `camera` object (the `TiledMapHost` sends `{x,y,zoom}`) or
/// its JSON text, canonicalizes it, and refuses a foreign action.
#[semio_framework_async_macros::async_test]
async fn the_args_bridge_canonicalizes_the_hosts_camera_and_refuses_a_foreign_action() {
    for raw in ["{\"surfaceId\":\"gis2d.view.composite\",\"camera\":{\"x\":12.0,\"y\":-4.5,\"zoom\":2.0}}", "{\"camera\":\"{\\\"x\\\":12.0,\\\"y\\\":-4.5,\\\"zoom\\\":2.0}\"}"] {
        let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("args");
        let command = command_from_action(map::SET_CAMERA_ACTION_ID, Some(&args)).expect("the bridge accepts the host's camera");
        assert_eq!(command, GisMapViewCommand::SetCamera { camera: map::config::GisMapViewerCamera { x: 12.0, y: -4.5, zoom: 2.0, ..Default::default() }.scene_camera_json() });
        assert_eq!(GisMapViewer::command_id(&command), map::SET_CAMERA_ACTION_ID);
    }
    assert!(command_from_action("addFeature", None).is_err(), "the viewer has no document verb to bridge to");
}

#[semio_framework_async_macros::async_test]
async fn the_view_command_round_trips_through_its_binary_codec() {
    use protocol::OpBinary;
    let command = GisMapViewCommand::SetCamera { camera: "{\"x\":1.0,\"y\":2.0,\"zoom\":3.0}".into() };
    assert_eq!(GisMapViewCommand::decode_op(&command.encode_op().expect("encode")).expect("decode"), command);
}
/// 🚀️ LAW: a pan dispatched exactly as the `TiledMapHost` sends it (`{surfaceId, camera:{x,y,zoom}}`
/// from one map window) settles through the viewer's retained route into THAT window's config, and the
/// window's next render publishes the retained camera.
#[semio_framework_async_macros::async_test]
async fn a_dispatched_pan_is_retained_by_its_window_and_rendered_back() {
    use semio_plugin::PluginApp;
    let mut app = viewer_app().await;
    let view = map_view(map::WINDOW_KIND_ID);
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(semio_plugin::artifact_app_laws::receive_view_fixture(view.clone(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock()));
    let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>("{\"surfaceId\":\"gis2d.view.composite\",\"camera\":{\"x\":12.0,\"y\":-4.5,\"zoom\":2.0}}", semio_framework_pack_json::JsonMemberPolicy::Reject).expect("args");
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, map::SET_CAMERA_ACTION_ID, Some(args.clone()), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("the pan is admitted");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the pan settles");
    let projection = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, map::BODY_KEY, &view, app.1.cx()).await.expect("projection");
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene::<semio_plugin::TiledMapScene>(&projection).expect("tiled map scene");
    assert_eq!(scene.camera_json, map::config::GisMapViewerCamera { x: 12.0, y: -4.5, zoom: 2.0, ..Default::default() }.scene_camera_json());
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}
//#endregion 🧭️ViewerCamera

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<GisMapViewer>>(create_gismap_viewer).await;
}

/// ⚖️ LAW: every view verb bridges from its args, writes exactly one window config and never the artifact; unknown values are refused.
#[semio_framework_async_macros::async_test]
async fn every_view_verb_writes_only_its_window_and_refuses_unknown_values() {
    let view = map_view(map::WINDOW_KIND_ID);
    for (action, args) in [("fitWorld", "{}"), ("toggleLayerVisibility", "{\"layerId\":\"roads\"}"), ("setRenderMode", "{\"value\":\"vector\"}"), ("setVectorStyle", "{\"value\":\"figureGround\"}"), ("setLodMode", "{\"value\":\"automatic\"}"), ("moveLayer", "{\"layerId\":\"routes\",\"direction\":\"up\"}")] {
        let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(args, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("args");
        let command = command_from_action(action, Some(&args)).expect("bridged");
        assert_eq!(command.action_id(), action);
        let emitted = emit(&command, Some(&view)).expect("admissible");
        assert_eq!(emitted.window_config_mutations.len(), 1, "{action}");
        assert!(emitted.artifact_mutations.is_empty() && emitted.config_mutations.is_empty() && emitted.effects.is_empty(), "{action}");
    }
    for action in ["toggleLayerVisibility", "setRenderMode", "setVectorStyle", "setLodMode", "focusFeature", "moveLayer"] {
        assert!(emit(&command_from_action(action, None).expect("bridged"), Some(&view)).is_err(), "{action} without its argument is refused");
    }
}
