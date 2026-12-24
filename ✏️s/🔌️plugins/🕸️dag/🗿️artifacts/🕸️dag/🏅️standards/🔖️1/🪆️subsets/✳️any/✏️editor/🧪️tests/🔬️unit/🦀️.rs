use crate::{editor::dag::commands::add_node, editor::dag::commands::patch_dag_nodes, editor::dag::commands::remove_node, editor::dag::commands::rename_dag_node};
use crate::{editor::dag::commands::connect_media_ports, editor::dag::commands::delete_selection, editor::dag::commands::disconnect, editor::dag::commands::move_media_node, editor::dag::commands::node_graph_edit};
use crate::{editor::dag::commands::graph_pointer_down, editor::dag::commands::node_graph_viewport};
use crate::{editor::dag::commands::export_graph, editor::dag::commands::import_graph, editor::dag::commands::import_graph_request};
use crate::{editor::dag::config::DagConfig, editor::dag::config::DagConfigMutation};
use crate::editor::dag::modes::edit;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ContextMenuRequest;
use semio_plugin::EditorApp;
use semio_plugin::HierarchyProvider;
use semio_plugin::InteractionRef;
use crate::editor::dag::{DAG_RETAINED_TOOL_IDS, DAG_RETAINED_PUBLICATION_CONTRACTS, DagRetainedCommandJobFactory, dag_config_footprint, prepare_dag_config};
pub(crate) mod context {
    use crate::editor::dag::*;
    use semio_plugin::artifact_app_laws::new_app_with_registry_and_members as framework_new_app_with_registry;
    use semio_plugin::{EditorApp, PluginApp, VcsArtifactApp, ViewModel};
    
