pub mod context {
    
    use super::super::*;
    use semio_os::{ArtifactPresentation, MediaClass, MediaForm, PortMultiplicity, apply_workflow_operation, register_app_io};
    use semio_os::{MediaPortDirection, MediaPortSpec, MediaType, WorkflowMediaPort, WorkflowNode};
    use semio_ui_locale::{LocalizedLabel};
use semio_plugin::{App, AppIo, HistoryView};
    
    pub fn empty_history() -> HistoryView {
        HistoryView::empty()
    }
    
    pub type SpaceVcsApp = semio_plugin::VcsArtifactApp<SpaceApp>;
    
    /// 🧰️ The registry-backed app every test drives, with the fixture's ONE original caller scope (field `1`) every call threads through `cx()`; it closes to terminal-empty ownership when dropped, unless a test closed it earlier.
    pub struct SpaceTestApp(pub SpaceVcsApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope, bool);

    impl std::ops::Deref for SpaceTestApp {
        type Target = SpaceVcsApp;
        fn deref(&self) -> &SpaceVcsApp {
            &self.0
        }
    }

    impl std::ops::DerefMut for SpaceTestApp {
        fn deref_mut(&mut self) -> &mut SpaceVcsApp {
            &mut self.0
        }
    }

    impl Drop for SpaceTestApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                close_app(self);
            }
        }
    }

    /// 🕹️ Creates a fixture with the real manifest registry and graph interaction domain.
    ///
    /// 🔗️ The instance id is BOUND here: a retained (migrated) tool command is refused with
    /// `interactive-job.live-instance` unless the app's mounted live instance id equals the
    /// dispatching `ActionMeta`'s, and every fixture in this tree dispatches as `meta("local")`.
    pub async fn app_with_registry() -> SpaceTestApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        let mut app = semio_plugin::artifact_app_laws::new_registered_app::<SpaceApp, _>(create_space_app(), semio_os_kernel::ActorId(semio_os_kernel::os_spr::LOCAL_ACTOR_ID.into()), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut identity).await;
        semio_plugin::PluginApp::bind_instance_id(&mut app, semio_plugin::artifact_app_laws::meta("local").instance_id).await;
        SpaceTestApp(app, scope, false)
    }

    /// 🧹️ Closes `app` to terminal-empty ownership exactly once; `#[track_caller]` so a refusal names WHICH app did not get there.
    #[track_caller]
    pub fn close_app(app: &mut SpaceTestApp) {
        if !std::mem::replace(&mut app.2, true) {
            semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("same original Space app close");
        }
    }

    pub async fn dispatch(app: &mut SpaceTestApp, command: SpaceCommand) -> semio_plugin::InvocationResult {
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &semio_plugin::artifact_app_laws::meta("local"), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut identity, app.1.cx()).await.expect("dispatch")
    }

    /// 🔁️ Dispatches one retained tool command and settles its publication — the admission receipt
    /// alone publishes nothing.
    pub(crate) async fn dispatch_settled(app: &mut SpaceTestApp, command: SpaceCommand) {
        dispatch(app, command).await;
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut identity, app.1.cx()).await.expect("typed operation publication");
    }

    /// 🔖️ Dispatches one framework-reserved action and settles its publication, as the host does for `commitCheckpoint`/`checkoutCheckpoint`.
    pub async fn reserved_action(app: &mut SpaceTestApp, action: &str, args: semio_framework::DslValue) {
        let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
        let policy = semio_plugin::artifact_app_laws::fixture_mounted_policy();
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(args), &semio_plugin::artifact_app_laws::meta("local"), &mut identity, app.1.cx(), policy.close).await.expect("reserved action admission");
        semio_plugin::app::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("reserved action publication");
    }

    /// 🖼️ The projected body tree of `body_key` as JSON under the native English view.
    pub async fn render_body(app: &mut SpaceTestApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render")
    }

    /// 🕹️ Routes through `SpaceCommand::dispatch` (the `app_commands!`-generated, framework-fixed
    /// 3-arg path — ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM), NOT
    /// `SpaceApp::handle` (which now needs a real `InteractionView`, only obtainable through a full
    /// `VcsArtifactApp` dispatch — see `context::app`/`dispatch` below for that path). The 7 commands
    /// that read live selection (`deleteSelection`/`nodeGraphEdit`/`reorganizeWorkflow`/
    /// `copyAppInstance`/`duplicateAppInstance`/`removeAppInstance`/`renameAppInstance`) fall back to
    /// treating the selection as empty here — exactly the same degradation `SpaceApp::render`'s own
    /// selection-dependent branches already carry — so this helper stays usable for every OTHER
    /// command's non-selection-dependent behavior unchanged.
    pub async fn studio_emit(projection: &WorkflowSnapshot, config: &SpaceConfig, command: &SpaceCommand) -> Result<Emit<WorkflowMutation, SpaceConfigMutation>, Fault> {
        let history = empty_history();
        let doc = ArtifactView::new(projection, &history);
        let cfg = ConfigView { snapshot: config, window: None };
        command.dispatch(&doc, &cfg)
    }
    
    /// 📽️ Folds studio document operations onto a projection the way the store would (minus history).
    pub async fn apply_mutations(projection: &WorkflowSnapshot, operations: &[WorkflowMutation]) -> WorkflowSnapshot {
        operations.iter().fold(projection.clone(), |current, operation| apply_workflow_operation(&current, operation))
    }
    
    /// 📽️ Folds studio config operations onto a config snapshot the way the store would.
    pub async fn apply_config(config: &SpaceConfig, operations: &[SpaceConfigMutation]) -> SpaceConfig {
        apply_config_mutations(config, operations).await
    }
    
    /// 🪪️ Canonical surface id for a synthetic test-registry app (ticket
    /// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET §1) — every `App::builder(...)` id must parse
    /// via `semio_framework::parse_surface_app_id`, so this mirrors `surface_app_id` over a throwaway
    /// `s.<slug>@1/*` dialect. Shared by `seed_app` and every command test module that dispatches
    /// `SpawnApp`/looks the registration back up, so both sides agree on the same string.
    pub async fn test_surface_id(slug: &str) -> String {
        semio_framework::surface_app_id(&semio_framework::ArtifactDialect { artifact_kind: format!("s.{slug}"), standard: "1".into(), subset: "*".into() }, semio_framework::AppRole::Editor)
    }
    
    async fn seed_app(plugin_id: &str, app_id: &str, label: &str, document: &[&str], artifact_schema: &str, ports: Vec<MediaPortSpec>) {
        let surface_id = test_surface_id(app_id).await;
        let definition = App::builder(surface_id, LocalizedLabel::data(label))
            .await
            .document(document.iter().map(|segment| segment.to_string()))
            .mode("edit", LocalizedLabel::native("Edit", "Bearbeiten"), "pencil")
            .await
            .window_kind("main", LocalizedLabel::native("Main", "Hauptansicht"), format!("{app_id}.main"), semio_ui_contract::SurfaceKind::Canvas2d, "square-pen")
            .await
            .io(AppIo::from_artifact(artifact_schema, MediaType { class: MediaClass::Data, form: MediaForm::Value }, ArtifactPresentation { id: app_id.into(), name: label.into(), dimension: String::new(), component_kind: app_id.into() })
                .await
                .with_ports(ports)
                .await)
            .await
            .build_definition();
        register_app_io(plugin_id, &definition);
    }
    
    pub async fn seed_draw_plugin() {
        seed_app("draw", "draw", "Draw", &["semio", "draw"], "draw.document", Vec::new()).await;
    }
    
    pub async fn seed_multi_port_plugins() {
        let puzzle_ports = vec![
            MediaPortSpec {
                id: "in-a".into(),
                label: LocalizedLabel::data("In A"),
                direction: MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
                kind_id: Some("topology".into()),
                required: false,
                multiplicity: PortMultiplicity::One,
            },
            MediaPortSpec {
                id: "out-a".into(),
                label: LocalizedLabel::data("Out A"),
                direction: MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
                kind_id: Some("topology".into()),
                required: false,
                multiplicity: PortMultiplicity::One,
            },
            MediaPortSpec {
                id: "out-b".into(),
                label: LocalizedLabel::data("Out B"),
                direction: MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
                kind_id: Some("topology".into()),
                required: false,
                multiplicity: PortMultiplicity::One,
            },
        ];
        seed_app("puzzle.5d", "puzzle5d", "Puzzle 5D", &["semio", "puzzle", "5d"], "puzzle5d.document", puzzle_ports).await;
    
        let shooting_ports = vec![MediaPortSpec {
            id: "scene-in".into(),
            label: LocalizedLabel::data("Scene"),
            direction: MediaPortDirection::In,
            media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
            kind_id: Some("2d.shooting".into()),
            required: true,
            multiplicity: PortMultiplicity::One,
        }];
        seed_app("shooting", "shooting", "Shooting", &["semio", "shooting"], "shooting.document", shooting_ports).await;
    }
    
    pub async fn test_node(id: &str, inputs: Vec<WorkflowMediaPort>, outputs: Vec<WorkflowMediaPort>) -> WorkflowNode {
        WorkflowNode {
            id: id.into(),
            plugin_id: "test".into(),
            app_id: "test".into(),
            label: id.into(),
            yields: String::new(),
            artifact_ref: format!("artifacts/{id}"),
            config_ref: format!("config/{id}"),
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
            inputs,
            outputs,
        }
    }
    
    pub async fn test_port(node_id: &str, spec_id: &str, direction: MediaPortDirection, media_type: MediaType, kind_id: &str) -> WorkflowMediaPort {
        let dir_word = match direction {
            MediaPortDirection::In => "in",
            MediaPortDirection::Out => "out",
        };
        WorkflowMediaPort { id: format!("{node_id}:{spec_id}:{dir_word}"), spec: MediaPortSpec { id: spec_id.into(), label: LocalizedLabel::data(spec_id), direction, media_type, kind_id: Some(kind_id.into()), required: false, multiplicity: PortMultiplicity::One } }
    }
}

