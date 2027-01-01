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
        Block5dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: "glb".into(), retained_zip_transport: None }),
        Block5dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {}),
        Block5dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: "part.glb".into(), payload: "data:model/gltf-binary;base64,Z2xURg==".into() }),
        Block5dCommand::ExportPuzzleCatalog(export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: None }),
        Block5dCommand::PatchEntity(patch_entity::PatchEntity { entity: "grip".into(), id: "g0".into(), ids: Vec::new(), field: "angle".into(), value: "90".into() }),
        Block5dCommand::RemoveEntity(remove_entity::RemoveEntity { entity: "grip".into(), id: "g0".into() }),
        Block5dCommand::DeleteSelection(delete_selection::DeleteSelection { ids: vec!["grip:g0".into()] }),
        Block5dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection { entity: "rule".into(), id: "rule-0".into(), ids: Vec::new() }),
        Block5dCommand::AddRepresentation(add_representation::AddRepresentation {}),
        Block5dCommand::AddCompatibilityRule(add_compatibility_rule::AddCompatibilityRule {}),
        Block5dCommand::AddAttribute(add_attribute::AddAttribute {}),
        Block5dCommand::AddAuthor(add_author::AddAuthor {}),
        Block5dCommand::SetCamera(set_camera::SetCamera { camera: Some(semio_s_plugin_block::BlockCamera3d { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 0.0], zoom: 2.0 }), board: None }),
        Block5dCommand::TranslateSelection(translate_selection::TranslateSelection { mode: "grip".into(), ids: vec!["grip:g0".into()], dx: 1.0, dy: 2.0, dz: 3.0 }),
        Block5dCommand::RotateSelection(rotate_selection::RotateSelection { mode: "grip".into(), ids: vec!["grip:g0".into()], ax: 0.0, ay: 0.0, az: 1.0, angle: 0.5 }),
        Block5dCommand::FocusSelection(focus_selection::FocusSelection { ids: vec!["grip:g0".into()] }),
        Block5dCommand::OpenImportMesh(open_import_mesh::OpenImportMesh {}),
        Block5dCommand::OpenImportBrep(open_import_brep::OpenImportBrep {}),
        Block5dCommand::ImportMesh(import_mesh::ImportMesh { name: "part.glb".into(), payload: "data:model/gltf-binary;base64,Z2xURg==".into() }),
        Block5dCommand::ExportBrepSource(export_brep_source::ExportBrepSource { retained_byte_range_transport: Some(export_brep_source::TRANSPORT.into()) }),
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
    let mut retained = BLOCK5D_RETAINED_TOOL_IDS.to_vec();
    let import = retained.iter().position(|id| *id == "importMesh").expect("importMesh owns a retained route");
    retained.splice(import..import, Block5dBrepPickerJobFactory::TOOL_IDS.iter().copied());
    retained.extend_from_slice(export_brep_source::ExportFactory::TOOL_IDS);
    assert_eq!(ids, retained, "every Block5dCommand row has a retained owner in wire order");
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
/// 🎥️ The shell's own restore path: the bytes one board window saved enter a fresh instance through
/// `advance_window_config_load`; damaged bytes and another vocabulary's bytes are ignored.
#[semio_framework_async_macros::async_test]
async fn a_saved_board_view_is_restored_into_its_window_only() {
    use semio_plugin::plugin_app_close_prelude::semio_plugin_window_config::WindowConfigPackSource;
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_instances = ["board-a", "board-b"].map(|id| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: board::BLOCK5D_WINDOW_BOARD.into() }).into();
    let (first, second) = (view.for_window_instance("board-a").expect("first board"), view.for_window_instance("board-b").expect("second board"));
    async fn render(app: &mut Block5dAppFixture, view: &semio_plugin::ViewModel) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, board::BLOCK5D_BODY_BOARD, view, app.1.cx()).await.expect("render board")
    }
    fn restore(app: &mut Block5dAppFixture, window_kind_id: &str, envelope_pack: Vec<u8>) -> bool {
        let mut entry = protocol::WindowConfigPackEntry { window_id: "board-a".into(), window_kind_id: window_kind_id.into(), envelope_pack };
        let mut load = Default::default();
        for _ in 0..1_000_000 {
            match app.0.advance_window_config_load(&mut load, &mut entry, app.1.cx()) {
                Ok(true) => return true,
                Ok(false) => {}
                Err(_) => return false,
            }
        }
        panic!("the window config load never ended")
    }
    let mut source = new_app().await;
    let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(first.clone())), ..semio_plugin::artifact_app_laws::meta("local") };
    let command = Block5dCommand::SetCamera(set_camera::SetCamera { camera: None, board: Some(crate::board_view::BlockBoardView { x: -12.5, y: 30.0, zoom: 3.5, revision: 0, fitted: false }) });
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut source.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), source.1.cx()).await.expect("keep the view");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut source.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), source.1.cx()).await.expect("publish the view");
    let kept = render(&mut source, &first).await;
    let saved = source.window_config_packs().await.expect("window packs").into_iter().find(|pack| pack.window_id == "board-a").expect("the board window saved its view");
    let bytes = match saved.source {
        WindowConfigPackSource::Pair(files) => semio_os_kernel::os_store::serialization::encode_document_pack_bytes(&files.pack, &files.spr).await,
        WindowConfigPackSource::Framed(bytes) => bytes,
    };
    let mut reopened = new_app().await;
    let (fitted, other) = (render(&mut reopened, &first).await, render(&mut reopened, &second).await);
    assert_ne!(kept, fitted, "the kept view is what the source window shows");
    let document = source.document_pack().await.expect("document");
    let foreign = semio_os_kernel::os_store::serialization::encode_document_pack_bytes(&document.pack, &document.spr).await;
    let mut flipped = bytes.clone();
    flipped[0] ^= 0xff;
    for (window_kind_id, damaged) in [(board::BLOCK5D_WINDOW_BOARD, bytes[..bytes.len() / 2].to_vec()), (board::BLOCK5D_WINDOW_BOARD, flipped), (board::BLOCK5D_WINDOW_BOARD, Vec::new()), (board::BLOCK5D_WINDOW_BOARD, foreign), ("block-other-window", bytes.clone())] {
        assert!(!restore(&mut reopened, window_kind_id, damaged), "a damaged or foreign setting is refused");
        assert_eq!(render(&mut reopened, &first).await, fitted, "a refused setting changes nothing");
    }
    assert!(restore(&mut reopened, board::BLOCK5D_WINDOW_BOARD, bytes), "the saved setting is admitted");
    assert_eq!(render(&mut reopened, &first).await, kept);
    assert_eq!(render(&mut reopened, &second).await, other, "another window keeps its own view");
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
    assert_eq!(interaction.granularities.iter().map(|granularity| granularity.id.as_str()).collect::<Vec<_>>(), vec![BLOCK5D_GRANULARITY_GRIP, BLOCK5D_GRANULARITY_GRIP_KIND, BLOCK5D_GRANULARITY_REPRESENTATION]);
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
    assert_eq!(catalog.kind_id.as_deref(), Some("kit.catalog.5d"));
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
    assert!(crate::unit_tests::context::render(&mut app, board::BLOCK5D_BODY_BOARD).await.contains("grip:"));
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
    let grips: Vec<_> = projection.grips.iter().map(|grip| grip.id.clone()).collect();
    assert_eq!(grips, (0..11).map(|index| format!("g{index}")).collect::<Vec<_>>());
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