    /// 🕸️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the app's paid close.
pub struct DagApp(pub VcsArtifactApp<EditorApp<DagPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for DagApp {
    type Target = VcsArtifactApp<EditorApp<DagPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for DagApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
    
    /// 🧪️ An app instance using its declared tool catalog and concrete factories, bound to the live
    /// runtime instance `meta("local")` addresses. Binding is mandatory now that every document verb
    /// is classified `Migrated`: an unbound wrapper answers every typed dispatch
    /// `interactive-job.live-instance: typed command does not belong to the mounted live app instance`.
    pub async fn new_app() -> DagApp {
        let mut app = new_app_with_registry().await;
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(1));
        app
    }
    
    /// ✏️ Adapts `create_dag_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `new_app_with_registry`'s framework test context signature (contract §2.5 gap 3,
    /// not yet updated for the `AppDefinition`-returning convention) still expects.
    pub fn dag_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_dag_app(), examples: Vec::new() }
    }

    semio_plugin::composed_reload_law!("dag", DagPlayApp, dag_app_manifest_for_tests, "../..");
    semio_plugin::composed_child_history_law!("dag", DagPlayApp, dag_app_manifest_for_tests, [("addNode", r#"{"kind":"computation","x":40.0,"y":60.0}"#)]);

    /// 🧸️ The live scene composed from the app's `content` member store (design §20.15: the parent holds no content).
    pub async fn live_scene(app: &DagApp) -> crate::DagScene {
        use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
        use store::{snapshot::ArtifactPack, SpaceMember, ReferenceSpaceMember};
        let snapshot = app.snapshot().expect("DAG parent projection");
        let bytes = app.child_store("content", &snapshot.content.child_id).await.expect("DAG content child").document_pack_bytes().await.expect("DAG content child pack");
        crate::dag_scene_of_content(&SemioGraphSnapshot::decode_pack(&bytes).expect("DAG content child snapshot"))
    }
    
    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
    pub async fn new_app_with_registry() -> DagApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let app = framework_new_app_with_registry::<EditorApp<DagPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(dag_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        DagApp(app, scope)
    }
    
    /// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does, draining
    /// EVERY result page — on a mounted app `dispatch_typed` only QUEUES the operation, so a test
    /// reading `app.snapshot()` straight afterwards would observe the pre-dispatch document.
    pub async fn settle(app: &mut DagApp) {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
    }

    /// 🎛️ Dispatches one typed command and settles its publication.
    pub async fn dispatch(app: &mut DagApp, command: DagCommand) -> semio_plugin::InvocationResult {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &semio_plugin::artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        settle(app).await;
        result
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it
    /// was driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
    pub fn close(app: &mut DagApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }

    /// 🖼️ Projects one rendered tree through the retained page transport — a bare `serde_json` of
    /// `tree.root` cannot see `BuiltChildren`, whose rows only exist on the retained transport.
    pub async fn render(app: &mut DagApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render json")
    }
}

use crate::editor::dag::*;

//#region 🧪️RetainedConfigOracle
#[test]
fn retained_config_preparation_matches_the_json_oracle_and_rejects_snapshot_input() {
    use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
    let vectors: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../🎚️config/🧪️tests/🧫️fixtures/🔁️mutations.json")).expect("config mutation fixtures");
    for vector in vectors {
        let base: DagConfig = from_json_str(&vector["base"].to_string(), JsonMemberPolicy::Reject).expect("config fixture base");
        let mutation: DagConfigMutation = from_json_str(&vector["mutation"].to_string(), JsonMemberPolicy::Reject).expect("config fixture mutation");
        if matches!(&mutation, DagConfigMutation::ReplaceConfig(_)) {
            assert!(dag_config_footprint(&mutation).is_err());
            assert!(prepare_dag_config(&base, &mutation).is_err());
            continue;
        }
        let (post, inverse) = prepare_dag_config(&base, &mutation).expect("bounded config candidate");
        let expected = &vector["after"];
        assert_eq!(post.camera_x, expected["cameraX"].as_f64().unwrap());
        assert_eq!(post.camera_y, expected["cameraY"].as_f64().unwrap());
        assert_eq!(post.camera_zoom, expected["cameraZoom"].as_f64().unwrap());
        let [restore] = inverse.as_slice() else { panic!("camera preparation must produce one inverse") };
        assert_eq!(prepare_dag_config(&post, restore).expect("restore camera").0, base);
    }
    assert_eq!(super::DAG_CONFIG_PREPARATION_COPY_BYTES, 4_096);
}
//#endregion 🧪️RetainedConfigOracle
use crate::editor::dag::unit_tests::context::{new_app_with_registry, DagApp};
use semio_plugin::PluginApp;

//#region 🔖️CommandSurface
/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(crate) fn every_command() -> Vec<DagCommand> {
    vec![
        DagCommand::AddNode(add_node::AddNode { kind: "slider".into(), x: Some(10.0), y: None }),
        DagCommand::RemoveNode(remove_node::RemoveNode { node_id: "n1".into() }),
        DagCommand::DeleteSelection(delete_selection::DeleteSelection {}),
        DagCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit {
            operations: vec![
                node_graph_edit::DagNodeGraphEditOp::Connect { source_node_id: "n1".into(), source_port_id: "out".into(), target_node_id: "n2".into(), target_port_id: "in".into() },
                node_graph_edit::DagNodeGraphEditOp::Disconnect { synapse_id: "e1".into() },
                node_graph_edit::DagNodeGraphEditOp::Move { gesture_id: "node-drag:1".into(), node_ids: vec!["n1".into()], dx: 4.0, dy: -2.5 },
                node_graph_edit::DagNodeGraphEditOp::SetSlider { widget_id: "n1".into(), value: 6.5 },
                node_graph_edit::DagNodeGraphEditOp::InsertPort { node_id: "n1".into(), side: "input".into(), index: 2 },
                node_graph_edit::DagNodeGraphEditOp::Delete { node_ids: vec!["n1".into()], synapse_ids: vec!["e1".into()] },
            ],
        }),
        DagCommand::ConnectMediaPorts(connect_media_ports::ConnectMediaPorts { source_node_id: "n1".into(), source_port_id: "out".into(), target_node_id: "n2".into(), target_port_id: "in".into() }),
        DagCommand::Disconnect(disconnect::Disconnect { edge_id: "e1".into() }),
        DagCommand::MoveMediaNode(move_media_node::MoveMediaNode { node_id: "n1".into(), x: 1.0, y: 2.0 }),
        DagCommand::RenameDagNode(rename_dag_node::RenameDagNode { old_id: "n1".into(), value: "renamed".into() }),
        DagCommand::PatchDagNodes(patch_dag_nodes::PatchDagNodes { node_ids: vec!["n1".into(), "n2".into()], field: "value".into(), value: "5".into() }),
        DagCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: semio_os_kernel::Viewport2d { x: 1.0, y: 2.0, zoom: 1.5 } }),
        DagCommand::GraphPointerDown(graph_pointer_down::GraphPointerDown {}),
        DagCommand::ExportGraph(export_graph::ExportGraph { format: "graphml".into() }),
        DagCommand::ImportGraphRequest(import_graph_request::ImportGraphRequest {}),
        DagCommand::ImportGraph(import_graph::ImportGraph { name: "g.json".into(), payload: "{}".into() }),
    ]
}

