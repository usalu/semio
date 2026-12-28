pub(crate) mod context {
    
    use crate::*;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    pub type Block2dApp = VcsArtifactApp<EditorApp<Block2dPlayApp>>;
    
    /// 🧹️ A live app fixture that CLOSES itself: the document store's `Drop` asserts its exact
    /// terminal-empty witness, so a plainly dropped app panics with "artifact store reached Drop
    /// without its exact terminal-empty shallow-shell witness". Dereferences to the app and drains the
    /// same retained close ladder (`PluginApp::close_step`) the runtime uses on the way out.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct Block2dAppFixture(pub Block2dApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for Block2dAppFixture {
        type Target = Block2dApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    
    impl std::ops::DerefMut for Block2dAppFixture {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }
    
    impl Drop for Block2dAppFixture {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    pub async fn new_app() -> Block2dAppFixture {
        app_with_registry().await
    }
    
    /// ✏️ Adapts `create_block2d_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `new_app_with_registry`/`assert_declared_actions_bridge_to_commands` still
    /// expect — framework test context gap, not modifiable here (`🧰️framework/**` is outside this
    /// packet's lease).
    pub fn block2d_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_block2d_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("block", Block2dPlayApp, block2d_app_manifest_for_tests, "../..");
    
    /// 🧬️ A wrapper carrying the real registry so kind discipline (View-emits-operations rejection) runs.
    /// 🪪️ Bound to the `local` instance id, as the runtime mounts it — an unbound app refuses every
    /// retained typed command with `interactive-job.live-instance`.
    pub async fn app_with_registry() -> Block2dAppFixture {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<Block2dPlayApp>>(block2d_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        Block2dAppFixture(app, scope)
    }
    
    /// 🔁️ Admits one typed command and settles it through the same bounded continuation, maintenance
    /// and ACK protocol the plugin host drives — a fault in any of those turns fails the dispatch.
    pub async fn dispatch(app: &mut Block2dAppFixture, command: Block2dCommand) -> InvocationResult {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle typed operation");
        result
    }
    
    /// 📚️ Runs the `setActiveExample` handler and lands its `LoadDocument` effect exactly like the runtime does: an example
    /// switch is a whole-document load, so the handler must emit no mutation and the app only changes through the load.
    pub async fn load_example(app: &mut Block2dAppFixture, id: &str) {
        let snapshot = app.snapshot().expect("snapshot");
        let config = crate::config::Block2dConfig::default();
        let emit = crate::commands::set_active_example::handle(
            &crate::commands::set_active_example::SetActiveExample { id: id.into() },
            &semio_plugin::ArtifactView::new(&snapshot, &semio_plugin::HistoryView::empty()),
            &semio_plugin::ConfigView { snapshot: &config, window: None },
        )
        .expect("example handler");
        assert!(emit.artifact_mutations.is_empty(), "an example load is not a document edit");
        for effect in emit.effects {
            if let semio_framework::kernel::Effect::LoadDocument { pack, spr } = effect {
                semio_plugin::artifact_app_laws::load_document(&mut app.0, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the example loads");
            }
        }
    }

    pub async fn render(app: &mut Block2dAppFixture, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render json")
    }
}

use crate::*;
use crate::unit_tests::context::{Block2dApp, Block2dAppFixture, new_app};
use semio_plugin::PluginApp;

//#region 🔖️CommandSurface
/// ⚖️ LAW: block2d's retained route table, its publication contracts, its bounded-first-step proofs
/// and the manifest's `Migrated` classifications are the SAME nine ids — the exact join the
/// framework's `validate_tool_job_rows` demands (`interactive-job.catalog-authority` /
/// `interactive-job.catalog-incomplete`). Mirrors generation2d's
/// `retained_route_dispositions_are_exact_and_exhaustive`.
#[semio_framework_async_macros::async_test]
async fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::{ToolCancellationPolicy, ToolExecutionShape};
    assert_eq!(BLOCK2D_RETAINED_TOOL_IDS.len(), 12);
    assert_eq!(<Block2dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), 12);
    assert_eq!(Block2dRetainedCommandJobFactory::PUBLICATION_CONTRACTS.len(), 12);
    assert_eq!(block2d_retained_contract().shape, ToolExecutionShape::Resumable);
    assert_eq!(block2d_retained_contract().cancellation, ToolCancellationPolicy::PerOperation);
    for tool_id in BLOCK2D_RETAINED_TOOL_IDS {
        let contract = Block2dRetainedCommandJobFactory::PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == *tool_id).unwrap_or_else(|| panic!("publication contract for {tool_id}"));
        let lane = if matches!(*tool_id, "setActiveExample" | "edit" | "exportSnapshot" | "openImportSnapshot" | "importSnapshot") { ArtifactToolPublicationLane::HostOnly } else { ArtifactToolPublicationLane::Artifact };
        assert_eq!(contract.lanes, [lane].as_slice(), "every block2d handler emits document mutations only, except the two whole-document loads (host-only)");
    }
    let definition = create_block2d_app();
    let migrated: Vec<&str> = every_command().iter().map(Block2dCommand::command_id).collect();
    assert_eq!(migrated.iter().copied().collect::<std::collections::BTreeSet<_>>(), BLOCK2D_RETAINED_TOOL_IDS.iter().copied().collect::<std::collections::BTreeSet<_>>());
    let resolved: Vec<&semio_plugin::ActionDefinition> = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).collect();
    for tool_id in BLOCK2D_RETAINED_TOOL_IDS {
        let interactive_job = resolved.iter().find(|action| action.id == *tool_id).map(|action| action.semantics.execution.interactive_job).or_else(|| definition.commands.iter().find(|command| command.id == *tool_id).map(|command| command.semantics.execution.interactive_job)).unwrap_or_else(|| panic!("verb {tool_id} is dispatchable from a window or as a command"));
        assert_eq!(interactive_job, InteractiveJobClassification::Migrated, "{tool_id} must be UI-dispatchable");
    }
}

