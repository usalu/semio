pub(crate) mod context {
    
    use crate::*;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry_boxed_and_members};
    use semio_plugin::{ActionMeta, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    /// ✏️ `Block3dPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
    /// `ArtifactApp` — `EditorApp<Block3dPlayApp>` (SDK adapter, contract §2.1) is the real
    /// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way
    /// `PluginBuilder::editor::<Block3dPlayApp>` builds it.
    pub type Block3dApp = VcsArtifactApp<EditorApp<Block3dPlayApp>, <Block3dPlayApp as semio_plugin::ArtifactEditor>::Members>;
    
    /// 🧹️ A live app fixture that CLOSES itself: the document store's `Drop` asserts its exact
    /// terminal-empty witness, so a plainly dropped app panics with "artifact store reached Drop
    /// without its exact terminal-empty shallow-shell witness". Dereferences to the app and drains the
    /// same retained close ladder (`PluginApp::close_step`) the runtime uses on the way out — the twin
    /// of block5d's `Block5dAppFixture`.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct Block3dAppFixture(pub Box<Block3dApp>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);
    
    impl std::ops::Deref for Block3dAppFixture {
        type Target = Block3dApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    
    impl std::ops::DerefMut for Block3dAppFixture {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }
    
    impl Drop for Block3dAppFixture {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut *self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    pub async fn new_app() -> Block3dAppFixture {
        app_with_registry().await
    }
    
    /// ✏️ Adapts `create_block3d_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::assert_declared_actions_bridge_to_commands` still expects —
    /// framework test context gap, not modifiable here (`🧰️framework/**` is outside this packet's lease).
    pub fn block3d_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_block3d_app(), examples: Vec::new() }
    }
    
    /// 🪪️ Bound to the `local` instance id the way the runtime mounts it — an unbound app refuses
    /// every retained typed command with `interactive-job.live-instance`, and an app bound to another
    /// id never settles the operations this harness drives.
    pub async fn app_with_registry() -> Block3dAppFixture {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry_boxed_and_members::<EditorApp<Block3dPlayApp>, <Block3dPlayApp as semio_plugin::ArtifactEditor>::Members>(block3d_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        Block3dAppFixture(app, scope)
    }
    
    /// 🔁️ Admits one typed command and SETTLES it through the same bounded continuation, maintenance
    /// and ACK protocol the plugin host drives. Without the settle the command is only admitted: the
    /// document keeps the value it had before, which is why every count/identity assertion in this
    /// file used to read the boot document back (block5d's `dispatch` settles the same way).
    pub async fn dispatch(app: &mut Block3dAppFixture, command: Block3dCommand) -> InvocationResult {
        let window_id = match &command {
            Block3dCommand::HoverSurface(payload) => payload.window_id.clone(),
            Block3dCommand::PlaceVortex(payload) => payload.window_id.clone(),
            Block3dCommand::LeaveSurface(_) => BLOCK3D_DEFAULT_WINDOW_ID.into(),
            _ => {
                let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
                result.requested_effects.extend(settle(app).await);
                return result;
            }
        };
        let mut result = dispatch_in_window(app, command, &window_id).await;
        result.requested_effects.extend(settle(app).await);
        result
    }
    
    /// 🪟️ Admits a window-scoped command WITHOUT settling it: the window-transient partition law
    /// drives the publication itself, turn by turn, to count the lanes each hover/leave/place reaches.
    pub async fn dispatch_in_window(app: &mut Block3dAppFixture, command: Block3dCommand, window_id: &str) -> InvocationResult {
        let view_state = world_view_state(window_id);
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut *app.0, &command, &ActionMeta { view_state: Some(view_state.into()), ..meta("local") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch")
    }
    
    /// 🕰️ Admits one framework-RESERVED history verb (`undo`/`redo`/checkpoints) and settles it —
    /// `handle_action` only admits such a verb; the ledger moves on the following turns.
    pub async fn settle_history_verb(app: &mut Block3dAppFixture, verb: &str) {
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut *app.0, verb, None, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|error| panic!("{verb}: {error:?}"));
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut *app.0, admitted, app.1.cx()).await.unwrap_or_else(|error| panic!("{verb} settle: {error:?}"));
    }
    
    /// 🫧️ Drives the admitted typed operation to its publication, exactly as the host's reactor turn does.
    pub async fn settle(app: &mut Block3dAppFixture) -> Vec<semio_framework::kernel::Effect> {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut *app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle typed operation").effects
    }
    
    pub fn world_view_state(window_id: &str) -> ViewModel {
        ViewModel {
            active_window_kind_id: Some(world::BLOCK3D_WINDOW_WORLD.into()),
            active_utility_id: Some(semio_s_artifact_block_3d_editor_modes::BLOCK3D_UTILITY_SURFACE_BRUSH.into()),
            window_id: Some(window_id.into()),
            window_instances: vec![semio_plugin::ViewWindowInstance { id: window_id.into(), window_kind_id: world::BLOCK3D_WINDOW_WORLD.into() }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        }
    }
    
    /// 📚️ Runs the `setActiveExample` handler and lands its `LoadDocument` effect exactly like the runtime does: an example
    /// switch is a whole-document load, so the handler must emit no mutation and the app only changes through the load.
    pub async fn load_example(app: &mut Block3dAppFixture, id: &str) {
        let snapshot = app.snapshot().expect("snapshot");
        let config = semio_s_artifact_block_3d_editor_config::Block3dConfig::default();
        let emit = semio_s_artifact_block_3d_editor_commands::set_active_example::handle(
            &semio_s_artifact_block_3d_editor_commands::set_active_example::SetActiveExample { id: id.into() },
            &semio_plugin::ArtifactView::new(&snapshot, &semio_plugin::HistoryView::empty()),
            &semio_plugin::ConfigView { snapshot: &config, window: None },
        )
        .expect("example handler");
        assert!(emit.artifact_mutations.is_empty(), "an example load is not a document edit");
        for effect in emit.effects {
            if let semio_framework::kernel::Effect::LoadDocument { pack, spr } = effect {
                semio_plugin::artifact_app_laws::load_document(&mut *app.0, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the example loads");
            }
        }
    }

    pub async fn render(app: &mut Block3dAppFixture, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut *app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render json")
    }
    
    /// ☑️ Window measures are collected PER LIVE WINDOW INSTANCE (`EditorApp::window_measures` walks
    /// `ViewModel::window_instances`), so an empty view model yields an empty map — the harness mirrors
    /// the shell and opens the one world window this app lays out by default.
    pub async fn main_window_measures(app: &mut Block3dAppFixture) -> Vec<semio_plugin::WindowMeasure> {
        app.window_measures(&world_view_state(BLOCK3D_DEFAULT_WINDOW_ID)).await.get(BLOCK3D_DEFAULT_WINDOW_ID).cloned().unwrap_or_default()
    }
}

use crate::*;
use semio_plugin::PluginApp;
use crate::unit_tests::context::{Block3dApp, Block3dAppFixture, new_app};

fn block_on_preview_law<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// 🫧️ Drives ONE admitted typed operation to its publication and reports the
/// `(artifact, config, window-transient)` lane counts it produced.
///
/// 🐛️ This used to be a hand-rolled turn loop that drained result pages, effects, events and UI
/// scopes but never `take_typed_operation_completion` — and the terminal witness lands in its OWN
/// outbox, which `has_pending_typed_operations` counts, so every operation spun here until the 30 s
/// deadline and reported "did not finish". `settle_registered_typed_operation` is the framework's own
/// turn driver and drains all of them.
async fn drive_preview_operation(app: &mut Block3dAppFixture, stage: &str) -> Result<(u64, u64, u64), String> {
    use semio_plugin::app::TypedOperationResultLane;
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut *app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
        .await
        .map_err(|error| format!("block3d preview {stage} publication fault: {error:?}"))?;
    let lanes = |wanted: TypedOperationResultLane| receipt.lanes.iter().filter(|lane| **lane == wanted).count() as u64;
    Ok((lanes(TypedOperationResultLane::Artifact), lanes(TypedOperationResultLane::Config), lanes(TypedOperationResultLane::WindowTransient)))
}

//#region 🔖️CommandSurface
fn every_command() -> Vec<Block3dCommand> {
    vec![
        Block3dCommand::PatchObjectKind(patch_object_kind::PatchObjectKind { field: "name".into(), value: "x".into() }),
        Block3dCommand::AddRepresentation(add_representation::AddRepresentation {}),
        Block3dCommand::RemoveRepresentation(remove_representation::RemoveRepresentation { id: "r0".into() }),
        Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {}),
        Block3dCommand::RemoveVortexKind(remove_vortex_kind::RemoveVortexKind { id: "v0".into() }),
        Block3dCommand::AddVortex(add_vortex::AddVortex {}),
        Block3dCommand::RemoveVortex(remove_vortex::RemoveVortex { id: "v0".into() }),
        Block3dCommand::SetActiveExample(set_active_example::SetActiveExample { id: "capsule".into() }),
        Block3dCommand::Edit(edit::Edit { text: "{}".into() }),
        Block3dCommand::SetActiveRepresentation(set_active_representation::SetActiveRepresentation { representation_id: Some("r0".into()) }),
        Block3dCommand::SetWindowRepresentations(set_window_representations::SetWindowRepresentations { window_id: "w0".into(), representation_ids: Some(vec!["r0".into()]) }),
        Block3dCommand::ToggleWindowRepresentation(toggle_window_representation::ToggleWindowRepresentation { window_id: "w0".into(), representation_id: "r0".into(), visible: true }),
        Block3dCommand::SetWindowArrangement(set_window_arrangement::SetWindowArrangement { window_id: "w0".into(), arrangement: "x".into() }),
        Block3dCommand::SetWindowSpacing(set_window_spacing::SetWindowSpacing { window_id: "w0".into(), spacing: 8.0 }),
        Block3dCommand::SetBrushVortexKind(set_brush_vortex_kind::SetBrushVortexKind { vortex_kind_id: Some("v0".into()) }),
        Block3dCommand::SetBrushRadius(set_brush_radius::SetBrushRadius { radius: 0.3 }),
        Block3dCommand::SetBrushFlip(set_brush_flip::SetBrushFlip { flip: true }),
        Block3dCommand::HoverSurface(hover_surface::HoverSurface { window_id: "w0".into(), object_id: "r0".into(), position: [0.0, 0.0, 0.0], normal: [0.0, 1.0, 0.0] }),
        Block3dCommand::LeaveSurface(leave_surface::LeaveSurface {}),
        Block3dCommand::PlaceVortex(place_vortex::PlaceVortex { window_id: "w0".into(), object_id: "r0".into(), position: [0.0, 0.0, 0.0], normal: [0.0, 1.0, 0.0] }),
        Block3dCommand::SetCamera(set_camera::SetCamera { camera: BlockCamera3d::default() }),
        Block3dCommand::PatchRepresentation(patch_representation::PatchRepresentation { id: "r0".into(), field: "name".into(), value: "x".into() }),
        Block3dCommand::ExportSnapshot(export_snapshot::ExportSnapshot { format: "glb".into(), retained_zip_transport: None }),
        Block3dCommand::OpenImportSnapshot(open_import_snapshot::OpenImportSnapshot {}),
        Block3dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: "part.glb".into(), payload: "data:model/gltf-binary;base64,Z2xURg==".into() }),
        Block3dCommand::OpenImportBrep(open_import_brep::OpenImportBrep {}),
        Block3dCommand::ExportBrepSource(export_brep_source::ExportBrepSource { retained_byte_range_transport: None }),
        Block3dCommand::ExportPuzzleCatalog(export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: None }),
        Block3dCommand::DeleteSelection(delete_selection::DeleteSelection { ids: vec!["vortex:v0".into()] }),
        Block3dCommand::DuplicateSelection(duplicate_selection::DuplicateSelection { ids: vec!["surface:r0".into()] }),
        Block3dCommand::TranslateSelection(translate_selection::TranslateSelection { ids: vec!["vortex:v0".into()], dx: 0.1, dy: 0.0, dz: -0.1 }),
        Block3dCommand::PatchVortex(patch_vortex::PatchVortex { ids: vec!["vortex:v0".into()], field: "radius".into(), value: "0.5".into() }),
        Block3dCommand::RotateSelection(rotate_selection::RotateSelection { ids: vec!["vortex:v0".into()], ax: 0.0, ay: 0.0, az: 1.0, angle: 0.5 }),
        Block3dCommand::DropVortex(drop_vortex::DropVortex { window_id: "w0".into(), id: "vortex:v0".into(), object_id: "r0".into(), position: [1.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0] }),
        Block3dCommand::FocusSelection(focus_selection::FocusSelection { ids: vec!["vortex:v0".into()] }),
        Block3dCommand::StandardView(standard_view::StandardView { view: "top".into() }),
        Block3dCommand::PatchMetadata(patch_metadata::PatchMetadata { field: "author".into(), id: String::new(), key: String::new(), value: "Ada".into() }),
        Block3dCommand::OpenImportMesh(open_import_mesh::OpenImportMesh {}),
        Block3dCommand::ImportMesh(import_mesh::ImportMesh { name: "part.glb".into(), payload: "data:model/gltf-binary;base64,Z2xURg==".into() }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_cover_every_row() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(Block3dCommand::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎮️command-roster/🔣️.json")).unwrap();
    let expected: Vec<&str> = fixture["toolIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    assert_eq!(ids, expected, "the artifact command roster matches the language-neutral oracle");
}

#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// 🧷️ Pins the current binary ordinal and text of the divergent leave-surface command.
#[semio_framework_async_macros::async_test]
async fn leave_surface_text_and_binary_match_the_command_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎮️command-roster/🔣️.json")).unwrap();
    let hex = |command: &Block3dCommand| protocol::OpBinary::encode_op(command).expect("encode").iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(protocol::OpText::print_op(&Block3dCommand::LeaveSurface(leave_surface::LeaveSurface {})), fixture["leaveSurface"]["text"].as_str().unwrap());
    assert_eq!(hex(&Block3dCommand::LeaveSurface(leave_surface::LeaveSurface {})), fixture["leaveSurface"]["binaryHex"].as_str().unwrap());
}

/// ⚖️ Every declared Block 3D command has a migrated route and a nonempty publication contract.
#[semio_framework_async_macros::async_test]
async fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::ToolExecutionShape;
    let tools = BLOCK3D_RETAINED_TOOL_IDS.iter().chain(Block3dBrepPickerJobFactory::TOOL_IDS);
    let publication = BLOCK3D_PUBLICATION_CONTRACTS.iter().chain(Block3dBrepPickerJobFactory::PUBLICATION_CONTRACTS);
    let commands = every_command();
    assert_eq!(tools.clone().count(), commands.len());
    assert_eq!(publication.clone().count(), commands.len());
    assert_eq!(<Block3dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), commands.len());
    assert_eq!(block3d_retained_contract().shape, ToolExecutionShape::Resumable);
    let mut sorted_ids: Vec<_> = tools.clone().copied().collect();
    sorted_ids.sort_unstable();
    sorted_ids.dedup();
    assert_eq!(sorted_ids.len(), commands.len(), "duplicate retained tool ids");
    assert_eq!(Block3dRetainedCommandJobFactory::TOOL_IDS, BLOCK3D_RETAINED_TOOL_IDS);
    for command in commands {
        let tool_id = command.command_id();
        assert!(tools.clone().any(|id| *id == tool_id), "command {tool_id} has a retained owner");
        let contract = publication.clone().find(|contract| contract.tool_id == tool_id).unwrap_or_else(|| panic!("tool {tool_id} declares a publication contract"));
        assert!(!contract.lanes.is_empty(), "tool {tool_id} declares a nonempty publication lane set");
    }
    let definition = create_block3d_app();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎮️command-roster/🔣️.json")).unwrap();
    assert_eq!(serde_json::to_value(&definition.breadcrumb).unwrap(), fixture["document"]);
    let world_window = definition.window_kinds.iter().find(|window| window.id == world::BLOCK3D_WINDOW_WORLD).expect("world window declared");
    let world_actions = semio_framework::window_kind_actions(&definition, world_window);
    for tool_id in tools {
        let interactive_job = world_actions.iter().find(|action| action.id == *tool_id).map(|action| action.semantics.execution.interactive_job).or_else(|| definition.commands.iter().find(|command| command.id == *tool_id).map(|command| command.semantics.execution.interactive_job)).unwrap_or_else(|| panic!("verb {tool_id} is dispatchable from the world window or as a command"));
        assert_eq!(interactive_job, InteractiveJobClassification::Migrated, "verb {tool_id} must be UI-dispatchable");
    }
}

