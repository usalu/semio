pub(crate) mod context {
    
    use crate::*;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    /// ✏️ `Block5dPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
    /// `ArtifactApp` — `EditorApp<Block5dPlayApp>` (SDK adapter, contract §2.1) is the real
    /// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way
    /// `PluginBuilder::editor::<Block5dPlayApp>` builds it.
    pub type Block5dApp = VcsArtifactApp<EditorApp<Block5dPlayApp>>;
    
    /// 🧹️ A live app fixture that CLOSES itself: the document store's `Drop` asserts its exact
    /// terminal-empty witness, so a plainly dropped app panics with "artifact store reached Drop
    /// without its exact terminal-empty shallow-shell witness". Dereferences to the app and drains the
    /// same retained close ladder (`PluginApp::close_step`) the runtime uses on the way out.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct Block5dAppFixture(pub Block5dApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for Block5dAppFixture {
        type Target = Block5dApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    
    impl std::ops::DerefMut for Block5dAppFixture {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }
    
    impl Drop for Block5dAppFixture {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    pub async fn new_app() -> Block5dAppFixture {
        app_with_registry().await
    }
    
    /// ✏️ Adapts `create_block5d_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::assert_declared_actions_bridge_to_commands`/`new_app_with_registry`
    /// still expect — framework test context gap, not modifiable here (`🧰️framework/**` is outside this
    /// packet's lease).
    pub fn block5d_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_block5d_app(), examples: Vec::new() }
    }
    
    /// 🧬️ A wrapper carrying the real registry so kind discipline (View-emits-operations rejection) runs.
    /// 🪪️ Bound to the `local` instance id, as the runtime mounts it — an unbound app refuses every
    /// retained typed command with `interactive-job.live-instance`.
    pub async fn app_with_registry() -> Block5dAppFixture {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<Block5dPlayApp>>(block5d_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        Block5dAppFixture(app, scope)
    }
    
    /// 🔁️ Admits one typed command and settles it through the same bounded continuation, maintenance
    /// and ACK protocol the plugin host drives — a fault in any of those turns fails the dispatch.
    pub async fn dispatch(app: &mut Block5dAppFixture, command: Block5dCommand) -> InvocationResult {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle typed operation");
        result
    }
    
    /// 📚️ Runs the `setActiveExample` handler and lands its `LoadDocument` effect exactly like the runtime does: an example
    /// switch is a whole-document load, so the handler must emit no mutation and the app only changes through the load.
    pub async fn load_example(app: &mut Block5dAppFixture, id: &str) {
        let snapshot = app.snapshot().expect("snapshot");
        let config = crate::config::Block5dConfig::default();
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

    pub async fn render(app: &mut Block5dAppFixture, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render json")
    }
}

use crate::*;
use crate::unit_tests::context::{Block5dApp, Block5dAppFixture, new_app};
use semio_plugin::PluginApp;

//#region 🔖️CommandSurface
fn every_command() -> Vec<Block5dCommand> {
    vec![
        Block5dCommand::PatchPartKind(patch_part_kind::PatchPartKind { field: "name".into(), value: "x".into() }),
        Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {}),
        Block5dCommand::RemoveGripKind(remove_grip_kind::RemoveGripKind { id: "g0".into() }),
        Block5dCommand::AddGrip(add_grip::AddGrip {}),
        Block5dCommand::RemoveGrip(remove_grip::RemoveGrip { id: "g0".into() }),
        Block5dCommand::SetActiveExample(set_active_example::SetActiveExample { id: "forest".into() }),
        Block5dCommand::Edit(edit::Edit { text: "{}".into() }),
        Block5dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: "glb".into() }),
        Block5dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {}),
        Block5dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: "part.glb".into(), payload: "data:model/gltf-binary;base64,Z2xURg==".into() }),
        Block5dCommand::ExportPuzzleCatalog(export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: None }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_cover_every_row() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(Block5dCommand::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids, BLOCK5D_RETAINED_TOOL_IDS, "every Block5dCommand row has a retained owner in wire order");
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
/// silently rewritten — copied verbatim from the ticket's `🧪️wire-baseline-5d-before.txt`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let hex = |command: &Block5dCommand| protocol::OpBinary::encode_op(command).expect("encode").iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(hex(&Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})), "01010000");
    assert_eq!(hex(&Block5dCommand::AddGrip(add_grip::AddGrip {})), "01030000");
}