/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every
/// row's wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to hold.
#[semio_framework_async_macros::async_test]
async fn command_surface_has_the_expected_row_count_and_distinct_wire_keywords() {
    let commands = every_command();
    assert_eq!(commands.len(), 14, "every DagCommand row must be covered by every_command()");
    let mut keywords: Vec<String> = commands.iter().map(|command| protocol::OpText::print_op(command).split(' ').next().unwrap_or_default().to_string()).collect();
    keywords.sort();
    keywords.dedup();
    assert_eq!(keywords.len(), commands.len(), "every row's wire keyword must be distinct");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword — what a
/// missing `#[dsl(keyword = ..)]` on a payload struct silently breaks (the record prints with no
/// keyword at all and no longer parses).
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_declared_wire_keyword() {
    let expectations: Vec<(&str, DagCommand)> = vec![
        ("add-node", DagCommand::AddNode(add_node::AddNode { kind: "slider".into(), x: Some(10.0), y: None })),
        ("remove-node", DagCommand::RemoveNode(remove_node::RemoveNode { node_id: "n1".into() })),
        ("delete-selection", DagCommand::DeleteSelection(delete_selection::DeleteSelection {})),
        ("node-graph-edit", DagCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations: Vec::new() })),
        ("connect-media-ports", DagCommand::ConnectMediaPorts(connect_media_ports::ConnectMediaPorts { source_node_id: "n1".into(), source_port_id: "out".into(), target_node_id: "n2".into(), target_port_id: "in".into() })),
        ("disconnect", DagCommand::Disconnect(disconnect::Disconnect { edge_id: "e1".into() })),
        ("move-media-node", DagCommand::MoveMediaNode(move_media_node::MoveMediaNode { node_id: "n1".into(), x: 1.0, y: 2.0 })),
        ("rename-dag-node", DagCommand::RenameDagNode(rename_dag_node::RenameDagNode { old_id: "n1".into(), value: "renamed".into() })),
        ("patch-dag-nodes", DagCommand::PatchDagNodes(patch_dag_nodes::PatchDagNodes { node_ids: vec!["n1".into()], field: "value".into(), value: "5".into() })),
        ("node-graph-viewport", DagCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: semio_os_kernel::Viewport2d { x: 1.0, y: 2.0, zoom: 1.0 } })),
        ("graph-pointer-down", DagCommand::GraphPointerDown(graph_pointer_down::GraphPointerDown {})),
        ("export-graph", DagCommand::ExportGraph(export_graph::ExportGraph { format: "json".into() })),
        ("import-graph-request", DagCommand::ImportGraphRequest(import_graph_request::ImportGraphRequest {})),
        ("import-graph", DagCommand::ImportGraph(import_graph::ImportGraph { name: "g.json".into(), payload: "{}".into() })),
    ];
    for (expected_keyword, command) in expectations {
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected_keyword, "wire keyword drifted for {command:?}: {printed:?}");
    }
}