/// ⚖️ LAW: the two lanes any block3d tool can publish into both have a real one-item preparation
/// factory — a Config-lane tool without `build_config_store_one_item_preparation_factory` is
/// rejected at dispatch with `interactive-job.publication-authority-missing`.
#[semio_framework_async_macros::async_test]
async fn both_declared_publication_lanes_have_a_preparation_factory() {
    assert!(<Block3dPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().is_some());
    assert!(<Block3dPlayApp as ArtifactEditor>::build_config_store_one_item_preparation_factory().is_some());
}

/// 🧗️ Hover, leave and placement publish only into the trusted window.
///
/// The thread has 32 MiB, not the 8 MiB of the guest's shadow stack, because unoptimized frames alone exceed that: the
/// crash report of an 8 MiB run showed 50 frames with 8.4 MiB while the app was still being built, and with the app kept
/// boxed it overflowed later, in the typed-operation publication turn. The guest's real limit is guarded on the built
/// guest itself, by the stack high-water script of the release ticket, not by this debug build.
#[test]
fn brush_preview_publications_are_partitioned_by_trusted_window_context() {
    std::thread::Builder::new()
        .name("block3d-window-transient-law".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(|| block_on_preview_law(async {
    let mut app = new_app().await;
    let outcome: Result<(), String> = async {
        let document = app.snapshot().map_err(|error| format!("{error:?}"))?;
        let view_a = crate::unit_tests::context::world_view_state("world-a");
        let view_b = crate::unit_tests::context::world_view_state("world-b");
        crate::unit_tests::context::dispatch_in_window(
            &mut app,
            Block3dCommand::HoverSurface(hover_surface::HoverSurface {
                window_id: "spoofed-window".into(),
                object_id: "object-a".into(),
                position: [1.0, 2.0, 3.0],
                normal: [0.0, 1.0, 0.0],
            }),
            "world-a",
        )
        .await;
        if drive_preview_operation(&mut app, "world-a hover").await? != (0, 0, 1)
            || app.window_transient_generation(&view_a).map_err(|error| format!("{error:?}"))? != Some(1)
            || app.window_transient_generation(&view_b).map_err(|error| format!("{error:?}"))? != Some(0)
        {
            return Err("world-a hover leaked into world-b".into());
        }
        if app.snapshot().map_err(|error| format!("{error:?}"))? != document {
            return Err("hover modified document content".into());
        }
        crate::unit_tests::context::dispatch_in_window(
            &mut app,
            Block3dCommand::HoverSurface(hover_surface::HoverSurface {
                window_id: "world-a".into(),
                object_id: "object-b".into(),
                position: [-4.0, 5.0, 6.0],
                normal: [0.0, 0.0, -1.0],
            }),
            "world-b",
        )
        .await;
        if drive_preview_operation(&mut app, "world-b hover").await? != (0, 0, 1)
            || app.window_transient_generation(&view_a).map_err(|error| format!("{error:?}"))? != Some(1)
            || app.window_transient_generation(&view_b).map_err(|error| format!("{error:?}"))? != Some(1)
        {
            return Err("world-b hover did not remain independent".into());
        }
        let before_place = app.snapshot().map_err(|error| format!("{error:?}"))?.vortices.len();
        crate::unit_tests::context::dispatch_in_window(&mut app, Block3dCommand::LeaveSurface(leave_surface::LeaveSurface {}), "world-a").await;
        if drive_preview_operation(&mut app, "world-a leave").await? != (0, 0, 1)
            || app.window_transient_generation(&view_a).map_err(|error| format!("{error:?}"))? != Some(2)
            || app.window_transient_generation(&view_b).map_err(|error| format!("{error:?}"))? != Some(1)
        {
            return Err("leave did not clear only world-a".into());
        }
        crate::unit_tests::context::dispatch_in_window(
            &mut app,
            Block3dCommand::PlaceVortex(place_vortex::PlaceVortex {
                window_id: "world-a".into(),
                object_id: "object-b".into(),
                position: [0.5, 0.0, 1.0],
                normal: [0.0, 1.0, 0.0],
            }),
            "world-b",
        )
        .await;
        let place_lanes = drive_preview_operation(&mut app, "world-b place").await?;
        let place_generation_a = app.window_transient_generation(&view_a).map_err(|error| format!("{error:?}"))?;
        let place_generation_b = app.window_transient_generation(&view_b).map_err(|error| format!("{error:?}"))?;
        if place_lanes != (1, 0, 1) || place_generation_a != Some(2) || place_generation_b != Some(2) {
            return Err(format!(
                "placement did not mutate the artifact and clear only trusted world-b: lanes={place_lanes:?} world-a={place_generation_a:?} world-b={place_generation_b:?}"
            ));
        }
        if app.snapshot().map_err(|error| format!("{error:?}"))?.vortices.len() != before_place + 1 {
            return Err("placement did not create one vortex".into());
        }
        for view in [&view_a, &view_b] {
            let cleared = app.window_transient_snapshot(view).map_err(|error| format!("{error:?}"))?
                .is_some_and(|snapshot| snapshot.get::<Block3dWorldWindowTransientOwner>().is_some_and(|state| state.brush_preview.is_none()));
            if !cleared {
                return Err("placement or leave retained a window brush preview".into());
            }
        }
        Ok(())
    }
    .await;
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut *app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    outcome.expect("window-partitioned brush preview");
        }))
        .expect("spawn Block3d window-transient law")
        .join()
        .expect("Block3d window-transient law thread");
}

/// 🌉️ Every surface-declared action must bridge through `command_from_action` and round-trip
/// `command_id`.
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<Block3dPlayApp>>(crate::unit_tests::context::block3d_app_manifest_for_tests).await;
    assert!(<Block3dPlayApp as ArtifactEditor>::command_from_action("noSuchAction", &mut None, &mut None).is_err());
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_block3d_app();
    assert_eq!(definition.modes.len(), 1);
    assert_eq!(definition.window_kinds.len(), 1);
    for body_key in [document_panel::BLOCK3D_BODY_ARTIFACT, inspection_panel::BLOCK3D_BODY_INSPECTOR] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    assert!(definition.artifact_kinds.iter().any(|kind| kind.id == "kit.catalog"));
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the `vortex` domain is declared
/// once, with both granularities, a `Topology` hierarchy, and scoped to the world window kind —
/// the framework auto-injects the six interaction actions for it (asserted separately below via
/// `assert_declared_actions_bridge_to_commands`'s injected-action allowance).
#[semio_framework_async_macros::async_test]
async fn declares_the_vortex_interaction_domain_scoped_to_the_world_window() {
    let definition = create_block3d_app();
    let interaction = definition.interactions.iter().find(|def| def.id == BLOCK3D_INTERACTION_VORTEX).expect("vortex domain declared");
    assert_eq!(interaction.granularities.iter().map(|granularity| granularity.id.as_str()).collect::<Vec<_>>(), vec![BLOCK3D_GRANULARITY_VORTEX, BLOCK3D_GRANULARITY_SURFACE]);
    assert!(matches!(interaction.hierarchy, HierarchyProvider::Topology));
    let world_window = definition.window_kinds.iter().find(|window| window.id == world::BLOCK3D_WINDOW_WORLD).expect("world window declared");
    assert!(world_window.interactions.contains(&InteractionRef::new(BLOCK3D_INTERACTION_VORTEX)));
}

/// 🕹️ `interaction_topology` returns one flat root per representation (`surface` granularity) and
/// per vortex template (`vortex` granularity) — enough structure for `validate_state` to prune a
/// stale selection the moment `removeRepresentation`/`removeVortex` deletes its target.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_covers_every_representation_and_vortex() {
    let mut app = new_app().await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddRepresentation(add_representation::AddRepresentation {})).await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {})).await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddVortex(add_vortex::AddVortex {})).await;
    let snapshot = app.snapshot().expect("snapshot");
    let representation_id = snapshot.representations[0].id.clone();
    let vortex_id = snapshot.vortices[0].id.clone();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let cfg_snapshot = Block3dConfig::default();
    let cfg = ConfigView { snapshot: &cfg_snapshot, window: None };
    let topology = <Block3dPlayApp as ArtifactEditor>::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let domain = topology.domains.get(BLOCK3D_INTERACTION_VORTEX).expect("vortex domain topology present");
    assert!(domain.contains(&format!("surface:{representation_id}")).await);
    assert!(domain.contains(&format!("vortex:{vortex_id}")).await);
}