fn every_command() -> Vec<Block2dCommand> {
    vec![
        Block2dCommand::PatchNodeKind(patch_node_kind::PatchNodeKind { field: "name".into(), value: "x".into() }),
        Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {}),
        Block2dCommand::RemoveHandleKind(remove_handle_kind::RemoveHandleKind { id: "h0".into() }),
        Block2dCommand::AddHandle(add_handle::AddHandle {}),
        Block2dCommand::RemoveHandle(remove_handle::RemoveHandle { id: "h0".into() }),
        Block2dCommand::AddCompatibilityRule(add_compatibility_rule::AddCompatibilityRule { source: "a".into(), target: "b".into() }),
        Block2dCommand::RemoveCompatibilityRule(remove_compatibility_rule::RemoveCompatibilityRule { id: "c0".into() }),
        Block2dCommand::SetActiveExample(set_active_example::SetActiveExample { id: "left".into() }),
        Block2dCommand::Edit(edit::Edit { text: "{}".into() }),
        Block2dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: "svg".into() }),
        Block2dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {}),
        Block2dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: "a.svg".into(), payload: "<svg/>".into() }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_cover_every_row() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(Block2dCommand::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 12, "every Block2dCommand row must be covered by every_command()");
}

#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary_under_its_declared_wire_keyword() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
        let printed = protocol::OpText::print_op(&command);
        assert!(printed.starts_with(command.command_id()), "row {} printed {printed:?}", command.command_id());
    }
}

/// 🧷️ Pins the exact pre-migration bytes for the rows the `app_commands!` decomposition could have
/// silently rewritten — copied verbatim from the ticket's `🧪️wire-baseline-2d-before.txt`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let hex = |command: &Block2dCommand| protocol::OpBinary::encode_op(command).expect("encode").iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(hex(&Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {})), "01010000");
    assert_eq!(hex(&Block2dCommand::AddHandle(add_handle::AddHandle {})), "01030000");
}

/// 🎯️ Every app-declared action must bridge through `command_from_action` and round-trip
/// `command_id`.
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<Block2dPlayApp>>(crate::unit_tests::context::block2d_app_manifest_for_tests).await;
    assert!(Block2dPlayApp::command_from_action("noSuchAction", &mut None, &mut None).is_err());
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_block2d_app();
    assert_eq!(definition.modes.len(), 1);
    assert_eq!(definition.window_kinds.len(), 1);
    for body_key in [document_panel::BLOCK2D_BODY_ARTIFACT, inspection_panel::BLOCK2D_BODY_INSPECTOR] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == "kit.catalog"));
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `handle` domain is declared
/// once, with both granularities, a `Topology` hierarchy, and scoped to the board window kind.
#[semio_framework_async_macros::async_test]
async fn declares_the_handle_interaction_domain_scoped_to_the_board_window() {
    let definition = create_block2d_app();
    let interaction = definition.interactions.iter().find(|def| def.id == BLOCK2D_INTERACTION_HANDLE).expect("handle domain declared");
    assert_eq!(interaction.granularities.iter().map(|granularity| granularity.id.as_str()).collect::<Vec<_>>(), vec![BLOCK2D_GRANULARITY_HANDLE, BLOCK2D_GRANULARITY_HANDLE_KIND]);
    assert!(matches!(interaction.hierarchy, HierarchyProvider::Topology));
    let board_window = definition.window_kinds.iter().find(|window| window.id == board::BLOCK2D_WINDOW_BOARD).expect("board window declared");
    assert!(board_window.interactions.contains(&InteractionRef::new(BLOCK2D_INTERACTION_HANDLE)));
}