/// 🌉️ Both 5D catalog ports publish the exact geometry profile.
#[semio_framework_async_macros::async_test]
async fn export_media_catalog_out_uses_exact_geometry() {
    let law: serde_json::Value = serde_json::from_str(include_str!("catalog-media.json")).unwrap();
    let io = block5d_io();
    let ports = io.all_ports().await;
    for id in law["ports"].as_array().unwrap() {
        let port = ports.iter().find(|port| port.id == id.as_str().unwrap()).unwrap();
        assert_eq!(port.kind_id.as_deref(), law["kind"].as_str());
    }
    let kind = block5d_catalog_artifact_kind();
    assert_eq!(kind.id, law["kind"].as_str().unwrap());
    assert_eq!(kind.schema, law["schema"].as_str().unwrap());
    assert_eq!(kind.dimension, "5d");
    let bundle = &law["bundle"];
    let port = ports.iter().find(|port| port.id == bundle["port"].as_str().unwrap()).unwrap();
    assert_eq!(port.kind_id.as_deref(), bundle["kind"].as_str());
    let kind = block5d_catalog_bundle_artifact_kind();
    assert_eq!(kind.id, bundle["kind"].as_str().unwrap());
    assert_eq!(kind.schema, bundle["schema"].as_str().unwrap());
    assert_eq!(kind.dimension, "5d");
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT).await;
    let mut values = Vec::new();
    for port in law["ports"].as_array().unwrap() {
        let port = port.as_str().unwrap();
        let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut app.0, port, app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export catalog");
        assert_eq!(media.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
        let MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::String(json) } = media.payload else { panic!("expected exact geometry JSON") };
        assert_eq!(schema, law["schema"].as_str().unwrap());
        let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
        assert_eq!(value["partKind"]["id"], "Hexagonal Cut Concrete Forest Left");
        values.push(value);
    }
    assert_eq!(values[0], values[1]);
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