#[semio_framework_async_macros::async_test]
async fn block3d_io_declares_the_catalog_out_port() {
    let io = block3d_io();
    assert_eq!(io.artifact_schema, BLOCK_3D_SCHEMA);
    let ports = io.all_ports().await;
    assert!(ports.iter().any(|port| port.id == "artifact:in"));
    assert!(ports.iter().any(|port| port.id == "artifact:out"));
    let catalog = ports.iter().find(|port| port.id == "catalog:out").expect("catalog:out port declared");
    assert_eq!(catalog.kind_id.as_deref(), Some("kit.catalog"));
    assert_eq!(catalog.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(catalog.multiplicity, semio_plugin::PortMultiplicity::Many);
}

#[semio_framework_async_macros::async_test]
async fn renders_document_tree_and_inspector() {
    let mut app = new_app().await;
    let json = crate::unit_tests::context::render(&mut app, document_panel::BLOCK3D_BODY_ARTIFACT).await;
    assert!(json.contains("Representations"));
    let inspector = crate::unit_tests::context::render(&mut app, inspection_panel::BLOCK3D_BODY_INSPECTOR).await;
    assert!(inspector.contains("\"type\":\"tree\""));
    assert!(inspector.contains("Name"));
    assert!(inspector.contains("Vortices"));
}
//#endregion 🔖️Manifest

//#region 🔖️Behavior
/// ⚖️ LAW: the editor boots non-empty. `world_meshes_json` drops any representation whose
/// `mesh_url` is `None`, so a boot document must both carry representations and name their meshes
/// for the `World3d` window to paint anything before the first user action. The mesh url is
/// asserted on the scene's own compute facet rather than on the rendered body: the semantic
/// surface contract pack-encodes the scene into `SurfaceProps.doc.bytes`, so no scene string
/// survives into the rendered tree's JSON any more.
#[semio_framework_async_macros::async_test]
async fn the_editor_boots_with_a_renderable_world() {
    let mut app = new_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    assert!(!snapshot.representations.is_empty(), "the boot document must carry at least one representation");
    assert!(snapshot.representations.iter().all(|representation| representation.mesh_url.is_some()), "every boot representation must name a mesh url");
    let visible: Vec<&semio_s_plugin_block::BlockRepresentation> = snapshot.representations.iter().collect();
    assert!(semio_s_artifact_block_3d_editor_modes::world::world_meshes_json(&snapshot, &visible).contains("/mesh/🧊️hexagonal-cut-concrete-forest-left.glb"), "the world scene must reference the boot document's mesh");
    assert!(crate::unit_tests::context::render(&mut app, world::BLOCK3D_BODY_WORLD).await.contains("\"type\":\"surface\""), "the world body must render a semantic scene surface");
}

#[semio_framework_async_macros::async_test]
async fn world_scene_projects_only_the_supplied_window_preview() {
    let mut app = new_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let config = Block3dConfig::default();
    let view = semio_s_artifact_block_3d_model::Block3dWindowView::for_window("world-a");
    let visible = semio_s_artifact_block_3d_editor_modes::world::visible_representations(&snapshot, &view);
    let preview = Block3dBrushPreview { position: [1.0, 2.0, 3.0], direction: [0.0, 1.0, 0.0] };
    let with_preview: serde_json::Value = serde_json::from_str(&semio_s_artifact_block_3d_editor_modes::world::world_vortices_json(&snapshot, &config, &visible, &view, "surfaceBrush", Some(&preview), &Default::default())).expect("preview scene");
    let without_preview: serde_json::Value = serde_json::from_str(&semio_s_artifact_block_3d_editor_modes::world::world_vortices_json(&snapshot, &config, &visible, &view, "surfaceBrush", None, &Default::default())).expect("plain scene");
    let find_preview = |value: &serde_json::Value| {
        value
            .as_array()
            .and_then(|records| records.iter().find(|record| record["fullId"] == "__brush_preview__"))
            .cloned()
    };
    let projected = find_preview(&with_preview).expect("supplied preview projected");
    assert_eq!(projected["position"], serde_json::json!([1.0, 2.0, 3.0]));
    assert_eq!(projected["direction"], serde_json::json!([0.0, 1.0, 0.0]));
    assert!(find_preview(&without_preview).is_none(), "a window without transient preview must render none");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut *app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

#[semio_framework_async_macros::async_test]
async fn add_representation_then_set_active_then_render_world_shows_mesh() {
    let mut app = new_app().await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddRepresentation(add_representation::AddRepresentation {})).await;
    let representation_id = app.snapshot().expect("snapshot").representations[0].id.clone();
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::SetActiveRepresentation(set_active_representation::SetActiveRepresentation { representation_id: Some(representation_id) })).await;
    let json = crate::unit_tests::context::render(&mut app, world::BLOCK3D_BODY_WORLD).await;
    assert!(json.contains("\"type\":\"surface\""), "world body must render a scene surface");
    assert!(json.contains("world-3d"), "the scene surface must declare the world-3d surface kind");
}