/// ⚖️ The row whose `Option` fields make `None`/`Some` distinct wire cases (`AddNode` is the only
/// `DagCommand` row with `Option` fields), pinned to the exact bytes captured from the pre-merge
/// `dag_protocol` crate (this ticket's `🧪️wire-baseline-before.txt`, row 1). A regression here is a
/// real format break, not a test-fixture mismatch.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let cases: [(DagCommand, &str, &str); 1] = [(DagCommand::AddNode(add_node::AddNode { kind: "slider".into(), x: Some(10.0), y: None }), "add-node add-node kind=slider x=10", "01000106736c696465720200060001050000000000002440")];
    for (command, text, hex) in cases {
        assert_eq!(protocol::OpText::print_op(&command), text);
        assert_eq!(protocol::OpBinary::encode_op(&command).expect("encode").iter().map(|b| format!("{b:02x}")).collect::<String>(), hex);
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}
//#endregion 🔖️CommandSurface

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = serde_json::to_string(&create_dag_app()).expect("app definition json");
    assert!(json.contains(DAG_PLAY_WINDOW_MAIN), "main window kind missing from the manifest: {json}");
    assert!(json.contains(DAG_PLAY_WINDOW_COMPILED), "compiled window kind missing from the manifest: {json}");
    assert!(json.contains(edit::DAG_PLAY_MODE_EDIT), "mode missing from the manifest");
    for body in [DAG_PLAY_BODY_ARTIFACT, DAG_PLAY_BODY_CATALOGUE, DAG_PLAY_BODY_INSPECTOR] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("graph.dag"), "artifact kind missing from the manifest");
}

// 🚧️ SDK GAP (contract §2.4): `Editor::builder(...)`/`.build_definition()` returns a bare
// `AppDefinition` with no `.examples` slot — the old `manifest_includes_the_demo_example` test
// (asserting `create_dag_app().examples` contained "demo") no longer applies; the app-level example
// registration this test guarded is dropped along with `.example_source(...)` (see the doc comment
// on `create_dag_app`'s `.build_definition()` call), not silently — reported in the migration report.

/// 🪟️ Every verb this app declares must be DISPATCHABLE from a window kind. Since ticket
/// 26/09/18 slice DS1 an app-level `.action_with(...)` is no longer cloned into every
/// `WindowKindDefinition.actions` (the copy made a package descriptor grow as
/// `apps × window kinds × actions`); the union a shell actually offers is
/// `semio_framework::window_kind_actions` — the same predicate the plugin host itself uses
/// (`🔌️plugin/🦀️.rs:7520`). Reading `window.actions` alone now sees only the rows a window
/// claims for itself, so this law reads through the resolver instead.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_is_registered() {
    let definition = create_dag_app();
    let dispatchable: Vec<String> = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window).into_iter().map(|action| action.id.clone())).collect();
    for action in ["nodeGraphEdit", "moveMediaNode", "nodeGraphViewport", "graphPointerDown"] {
        assert!(dispatchable.iter().any(|id| id == action), "registry declares {action}; dispatchable: {dispatchable:?}");
    }
    for command in ["addNode", "removeNode", "deleteSelection", "connectMediaPorts", "disconnect", "renameDagNode", "patchDagNodes", "setActiveExample"] {
        assert!(definition.commands.iter().any(|declared| declared.id == command), "registry declares command {command}");
        assert!(!dispatchable.iter().any(|id| id == command), "{command} is a whole-artifact command, not a window action");
    }
}

/// 🕹️ `graph` is declared once, node/edge granularities, `Topology` hierarchy, scoped to the main
/// window — the framework auto-injects the six interaction actions for it (never app-declared).
#[semio_framework_async_macros::async_test]
async fn declares_the_graph_interaction_domain_scoped_to_the_main_window() {
    let definition = create_dag_app();
    let interaction = definition.interactions.iter().find(|def| def.id == DAG_PLAY_INTERACTION_DOMAIN).expect("graph domain declared");
    assert_eq!(interaction.granularities.iter().map(|granularity| granularity.id.as_str()).collect::<Vec<_>>(), vec!["node", "edge"]);
    assert!(matches!(interaction.hierarchy, HierarchyProvider::Topology));
    assert!(interaction.hover.transitive, "hovering a node must cover its downstream descendants");
    assert!(!interaction.selection.transitive, "selection must NOT cascade into downstream nodes — a dependent is not a structural child");
    let main_window = definition.window_kinds.iter().find(|window| window.id == DAG_PLAY_WINDOW_MAIN).expect("main window declared");
    assert!(main_window.interactions.contains(&InteractionRef::new(DAG_PLAY_INTERACTION_DOMAIN)));
}