/// 🕹️ `interaction_topology` nests every handle under its own handle-kind, enabling both pruning
/// (`removeHandleKind`/`removeHandle`) and transitive hover from a kind to its handles.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_nests_handles_under_their_handle_kind() {
    let mut app = new_app().await;
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {})).await;
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::AddHandle(add_handle::AddHandle {})).await;
    let snapshot = app.snapshot().expect("snapshot");
    let kind_id = snapshot.handles[0].handle_kind.clone();
    let handle_id = snapshot.handles[0].id.clone();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg_snapshot = Block2dConfig::default();
    let cfg = ConfigView { snapshot: &cfg_snapshot, window: None };
    let topology = Block2dPlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let domain = topology.domains.get(BLOCK2D_INTERACTION_HANDLE).expect("handle domain topology present");
    let handle_node = domain.ordered.iter().find(|node| node.id == format!("handle:{handle_id}")).expect("handle node present");
    assert_eq!(handle_node.parent.as_deref(), Some(format!("handleKind:{kind_id}").as_str()));
}

#[semio_framework_async_macros::async_test]
async fn block2d_io_is_wired_into_the_manifest() {
    let definition = create_block2d_app();
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == "kit.catalog"));
}

#[semio_framework_async_macros::async_test]
async fn block2d_io_declares_the_catalog_out_port() {
    let io = block2d_io();
    assert_eq!(io.artifact_schema, BLOCK_2D_SCHEMA);
    let ports = io.all_ports().await;
    let catalog = ports.iter().find(|port| port.id == "catalog:out").expect("catalog:out port declared");
    assert_eq!(catalog.kind_id.as_deref(), Some("kit.catalog"));
    assert_eq!(catalog.direction, MediaPortDirection::Out);
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = new_app().await;
    assert!(crate::unit_tests::context::render(&mut app, "block2d.play.nope").await.contains("Unknown body"));
}
//#endregion 🔖️Manifest

//#region 🔖️Behavior
#[semio_framework_async_macros::async_test]
async fn add_handle_kind_then_add_handle_then_remove_round_trips() {
    let mut app = new_app().await;
    let booted = app.snapshot().expect("snapshot");
    let (kinds, handles) = (booted.handle_kinds.len(), booted.handles.len());
    let booted_ids: Vec<String> = booted.handles.iter().map(|handle| handle.id.clone()).collect();
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {})).await;
    assert_eq!(app.snapshot().expect("snapshot").handle_kinds.len(), kinds + 1);
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::AddHandle(add_handle::AddHandle {})).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.handles.len(), handles + 1);
    let handle_id = projection.handles.iter().map(|handle| handle.id.clone()).find(|id| !booted_ids.contains(id)).expect("the added handle");
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::RemoveHandle(remove_handle::RemoveHandle { id: handle_id })).await;
    assert_eq!(app.snapshot().expect("snapshot").handles.len(), handles);
}

#[semio_framework_async_macros::async_test]
async fn patch_node_kind_updates_name() {
    let mut app = new_app().await;
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::PatchNodeKind(patch_node_kind::PatchNodeKind { field: "name".into(), value: "Renamed".into() })).await;
    assert_eq!(app.snapshot().expect("snapshot").node_kind.name, "Renamed");
}

/// 📄️ The app boots on a real document, so every window renders content before the first action.
#[semio_framework_async_macros::async_test]
async fn boots_on_the_forest_left_example_document() {
    let mut app = new_app().await;
    let booted = app.snapshot().expect("snapshot");
    assert_eq!(booted.node_kind.id, "Hexagonal Cut Concrete Forest Left");
    assert_eq!(booted.handles.len(), 11);
    assert!(!booted.handle_kinds.is_empty());
    assert_ne!(booted, semio_s_artifact_block_2d_io::text::snapshot::empty_block2d_snapshot());
    assert!(crate::unit_tests::context::render(&mut app, board::BLOCK2D_BODY_BOARD).await.contains("Hexagonal Cut Concrete Forest Left"));
}