/// 🌉️ Every app-declared action must bridge through `command_from_action` and round-trip
/// `command_id`.
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<Block5dPlayApp>>(crate::unit_tests::context::block5d_app_manifest_for_tests).await;
    assert!(<Block5dPlayApp as ArtifactEditor>::command_from_action("noSuchAction", &mut None, &mut None).is_err());
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_block5d_app();
    assert_eq!(definition.modes.len(), 1);
    assert_eq!(definition.window_kinds.len(), 2);
    for body_key in [document_panel::BLOCK5D_BODY_ARTIFACT, inspection_panel::BLOCK5D_BODY_INSPECTOR] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == "kit.catalog"));
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `grip` domain is declared
/// once, with both granularities, a `Topology` hierarchy, and scoped to both window kinds.
#[semio_framework_async_macros::async_test]
async fn declares_the_grip_interaction_domain_scoped_to_both_windows() {
    let definition = create_block5d_app();
    let interaction = definition.interactions.iter().find(|def| def.id == BLOCK5D_INTERACTION_GRIP).expect("grip domain declared");
    assert_eq!(interaction.granularities.iter().map(|granularity| granularity.id.as_str()).collect::<Vec<_>>(), vec![BLOCK5D_GRANULARITY_GRIP, BLOCK5D_GRANULARITY_GRIP_KIND]);
    assert!(matches!(interaction.hierarchy, HierarchyProvider::Topology));
    for window_id in [board::BLOCK5D_WINDOW_BOARD, world::BLOCK5D_WINDOW_WORLD] {
        let window = definition.window_kinds.iter().find(|window| window.id == window_id).unwrap_or_else(|| panic!("window {window_id} declared"));
        assert!(window.interactions.contains(&InteractionRef::new(BLOCK5D_INTERACTION_GRIP)), "window {window_id} scoped to the grip domain");
    }
}

/// 🕹️ `interaction_topology` nests every grip under its own grip-kind, enabling both pruning
/// (`removeGripKind`/`removeGrip`) and transitive hover from a kind to its grips.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_nests_grips_under_their_grip_kind() {
    let mut app = new_app().await;
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})).await;
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    let snapshot = app.snapshot().expect("snapshot");
    let kind_id = snapshot.grip_kinds[0].id.clone();
    let grip_id = snapshot.grips[0].id.clone();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg_snapshot = Block5dConfig::default();
    let cfg = ConfigView { snapshot: &cfg_snapshot, window: None };
    let topology = Block5dPlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let domain = topology.domains.get(BLOCK5D_INTERACTION_GRIP).expect("grip domain topology present");
    let grip_node = domain.ordered.iter().find(|node| node.id == format!("grip:{grip_id}")).expect("grip node present");
    assert_eq!(grip_node.parent.as_deref(), Some(format!("gripKind:{kind_id}").as_str()));
}

#[semio_framework_async_macros::async_test]
async fn block5d_io_declares_the_catalog_out_port() {
    let io = block5d_io();
    assert_eq!(io.artifact_schema, BLOCK_5D_SCHEMA);
    let ports = io.all_ports().await;
    let catalog = ports.iter().find(|port| port.id == "catalog:out").expect("catalog:out port declared");
    assert_eq!(catalog.kind_id.as_deref(), Some("kit.catalog"));
    assert_eq!(catalog.direction, semio_plugin::MediaPortDirection::Out);
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = new_app().await;
    assert!(crate::unit_tests::context::render(&mut app, "block5d.play.nope").await.contains("Unknown body"));
}
//#endregion 🔖️Manifest

//#region 🔖️Behavior
#[semio_framework_async_macros::async_test]
async fn renders_document_tree_board_and_world() {
    let mut app = new_app().await;
    assert!(crate::unit_tests::context::render(&mut app, document_panel::BLOCK5D_BODY_ARTIFACT).await.contains("Grip Kinds"));
    assert!(crate::unit_tests::context::render(&mut app, board::BLOCK5D_BODY_BOARD).await.contains("2d grips"));
    assert!(crate::unit_tests::context::render(&mut app, world::BLOCK5D_BODY_WORLD).await.contains("mesh:"));
}