/// 🌳️ `interaction_topology` derives every node's parent from its first incoming edge's source, and
/// registers every edge as a sibling child of that same source — enough structure for
/// `validate_state` to prune a stale selection the moment `removeNode`/`disconnect` deletes its
/// target, and for transitive hover to cover a node's downstream nodes and edges.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_covers_every_node_and_edge_via_their_edges() {
    let mut app: DagApp = new_app_with_registry().await;
    let scene = crate::editor::dag::unit_tests::context::live_scene(&app).await;
    let node_id = scene.nodes.first().expect("seed node").id.clone();
    let topology = dag_interaction_topology(&scene);
    let domain = topology.domains.get(DAG_PLAY_INTERACTION_DOMAIN).expect("graph domain topology present");
    let registered_node = domain.ordered.iter().any(|node| node.id == node_id && node.granularity == "node");
    let registered_edges = domain.ordered.iter().filter(|node| node.granularity == "edge").count();
    let seed_edges = scene.edges.len();
    crate::editor::dag::unit_tests::context::close(&mut app);
    assert!(registered_node, "every seed node is registered");
    assert_eq!(registered_edges, seed_edges, "every seed edge is registered");
}
//#endregion 🔖️ManifestSanity

//#region 🔖️ContextMenu
/// 🗂️ Grouped-context-menu disclosure: the top-level row budget stays small even with a large
/// selection, and the known `deleteSelection` destructive row (dispatched via `nodeGraphEdit` —
/// `NodeGraphDeleteDispatch::ViaNodeGraphEdit`) is always last, either as a top-level leaf or as the
/// tail of its group.
#[semio_framework_async_macros::async_test]
async fn context_menu_grouped_disclosure_stays_within_budget_and_keeps_destructive_last() {
    use semio_plugin::{ContextMenuHit, ContextMenuSelectionGroup, ContextMenuSurfaceTarget, UiMenuRef};

    let mut app: DagApp = new_app_with_registry().await;
    let node_ids: Vec<String> = crate::editor::dag::unit_tests::context::live_scene(&app).await.nodes.iter().map(|node| node.id.clone()).collect();
    let request = ContextMenuRequest {
        menu: UiMenuRef { id: "nodeGraph".into(), args: None },
        surface: Some(ContextMenuSurfaceTarget {
            surface_id: "main".into(),
            kind: "nodeGraph".into(),
            hits: vec![ContextMenuHit { domain: "node".into(), id: node_ids[0].clone(), label: None }],
            selection: vec![ContextMenuSelectionGroup { domain: "node".into(), ids: node_ids.clone() }],
            text: None,
        }),
        window_instance_id: None,
        point: None,
    };
    let menu = app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await;
    assert!(menu.len() <= 9, "top-level menu (leaves+groups+separator) should stay within the row budget: {menu:?}");
    let last = menu.last().expect("grouped disclosure menu should not be empty");
    let last_is_destructive_leaf = last.id == "delete-selection" && last.destructive == Some(true) && last.action.as_deref() == Some("nodeGraphEdit");
    let last_is_group_ending_in_destructive = last.children.as_ref().and_then(|children| children.last()).is_some_and(|child| child.destructive == Some(true));
    let ordered = last_is_destructive_leaf || last_is_group_ending_in_destructive;
    let rendered = format!("{menu:?}");
    crate::editor::dag::unit_tests::context::close(&mut app);
    assert!(ordered, "known destructive deleteSelection (via nodeGraphEdit) must be last: {rendered}");
}
//#endregion 🔖️ContextMenu

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    use crate::editor::dag::unit_tests::context::{close, new_app, render};
    let mut app = new_app().await;
    let json = render(&mut app, "dag.play.nope").await;
    close(&mut app);
    assert!(json.contains("Unknown body"));
}

