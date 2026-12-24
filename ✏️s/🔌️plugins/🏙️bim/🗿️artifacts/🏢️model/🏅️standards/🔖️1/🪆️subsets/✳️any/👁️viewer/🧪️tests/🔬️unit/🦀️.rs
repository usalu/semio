use semio_plugin::WindowLayoutNode;
use semio_s_artifact_bim_model_tests_5::render::world::{ELEMENT_DOMAIN, ELEMENT_GRANULARITY};
use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::{plan, world};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_DIALECT;
use semio_plugin::{ActionKind, ArtifactView, ArtifactViewer, CapabilityAudience, ConfigView, InteractiveJobClassification, NoConfig, ViewModel, ViewerApp};
use semio_framework_value::DslValue;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::BIM_MODEL_DOCUMENT_SCHEMA;
#[allow(unused_imports)]
use semio_framework::kernel::UiDirtyScope;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
#[allow(unused_imports)]
use semio_plugin::{ActionArgDef, ActionDefinition, ActionDescriptor, AppOperationContext, ArtifactInstanceOperationOwnerHandle, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactToolPublicationContract, ArtifactToolPublicationLane, ComponentTree, DomainTopology, Emit, Fault, FaultCode, FaultOrigin, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, MergeMode, NoConfigMutation, NoDraftMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, SelectionMethod, SelectionMode, SelectionSpec, ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError, TopologyNode, UiAssemblyResult, ViewEmit, Viewer, WindowConfigMutation, WindowConfigSnapshot, WindowMeasure};
#[allow(unused_imports)]
use semio_ui_locale::{Label, LocalizedLabel};
#[allow(unused_imports)]
use semio_framework_value::FromValue;
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
#[allow(unused_imports)]
use std::collections::{BTreeMap, HashMap};
use semio_os_kernel as protocol;
use semio_s_artifact_bim_model_viewer::viewer::bim::*;
use semio_s_artifact_bim_model_tests::viewer::bim::terminology;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, BIM_EXAMPLE_TEXT};
use semio_plugin::{artifact_app_laws, ActionMeta, App, HistoryView, PluginApp, VcsArtifactApp, ViewWindowInstance, Axis};
use semio_ui_locale::{Locale, Terminology};
use semio_framework_value::ToValue;

fn view_model() -> ViewModel {
    ViewModel::new(Locale::En, Terminology::Native)
}

fn windows(rows: &[(&str, &str)]) -> ViewModel {
    ViewModel { window_instances: rows.iter().map(|(id, kind)| ViewWindowInstance { id: (*id).into(), window_kind_id: (*kind).into() }).collect(), ..view_model() }
}

fn addressed(view: &ViewModel, id: &str) -> ViewModel {
    view.for_window_instance(id).expect("a declared window instance")
}