semio_plugin::history_edit_acceptance_law!("block", crate::Block5dPlayApp, || semio_plugin::App { definition: crate::create_block5d_app(), examples: Vec::new() }, "../../..");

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
    assert_eq!(result.artifact_mutations.len(), 1);
}

#[path = "../../../../../../../../../🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod catalog_bundle_fixture;

#[test]
fn exact_geometry_media_refuses_overflow_and_bundle_port_keeps_original_zip() {
    use semio_s_artifact_block_5d_io_write::puzzle_catalog::{PUZZLE5D_BUNDLE_SCHEMA, PUZZLE5D_GEOMETRY_SCHEMA};
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut snapshot: Block5dSnapshot = semio_framework_pack_json::from_json_str(&fixture["source"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let history = semio_plugin::HistoryView::empty();
    let small = Block5dPlayApp::export_media(BLOCK5D_GEOMETRY_OUTPUT, &ArtifactView::new(&snapshot, &history)).unwrap();
    assert!(matches!(small.payload, MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::String(_) } if schema == PUZZLE5D_GEOMETRY_SCHEMA));
    let mesh = catalog_bundle_fixture::fixture_mesh();
    snapshot.representations[1].mesh_url = Some(format!("{}{}", catalog_bundle_fixture::GLB_DATA_PREFIX, semio_framework_io_base64::base64_standard_encode(&mesh)));
    for port in ["catalog:out", BLOCK5D_GEOMETRY_OUTPUT] {
        assert!(matches!(Block5dPlayApp::export_media(port, &ArtifactView::new(&snapshot, &history)), Err(MediaError::Payload(_, reason)) if reason == "encoded-budget-exceeded"));
    }
    let large = Block5dPlayApp::export_media(BLOCK5D_CATALOG_BUNDLE_OUTPUT, &ArtifactView::new(&snapshot, &history)).unwrap();
    assert_eq!(large.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
    let MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(bytes) } = large.payload else {
        panic!("geometry must supply an owned archive");
    };
    assert_eq!(schema, PUZZLE5D_BUNDLE_SCHEMA);
    let restored = catalog_bundle_fixture::CatalogBundle::decode(&bytes, 16 * 1024).unwrap();
    assert_eq!(restored.meshes[&1], mesh.as_slice());
}

/// 💾️ What a user saves reopens in a fresh app with the same document and the same composed members: every example and every example after an edit.
#[semio_framework_async_macros::async_test]
async fn every_saved_document_reopens_in_a_fresh_app() {
    let mut operation = 0;
    for example in [None, Some(set_active_example::BLOCK5D_EXAMPLE_FOREST_LEFT), Some(set_active_example::BLOCK5D_EXAMPLE_CAPSULE)] {
        for edited in [false, true] {
            operation += 1;
            let mut source = crate::unit_tests::context::new_app().await;
            if let Some(id) = example {
                crate::unit_tests::context::load_example(&mut source, id).await;
            }
            let loaded = source.snapshot().expect("loaded snapshot");
            if edited {
                for command in [Block5dCommand::PatchPartKind(patch_part_kind::PatchPartKind { field: "name".into(), value: "Saved".into() }), Block5dCommand::AddGripKind(add_grip_kind::AddGripKind {}), Block5dCommand::AddGrip(add_grip::AddGrip {})] {
                    crate::unit_tests::context::dispatch(&mut source, command).await;
                }
                assert!(source.snapshot().expect("edited snapshot") != loaded, "the edit must change {example:?}");
            }
            let snapshot = source.snapshot().expect("saved snapshot");
            let archive = PluginApp::document_archive(&source.0).await.unwrap_or_else(|fault| panic!("{example:?} edited={edited} saves: {fault:?}"));
            let members: Vec<_> = archive.members.iter().map(|member| (member.reference.artifact_id.clone(), member.owner.slot.clone(), member.owner.child_id.clone())).collect();
            let mut reopened = crate::unit_tests::context::new_app().await;
            semio_plugin::artifact_app_laws::admit_document_archive_load(&mut reopened.0, operation, archive, reopened.1.cx()).unwrap_or_else(|failure| panic!("{example:?} edited={edited} is admitted: {failure:?}"));
            semio_plugin::artifact_app_laws::settle_document_archive_load(&mut reopened.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.unwrap_or_else(|failure| panic!("{example:?} edited={edited} reopens: {failure:?}"));
            assert!(reopened.snapshot().expect("reopened snapshot") == snapshot, "{example:?} edited={edited} reopens with another document");
            let query: &[u8] = if members.is_empty() { br#"{"part":"archive-byte-references-v1"}"# } else { br#"{"part":"archive-byte-references-v2"}"# };
            PluginApp::read_state(&mut reopened.0, query).await.unwrap_or_else(|fault| panic!("{example:?} edited={edited} names its byte files: {fault:?}"));
            let again = PluginApp::document_archive(&reopened.0).await.unwrap_or_else(|fault| panic!("{example:?} edited={edited} saves again: {fault:?}"));
            assert_eq!(again.members.iter().map(|member| (member.reference.artifact_id.clone(), member.owner.slot.clone(), member.owner.child_id.clone())).collect::<Vec<_>>(), members, "{example:?} edited={edited} keeps its members");
        }
    }
    operation += 1;
    let probe = inline_mesh_command(256);
    let per_triangle = inline_mesh_url(&probe).len() / 256;
    let large = inline_mesh_command(670_000 / per_triangle);
    let url = inline_mesh_url(&large);
    assert!((600_000..=semio_s_plugin_block_exchange::MESH_INLINE_BYTES.div_ceil(3) * 4 + 64).contains(&url.len()), "the mesh must be close to the inline limit: {}", url.len());
    let mut source = crate::unit_tests::context::new_app().await;
    let before = source.snapshot().expect("snapshot").representations.len();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "name": large.name.as_str(), "payload": large.payload.as_str() }));
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_block5d_app().id }, command_id: "importMesh".into() };
    semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut source.0, &address, Some(args), None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), source.1.cx(), policy.maintenance).await.expect("the picked file's command");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut source.0, semio_plugin::artifact_app_laws::meta("local").instance_id, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), source.1.cx()).await.expect("the import publishes");
    let snapshot = source.snapshot().expect("saved snapshot");
    assert_eq!(snapshot.representations.len(), before + 1, "the inline mesh is one representation");
    assert_eq!(snapshot.representations.last().and_then(|representation| representation.mesh_url.as_deref()), Some(url.as_str()));
    let archive = PluginApp::document_archive(&source.0).await.unwrap_or_else(|fault| panic!("the large mesh saves: {fault:?}"));
    let mut reopened = crate::unit_tests::context::new_app().await;
    semio_plugin::artifact_app_laws::admit_document_archive_load(&mut reopened.0, operation, archive, reopened.1.cx()).unwrap_or_else(|failure| panic!("the large mesh is admitted: {failure:?}"));
    semio_plugin::artifact_app_laws::settle_document_archive_load(&mut reopened.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.unwrap_or_else(|failure| panic!("the large mesh reopens: {failure:?}"));
    assert!(reopened.snapshot().expect("reopened snapshot") == snapshot, "the large mesh reopens with another document");
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut reopened.0, "undo", None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx(), policy.maintenance).await.expect("undo admission");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut reopened.0, admitted, reopened.1.cx()).await.expect("undo settles");
    assert_eq!(reopened.snapshot().expect("undone snapshot").representations.len(), before, "undo after reopening removes the mesh");
}