/// 🚀️ Counted relative to the boot document (`initial_snapshot` now parses the
/// `hexagonal-cut-concrete-forest-left` fixture, which already ships vortex kinds and vortices)
/// rather than against a hard-coded 1/0.
#[semio_framework_async_macros::async_test]
async fn add_vortex_kind_then_add_vortex_then_remove_round_trips() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot").vortices.len();
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {})).await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddVortex(add_vortex::AddVortex {})).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.vortices.len(), before + 1);
    let vortex_id = projection.vortices[before].id.clone();
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::RemoveVortex(remove_vortex::RemoveVortex { id: vortex_id })).await;
    assert_eq!(app.snapshot().expect("snapshot").vortices.len(), before);
}

#[semio_framework_async_macros::async_test]
async fn set_active_example_loads_capsule_fixture() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK3D_EXAMPLE_CAPSULE).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.object_kind.name, "Capsule J");
    assert_eq!(projection.object_kind.id, "Capsule J", "an example load replaces the whole document, object kind identity included");
    assert_eq!(projection.representations.len(), 1);
    assert_eq!(projection.representations[0].mesh_url.as_deref(), Some("/mesh/🧊️capsule_J.glb"));
}

/// 🐘️ A very long name is an ordinary edit and a large mesh arrives by the file import, the one command with room for a file; both
/// undo. A value above the command ceiling is refused with the framework's notice and changes nothing.
#[semio_framework_async_macros::async_test]
async fn a_very_long_rename_and_a_large_mesh_url_apply_and_undo_through_commands() {
    let mut app = new_app().await;
    let original = app.snapshot().expect("snapshot").object_kind.name.clone();
    let name = "n".repeat(10_000);
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::PatchObjectKind(patch_object_kind::PatchObjectKind { field: "name".into(), value: name.clone() })).await;
    assert_eq!(app.snapshot().expect("snapshot").object_kind.name, name);
    crate::unit_tests::context::settle_history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").object_kind.name, original);

    let per_triangle = inline_mesh_url(&inline_mesh_command(256)).len() / 256;
    let large = inline_mesh_command(500_000 / per_triangle);
    let url = inline_mesh_url(&large);
    let before = app.snapshot().expect("snapshot").representations.len();
    import_by_action(&mut app, &large).await;
    let imported = app.snapshot().expect("snapshot");
    assert_eq!(imported.representations.len(), before + 1, "the inline mesh is one representation");
    assert_eq!(imported.representations.last().and_then(|representation| representation.mesh_url.clone()), Some(url));
    crate::unit_tests::context::settle_history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").representations.len(), before);

    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "field": "name", "value": "n".repeat(70_000).as_str() }));
    let refused = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut *app.0, &app_command("patchObjectKind"), Some(args), None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await;
    let refused = format!("{refused:?}");
    assert!(refused.contains("plugin.command-wire-exceeds-maximum"), "a name above the ceiling is refused: {}", refused.chars().take(600).collect::<String>());
    assert_eq!(app.snapshot().expect("snapshot").object_kind.name, original);
}