fn object(pairs: &[(&str, DslValue)]) -> DslValue {
    DslValue::object(pairs.iter().map(|(name, value)| (name.to_string(), value.clone())))
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn orbit_pose() -> DslValue {
    object(&[("position", [8.0, -8.0, 6.0_f64].to_value()), ("target", [1.0, 1.0, 0.0_f64].to_value()), ("zoom", DslValue::float(1.0))])
}

fn viewport_pose() -> DslValue {
    object(&[("x", DslValue::float(4.0)), ("y", DslValue::float(-2.0)), ("zoom", DslValue::float(30.0))])
}

fn orbit_json() -> String {
    semio_framework_pack_json::to_json_string(&orbit_pose())
}

fn viewport_json() -> String {
    semio_framework_pack_json::to_json_string(&viewport_pose())
}

/// 🧾️ A tool id without its proof traps assembly with `plugin-assembly.cancellation-incomplete`.
#[test]
fn every_viewer_tool_has_its_bounded_proof() {
    let proven = <BimModelViewer as ArtifactViewer>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(proven, BIM_VIEW_TOOL_IDS.iter().copied().collect::<std::collections::BTreeSet<_>>());
}

#[semio_framework_async_macros::async_test]
async fn create_bim_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_bim_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, BIM_MODEL_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<BimModelViewer as ArtifactViewer>::DIALECT, BIM_MODEL_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn the_manifest_declares_one_view_mode_with_a_world_and_a_plan_window() {
    let def = create_bim_viewer();
    assert_eq!(def.modes.iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>(), vec![view::BIM_VIEW_MODE_VIEW]);
    assert_eq!(def.default_mode_id, view::BIM_VIEW_MODE_VIEW);
    let kinds: Vec<(&str, SurfaceKindTag)> = def.window_kinds.iter().map(|window| (window.id.as_str(), SurfaceKindTag::of(&window.surface_kind))).collect();
    assert_eq!(kinds, vec![(world::WINDOW_KIND_ID, SurfaceKindTag::World3d), (plan::WINDOW_KIND_ID, SurfaceKindTag::Canvas2d)]);
}

#[derive(Debug, PartialEq, Eq)]
enum SurfaceKindTag {
    World3d,
    Canvas2d,
    Other,
}

impl SurfaceKindTag {
    fn of(kind: &semio_plugin::SurfaceKind) -> Self {
        match kind {
            semio_plugin::SurfaceKind::World3d => Self::World3d,
            semio_plugin::SurfaceKind::Canvas2d => Self::Canvas2d,
            _ => Self::Other,
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_default_layout_splits_world_and_plan_side_by_side() {
    let layout = create_bim_viewer().default_layout.expect("a default layout");
    let WindowLayoutNode::Split { axis, children, .. } = layout.root else { panic!("the layout is a split") };
    assert_eq!(axis, Axis::Horizontal);
    let order: Vec<String> = children
        .iter()
        .map(|child| match child {
            WindowLayoutNode::Stack { children, .. } => semio_plugin::collect_window_kind_ids(&children[0]).remove(0),
            _ => panic!("a stack per window"),
        })
        .collect();
    assert_eq!(order, vec![world::WINDOW_KIND_ID.to_string(), plan::WINDOW_KIND_ID.to_string()]);
}

#[semio_framework_async_macros::async_test]
async fn every_window_verb_is_declared_chrome_only_and_migrated() {
    let def = create_bim_viewer();
    for id in BIM_VIEW_TOOL_IDS {
        let action = def.actions.iter().find(|action| action.id == *id).unwrap_or_else(|| panic!("{id} is declared"));
        assert_eq!(action.kind, ActionKind::View, "{id} never mutates the document");
        assert_eq!(semio_framework::resolve_audience(action), CapabilityAudience::Chrome, "{id} is window chrome");
        assert_eq!(action.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_world_window_is_bound_to_the_element_domain() {
    let def = create_bim_viewer();
    assert!(def.interactions.iter().any(|interaction| interaction.id == ELEMENT_DOMAIN));
    let world_window = def.window_kinds.iter().find(|window| window.id == semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID).expect("the world window");
    assert!(world_window.interactions.iter().any(|reference| reference.as_str() == ELEMENT_DOMAIN));
}

#[semio_framework_async_macros::async_test]
async fn a_viewer_never_emits_a_document_mutation() {
    artifact_app_laws::assert_viewer_never_mutates::<BimModelViewer>(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
}

#[test]
fn every_view_command_emits_exactly_one_window_config_mutation_and_nothing_else() {
    let view = windows(&[("w", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID), ("p", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID)]);
    let rows = [
        (BimViewCommand::SetCamera { camera: orbit_json() }, "w"),
        (BimViewCommand::SetCamera { camera: viewport_json() }, "p"),
        (BimViewCommand::SetProjection { field: "orthographicView".into(), value: "top".into() }, "w"),
        (BimViewCommand::SetProjectionParameter { param: "fov".into(), value: 60.0 }, "w"),
        (BimViewCommand::SetStoreyVisible { storey: "st-first".into(), visible: false }, "w"),
        (BimViewCommand::SetPlanStorey { storey: "st-first".into() }, "p"),
        (BimViewCommand::HideElements, "w"),
        (BimViewCommand::IsolateElements, "p"),
        (BimViewCommand::ShowAllElements, "w"),
    ];
    for (command, window) in rows {
        let emit = view_emit(&command, Some(&addressed(&view, window)), None, &["w-south".to_string()]).unwrap_or_else(|fault| panic!("{command:?} is admitted: {fault:?}"));
        assert_eq!(emit.window_config_mutations.len(), 1, "{command:?}");
        assert!(emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty() && emit.draft_mutations.is_empty(), "{command:?} writes nothing but a window configuration");
    }
}

#[test]
fn a_verb_aimed_at_the_wrong_window_a_stale_window_or_no_window_is_refused() {
    let view = windows(&[("w", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID), ("p", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID)]);
    let plan_only = BimViewCommand::SetPlanStorey { storey: "st-first".into() };
    let world_only = BimViewCommand::SetStoreyVisible { storey: "st-first".into(), visible: false };
    assert!(view_emit(&plan_only, Some(&addressed(&view, "w")), None, &[]).is_err());
    assert!(view_emit(&world_only, Some(&addressed(&view, "p")), None, &[]).is_err());
    assert!(view_emit(&world_only, Some(&ViewModel { window_id: Some("gone".into()), ..view.clone() }), None, &[]).is_err());
    assert!(view_emit(&world_only, Some(&view), None, &[]).is_err(), "no addressed window");
    assert!(view_emit(&world_only, None, None, &[]).is_err(), "no view state");
}

#[test]
fn malformed_poses_and_unknown_projection_fields_are_refused() {
    let view = windows(&[("w", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID), ("p", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID)]);
    let world_view = addressed(&view, "w");
    let plan_view = addressed(&view, "p");
    assert!(view_emit(&BimViewCommand::SetCamera { camera: String::new() }, Some(&world_view), None, &[]).is_err());
    assert!(view_emit(&BimViewCommand::SetCamera { camera: viewport_json() }, Some(&world_view), None, &[]).is_err(), "a plan pose is not an orbit");
    assert!(view_emit(&BimViewCommand::SetCamera { camera: orbit_json() }, Some(&plan_view), None, &[]).is_err(), "an orbit is not a plan pose");
    assert!(view_emit(&BimViewCommand::SetProjection { field: "nope".into(), value: "x".into() }, Some(&world_view), None, &[]).is_err());
    assert!(view_emit(&BimViewCommand::SetProjectionParameter { param: "fov".into(), value: f64::NAN }, Some(&world_view), None, &[]).is_err());
}

#[test]
fn actions_are_bridged_to_typed_commands() {
    assert_eq!(command_from_action(SET_CAMERA, Some(&object(&[("camera", object(&[("x", DslValue::float(1.0)), ("y", DslValue::float(2.0)), ("zoom", DslValue::float(3.0))]))]))).expect("a plan pose"), BimViewCommand::SetCamera { camera: semio_framework_pack_json::to_json_string(&object(&[("x", DslValue::float(1.0)), ("y", DslValue::float(2.0)), ("zoom", DslValue::float(3.0))])) });
    assert!(matches!(command_from_action(SET_CAMERA, Some(&object(&[("camera", text("front"))]))), Err(_)));
    assert!(matches!(command_from_action(SET_CAMERA, None), Err(_)));
    assert_eq!(command_from_action(SET_PROJECTION, Some(&object(&[("field", text("orthographicView")), ("value", text("top"))]))).expect("a projection"), BimViewCommand::SetProjection { field: "orthographicView".into(), value: "top".into() });
    assert_eq!(command_from_action(SET_PROJECTION_PARAMETER, Some(&object(&[("param", text("fov")), ("value", DslValue::float(70.0))]))).expect("a parameter"), BimViewCommand::SetProjectionParameter { param: "fov".into(), value: 70.0 });
    assert_eq!(command_from_action(SET_STOREY_VISIBLE, Some(&object(&[("storey", text("st-first")), ("value", DslValue::Bool(false))]))).expect("a visibility"), BimViewCommand::SetStoreyVisible { storey: "st-first".into(), visible: false });
    assert_eq!(command_from_action(SET_PLAN_STOREY, Some(&object(&[("value", text("st-first"))]))).expect("a storey"), BimViewCommand::SetPlanStorey { storey: "st-first".into() });
    assert!(matches!(command_from_action("deleteWall", None), Err(_)));
}

#[test]
fn every_command_round_trips_through_its_binary_form() {
    for command in [
        BimViewCommand::SetCamera { camera: orbit_json() },
        BimViewCommand::SetProjection { field: "perspectiveKind".into(), value: "twoPoint".into() },
        BimViewCommand::SetProjectionParameter { param: "twoPointShift".into(), value: 0.25 },
        BimViewCommand::SetStoreyVisible { storey: "st-first".into(), visible: true },
        BimViewCommand::SetPlanStorey { storey: "st-ground".into() },
        BimViewCommand::HideElements,
        BimViewCommand::IsolateElements,
        BimViewCommand::ShowAllElements,
    ] {
        let bytes = protocol::OpBinary::encode_op(&command).expect("encodes");
        assert_eq!(<BimViewCommand as protocol::OpBinary>::decode_op(&bytes).expect("decodes"), command);
        assert!(BIM_VIEW_TOOL_IDS.contains(&command.action_id()));
    }
}

#[test]
fn the_element_domain_lists_every_placed_element() {
    let model = parse_dsl(BIM_EXAMPLE_TEXT).expect("the committed demo parses");
    let history = HistoryView::empty();
    let topology = <BimModelViewer as ArtifactViewer>::interaction_topology(&ArtifactView::new(&model, &history), &ConfigView { snapshot: &NoConfig {}, window: None }).expect("topology");
    let ordered = &topology.domains[ELEMENT_DOMAIN].ordered;
    assert_eq!(ordered.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), vec!["w-east", "w-north", "w-south", "w-west"]);
    assert!(ordered.iter().all(|node| node.granularity == ELEMENT_GRANULARITY && node.parent.is_none()));
}

#[semio_framework_async_macros::async_test]
async fn the_demo_renders_in_both_windows() {
    let model = parse_dsl(BIM_EXAMPLE_TEXT).expect("the committed demo parses");
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&model, &history);
    let cfg = ConfigView { snapshot: &NoConfig {}, window: None };
    for body in [semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY, semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY] {
        let tree = <BimModelViewer as ArtifactViewer>::render(body, &doc, &cfg, &view_model()).unwrap_or_else(|fault| panic!("{body} renders: {fault:?}"));
        artifact_app_laws::project_and_retire_fixture_tree(tree).expect("the tree projects");
    }
    assert!(<BimModelViewer as ArtifactViewer>::render("unknown", &doc, &cfg, &view_model()).is_ok(), "an unknown body renders a label, not a failure");
}

#[semio_framework_async_macros::async_test]
async fn an_empty_model_renders_in_both_windows() {
    let model = ModelSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&model, &history);
    let cfg = ConfigView { snapshot: &NoConfig {}, window: None };
    for body in [semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY, semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY] {
        let tree = <BimModelViewer as ArtifactViewer>::render(body, &doc, &cfg, &view_model()).unwrap_or_else(|fault| panic!("{body} renders: {fault:?}"));
        artifact_app_laws::project_and_retire_fixture_tree(tree).expect("the tree projects");
    }
}

fn manifest() -> App {
    App { definition: create_bim_viewer(), examples: Vec::new() }
}

#[test]
fn window_commands_persist_per_window_and_never_touch_the_document() {
    std::thread::Builder::new()
        .name("bim-viewer-window-isolation".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(|| semio_framework_async::block_on(exercise_viewer_window_commands()))
        .expect("viewer fixture thread starts")
        .join()
        .unwrap_or_else(|failure| std::panic::resume_unwind(failure));
}

async fn exercise_viewer_window_commands() {
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = Box::new(artifact_app_laws::new_app_with_registry::<ViewerApp<BimModelViewer>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
    app.bind_instance_id(91).await;
    let view = windows(&[("left", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID), ("right", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::WINDOW_KIND_ID), ("plan", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID)]);
    let mut reopened = Box::new(artifact_app_laws::new_app_with_registry::<ViewerApp<BimModelViewer>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
    reopened.bind_instance_id(92).await;
    load_demo(&mut app, scope.cx()).await;
    load_demo(&mut reopened, scope.cx()).await;
    let outcome: Result<(), String> = async {
        let before = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
        let steps = [
            ("left", SET_CAMERA, object(&[("camera", orbit_pose())])),
            ("left", SET_STOREY_VISIBLE, object(&[("storey", text("st-first")), ("visible", DslValue::Bool(false))])),
            ("plan", SET_CAMERA, object(&[("camera", viewport_pose())])),
            ("plan", SET_PLAN_STOREY, object(&[("storey", text("st-first"))])),
        ];
        for (window, action, arguments) in steps {
            let meta = ActionMeta { instance_id: 91, view_state: Some(addressed(&view, window).into()), ..artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
            let label = format!("{window} {action}");
            artifact_app_laws::dispatch_fixture_action(&mut *app, action, Some(arguments), &meta, &mut artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.map_err(|error| format!("dispatch {label}: {error:?}"))?;
            let receipt = artifact_app_laws::settle_registered_typed_operation(&mut *app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("settle {label}: {error:?}"))?;
            if !receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig) {
                return Err(format!("the viewer command published no window configuration: {:?}", receipt.lanes));
            }
            if receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact) {
                return Err(format!("the viewer command touched the artifact lane: {:?}", receipt.lanes));
            }
        }
        let after = app.document_pack().await.map_err(|error| format!("{error:?}"))?;
        if before.pack != after.pack || before.spr != after.spr {
            return Err("viewer navigation changed artifact bytes".into());
        }
        for pack in app.window_config_packs().await.map_err(|error| format!("{error:?}"))? {
            semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.map_err(|error| format!("{error:?}"))?;
        }
        for target in [&mut app, &mut reopened] {
            let left = render_world(target, &addressed(&view, "left"), scope.cx()).await?;
            let camera: serde_json::Value = serde_json::from_str(&left.camera_json).map_err(|error| error.to_string())?;
            if camera["position"] != serde_json::json!([8.0, -8.0, 6.0]) {
                return Err(format!("the left window lost its stored orbit: {camera}"));
            }
            let right = render_world(target, &addressed(&view, "right"), scope.cx()).await?;
            let right_fit: serde_json::Value = serde_json::from_str(right.fit_json.as_deref().unwrap_or("{}")).map_err(|error| error.to_string())?;
            if right_fit["enabled"] != true {
                return Err("the untouched right window must still fit the model".into());
            }
            let canvas = render_plan(target, &addressed(&view, "plan"), scope.cx()).await?;
            if (canvas.camera_x, canvas.camera_y, canvas.zoom) != (4.0, -2.0, 30.0) {
                return Err(format!("the plan window lost its viewport: {:?}", (canvas.camera_x, canvas.camera_y, canvas.zoom)));
            }
        }
        Ok(())
    }
    .await;
    artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
    artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
    outcome.expect("BIM viewer window configuration ownership and restoration");
}

async fn load_demo(app: &mut VcsArtifactApp<ViewerApp<BimModelViewer>>, cx: &mut semio_framework_job::StepContext<'_>) {
    let booted = app.document_text().await.expect("booted document text");
    let files = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl: BIM_EXAMPLE_TEXT.into(), ops: booted.ops };
    artifact_app_laws::load_document_text(app, &files, &mut artifact_app_laws::fixture_identity(), cx).await.expect("the demo loads");
}

async fn render_world(app: &mut VcsArtifactApp<ViewerApp<BimModelViewer>>, view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::World3dScene, String> {
    let json = artifact_app_laws::render_registered_fixture_app(app, semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::world::BODY_KEY, view, cx).await.map_err(|error| format!("{error:?}"))?;
    artifact_app_laws::decode_fixture_scene_with_lanes(&json).map_err(str::to_string)
}

async fn render_plan(app: &mut VcsArtifactApp<ViewerApp<BimModelViewer>>, view: &ViewModel, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::Canvas2dScene, String> {
    let json = artifact_app_laws::render_registered_fixture_app(app, semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::BODY_KEY, view, cx).await.map_err(|error| format!("{error:?}"))?;
    artifact_app_laws::decode_fixture_scene(&json).map_err(str::to_string)
}

/// 🧹️ A viewer whose window instance has been rendered closes through the exact retained ladder to its terminal-empty witness: the window-config partition publishes the physical release its store owes.
#[semio_framework_async_macros::async_test]
async fn a_window_addressed_viewer_closes_to_its_terminal_empty_witness() {
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = Box::new(artifact_app_laws::new_app_with_registry::<ViewerApp<BimModelViewer>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await);
    app.bind_instance_id(81).await;
    let view = windows(&[("plan", semio_s_artifact_bim_model_family_tests::viewer::bim::modes::view::windows::plan::WINDOW_KIND_ID)]);
    render_plan(&mut app, &addressed(&view, "plan"), scope.cx()).await.expect("render");
    artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
}

#[semio_framework_async_macros::async_test]
async fn the_viewer_speaks_both_languages_from_its_one_label_block() {
    use semio_s_artifact_bim_model_tests::viewer::bim::terminology::BimViewerLabels as Labels;
    let json = serde_json::to_string(&create_bim_viewer()).expect("viewer definition json");
    let picks: [fn(&Labels) -> semio_ui_locale::LabelText; 13] = [
        |labels| labels.hide_elements,
        |labels| labels.isolate_elements,
        |labels| labels.show_all_elements,
        |labels| labels.mode_view,
        |labels| labels.window_world,
        |labels| labels.window_plan,
        |labels| labels.set_camera,
        |labels| labels.set_projection,
        |labels| labels.set_projection_parameter,
        |labels| labels.set_storey_visible,
        |labels| labels.set_plan_storey,
        |labels| labels.camera_pose,
        |labels| labels.elements,
    ];
    for pick in picks {
        for labels in [&Labels::NATIVE_EN, &Labels::NATIVE_DE] {
            assert!(json.contains(pick(labels).as_str()), "the viewer manifest lacks '{}'", pick(labels).as_str());
        }
    }
    assert!(json.contains("Bauteil") && json.contains("Ansicht") && json.contains("Grundriss"), "the German texts are in the manifest");
}

#[semio_framework_async_macros::async_test]
async fn the_layout_tabs_are_the_localized_window_labels_not_english_text() {
    assert_eq!(view::layout(), semio_plugin::create_default_layout(&[world::WINDOW_KIND_ID.into(), plan::WINDOW_KIND_ID.into()], Axis::Horizontal, Some(&[0.6, 0.4]), None), "no tab titles of its own: the windows' labels name the tabs");
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_is_named_in_the_viewers_language() {
    let model = parse_dsl(BIM_EXAMPLE_TEXT).expect("the committed demo parses");
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&model, &history);
    let cfg = ConfigView { snapshot: &NoConfig {}, window: None };
    for (locale, expected) in [(Locale::En, "Unknown body: nowhere"), (Locale::De, "Unbekannter Bereich: nowhere")] {
        let tree = <BimModelViewer as ArtifactViewer>::render("nowhere", &doc, &cfg, &ViewModel::new(locale, Terminology::Native)).expect("renders a label");
        assert!(artifact_app_laws::project_and_retire_fixture_tree(tree).expect("projects").contains(expected), "{locale:?}");
    }
}

#[test]
fn viewer_opens_authored_catalogue_without_document_mutation_commands() {
    use semio_plugin::ArtifactApp;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️catalogue.json")).unwrap();
    let sources = <BimModelViewer as ArtifactViewer>::examples();
    for case in fixture["examples"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let expected = sources.iter().find(|source| source.id() == id).expect("authored example").document();
        let actual = <ViewerApp<BimModelViewer> as ArtifactApp>::catalogue_example_document(id).expect("catalogue").expect("known example");
        assert_eq!(actual, expected);
        let snapshot = parse_dsl(&actual).expect("example snapshot");
        assert_eq!(snapshot.project.name, case["name"].as_str().unwrap());
        assert!(!snapshot.storeys.is_empty());
    }
    let refusal = <ViewerApp<BimModelViewer> as ArtifactApp>::catalogue_example_document(fixture["unknown"].as_str().unwrap()).expect("catalogue").expect_err("unknown example");
    assert_eq!(refusal.code.0, "app.example.unknown");
    let definition = create_bim_viewer();
    let command = definition.commands.iter().find(|command| command.id == fixture["command"].as_str().unwrap()).expect("view command");
    assert_eq!(command.kind, ActionKind::View);
    assert_eq!(command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    assert!(semio_framework::validate_interactive_job_classification(std::iter::empty(), std::iter::once((definition.id.as_str(), command))).is_ok());
    assert!(command.args.iter().any(|arg| arg.id == fixture["argument"].as_str().unwrap()));
    assert!(definition.commands.iter().all(|command| command.kind != ActionKind::Mutation));
}

#[test]
fn addressed_viewer_catalogue_command_loads_house_and_office() {
    std::thread::Builder::new().name("bim-viewer-catalogue".into()).stack_size(16 * 1024 * 1024)
        .spawn(|| semio_framework_async::block_on(exercise_addressed_viewer_catalogue()))
        .expect("catalogue fixture thread").join().unwrap_or_else(|failure| std::panic::resume_unwind(failure));
}

async fn exercise_addressed_viewer_catalogue() {
    use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
    use protocol::snapshot::ArtifactPack;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️catalogue.json")).unwrap();
    let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = Box::new(artifact_app_laws::new_app_with_registry::<ViewerApp<BimModelViewer>>(manifest, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity()).await);
    app.bind_instance_id(93).await;
    let outcome: Result<(), String> = async {
        let address = CommandAddress { owner: CommandOwnerAddress::App { plugin_id: "bim".into(), app_id: semio_plugin::ArtifactApp::instance_id(&app.app).await.to_string() }, command_id: fixture["command"].as_str().unwrap().into() };
        let meta = ActionMeta { instance_id: 93, ..artifact_app_laws::meta(protocol::LOCAL_ACTOR_ID) };
        for case in fixture["examples"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let args = object(&[("exampleId", text(id))]);
            let receipt = artifact_app_laws::dispatch_fixture_command(&mut *app, &address, Some(args), Some(view::BIM_VIEW_MODE_VIEW), &meta, &mut artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.map_err(|error| format!("{id} dispatch: {error:?}"))?;
            if !receipt.mutations.is_empty() { return Err(format!("{id} emitted document mutations")); }
            let effect = receipt.requested_effects.iter().find_map(|effect| match effect {
                semio_framework::kernel::Effect::LoadDocument { pack, .. } | semio_framework::kernel::Effect::LoadOperationDocument { pack, .. } => Some(pack),
                _ => None,
            }).ok_or_else(|| format!("{id} did not emit LoadDocument"))?;
            let snapshot = ModelSnapshot::decode_pack(effect).map_err(|error| format!("{id} pack: {error:?}"))?;
            if snapshot.project.name != case["name"].as_str().unwrap() { return Err(format!("{id} loaded the wrong document")); }
        }
        let args = object(&[("exampleId", text(fixture["unknown"].as_str().unwrap()))]);
        let refused = artifact_app_laws::dispatch_fixture_command(&mut *app, &address, Some(args), Some(view::BIM_VIEW_MODE_VIEW), &meta, &mut artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await;
        if !matches!(refused, Err(ref error) if format!("{error:?}").contains("app.example.unknown")) { return Err(format!("unknown example was not refused: {refused:?}")); }
        Ok(())
    }.await;
    artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("viewer terminal close");
    outcome.expect("addressed Viewer catalogue");
}

#[test]
fn the_viewer_has_the_shortcuts_of_the_editor_and_says_how_much_it_hides() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🙈️hidden.json")).unwrap();
    let def = create_bim_viewer();
    for (keys, action) in fixture["keys"].as_object().unwrap() {
        assert!(def.keybindings.iter().any(|binding| binding.keys == *keys && binding.action.action == action.as_str().unwrap()), "{keys}");
    }
    let model = parse_dsl(BIM_EXAMPLE_TEXT).expect("the committed demo parses");
    for case in fixture["cases"].as_array().unwrap() {
        let list = |name: &str| case[name].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
        for (name, locale) in [("en", Locale::En), ("de", Locale::De)] {
            let status = hidden_status(&model, &list("hidden"), &list("isolated"), &ViewModel::new(locale, Terminology::Native));
            assert_eq!(status.as_deref(), case[name].as_str(), "{case}");
        }
    }
}