/// 🧊️ One import command whose OBJ file holds `triangles` separate triangles.
fn inline_mesh_command(triangles: usize) -> import_mesh::ImportMesh {
    let mut obj = String::new();
    for index in 0..triangles {
        obj.push_str(&format!("v {index} 0 0\nv {index} 1 0\nv {index} 0 1\nf {} {} {}\n", 3 * index + 1, 3 * index + 2, 3 * index + 3));
    }
    import_mesh::ImportMesh { name: "large.obj".into(), payload: format!("data:text/plain;base64,{}", semio_framework_io_base64::base64_standard_encode(obj.as_bytes())) }
}

/// 🌐️ The `data:` URL the import keeps inside the document.
fn inline_mesh_url(command: &import_mesh::ImportMesh) -> String {
    semio_s_plugin_block_exchange::mesh_reference::picked_mesh(&command.name, &command.payload, &[]).expect("an inline mesh").mesh_url.expect("an inline url")
}

/// ↩️ Choosing another example over an edited document keeps the edit one undo away.
#[semio_framework_async_macros::async_test]
async fn switching_the_example_over_an_edit_keeps_the_edit_one_undo_away() {
    use semio_plugin::artifact_app_laws::{dispatch_fixture_action, dispatch_original_fixture_command, fixture_identity, load_published_documents, meta, settle_framework_reserved_admission, settle_registered_typed_operation};
    let mut app = crate::unit_tests::context::new_app().await;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    crate::unit_tests::context::dispatch(&mut app, Block5dCommand::PatchPartKind(patch_part_kind::PatchPartKind { field: "name".into(), value: "My edited block".into() })).await;
    assert_eq!(app.snapshot().expect("snapshot").part_kind.name, "My edited block");
    let switch = Block5dCommand::SetActiveExample(set_active_example::SetActiveExample { id: set_active_example::BLOCK5D_EXAMPLE_CAPSULE.into() });
    let mut effects = dispatch_original_fixture_command(&mut app.0, &switch, &meta("local"), policy, &mut fixture_identity(), app.1.cx()).await.expect("switch").requested_effects;
    effects.extend(settle_registered_typed_operation(&mut app.0, meta("local").instance_id, policy, &mut fixture_identity(), app.1.cx()).await.expect("switch publication").effects);
    assert_eq!(load_published_documents(&mut app.0, &effects, &mut fixture_identity(), app.1.cx()).await.expect("the example loads"), 1);
    assert_ne!(app.snapshot().expect("snapshot").part_kind.name, "My edited block");
    let admitted = dispatch_fixture_action(&mut app.0, "undo", None, &meta("local"), &mut fixture_identity(), app.1.cx(), policy.maintenance).await.expect("undo admission");
    let mut undone = settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo commit").requested_effects;
    undone.extend(settle_registered_typed_operation(&mut app.0, meta("local").instance_id, policy, &mut fixture_identity(), app.1.cx()).await.expect("undo publication").effects);
    assert_eq!(load_published_documents(&mut app.0, &undone, &mut fixture_identity(), app.1.cx()).await.expect("the kept document loads"), 1, "undo publishes one whole-document load");
    assert_eq!(app.snapshot().expect("snapshot").part_kind.name, "My edited block");
}