/// 🪪️ The address the shell sends an app command of this editor to.
fn app_command(command: &str) -> semio_framework::manifest::CommandAddress {
    semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_block3d_app().id }, command_id: command.into() }
}

/// 📥️ Imports the way the shell does, by the file picker's `importMesh` command, and settles the publication.
async fn import_by_action(app: &mut crate::unit_tests::context::Block3dAppFixture, command: &import_mesh::ImportMesh) {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "name": command.name.as_str(), "payload": command.payload.as_str() }));
    semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut *app.0, &app_command("importMesh"), Some(args), None, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.maintenance).await.expect("the picked file's command");
    crate::unit_tests::context::settle(app).await;
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = new_app().await;
    let kinds = |app: &mut Block3dApp| semio_s_artifact_block_3d_model::vortex_kinds_of(&app.snapshot().expect("snapshot")).len();
    let before = kinds(&mut app);
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {})).await;
    assert_eq!(kinds(&mut app), before + 1);
    crate::unit_tests::context::settle_history_verb(&mut app, "undo").await;
    assert_eq!(kinds(&mut app), before);
    crate::unit_tests::context::settle_history_verb(&mut app, "redo").await;
    assert_eq!(kinds(&mut app), before + 1);
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `setSelection`/`selectVortex`/
/// `hoverVortex` are gone — the still-config-only `setActiveRepresentation` view action now
/// exercises the "view action never touches the document" contract this test used to cover.
#[semio_framework_async_macros::async_test]
async fn set_active_representation_writes_config_not_document() {
    let mut app = new_app().await;
    let result = crate::unit_tests::context::dispatch(&mut app, Block3dCommand::SetActiveRepresentation(set_active_representation::SetActiveRepresentation { representation_id: Some("r0".into()) })).await;
    assert!(result.mutations.is_empty(), "setActiveRepresentation is config-only and must emit no document operations");
}

#[semio_framework_async_macros::async_test]
async fn export_media_catalog_out_wraps_the_puzzle3d_fragment() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK3D_EXAMPLE_CAPSULE).await;
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut *app.0, "catalog:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("export catalog");
    assert_eq!(media.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
    match media.payload {
        MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::String(json) } => {
            assert_eq!(schema, "kit.catalog");
            let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
            assert_eq!(value["objectKinds"][0]["name"], "Capsule J");
            let snapshot = app.snapshot().expect("snapshot");
            assert_eq!(value["objectKinds"][0]["id"].as_str(), Some(snapshot.object_kind.id.as_str()));
            assert_eq!(value["objectKinds"][0]["representations"].as_array().unwrap().len(), snapshot.representations.len());
            assert_eq!(value["objectKinds"][0]["vortices"].as_array().unwrap().len(), snapshot.vortices.len());
        }
        other => panic!("expected intrinsic JSON string payload, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn puzzle3d_catalog_file_download_matches_catalog_port_and_is_read_only() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK3D_EXAMPLE_CAPSULE).await;
    let before = app.edit_transactions().len();
    let media = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::export_fixture_media(&mut *app.0, "catalog:out", app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).unwrap();
    let MediaPayload::Intrinsic { value: semio_framework_value::DslValue::String(wire), .. } = media.payload else {
        panic!("string catalog port");
    };
    let result = crate::unit_tests::context::dispatch(&mut app, Block3dCommand::ExportPuzzleCatalog(export_puzzle_catalog::ExportPuzzleCatalog { retained_zip_transport: None })).await;
    let (filename, mime, data, encoding) = result.requested_effects.iter().find_map(|effect| match effect {
        semio_framework::kernel::Effect::DownloadMediaExport { filename, mime_type, data, encoding } => Some((filename, mime_type, data, encoding)),
        _ => None,
    }).expect("download catalog");
    assert!(filename.ends_with(".puzzle-catalog.json"));
    assert_eq!(mime, "application/json");
    assert_eq!(encoding.as_deref(), Some("utf-8"));
    assert_eq!(data, &wire);
    assert_eq!(app.edit_transactions().len(), before);
}

#[semio_framework_async_macros::async_test]
async fn place_vortex_on_surface_auto_creates_kind_and_vortex() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK3D_EXAMPLE_CAPSULE).await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::PlaceVortex(place_vortex::PlaceVortex { window_id: BLOCK3D_DEFAULT_WINDOW_ID.into(), object_id: "r0".into(), position: [0.5, 0.0, 1.0], normal: [0.0, 1.0, 0.0] })).await;
    let projection = app.snapshot().expect("snapshot");
    assert!(!semio_s_artifact_block_3d_model::vortex_kinds_of(&projection).is_empty());
    assert_eq!(projection.vortices.len(), 2);
}

/// 🎯️ LAW (design §22.32): one surface click is ONE tool transaction — whatever it had to create (the vortex, and the
/// vortex kind of a document that has none) are the mutations of ONE edit stamped `block3d-play#worldSurfacePlace`, so the
/// history lists the click as one row whose mutations stay editable.
#[semio_framework_async_macros::async_test]
async fn a_surface_click_is_one_tool_transaction_of_its_mutations() {
    let mut app = new_app().await;
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK3D_EXAMPLE_CAPSULE).await;
    let edits = app.edit_transactions().len();
    let vortices = app.snapshot().expect("snapshot").vortices.len();
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::PlaceVortex(place_vortex::PlaceVortex { window_id: BLOCK3D_DEFAULT_WINDOW_ID.into(), object_id: "r0".into(), position: [0.5, 0.0, 1.0], normal: [0.0, 1.0, 0.0] })).await;
    let transactions = app.edit_transactions();
    assert_eq!(transactions.len(), edits + 1, "one click, one edit");
    let transaction = transactions.last().cloned().flatten().expect("the click's edit carries its tool transaction");
    assert!(transaction.id.starts_with("tx-"), "{transaction:?}");
    assert_eq!(transaction.tool, format!("{BLOCK3D_PLAY_APP_ID}#{}", place_vortex::PLACE_VORTEX_VERB));
    assert_eq!(app.snapshot().expect("snapshot").vortices.len(), vortices + 1, "and the click placed its vortex");
}