#[semio_framework_async_macros::async_test]
async fn set_active_example_loads_left_fixture() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK2D_EXAMPLE_LEFT).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.node_kind.id, "Hexagonal Cut Concrete Forest Left");
    assert_eq!(projection.handles.len(), 11);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = new_app().await;
    let kinds = app.snapshot().expect("snapshot").handle_kinds.len();
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {})).await;
    assert_eq!(app.snapshot().expect("snapshot").handle_kinds.len(), kinds + 1);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "undo", None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("undo");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo settles");
    assert_eq!(app.snapshot().expect("snapshot").handle_kinds.len(), kinds);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "redo", None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("redo");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("redo settles");
    assert_eq!(app.snapshot().expect("snapshot").handle_kinds.len(), kinds + 1);
}

#[test]
fn export_snapshot_offers_a_portable_puzzle2d_catalog_file() {
    use semio_s_plugin_block_exchange::Publication;
    let mut block = Block2dSnapshot::default();
    block.node_kind.name = "Stair".into();
    block.presentation.shape = Some("rectangle".into());
    block.presentation.width = Some(73.875);
    let publication = export_snapshot::export_publication(&block, "puzzle-catalog", "en").expect("portable catalog export");
    let Publication::Inline(effects) = publication else { panic!("small catalog should download inline") };
    let data = effects.iter().find_map(|effect| match effect {
        semio_framework::kernel::Effect::DownloadMediaExport { filename, data, .. } if filename == "Stair.puzzle2d-catalog.json" => Some(data),
        _ => None,
    }).expect("Puzzle 2D JSON file");
    let expected = semio_s_artifact_block_2d_io_write::puzzle_catalog::puzzle2d_manifest_fragment(&block).to_string();
    assert_eq!(data.as_str(), expected);
}

/// 🌉️ `puzzle2d_manifest_fragment`'s new caller round-trips through the `"catalog:out"` media port.
#[semio_framework_async_macros::async_test]
async fn export_media_catalog_out_wraps_the_puzzle2d_fragment() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK2D_EXAMPLE_LEFT).await;
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut app.0, "catalog:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export catalog");
    assert_eq!(media.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
    match media.payload {
        MediaPayload::Structured { schema, json } => {
            assert_eq!(schema, "kit.catalog");
            let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
            assert_eq!(value["nodeKinds"][0]["id"], "Hexagonal Cut Concrete Forest Left");
        }
        other => panic!("expected Structured payload, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn command_from_action_bridges_set_active_example() {
    let _app = Block2dPlayApp;
    assert!(matches!(Block2dPlayApp::command_from_action("setActiveExample", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "left" }))).clone()), &mut None), Ok(Block2dCommand::SetActiveExample(set_active_example::SetActiveExample { id })) if id == "left"));
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the old `setSelection` view
/// action this test exercised is gone — 2d now declares zero app-level view actions (selection
/// moved to the framework-owned `handle` domain, an `ActionKind::Interaction` verb entirely
/// outside `Block2dCommand`/kind-discipline dispatch; that domain declaration itself is asserted
/// by `declares_the_handle_interaction_domain_scoped_to_the_board_window` above).
/// `app_with_registry` still earns its keep here: a genuine `Mutation`-kind command must still
/// emit document operations under the real, kind-discipline-enforcing registry.
#[semio_framework_async_macros::async_test]
async fn mutation_commands_still_emit_artifact_mutations_under_the_real_registry() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let before = app.snapshot().expect("snapshot").handle_kinds.len();
    crate::unit_tests::context::dispatch(&mut app, Block2dCommand::AddHandleKind(add_handle_kind::AddHandleKind {})).await;
    assert_eq!(app.snapshot().expect("snapshot").handle_kinds.len(), before + 1, "addHandleKind is a mutation and must publish its document operation under kind discipline");
}
//#endregion 🔖️Behavior