#[semio_framework_async_macros::async_test]
async fn add_grip_kind_then_add_grip_then_remove_round_trips() {
    let mut app = new_app().await;
    let booted = app.snapshot().expect("snapshot");
    let (kinds, grips) = (booted.grip_kinds.len(), booted.grips.len());
    let booted_ids: Vec<String> = booted.grips.iter().map(|grip| grip.id.clone()).collect();
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})).await;
    assert_eq!(app.snapshot().expect("snapshot").grip_kinds.len(), kinds + 1);
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::AddGrip(add_grip::AddGrip {})).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.grips.len(), grips + 1);
    let grip_id = projection.grips.iter().map(|grip| grip.id.clone()).find(|id| !booted_ids.contains(id)).expect("the added grip");
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::RemoveGrip(remove_grip::RemoveGrip { id: grip_id })).await;
    assert_eq!(app.snapshot().expect("snapshot").grips.len(), grips);
}

/// 📄️ The app boots on a real document, so every window renders content before the first action.
#[semio_framework_async_macros::async_test]
async fn boots_on_the_forest_left_example_document() {
    let mut app = new_app().await;
    let booted = app.snapshot().expect("snapshot");
    assert_ne!(booted, semio_s_artifact_block_5d_io::text::snapshot::empty_block5d_snapshot());
    assert_eq!(booted.part_kind.label, "Hexagonal Cut Concrete Forest Left");
    assert!(booted.representations.first().and_then(|representation| representation.mesh_url.as_deref()).is_some());
    assert!(!booted.grip_kinds.is_empty());
    assert!(crate::unit_tests::context::render(&mut app, board::BLOCK5D_BODY_BOARD).await.contains("Hexagonal Cut Concrete Forest Left"));
    assert!(crate::unit_tests::context::render(&mut app, world::BLOCK5D_BODY_WORLD).await.contains("hexagonal-cut-concrete-forest-left.glb"));
}

#[semio_framework_async_macros::async_test]
async fn set_active_example_loads_forest_left_fixture() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.part_kind.id, "Hexagonal Cut Concrete Forest Left");
    assert_eq!(projection.grips.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = new_app().await;
    let kinds = app.snapshot().expect("snapshot").grip_kinds.len();
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})).await;
    assert_eq!(app.snapshot().expect("snapshot").grip_kinds.len(), kinds + 1);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "undo", None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("undo");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo settles");
    assert_eq!(app.snapshot().expect("snapshot").grip_kinds.len(), kinds);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "redo", None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("redo");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("redo settles");
    assert_eq!(app.snapshot().expect("snapshot").grip_kinds.len(), kinds + 1);
}

/// 🌉️ `puzzle5d_catalog_fragment`'s new caller round-trips through the `"catalog:out"` media port.
#[semio_framework_async_macros::async_test]
async fn export_media_catalog_out_wraps_the_puzzle5d_fragment() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT).await;
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut app.0, "catalog:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export catalog");
    assert_eq!(media.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
    match media.payload {
        MediaPayload::Structured { schema, json } => {
            assert_eq!(schema, "kit.catalog");
            let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
            assert_eq!(value["parts"][0]["id"], "Hexagonal Cut Concrete Forest Left");
        }
        other => panic!("expected Structured payload, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn command_from_action_bridges_set_active_example() {
    let _app = Block5dPlayApp;
    assert!(
        matches!(<Block5dPlayApp as ArtifactEditor>::command_from_action("setActiveExample", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "forest" }))).clone()), &mut None), Ok(Block5dCommand::SetActiveExample(set_active_example::SetActiveExample { id })) if id == "forest")
    );
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the old `setSelection` view
/// action this test exercised is gone — 5d now declares zero app-level view actions (selection
/// moved to the framework-owned `grip` domain, an `ActionKind::Interaction` verb entirely outside
/// `Block5dCommand`/kind-discipline dispatch; that domain declaration itself is asserted by
/// `declares_the_grip_interaction_domain_scoped_to_both_windows` above). `app_with_registry`
/// still earns its keep here: a genuine `Mutation`-kind command must still emit document
/// operations under the real, kind-discipline-enforcing registry.
#[semio_framework_async_macros::async_test]
async fn mutation_commands_still_emit_artifact_mutations_under_the_real_registry() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let before = app.snapshot().expect("snapshot").grip_kinds.len();
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {})).await;
    assert_eq!(app.snapshot().expect("snapshot").grip_kinds.len(), before + 1, "addGripKind is a mutation and must publish its document operation under kind discipline");
}
//#endregion 🔖️Behavior