#[semio_framework_async_macros::async_test]
async fn command_from_action_reads_the_camera_pose_the_hosts_send() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎥️set-camera-wire.json")).expect("set camera fixture");
    let wire = semio_framework_pack_json::parse(&law["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("wire args");
    let vector = |key: &str| [0, 1, 2].map(|axis| law["camera"][key][axis].as_f64().expect("axis"));
    let command = <Block3dPlayApp as ArtifactEditor>::command_from_action("setCamera", &mut Some(semio_framework_pack_json::to_dsl_value(&wire)), &mut None);
    assert!(matches!(command, Ok(Block3dCommand::SetCamera(set_camera::SetCamera { camera })) if camera.position == vector("position") && camera.target == vector("target") && camera.zoom == law["camera"]["zoom"].as_f64().expect("zoom")));
}

#[semio_framework_async_macros::async_test]
async fn command_from_action_bridges_set_active_example() {
    assert!(
        matches!(<Block3dPlayApp as ArtifactEditor>::command_from_action("setActiveExample", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "capsule" }))).clone()), &mut None), Ok(Block3dCommand::SetActiveExample(set_active_example::SetActiveExample { id })) if id == "capsule")
    );
}
//#endregion 🔖️Behavior

//#region 🔖️WindowMeasures
/// 🧬️ Kind-discipline wrapper: the real registry enforces View actions never emit document
/// operations. Exercising it here (rather than only the plain `new_app()`) is the reason
/// `context::app_with_registry` exists.
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let result = crate::unit_tests::context::dispatch(&mut app, Block3dCommand::SetActiveRepresentation(set_active_representation::SetActiveRepresentation { representation_id: Some("r0".into()) })).await;
    assert!(result.mutations.is_empty(), "setActiveRepresentation is a view action and must never reach document operations under kind discipline");
}

/// 🎚️ The world window collects its five option measures (representations/quick-pick/arrangement/
/// spacing/brush) fresh per frame — never frozen into the manifest.
#[semio_framework_async_macros::async_test]
async fn world_window_measures_collect_all_five_options() {
    let mut app = new_app().await;
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::AddRepresentation(add_representation::AddRepresentation {})).await;
    let measures = crate::unit_tests::context::main_window_measures(&mut app).await;
    assert_eq!(measures.len(), 5, "world window must expose representations/quick-pick/arrangement/spacing/brush");
}
//#endregion 🔖️WindowMeasures

semio_plugin::history_edit_acceptance_law!("block", crate::Block3dPlayApp, || semio_plugin::App { definition: crate::create_block3d_app(), examples: Vec::new() }, "../../..");

/// 🗃️ An example switch and a JSON edit answer a whole-document `LoadDocument` effect, never mutation rows: no diff, no history row.
#[test]
fn example_switch_and_json_edit_load_a_document_instead_of_editing_one() {
    let document = semio_s_artifact_block_3d_schema::empty_block3d_snapshot();
    let config = semio_s_artifact_block_3d_editor_config::Block3dConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let view = semio_plugin::ArtifactView::new(&document, &history);
    let config_view = semio_plugin::ConfigView { snapshot: &config, window: None };
    for id in [set_active_example::BLOCK3D_EXAMPLE_CAPSULE, set_active_example::BLOCK3D_EXAMPLE_FOREST_LEFT] {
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
    crate::unit_tests::context::load_example(&mut app, set_active_example::BLOCK3D_EXAMPLE_CAPSULE).await;
    assert_ne!(app.snapshot().expect("snapshot"), Block3dSnapshot::default());
    crate::unit_tests::context::load_example(&mut app, "").await;
    assert_eq!(app.snapshot().expect("snapshot"), Block3dSnapshot::default());
}

#[test]
fn surface_import_command_creates_a_representation() {
    let input = import_snapshot::ImportSnapshot { name: "triangle.obj".into(), payload: "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".into() };
    let result = import_snapshot::import_emit(&input, &Block3dSnapshot::default()).expect("surface import");
    assert_eq!(result.artifact_mutations.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn representation_control_values_round_trip_without_reserved_collisions() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🎚️config/🧪️tests/🔬️unit/🔣️selector.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let value = case["value"].as_str().unwrap();
        assert_eq!(semio_s_artifact_block_3d_editor_modes::world::representation_control_value(id), value);
        let mut args = Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"value": value})));
        assert!(matches!(<Block3dPlayApp as ArtifactEditor>::command_from_action("setWindowRepresentations", &mut args, &mut None), Ok(Block3dCommand::SetWindowRepresentations(payload)) if payload.representation_ids == Some(vec![id.to_string()])));
    }
    for (value, expected) in [("all", Some(Vec::<String>::new())), ("custom", None)] {
        let mut args = Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"value": value})));
        assert!(matches!(<Block3dPlayApp as ArtifactEditor>::command_from_action("setWindowRepresentations", &mut args, &mut None), Ok(Block3dCommand::SetWindowRepresentations(payload)) if payload.representation_ids == expected));
    }
}


/// 📂️ A standalone authored JSON file restores its required catalog from the parent alone.
#[semio_framework_async_macros::async_test]
async fn block3d_authored_file_restores_catalog_on_pack_and_history_load() {
    use semio_framework::kernel::Effect;
    use semio_s_plugin_block_exchange::Refusal;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/catalog-closure.json")).unwrap();
    let cases = law["fileReplacement"]["cases"].as_array().unwrap();
    let raw: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/📃️change-object-kind-description/🧪️rewrites/🔣️.before.json")).unwrap();
    let before = Block3dSnapshot::default();
    for case in cases {
        let mut candidate = raw.clone();
        if let Some(path) = case["path"].as_str() {
            *candidate.pointer_mut(path).expect("fixture target pointer") = case["value"].clone();
        }
        let payload = import_snapshot::ImportSnapshot { name: "authored.block3d.json".into(), payload: candidate.to_string() };
        let outcome = import_snapshot::import_emit(&payload, &before);
        if case["accepted"].as_bool() == Some(true) {
            assert!(matches!(outcome.expect("valid standalone document").effects.as_slice(), [Effect::LoadDocument { .. }]));
        } else {
            assert_eq!(outcome.err(), Some(Refusal::InvalidCatalogReference), "{}", case["id"]);
        }
    }

    let mut app = context::new_app().await;
    let before = app.snapshot().expect("boot snapshot");
    let id = law["fileReplacement"]["catalogId"].as_str().unwrap();
    assert_ne!(before.catalog.child_id, id);
    let command = Block3dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: "authored.block3d.json".into(), payload: raw.to_string() });
    let result = context::dispatch(&mut app, command).await;
    assert!(result.mutations.is_empty());
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let loaded = semio_plugin::artifact_app_laws::load_published_documents(&mut *app.0, &result.requested_effects, &mut identity, app.1.cx()).await.unwrap();
    assert_eq!(loaded, 1);
    let after = app.snapshot().expect("loaded snapshot");
    assert_eq!(after.catalog.child_id, id);
    assert_eq!(after.vortices[0].position, [0.0, -1.6, 1.2]);
    assert!(app.child_store("catalog", id).await.is_some());
    let archive = semio_plugin::PluginApp::document_archive(&*app.0).await.unwrap();
    assert_eq!(archive.members.len(), 1);
    assert_eq!(archive.members[0].reference.artifact_id, id);
}