use super::*;
use semio_hub_space_foundation::config::{ActiveNodeSetting, FocusedNodeSetting, SpaceIdSetting, WorkflowEngagementInputSetting};

//#region 🧪️RetainedConfigOracle
#[test]
fn retained_config_preparation_matches_the_json_oracle_and_rejects_maximum_plus_one() {
    let base = SpaceConfig::default();
    let base_value = semio_framework_pack_json::from_dsl_value(&semio_framework_value_intrinsic::ToValue::to_value(&base));
    let mut expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&base_value)).expect("third-party JSON decode");
    expected["workflowEngagementInput"] = serde_json::json!("draft");
    let draft = SpaceConfigMutation::SetWorkflowEngagementInput(WorkflowEngagementInputSetting { value: "draft".into() });
    let (post, _messages) = store::apply_mutation(&base, &draft).expect("bounded config candidate");
    let post_value = semio_framework_pack_json::from_dsl_value(&semio_framework_value_intrinsic::ToValue::to_value(&post));
    let post_oracle: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&post_value)).expect("third-party JSON decode");
    assert_eq!(post_oracle, expected);
    let inverse = protocol::ColdMutation::inverse(&draft, &base).expect("bounded config inverse");
    assert!(matches!(inverse.as_slice(), [SpaceConfigMutation::SetWorkflowEngagementInput(WorkflowEngagementInputSetting { value })] if *value == base.workflow_engagement_input));
    let factory = space_retained_store_preparation::<SpaceConfig, SpaceConfigMutation>("space-studio-config-retained-law", SPACE_CONFIG_RETAINED_BYTES).expect("space lanes always supply a preparation factory");
    let lane = store::os_store::store_schema::HistoryLane::Document;
    let sized = |bytes: usize| factory.preflight(&SpaceConfigMutation::SetWorkflowEngagementInput(WorkflowEngagementInputSetting { value: "x".repeat(bytes) }), lane);
    let (mut maximum, mut ceiling) = (0usize, SPACE_CONFIG_RETAINED_BYTES);
    while maximum < ceiling {
        let probe = (maximum + ceiling).div_ceil(2);
        if sized(probe).is_ok() {
            maximum = probe;
        } else {
            ceiling = probe - 1;
        }
    }
    assert!(maximum > 8_192, "the retained config lane must admit a text well beyond one toggle, admitted {maximum}");
    assert!(sized(maximum).expect("maximum text is admitted").retained_bytes <= SPACE_CONFIG_RETAINED_BYTES);
    assert!(sized(maximum + 1).is_err(), "the retained config lane must refuse maximum plus one");
    for admitted in [
        SpaceConfigMutation::SetClipboard(ClipboardSetting { node_ids: Vec::new() }),
        SpaceConfigMutation::SetSpaceId(SpaceIdSetting { space_id: Some("demo".into()), workflow_artifact_id: None }),
        SpaceConfigMutation::SetActiveNode(ActiveNodeSetting { node_id: Some("node-1".into()) }),
        SpaceConfigMutation::SetFocusedNode(FocusedNodeSetting { node_id: Some("node-1".into()) }),
    ] {
        assert!(factory.preflight(&admitted, lane).is_ok(), "the retained config lane must admit the session mutation published by openSpace/openInstance/spawnApp");
        assert!(store::apply_mutation(&base, &admitted).is_ok());
    }
    let active = SpaceConfigMutation::SetActiveNode(ActiveNodeSetting { node_id: Some("node-1".into()) });
    let footprint = factory.preflight(&active, lane).expect("active node footprint");
    assert!(footprint.retained_bytes <= 4_096, "one real session config turn must fit the host's fixed 4 KiB typed-operation page grant, priced {}", footprint.retained_bytes);
    assert_eq!(footprint.work_items, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS);
}
//#endregion 🧪️RetainedConfigOracle
use crate::demo_space_projection;
use crate::unit_tests::context::{empty_history, studio_emit};
use semio_plugin::artifact_app_laws as plugin_laws;
use semio_plugin::{PluginApp, VcsArtifactApp};
use semio_hub_space_foundation::{S_PLAY_APP_ID, S_PLAY_CATALOGUE_BODY_KEY, S_PLAY_PARAMETERS_BODY_KEY, S_STUDIO_EXAMPLES};