/// 🧬️ Two instances apply DISJOINT edits (A adds a note node, B adds a slider node) and converge to
/// contain BOTH via a `MemoryBackbone` — impossible with whole-document snapshots.
/// `artifact_app_laws::assert_two_registered_instances_converge` replayed over THIS crate's harness: the
/// registry-less law faults `interactive-job.catalog-authority` at construction, and the registered twin
/// builds member-less apps, whose genesis refuses dag's derived `s.stdio.semio@v1/graph` child ("not
/// declared by this app's member roster"). Same law, same shape: settle each edit, fold both ways, commit
/// a checkpoint on A, fold it on B, and the probe must agree after each exchange.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_edits_via_backbone() {
    use crate::editor::dag::unit_tests::context::{new_app, DagApp};
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, settle_registered_typed_operation};
    use store::os_store::backbone::MemoryBackbone;
    async fn probe(app: &DagApp) -> (bool, bool) {
        let nodes = crate::editor::dag::unit_tests::context::live_scene(app).await.nodes;
        (nodes.iter().any(|node| matches!(node.kind, semio_os_infinite_directed_presentation::DagNodeKind::Note { .. })), nodes.iter().any(|node| matches!(node.kind, semio_os_infinite_directed_presentation::DagNodeKind::Slider { .. })))
    }
    let mut instance_a = new_app().await;
    let mut instance_b = new_app().await;
    let (backbone_a, backbone_b) = MemoryBackbone::pair("mem://dag-convergence", "mem://dag-convergence").await;
    instance_a.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_a)).await.expect("attach a");
    instance_b.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_b)).await.expect("attach b");
    let genesis = probe(&instance_a).await;
    let receiver = meta("actor-a").instance_id;
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut instance_a.0, &DagCommand::AddNode(add_node::AddNode { kind: "note".into(), x: None, y: None }), &meta("actor-a"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a applies its edit");
    settle_registered_typed_operation(&mut instance_a.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a's edit publishes");
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut instance_b.0, &DagCommand::AddNode(add_node::AddNode { kind: "slider".into(), x: None, y: None }), &meta("actor-b"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b applies its edit");
    settle_registered_typed_operation(&mut instance_b.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b's edit publishes");
    instance_a.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a folds b's events");
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's events");
    assert_eq!(probe(&instance_a).await, probe(&instance_b).await, "both instances must converge on the same snapshot");
    assert_eq!(probe(&instance_a).await, (true, true), "each instance holds both disjoint edits");
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance_a.0, "commitCheckpoint", None, &meta("actor-a"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("a commits a checkpoint");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance_a.0, admitted).await.expect("a's checkpoint commit settles");
    settle_registered_typed_operation(&mut instance_a.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a's checkpoint publication settles");
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's checkpoint");
    assert_eq!(probe(&instance_a).await, probe(&instance_b).await, "a replicated checkpoint keeps both instances converged");
    assert_ne!(probe(&instance_a).await, genesis, "the replicated edits must actually land, not converge on the untouched genesis");
    instance_a.detach_backbone().await.expect("a releases its backbone");
    instance_b.detach_backbone().await.expect("b releases its backbone");
    close_registered_fixture_app(&mut instance_a.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, instance_a.1.cx()).expect("original caller paid app close");
    close_registered_fixture_app(&mut instance_b.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, instance_b.1.cx()).expect("original caller paid app close");
}

/// 🔁️ `artifact_app_laws::assert_ingest_idempotent` over THIS crate's registered, bound harness: the
/// registry-less law faults `interactive-job.catalog-authority`, and the registered twin binds no live
/// instance (`interactive-job.live-instance`). Same law, same shape — a sender on a memory backbone, its
/// envelopes replayed twice onto a fresh receiver.
#[semio_framework_async_macros::async_test]
async fn ingest_operations_is_idempotent_for_dag() {
    use crate::editor::dag::unit_tests::context::new_app;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, settle_registered_typed_operation};
    use store::{os_store::backbone::Backbone, os_store::backbone::BackboneMessage, os_store::backbone::MemoryBackbone};
    let mut sender = new_app().await;
    let (near, mut far) = MemoryBackbone::pair("mem://dag-idempotent", "mem://dag-idempotent").await;
    sender.attach_backbone(store::os_store::backbone::Backbones::Memory(near)).await.expect("attach sender");
    let genesis = crate::editor::dag::unit_tests::context::live_scene(&sender).await.nodes.len();
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut sender.0, &DagCommand::AddNode(add_node::AddNode { kind: "note".into(), x: None, y: None }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), sender.1.cx()).await.expect("apply command");
    settle_registered_typed_operation(&mut sender.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), sender.1.cx()).await.expect("the add publishes");
    assert_eq!(crate::editor::dag::unit_tests::context::live_scene(&sender).await.nodes.len(), genesis + 1, "the sender applied its edit");
    let mut envelopes = Vec::new();
    for message in far.receive().await.expect("receive") {
        if let BackboneMessage::Mutations { envelopes: operations } = message {
            envelopes.extend(protocol::decode_envelopes(&operations).expect("decode envelopes"));
        }
    }
    assert!(!envelopes.is_empty(), "the add reached the backbone");
    let operations = protocol::encode_envelopes(&envelopes);
    let mut receiver = new_app().await;
    receiver.0.ingest_operations(&operations, &mut semio_plugin::artifact_app_laws::fixture_identity(), receiver.1.cx()).await.expect("ingest once");
    let once = crate::editor::dag::unit_tests::context::live_scene(&receiver).await.nodes.len();
    assert_eq!(once, genesis + 1, "the replayed add applies");
    receiver.0.ingest_operations(&operations, &mut semio_plugin::artifact_app_laws::fixture_identity(), receiver.1.cx()).await.expect("ingest twice");
    assert_eq!(crate::editor::dag::unit_tests::context::live_scene(&receiver).await.nodes.len(), once, "feeding the same operation twice must not double-apply");
    sender.detach_backbone().await.expect("sender releases its backbone");
    close_registered_fixture_app(&mut sender.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, sender.1.cx()).expect("original caller paid app close");
    close_registered_fixture_app(&mut receiver.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, receiver.1.cx()).expect("original caller paid app close");
}
//#endregion 🔖️CrossCutting

//#region 🧵️RetainedToolCatalog
/// 🧾️ The exact three-way join the guest's own `interactive-job.catalog-authority` check performs at
/// boot: every retained id is declared `Migrated`, carries a publication contract, and is served by
/// the ONE registered factory type the proofs are bound to. dag shipped two factories over one owner
/// (`DagConfigCommandJobFactory` for `nodeGraphViewport`, a second for the document verbs) and
/// trapped the guest with `typed_join=false` before it could paint a single window — ticket
/// 26/09/18/OS-HUB-COLLABORATION-AI-END-TO-END slice B2b.
#[test]
fn every_retained_tool_id_is_migrated_contracted_and_served_by_one_factory() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    assert_eq!(DAG_RETAINED_TOOL_IDS.len(), DAG_RETAINED_PUBLICATION_CONTRACTS.len());
    for tool_id in DAG_RETAINED_TOOL_IDS {
        assert!(DAG_RETAINED_PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == *tool_id), "{tool_id} has no publication contract");
    }
    assert_eq!(<DagRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::TOOL_IDS, DAG_RETAINED_TOOL_IDS, "the proofs bind one factory type, so it must serve every retained id");
    let definition = create_dag_app();
    for window in definition.window_kinds.iter() {
        for action in window.actions.iter().filter(|action| DAG_RETAINED_TOOL_IDS.contains(&action.id.as_str())) {
            assert_eq!(action.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated, "{} is retained but not Migrated", action.id);
        }
    }
    for command in definition.commands.iter().filter(|command| DAG_RETAINED_TOOL_IDS.contains(&command.id.as_str())) {
        assert_eq!(command.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated, "{} is retained but not Migrated", command.id);
    }
}