/// 📦️ A picked ZIP goes through the retained import action and publishes a complete native document.
#[semio_framework_async_macros::async_test]
async fn block3d_authored_zip_routes_through_retained_file_read() {
    use semio_framework::kernel::Effect;
    use semio_s_plugin_block_exchange::Publication;
    let mut app = context::new_app().await;
    let mut intended = app.snapshot().expect("boot snapshot");
    intended.camera3d.position[0] = 0.0;
    intended.object_kind.description = "Retained Block ZIP round trip".into();
    let Publication::Inline(effects) = export_snapshot::export_publication(&intended, "zip", "en").unwrap() else {
        panic!("small native Block must produce an inline ZIP");
    };
    let [Effect::DownloadMediaExport { filename, mime_type, data, encoding: Some(encoding) }] = effects.as_slice() else {
        panic!("native Block ZIP export must contain one download");
    };
    assert_eq!(encoding, "base64");
    let payload = format!("data:{mime_type};base64,{data}");
    let command = Block3dCommand::ImportSnapshot(import_snapshot::ImportSnapshot { name: filename.clone(), payload });
    let result = context::dispatch(&mut app, command).await;
    assert!(result.mutations.is_empty());
    assert!(matches!(result.requested_effects.as_slice(), [Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. }]), "ZIP import answered {:?}", result.requested_effects);
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let loaded = semio_plugin::artifact_app_laws::load_published_documents(&mut *app.0, &result.requested_effects, &mut identity, app.1.cx()).await.unwrap();
    assert_eq!(loaded, 1);
    let restored = app.snapshot().unwrap();
    assert_eq!(restored.object_kind.description, intended.object_kind.description);
    assert_eq!(restored.catalog.child_id, intended.catalog.child_id);
    assert!(app.child_store("catalog", &restored.catalog.child_id).await.is_some());

    let mut signed = restored;
    signed.camera3d.position[0] = -0.0;
    let Publication::Inline(effects) = export_snapshot::export_publication(&signed, "zip", "en").unwrap() else {
        panic!("same-size document must produce an inline ZIP");
    };
    let [Effect::DownloadMediaExport { filename, mime_type, data, encoding: Some(_) }] = effects.as_slice() else {
        panic!("signed-zero Block ZIP export must contain one download");
    };
    let import = import_snapshot::ImportSnapshot { name: filename.clone(), payload: format!("data:{mime_type};base64,{data}") };
    let result = context::dispatch(&mut app, Block3dCommand::ImportSnapshot(import.clone())).await;
    assert!(matches!(result.requested_effects.as_slice(), [Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. }]), "ZIP import answered {:?}", result.requested_effects);
    let loaded = semio_plugin::artifact_app_laws::load_published_documents(&mut *app.0, &result.requested_effects, &mut identity, app.1.cx()).await.unwrap();
    assert_eq!(loaded, 1);
    assert_eq!(app.snapshot().unwrap().camera3d.position[0].to_bits(), (-0.0_f64).to_bits());
    let repeat = context::dispatch(&mut app, Block3dCommand::ImportSnapshot(import)).await;
    assert!(matches!(repeat.requested_effects.as_slice(), [Effect::PublishEvent { topic, .. }] if topic == "shell.import.identical"), "identical ZIP answered {:?}", repeat.requested_effects);
}

/// 🪆️ A mounted Block3D archive owns the current, content-addressed kit across edits and reload.
#[semio_framework_async_macros::async_test]
async fn catalog_member_tracks_vortex_edits_and_survives_archive_reload() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/catalog-closure.json")).unwrap();
    assert_eq!(semio_s_artifact_block_3d_model::catalog_child_handle(&[]).child_id, fixture["emptyCatalogId"].as_str().unwrap());
    for (text, key) in [
        (semio_s_artifact_block_3d_io::text::snapshot::BLOCK3D_CONCRETE_FOREST_LEFT_EXAMPLE_TEXT, "forestCatalogId"),
        (semio_s_artifact_block_3d_io::text::snapshot::BLOCK3D_NAKAGIN_CAPSULE_EXAMPLE_TEXT, "capsuleCatalogId"),
    ] {
        let example = semio_s_artifact_block_3d_io::text::snapshot::parse_dsl(text).expect("authored example");
        assert_eq!(example.catalog.child_id, fixture[key].as_str().unwrap());
        assert!(semio_s_artifact_block_3d_model::genesis_catalog_pack(&example, "catalog", &example.catalog.child_id).is_some());
    }
    let mut app = context::new_app().await;
    let before = app.snapshot().expect("boot snapshot");
    let before_id = before.catalog.child_id.clone();
    let before_count = semio_s_artifact_block_3d_model::vortex_kinds_of(&before).len();
    let boot = semio_plugin::PluginApp::document_archive(&*app.0).await.expect("boot archive");
    assert_eq!(boot.members.len(), 1);
    assert_eq!(boot.members[0].reference.artifact_id, before_id);
    context::dispatch(&mut app, Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {})).await;
    let edited = app.snapshot().expect("edited snapshot");
    let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(&edited);
    assert_eq!(kinds.len(), before_count + fixture["addedKinds"].as_u64().unwrap() as usize);
    let id = edited.catalog.child_id.clone();
    assert_ne!(id, before_id);
    let pack = semio_s_artifact_block_3d_model::genesis_catalog_pack(&edited, fixture["slot"].as_str().unwrap(), &id).expect("derived catalog");
    let kit = <semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("catalog pack");
    assert_eq!(kit, semio_s_artifact_block_3d_model::catalog_snapshot_from_vortex_kinds(&kinds));
    assert!(semio_s_artifact_block_3d_model::genesis_catalog_pack(&edited, "other", &id).is_none());
    assert!(semio_s_artifact_block_3d_model::genesis_catalog_pack(&edited, "catalog", "foreign").is_none());
    assert_eq!(<Block3dPlayApp as ArtifactEditor>::genesis_child_pack(&edited, "catalog", &id).unwrap(), Some(pack.clone()));
    let mut foreign_target = edited.clone();
    foreign_target.catalog.target.artifact_id = "foreign".into();
    assert!(semio_s_artifact_block_3d_model::genesis_catalog_pack(&foreign_target, "catalog", &id).is_none());
    let mut changed_content = edited.clone();
    changed_content.vortex_kind_extra[0].name.push('!');
    assert!(semio_s_artifact_block_3d_model::genesis_catalog_pack(&changed_content, "catalog", &id).is_none());
    let archive = semio_plugin::PluginApp::document_archive(&*app.0).await.expect("edited archive");
    assert_eq!(archive.members.len(), 1);
    let member = &archive.members[0];
    assert_eq!(member.owner.slot, fixture["slot"].as_str().unwrap());
    assert_eq!(member.reference.artifact_id, id);
    assert_eq!(member.reference.artifact_kind, fixture["artifactKind"].as_str().unwrap());
    assert_eq!(member.reference.standard, fixture["standard"].as_str().unwrap());
    assert_eq!(member.reference.subset, fixture["subset"].as_str().unwrap());
    semio_plugin::artifact_app_laws::admit_document_archive_load(&mut *app.0, 92, archive, app.1.cx()).expect("archive admission");
    semio_plugin::artifact_app_laws::settle_document_archive_load(&mut *app.0, 92, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("archive reload");
    let restored = app.snapshot().expect("reloaded snapshot");
    assert_eq!(restored.catalog.child_id, id);
    assert_eq!(semio_s_artifact_block_3d_model::vortex_kinds_of(&restored), kinds);
    assert!(app.child_store("catalog", &id).await.is_some());
}