//#region 🧪️RetainedCatalogOracle
#[derive(Debug, PartialEq, Eq)]
struct SpaceRetainedCatalogSummary {
    routes: usize,
    bounded: usize,
    batch: usize,
    migrated: usize,
    unique: bool,
    bounded_ids: std::collections::BTreeSet<String>,
    migrated_ids: std::collections::BTreeSet<String>,
    host_only_ids: std::collections::BTreeSet<String>,
}

trait SpaceRetainedCatalogOracle {
    fn summarize(&self, fixture: &str) -> SpaceRetainedCatalogSummary;
}

struct SerdeJsonSpaceRetainedCatalogOracle;

impl SpaceRetainedCatalogOracle for SerdeJsonSpaceRetainedCatalogOracle {
    fn summarize(&self, fixture: &str) -> SpaceRetainedCatalogSummary {
        let document: semio_framework_pack_json::Value = semio_framework_pack_json::parse(fixture, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("language-neutral retained catalog fixture");
        let routes = document.get("routes").and_then(semio_framework_pack_json::Value::as_array).expect("routes array");
        let bounded_ids = routes
            .iter()
            .filter(|route| route.get("execution").and_then(semio_framework_pack_json::Value::as_str) == Some("bounded"))
            .filter_map(|route| route.get("id").and_then(semio_framework_pack_json::Value::as_str).map(str::to_string))
            .collect::<std::collections::BTreeSet<_>>();
        let batch = routes.iter().filter(|route| route.get("execution").and_then(semio_framework_pack_json::Value::as_str) == Some("batch")).count();
        let migrated_ids =
            routes.iter().filter(|route| route.get("status").and_then(semio_framework_pack_json::Value::as_str) == Some("Migrated")).filter_map(|route| route.get("id").and_then(semio_framework_pack_json::Value::as_str).map(str::to_string)).collect::<std::collections::BTreeSet<_>>();
        let host_only_ids = document
            .get("publicationContracts")
            .and_then(semio_framework_pack_json::Value::as_array)
            .expect("publication contracts array")
            .iter()
            .filter(|contract| contract.get("lanes").and_then(semio_framework_pack_json::Value::as_array).is_some_and(|lanes| lanes.as_slice() == [semio_framework_pack_json::Value::String("HostOnly".into())]))
            .filter_map(|contract| contract.get("toolId").and_then(semio_framework_pack_json::Value::as_str).map(str::to_string))
            .collect::<std::collections::BTreeSet<_>>();
        let ids = routes.iter().filter_map(|route| route.get("id").and_then(semio_framework_pack_json::Value::as_str)).collect::<std::collections::BTreeSet<_>>();
        SpaceRetainedCatalogSummary { routes: routes.len(), bounded: bounded_ids.len(), batch, migrated: migrated_ids.len(), unique: ids.len() == routes.len(), bounded_ids, migrated_ids, host_only_ids }
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_command_catalog_matches_the_serde_json_oracle() {
    let oracle = SerdeJsonSpaceRetainedCatalogOracle.summarize(include_str!("../🧫️fixtures/🧫️retained-command-limits/🔣️.json"));
    let bounded_ids = SPACE_BOUNDED_TOOL_IDS.iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    let host_only_ids = <SpaceCommandJobFactory as semio_plugin::ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS
        .iter()
        .filter(|contract| contract.lanes == [semio_plugin::ArtifactToolPublicationLane::HostOnly])
        .map(|contract| contract.tool_id.to_string())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(oracle, SpaceRetainedCatalogSummary { routes: 41, bounded: 41, batch: 0, migrated: 41, unique: true, bounded_ids: bounded_ids.clone(), migrated_ids: bounded_ids.clone(), host_only_ids: host_only_ids.clone() });
    assert_eq!(bounded_ids.len(), SPACE_BOUNDED_TOOL_IDS.len());
    assert_eq!(host_only_ids.len(), 11);
}

#[semio_framework_async_macros::async_test]
async fn retained_publication_oracle_rejects_hostile_tool_and_lane_fixtures() {
    let fixture = include_str!("../🧫️fixtures/🧫️retained-command-limits/🔣️.json");
    let expected = ["presenceHeartbeat", "setActiveExample", "importSpacePack", "goHome", "navigateVirtualFileSystemNode", "importSpacePackPayload", "setAppRegistrations"].iter().map(|id| (*id).to_string()).collect::<std::collections::BTreeSet<_>>();
    let wrong_lane = fixture.replacen("\"HostOnly\"", "\"Artifact\"", 1);
    let wrong_tool = fixture.replacen("\"setActiveExample\"", "\"forgedTool\"", 1);
    assert_ne!(SerdeJsonSpaceRetainedCatalogOracle.summarize(&wrong_lane).host_only_ids, expected);
    assert_ne!(SerdeJsonSpaceRetainedCatalogOracle.summarize(&wrong_tool).host_only_ids, expected);
}
//#endregion 🧪️RetainedCatalogOracle

#[semio_framework_async_macros::async_test]
async fn initial_snapshot_is_empty_not_demo() {
    let app = context::app_with_registry().await;
    assert!(app.snapshot().expect("projection").graph.nodes.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn node_graph_viewport_writes_typed_workflow_camera_config() {
    let projection = empty_workflow_snapshot().await;
    let config = SpaceConfig::default();
    let viewport = semio_os_kernel::Viewport2d { x: 17.0, y: -9.0, zoom: 2.5 };
    let emit = context::studio_emit(&projection, &config, &SpaceCommand::NodeGraphViewport(semio_hub_space_commands_authoring::node_graph_viewport::NodeGraphViewport { viewport })).await.expect("viewport");
    assert!(emit.artifact_mutations.is_empty());
    let next = context::apply_config(&config, &emit.config_mutations).await;
    assert_eq!(next.camera.get(semio_hub_space_foundation::S_PLAY_WINDOW_WORKFLOW), Some(&semio_hub_space_foundation::config::SpaceWindowCamera { x: viewport.x, y: viewport.y, zoom: viewport.zoom }));
}

#[semio_framework_async_macros::async_test]
async fn demo_document_has_instances_and_edges() {
    let projection = demo_space_projection().await;
    assert!(projection.graph.nodes.len() >= 5);
    assert!(!projection.graph.edges.is_empty());
    let validation = semio_os::validate_workflow(&projection.graph);
    assert!(validation.ok, "demo workflow must validate: {:?}", validation.errors);
}

#[semio_framework_async_macros::async_test]
async fn space_window_kind_actions_scope_editing_to_workflow() {
    let definition = create_space_app().await.definition;
    let resolve = |window_id: &str| -> Vec<String> {
        let window = definition.window_kinds.iter().find(|window| window.id == window_id).unwrap();
        semio_plugin::resolve_window_actions(&definition, window).into_iter().map(|action| action.id.clone()).collect()
    };
    let graph = resolve(semio_hub_space_foundation::S_PLAY_WINDOW_WORKFLOW);
    let vfs = resolve(crate::modes::main::windows::media_vfs::S_PLAY_WINDOW_MEDIA_VFS);
    let dag = resolve(crate::modes::main::windows::compiled_dag::S_PLAY_WINDOW_COMPILED_DAG);
    for graph_operation in ["spawnApp", "connectMediaPorts", "removeAppInstance", "exportMedia", "addParameter"] {
        assert!(graph.contains(&graph_operation.to_string()), "Workflow must expose {graph_operation}");
        assert!(!vfs.contains(&graph_operation.to_string()), "Media VFS must NOT expose {graph_operation}");
        assert!(!dag.contains(&graph_operation.to_string()), "Compiled DAG must NOT expose {graph_operation}");
    }
    assert!(vfs.contains(&"navigateVirtualFileSystemNode".to_string()));
    assert!(!graph.contains(&"navigateVirtualFileSystemNode".to_string()));
    assert!(dag.contains(&"compiledDagEngagementSubmit".to_string()));
    assert!(!graph.contains(&"compiledDagEngagementSubmit".to_string()));
    for shared in ["setActiveExample", "goHome"] {
        assert!(graph.contains(&shared.to_string()) && vfs.contains(&shared.to_string()) && dag.contains(&shared.to_string()), "{shared} stays global");
    }
}

#[semio_framework_async_macros::async_test]
async fn space_manifest_uses_studio_app_id() {
    let app = create_space_app().await;
    assert_eq!(app.definition.id, S_PLAY_APP_ID);
    assert_eq!(app.definition.controller_id, "s.space.studio@1/*#editor");
}

/// 🪪️ `ArtifactStore::dispatch_inner`'s `CommitCheckpoint` arm (🏪️store `🦀️.rs`) rejects an
/// empty checkpoint (`VcsError::ValidationFailed("cannot create an empty checkpoint")`) — a
/// freshly-constructed `VcsArtifactApp` has no uncommitted edits at all (no `genesis()` on
/// `SpaceApp`, empty `initial_snapshot`), so this must spawn a real edit before committing, exactly
/// like the sibling `checkout_checkpoint_restores_projection` below.
#[semio_framework_async_macros::async_test]
async fn commit_checkpoint_round_trips_projection() {
    use semio_hub_space_commands_authoring::spawn_app;
    context::seed_draw_plugin().await;
    let mut app = context::app_with_registry().await;
    context::dispatch_settled(&mut app, SpaceCommand::SpawnApp(semio_hub_space_commands_authoring::spawn_app::SpawnApp { plugin_id: "draw".into(), app_id: context::test_surface_id("draw").await, x: 80.0, y: 80.0 })).await;
    let before = app.snapshot().expect("projection").graph.nodes.len();
    let commit_args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "message": "snapshot" }));
    context::reserved_action(&mut app, "commitCheckpoint", commit_args).await;
    assert_eq!(app.snapshot().expect("projection").graph.nodes.len(), before);
    context::close_app(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn checkout_checkpoint_restores_projection() {
    use semio_hub_space_commands_authoring::spawn_app;
    context::seed_draw_plugin().await;
    let mut app = context::app_with_registry().await;
    let before = app.snapshot().expect("projection").graph.nodes.len();
    context::dispatch_settled(&mut app, SpaceCommand::SpawnApp(semio_hub_space_commands_authoring::spawn_app::SpawnApp { plugin_id: "draw".into(), app_id: context::test_surface_id("draw").await, x: 80.0, y: 80.0 })).await;
    let commit_args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "message": "after-first-spawn" }));
    context::reserved_action(&mut app, "commitCheckpoint", commit_args).await;
    let after_first = app.snapshot().expect("projection").graph.nodes.len();
    assert!(after_first > before);
    let files = app.document_pack().await.expect("document pack");
    let parsed: store::os_store::text_format::ParsedDocumentText<WorkflowSnapshot, WorkflowMutation> = store::os_store::text_format::parse_document_pack(&files.pack, &files.spr, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("parse document pack");
    let checkpoint_id = parsed.envelope.vcs.checkpoints[0].id.clone();
    semio_os_store_test_support::retire_parsed_document(parsed);
    context::dispatch_settled(&mut app, SpaceCommand::SpawnApp(semio_hub_space_commands_authoring::spawn_app::SpawnApp { plugin_id: "draw".into(), app_id: context::test_surface_id("draw").await, x: 80.0, y: 80.0 })).await;
    assert!(app.snapshot().expect("projection").graph.nodes.len() > after_first);
    let checkout_args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "checkpointId": checkpoint_id }));
    context::reserved_action(&mut app, "checkoutCheckpoint", checkout_args).await;
    assert_eq!(app.snapshot().expect("projection").graph.nodes.len(), after_first);
    context::close_app(&mut app);
}