/// ⚖️ LAW (design §20.15): the dag parent vocabulary is uninhabited, so no retained verb declares the `Artifact` lane, and
/// every verb that edits the graph declares exactly the `Child` lane its `content` leaves are published on — the lane the
/// typed-operation route holds an emission against before it publishes (`addNode` faulted there while it said `Artifact`).
#[test]
fn every_graph_verb_publishes_on_the_child_lane_and_none_on_the_artifact_lane() {
    use semio_plugin::ArtifactToolPublicationLane as Lane;
    for contract in DAG_RETAINED_PUBLICATION_CONTRACTS {
        assert!(!contract.lanes.contains(&Lane::Artifact), "{} declares the Artifact lane of an uninhabited vocabulary", contract.tool_id);
    }
    for tool_id in ["addNode", "removeNode", "deleteSelection", "nodeGraphEdit", "connectMediaPorts", "disconnect", "moveMediaNode", "renameDagNode", "patchDagNodes"] {
        let contract = DAG_RETAINED_PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == tool_id).expect("a graph verb has a publication contract");
        assert_eq!(contract.lanes, &[Lane::Child], "{tool_id} publishes its content leaves on the Child lane");
    }
}

/// 🌉️ The `{action,args}` bridge resolves every flat verb without a payload, including the example
/// picker's `setActiveExample`, and decodes each structured canvas/inspector verb from the exact payload
/// its host dispatches (`NodeGraph/🟦️.tsx` `nodeGraphActions.edit`, the inspector's blur commit). An
/// absent payload is refused by that verb's own `malformed` code instead of decoding into an empty edit,
/// and an undeclared verb is `dag.unhandled-action`.
#[test]
fn command_from_action_resolves_every_flat_verb_and_decodes_every_structured_one() {
    use semio_plugin::{ArtifactEditor, FaultCode};
    let structured = [
        ("nodeGraphEdit", "dag.node-graph-edit.malformed", serde_json::json!({ "operations": [{ "operation": "move", "gestureId": "node-drag:1", "nodeIds": ["slider"], "dx": 4.0, "dy": -2.0 }] })),
        ("moveMediaNode", "dag.move-media-node.malformed", serde_json::json!({ "nodeId": "slider", "x": 10.0, "y": 20.0 })),
        ("patchDagNodes", "dag.patch-dag-nodes.malformed", serde_json::json!({ "nodeIds": ["slider"], "field": "value", "value": 7.0 })),
        ("renameDagNode", "dag.rename-dag-node.malformed", serde_json::json!({ "oldId": "slider", "value": "amount" })),
        ("connectMediaPorts", "dag.connect-media-ports.malformed", serde_json::json!({ "sourceNodeId": "slider", "targetNodeId": "scale" })),
    ];
    for tool_id in DAG_RETAINED_TOOL_IDS.iter().filter(|tool_id| structured.iter().all(|(verb, _, _)| verb != *tool_id)) {
        let command = DagPlayApp::command_from_action(tool_id, None, None).unwrap_or_else(|error| panic!("{tool_id} has no bridge: {error:?}"));
        assert_eq!(command.command_id(), *tool_id);
    }
    for (verb, code, payload) in &structured {
        let error = DagPlayApp::command_from_action(verb, None, None).expect_err("an absent payload must not decode into an empty edit");
        assert_eq!(error.code, FaultCode::new(*code), "{verb}");
        let command = DagPlayApp::command_from_action(verb, Some((semio_framework_value::DslValue::from(payload)).clone()), None).unwrap_or_else(|error| panic!("{verb}: {error:?}"));
        assert_eq!(command.command_id(), *verb);
    }
    assert_eq!(DagPlayApp::command_from_action("thereIsNoSuchVerb", None, None).expect_err("an undeclared verb").code, FaultCode::new("dag.unhandled-action"));
}
//#endregion 🧵️RetainedToolCatalog

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<DagPlayApp>>(create_dag_app).await;
}