//#region 🔖️LiveMaintenance
/// ⚖️ LAW (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP): swapping examples — a real document
/// replacement, unlike the boot announcement of the example the app already boots on — publishes and
/// leaves the runtime's live-cleanup pump healthy within the one-item / 32 KiB contract
/// `RuntimeLiveCleanupJob` enforces.
#[semio_framework_async_macros::async_test]
async fn example_swaps_publish_and_keep_live_maintenance_within_its_contract() {
    use semio_plugin::PluginLifecycleStep;
    const RUNTIME_LIVE_CLEANUP_BYTES: usize = 32 * 1_024;
    fn drain(app: &mut Block5dAppFixture, phase: &str) -> usize {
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
    for id in [set_active_example::BLOCK5D_EXAMPLE_CAPSULE, set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT] {
        crate::unit_tests::context::load_example(&mut app, id).await;
        drain(&mut app, id);
    }
    assert_eq!(app.snapshot().expect("snapshot").part_kind.id, "Hexagonal Cut Concrete Forest Left");
}
//#endregion 🔖️LiveMaintenance

semio_plugin::history_edit_acceptance_law!("block", crate::Block5dPlayApp, || semio_plugin::App { definition: crate::create_block5d_app(), examples: Vec::new() }, "../..");

/// 🗃️ An example switch and a JSON edit answer a whole-document `LoadDocument` effect, never mutation rows: no diff, no history row.
#[test]
fn example_switch_and_json_edit_load_a_document_instead_of_editing_one() {
    let document = semio_s_artifact_block_5d_io::text::snapshot::empty_block5d_snapshot();
    let config = crate::config::Block5dConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let view = semio_plugin::ArtifactView::new(&document, &history);
    let config_view = semio_plugin::ConfigView { snapshot: &config, window: None };
    for id in [set_active_example::BLOCK5D_EXAMPLE_CAPSULE, set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT] {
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
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT).await;
    assert_ne!(app.snapshot().expect("snapshot"), Block5dSnapshot::default());
    crate::unit_tests::context::load_example(&mut app, "").await;
    assert_eq!(app.snapshot().expect("snapshot"), Block5dSnapshot::default());
}

#[test]
fn surface_import_command_creates_a_representation() {
    let input = import_snapshot::ImportSnapshot { name: "triangle.obj".into(), payload: "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".into() };
    let result = import_snapshot::import_emit(&input, &Block5dSnapshot::default()).expect("surface import");
    assert_eq!(result.mutations.len(), 1);
}

#[path = "../../../../../../../../../🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod catalog_bundle_fixture;

#[test]
fn exact_geometry_media_uses_intrinsic_zip_when_mesh_exceeds_json_budget() {
    use semio_s_artifact_block_5d_io_write::puzzle_catalog::{PUZZLE5D_BUNDLE_SCHEMA, PUZZLE5D_GEOMETRY_SCHEMA};
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut snapshot: Block5dSnapshot = semio_framework_pack_json::from_json_str(&fixture["source"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let history = semio_plugin::HistoryView::empty();
    let small = Block5dPlayApp::export_media(BLOCK5D_GEOMETRY_OUTPUT, &ArtifactView::new(&snapshot, &history)).unwrap();
    assert!(matches!(small.payload, MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::String(_) } if schema == PUZZLE5D_GEOMETRY_SCHEMA));
    let mesh = catalog_bundle_fixture::fixture_mesh();
    snapshot.representations[1].mesh_url = Some(format!("{}{}", catalog_bundle_fixture::GLB_DATA_PREFIX, semio_framework_io_base64::base64_standard_encode(&mesh)));
    let large = Block5dPlayApp::export_media(BLOCK5D_GEOMETRY_OUTPUT, &ArtifactView::new(&snapshot, &history)).unwrap();
    assert_eq!(large.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
    let MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(bytes) } = large.payload else {
        panic!("geometry must supply an owned archive");
    };
    assert_eq!(schema, PUZZLE5D_BUNDLE_SCHEMA);
    let restored = catalog_bundle_fixture::CatalogBundle::decode(&bytes, 16 * 1024).unwrap();
    assert_eq!(restored.meshes[&1], mesh.as_slice());
}