/// 🧪️ The definitional proof: two independent instances start from `SpaceApp::initial_snapshot()`
/// (genuinely EMPTY — `paired_apps`/`new_app::<A>(semio_os_kernel::ActorId(semio_os_kernel::os_spr::LOCAL_ACTOR_ID.into()))` never seed the bundled demo projection; this
/// test previously assumed otherwise and dispatched a rename against a node id that could never
/// exist in either instance, which the missing-target guard correctly rejected once the crate could
/// finally link and run this test for the first time), apply DISJOINT edits (A spawns a "draw"
/// instance, B spawns a "shooting" instance from a different plugin), and exchanging operations
/// over a backbone converges both sides onto the same projection — impossible under whole-document
/// `setDocument` snapshots, where one side's write would clobber the other's.
///
/// 🚧️ BLOCKED (2026-08-17, lane 2-G): fails with `Fault { code: "module.vcs", message:
/// "validation failed: change ... has an invalid edit reference ..." }` inside `pump b`
/// (`assert_two_instances_converge`'s own `instance_b.handle_action("commitCheckpoint", ...)`,
/// `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs:5852`, itself calling into
/// `🏪️store/🦀️.rs`'s `validate_durable_history`/`CommitCheckpoint` handling). Confirmed via
/// two independent isolated (`--test-threads=1`) reproductions that this is NOT specific to
/// "shooting" or to using two different plugins: substituting a second `draw` spawn (different
/// position) at B reproduces the identical fault. This is therefore a genuine, pre-existing
/// framework bug in the backbone-relay + checkpoint path for CREATE-type mutations (`AddNode`),
/// never exercised before this lane: the ORIGINAL test always failed earlier, at `instance_b`'s own
/// `dispatch_typed` (missing-target, since it renamed a node id that never existed), so this
/// checkpoint code path was never reached by any test until the canonical-surface-id fix let this
/// suite compile and run for the first time. `🏪️store/**` and `🔌️plugin/**` are both under
/// `🧰️framework/**` — forbidden to this lane. Left failing per the brief's explicit instruction
/// ("never delete/#\[ignore\] to force green; leave failing + sharedFileRequest"); see this lane's
/// `📓️w2-g-report.md` for the sharedFileRequest.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_on_disjoint_edits_via_backbone() {
    use semio_hub_space_commands_authoring::spawn_app;
    context::seed_draw_plugin().await;
    context::seed_multi_port_plugins().await;
    let draw_surface_id = context::test_surface_id("draw").await;
    let shooting_surface_id = context::test_surface_id("shooting").await;
    plugin_laws::assert_two_registered_instances_converge::<SpaceApp, (usize, usize), _, _>(
        "mem://s-studio-convergence",
        || create_space_app(),
        SpaceCommand::SpawnApp(semio_hub_space_commands_authoring::spawn_app::SpawnApp { plugin_id: "draw".into(), app_id: draw_surface_id, x: 80.0, y: 80.0 }),
        SpaceCommand::SpawnApp(semio_hub_space_commands_authoring::spawn_app::SpawnApp { plugin_id: "shooting".into(), app_id: shooting_surface_id, x: 300.0, y: 100.0 }),
        move |app| {
            let projection = app.snapshot().expect("projection");
            let draw_count = projection.graph.nodes.iter().filter(|node| node.plugin_id == "draw").count();
            let shooting_count = projection.graph.nodes.iter().filter(|node| node.plugin_id == "shooting").count();
            (draw_count, shooting_count)
        },
        plugin_laws::fixture_mounted_policy(),
        &mut plugin_laws::fixture_identity(),
    )
    .await;
}