//#region 🔖️LiveMaintenance
/// ⚖️ LAW (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP): the boot `setActiveExample`
/// announcement the React shell sends right after ready — and every example swap after it — leaves
/// the runtime's live-cleanup pump healthy. Each `maintenance_step` turn must answer within the exact
/// one-item / 32 KiB contract `RuntimeLiveCleanupJob` enforces; a fault (or an over-contract
/// `Pending`) there is sticky and surfaces in the browser only as `plugin.internal.prior-outcome` on
/// every later typed-operation refresh, never as the original fault.
#[semio_framework_async_macros::async_test]
async fn example_announcements_keep_live_maintenance_within_its_contract() {
    use semio_plugin::PluginLifecycleStep;
    const RUNTIME_LIVE_CLEANUP_BYTES: usize = 32 * 1_024;
    fn drain(app: &mut Block2dAppFixture, phase: &str) -> usize {
        for turn in 0..100_000 {
            let demand = PluginApp::maintenance_retirement_demands(&app.0, RUNTIME_LIVE_CLEANUP_BYTES, semio_plugin::artifact_app_laws::FIXTURE_EFFECT_WORK).unwrap_or_else(|error| panic!("{phase}: maintenance turn {turn} refused its quote: {error:?}"));
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: RUNTIME_LIVE_CLEANUP_BYTES.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            match PluginApp::maintenance_step(&mut app.0, app.1.cx(), grant) {
                Ok(PluginLifecycleStep::Progress(progress)) => {
                    assert!(progress.fits(grant), "{phase}: maintenance turn {turn} exceeded its supplied grant: {progress:?}");
                    if progress == Default::default() {
                        return turn;
                    }
                }
                Ok(PluginLifecycleStep::Complete(_)) => return turn,
                Ok(other) => panic!("{phase}: maintenance turn {turn} stalled: {other:?}"),
                Err(fault) => panic!("{phase}: maintenance turn {turn} faulted: {fault:?}"),
            }
        }
        panic!("{phase}: maintenance never settled");
    }
    let mut app = new_app().await;
    drain(&mut app, "boot");
    for id in [set_active_example::BLOCK2D_EXAMPLE_LEFT, set_active_example::BLOCK2D_EXAMPLE_RIGHT, set_active_example::BLOCK2D_EXAMPLE_LEFT] {
        crate::unit_tests::context::load_example(&mut app, id).await;
        let turns = drain(&mut app, id);
        eprintln!("block2d {id}: live maintenance settled in {turns} turns");
    }
    assert_eq!(app.snapshot().expect("snapshot").node_kind.id, "Hexagonal Cut Concrete Forest Left");
}
//#endregion 🔖️LiveMaintenance

/// 🗃️ An example switch and a JSON edit answer a whole-document `LoadDocument` effect, never mutation rows: no diff, no history row.
#[test]
fn example_switch_and_json_edit_load_a_document_instead_of_editing_one() {
    let document = semio_s_artifact_block_2d_io::text::snapshot::empty_block2d_snapshot();
    let config = crate::config::Block2dConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let view = semio_plugin::ArtifactView::new(&document, &history);
    let config_view = semio_plugin::ConfigView { snapshot: &config, window: None };
    for id in [set_active_example::BLOCK2D_EXAMPLE_LEFT, set_active_example::BLOCK2D_EXAMPLE_RIGHT] {
        let emit = set_active_example::handle(&set_active_example::SetActiveExample { id: id.into() }, &view, &config_view).expect("every offered example loads");
        assert!(emit.artifact_mutations.is_empty(), "{id}: an example load is not a document edit");
        assert!(matches!(emit.effects.first(), Some(semio_framework::kernel::Effect::LoadDocument { .. })), "{id}: an example load is one LoadDocument effect");
    }
    let unknown = set_active_example::handle(&set_active_example::SetActiveExample { id: "not-an-example".into() }, &view, &config_view).expect("an unknown example is a no-op");
    assert!(unknown.artifact_mutations.is_empty() && unknown.effects.is_empty());
    let mut edited = document.clone();
    edited.meta.description = "edited through JSON".into();
    let emit = edit::handle(&edit::Edit { text: semio_framework_pack_json::to_json_string(&edited) }, &view, &config_view).expect("a valid JSON edit loads");
    assert!(emit.artifact_mutations.is_empty(), "a JSON edit is a load, not a mutation set");
    assert!(matches!(emit.effects.first(), Some(semio_framework::kernel::Effect::LoadDocument { .. })), "a JSON edit is one LoadDocument effect");
    let unchanged = edit::handle(&edit::Edit { text: semio_framework_pack_json::to_json_string(&document) }, &view, &config_view).expect("an unchanged document");
    assert!(unchanged.artifact_mutations.is_empty() && unchanged.effects.is_empty(), "re-sending the open document mints nothing");
}

/// ⚖️ LAW: the canonical empty example id `""` replaces the open example with the empty document.
#[semio_framework_async_macros::async_test]
async fn set_active_example_empty_id_loads_the_empty_document() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK2D_EXAMPLE_LEFT).await;
    assert_ne!(app.snapshot().expect("snapshot"), Block2dSnapshot::default());
    crate::unit_tests::context::load_example(&mut app, "").await;
    assert_eq!(app.snapshot().expect("snapshot"), Block2dSnapshot::default());
}