/// 🌱️ A pair-only archive derives the missing catalog without changing the authored mesh.
#[semio_framework_async_macros::async_test]
async fn pair_only_archive_derives_catalog_and_preserves_mesh() {
    let mut source = context::new_app().await;
    context::dispatch(&mut source, Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {})).await;
    let mesh = inline_mesh_command(1);
    let mesh_url = inline_mesh_url(&mesh);
    import_by_action(&mut source, &mesh).await;
    let expected = source.snapshot().expect("authored snapshot");
    let representation = expected.representations.last().expect("authored mesh representation");
    assert_eq!(representation.mesh_url.as_deref(), Some(mesh_url.as_str()));
    let representation_id = representation.id.clone();
    let catalog_id = expected.catalog.child_id.clone();
    let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(&expected);
    let expected_kit = semio_s_artifact_block_3d_model::catalog_snapshot_from_vortex_kinds(&kinds);
    let mut archive = PluginApp::document_archive(&*source.0).await.expect("authored archive");
    assert_eq!(archive.members.len(), 1);
    assert_eq!(archive.members[0].owner.slot, "catalog");
    assert_eq!(archive.members[0].reference.artifact_id, catalog_id);
    archive.members.clear();

    let mut reopened = context::new_app().await;
    semio_plugin::artifact_app_laws::admit_document_archive_load(&mut *reopened.0, 93, archive, reopened.1.cx()).expect("pair-only archive admission");
    semio_plugin::artifact_app_laws::settle_document_archive_load(&mut *reopened.0, 93, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.expect("pair-only archive reload");
    let restored = reopened.snapshot().expect("restored snapshot");
    assert_eq!(restored.catalog.child_id, catalog_id);
    let restored_representation = restored.representations.iter().find(|representation| representation.id == representation_id).expect("restored representation");
    assert_eq!(restored_representation.mesh_url.as_deref(), Some(mesh_url.as_str()));
    let child = reopened.child_store("catalog", &catalog_id).await.expect("derived catalog child");
    let child_pack = child.document_pack_bytes().await.expect("derived catalog pack");
    let actual_kit = <semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&child_pack).expect("decoded catalog");
    assert_eq!(actual_kit, expected_kit);
    let completed = PluginApp::document_archive(&*reopened.0).await.expect("completed archive");
    assert_eq!(completed.members.len(), 1);
    assert_eq!(completed.members[0].owner.slot, "catalog");
    assert_eq!(completed.members[0].owner.child_id, catalog_id);
    assert_eq!(completed.members[0].reference.artifact_id, catalog_id);
}

/// 💾️ What a user saves reopens in a fresh app with the same document and the same composed members: every example and every example after an edit.
#[semio_framework_async_macros::async_test]
async fn every_saved_document_reopens_in_a_fresh_app() {
    let mut operation = 0;
    for example in [None, Some(set_active_example::BLOCK3D_EXAMPLE_FOREST_LEFT), Some(set_active_example::BLOCK3D_EXAMPLE_CAPSULE)] {
        for edited in [false, true] {
            operation += 1;
            let mut source = crate::unit_tests::context::new_app().await;
            if let Some(id) = example {
                crate::unit_tests::context::load_example(&mut source, id).await;
            }
            let loaded = source.snapshot().expect("loaded snapshot");
            if edited {
                for command in [Block3dCommand::PatchObjectKind(patch_object_kind::PatchObjectKind { field: "name".into(), value: "Saved".into() }), Block3dCommand::AddVortexKind(add_vortex_kind::AddVortexKind {}), Block3dCommand::AddVortex(add_vortex::AddVortex {})] {
                    crate::unit_tests::context::dispatch(&mut source, command).await;
                }
                assert!(source.snapshot().expect("edited snapshot") != loaded, "the edit must change {example:?}");
            }
            let snapshot = source.snapshot().expect("saved snapshot");
            let archive = PluginApp::document_archive(&*source.0).await.unwrap_or_else(|fault| panic!("{example:?} edited={edited} saves: {fault:?}"));
            let members: Vec<_> = archive.members.iter().map(|member| (member.reference.artifact_id.clone(), member.owner.slot.clone(), member.owner.child_id.clone())).collect();
            let mut reopened = crate::unit_tests::context::new_app().await;
            semio_plugin::artifact_app_laws::admit_document_archive_load(&mut *reopened.0, operation, archive, reopened.1.cx()).unwrap_or_else(|failure| panic!("{example:?} edited={edited} is admitted: {failure:?}"));
            semio_plugin::artifact_app_laws::settle_document_archive_load(&mut *reopened.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.unwrap_or_else(|failure| panic!("{example:?} edited={edited} reopens: {failure:?}"));
            assert!(reopened.snapshot().expect("reopened snapshot") == snapshot, "{example:?} edited={edited} reopens with another document");
            let query: &[u8] = if members.is_empty() { br#"{"part":"archive-byte-references-v1"}"# } else { br#"{"part":"archive-byte-references-v2"}"# };
            PluginApp::read_state(&mut *reopened.0, query).await.unwrap_or_else(|fault| panic!("{example:?} edited={edited} names its byte files: {fault:?}"));
            let again = PluginApp::document_archive(&*reopened.0).await.unwrap_or_else(|fault| panic!("{example:?} edited={edited} saves again: {fault:?}"));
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
    import_by_action(&mut source, &large).await;
    let snapshot = source.snapshot().expect("saved snapshot");
    assert_eq!(snapshot.representations.len(), before + 1, "the inline mesh is one representation");
    assert_eq!(snapshot.representations.last().and_then(|representation| representation.mesh_url.as_deref()), Some(url.as_str()));
    let archive = PluginApp::document_archive(&*source.0).await.unwrap_or_else(|fault| panic!("the large mesh saves: {fault:?}"));
    let mut reopened = crate::unit_tests::context::new_app().await;
    semio_plugin::artifact_app_laws::admit_document_archive_load(&mut *reopened.0, operation, archive, reopened.1.cx()).unwrap_or_else(|failure| panic!("the large mesh is admitted: {failure:?}"));
    semio_plugin::artifact_app_laws::settle_document_archive_load(&mut *reopened.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.unwrap_or_else(|failure| panic!("the large mesh reopens: {failure:?}"));
    assert!(reopened.snapshot().expect("reopened snapshot") == snapshot, "the large mesh reopens with another document");
    crate::unit_tests::context::settle_history_verb(&mut reopened, "undo").await;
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
    crate::unit_tests::context::dispatch(&mut app, Block3dCommand::PatchObjectKind(patch_object_kind::PatchObjectKind { field: "name".into(), value: "My edited block".into() })).await;
    assert_eq!(app.snapshot().expect("snapshot").object_kind.name, "My edited block");
    let switch = Block3dCommand::SetActiveExample(set_active_example::SetActiveExample { id: set_active_example::BLOCK3D_EXAMPLE_CAPSULE.into() });
    let mut effects = dispatch_original_fixture_command(&mut *app.0, &switch, &meta("local"), policy, &mut fixture_identity(), app.1.cx()).await.expect("switch").requested_effects;
    effects.extend(settle_registered_typed_operation(&mut *app.0, meta("local").instance_id, policy, &mut fixture_identity(), app.1.cx()).await.expect("switch publication").effects);
    assert_eq!(load_published_documents(&mut *app.0, &effects, &mut fixture_identity(), app.1.cx()).await.expect("the example loads"), 1);
    assert_ne!(app.snapshot().expect("snapshot").object_kind.name, "My edited block");
    PluginApp::read_state(&mut *app.0, br#"{"part":"archive-byte-references-v2"}"#).await.expect("the byte files of a document that keeps an edited one, members and all, can be listed");
    let admitted = dispatch_fixture_action(&mut *app.0, "undo", None, &meta("local"), &mut fixture_identity(), app.1.cx(), policy.maintenance).await.expect("undo admission");
    let mut undone = settle_framework_reserved_admission(&mut *app.0, admitted, app.1.cx()).await.expect("undo commit").requested_effects;
    undone.extend(settle_registered_typed_operation(&mut *app.0, meta("local").instance_id, policy, &mut fixture_identity(), app.1.cx()).await.expect("undo publication").effects);
    assert_eq!(load_published_documents(&mut *app.0, &undone, &mut fixture_identity(), app.1.cx()).await.expect("the kept document loads"), 1, "undo publishes one whole-document load");
    assert_eq!(app.snapshot().expect("snapshot").object_kind.name, "My edited block");
}