#[semio_framework_async_macros::async_test]
async fn space_declares_expected_actions_and_examples() {
    let studio = create_space_app().await;
    let workflow = studio.definition.window_kinds.iter().find(|window| window.id == semio_hub_space_foundation::S_PLAY_WINDOW_WORKFLOW).expect("workflow window");
    assert!(workflow.actions.iter().any(|action| action.id == "spawnApp"));
    assert!(workflow.actions.iter().any(|action| action.id == "reorganizeWorkflow"));
    let registrations = studio.definition.commands.iter().find(|command| command.id == "setAppRegistrations").expect("host registration command");
    assert!(!registrations.in_palette);
    assert_eq!(registrations.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), vec!["json"]);
    assert_eq!(studio.examples.len(), S_STUDIO_EXAMPLES.len());
}

#[semio_framework_async_macros::async_test]
async fn space_labels_resolve_native_english_by_default() {
    let projection = demo_space_projection().await;
    let history = empty_history();
    let doc = ArtifactView::new(&projection, &history);
    let config = SpaceConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let _app = SpaceApp::default();
    let catalogue_tree = SpaceApp::render(S_PLAY_CATALOGUE_BODY_KEY, &doc, &cfg, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await.expect("catalogue tree");
    let catalogue_json = plugin_laws::project_and_retire_fixture_tree(catalogue_tree).expect("catalogue projection");
    assert!(catalogue_json.contains("\"Apps\""));

    let parameters_tree = SpaceApp::render(S_PLAY_PARAMETERS_BODY_KEY, &doc, &cfg, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await.expect("parameters tree");
    let parameters_json = plugin_laws::project_and_retire_fixture_tree(parameters_tree).expect("parameters projection");
    assert!(parameters_json.contains("Add Parameter"));
    assert!(parameters_json.contains("\"Name\""));
    assert!(parameters_json.contains("\"Remove\""));
    assert!(!parameters_json.contains("Parameter hinzufügen"));
}

/// 🗂️ Grouped-disclosure context menu: at most 9 top-level rows (leaves+groups combined) and the
/// destructive `removeAppInstance` row is always the final top-level entry.
#[semio_framework_async_macros::async_test]
async fn space_workflow_context_menu_stays_within_budget_with_destructive_tail() {
    let registry = semio_plugin::AppActionRegistry::from_definition(&create_space_app().await.definition);
    let labels = semio_plugin::resolve_labels::<SStudioLabels>(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let selected_node_ids = vec!["node-1".to_string()];
    let items = space_workflow_context_menu_items(&registry, labels, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), None, &selected_node_ids).await;
    assert!(items.len() <= 9, "top-level context menu rows must stay within budget: {} rows", items.len());
    let last = items.last().expect("non-empty menu");
    assert_eq!(last.id, "remove-instance");
    assert_eq!(last.destructive, Some(true), "removeAppInstance must be the last, destructive top-level row");
}

#[semio_framework_async_macros::async_test]
async fn graph_hit_context_menu_owns_the_remove_target_argument() {
    let registry = semio_plugin::AppActionRegistry::from_definition(&create_space_app().await.definition);
    let labels = semio_plugin::resolve_labels::<SStudioLabels>(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let surface = semio_plugin::ContextMenuSurfaceTarget {
        surface_id: semio_hub_space_foundation::S_PLAY_SURFACE_WORKFLOW.into(),
        kind: "nodeGraph".into(),
        hits: vec![semio_plugin::ContextMenuHit { domain: "node".into(), id: "instance-7".into(), label: None }],
        selection: Vec::new(),
        text: None,
    };
    let items = space_workflow_context_menu_items(&registry, labels, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), Some(&surface), &[]).await;
    let remove = items.iter().find(|item| item.action.as_deref() == Some("removeAppInstance")).expect("remove item");
    assert_eq!(remove.args.as_ref().and_then(|args| args.get("nodeId")).and_then(DslValue::as_str), Some("instance-7"));
}

// 🌉️ Keeps `studio_emit`/`empty_history` imports exercised at this module's own level too (every
// command-group file also imports them directly from `test context`).
#[semio_framework_async_macros::async_test]
async fn artifact_app_laws_studio_emit_smoke_test() {
    let projection = demo_space_projection().await;
    let config = SpaceConfig::default();
    let _ = empty_history();
    let _ = studio_emit(&projection, &config, &SpaceCommand::GoHome(semio_hub_space_commands_media::go_home::GoHome {})).await.expect("handle");
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<SpaceApp>(|| semio_framework_async::poll::resolve_ready(create_space_app()).definition).await;
}
