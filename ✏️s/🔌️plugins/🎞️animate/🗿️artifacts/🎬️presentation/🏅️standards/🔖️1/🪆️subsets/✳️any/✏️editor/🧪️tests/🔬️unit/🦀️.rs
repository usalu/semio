use crate::editor::animate::commands::media::{export_deck, import_deck_file, load_deck_request};
use crate::{editor::animate::commands::add_tile, editor::animate::commands::canvas_pointer_down, editor::animate::commands::clear_tiles, editor::animate::commands::copy_prompt, editor::animate::commands::delete_selection, editor::animate::commands::delete_tile, editor::animate::commands::engagement_input, editor::animate::commands::engagement_submit, editor::animate::commands::export_video_from_deck, editor::animate::commands::no_operation, editor::animate::commands::patch_tile_crops, editor::animate::commands::rename_tiles, editor::animate::commands::reset_grid, editor::animate::commands::seed_grid, editor::animate::commands::set_active_example, editor::animate::commands::set_frame, editor::animate::commands::set_source};
use crate::editor::animate::config::PresentationConfigMutation;
use crate::editor::animate::modes::main;
use crate::editor::animate::modes::main::windows::tile_editor;
use crate::{default_presentation_snapshot, PRESENTATION_DOCUMENT_SCHEMA};
use semio_plugin::ActionKind;
use semio_plugin::EditorApp;
use semio_plugin::Effect;
use semio_plugin::Fault;
use semio_plugin::HierarchyProvider;
use semio_plugin::Media;
use semio_plugin::MediaPayload;
use semio_framework_test_fixtures::fixture_text;
#[allow(unused_imports)]
use semio_framework_job_publication::{RetainedJobPublication, JobPublicationKind};
#[allow(unused_imports)]
use crate::editor::animate::config::PresentationConfig;
#[allow(unused_imports)]
use crate::{editor::animate::panels::artifact, editor::animate::panels::catalogue, editor::animate::panels::inspection};
#[allow(unused_imports)]
use crate::editor::animate::terminology::animate_presentation_labels;
#[allow(unused_imports)]
use crate::editor::animate::support::*;
#[allow(unused_imports)]
use crate::mutations::create_tile::CreateTile;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::PresentationMutation;
#[allow(unused_imports)]
use crate::{FigureTileDraft, PresentationSnapshot};
#[allow(unused_imports)]
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
#[allow(unused_imports)]
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, StepContext};
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_plugin::{app::ArtifactReservedToolInput, app::ArtifactReservedToolJob, app::ArtifactReservedToolJobRequest, app::ArtifactToolCompletion};
#[allow(unused_imports)]
use semio_plugin::ArtifactReservedJob;
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionArgOption;
#[allow(unused_imports)]
use semio_plugin::AppIo;
#[allow(unused_imports)]
use semio_plugin::AppOperationContext;
#[allow(unused_imports)]
use semio_plugin::ArtifactEditor;
#[allow(unused_imports)]
use semio_plugin::ArtifactOwnedToolJobFactory;
#[allow(unused_imports)]
use semio_plugin::ArtifactOwnedToolJobRequest;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolFactoryRegistry;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationContract;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationLane;
#[allow(unused_imports)]
use semio_plugin::ArtifactView;
#[allow(unused_imports)]
use semio_plugin::ComponentTree;
#[allow(unused_imports)]
use semio_plugin::ConfigView;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::DraftView;
#[allow(unused_imports)]
use semio_plugin::Editor;
#[allow(unused_imports)]
use semio_plugin::Emit;
#[allow(unused_imports)]
use semio_plugin::GranularityDefinition;
#[allow(unused_imports)]
use semio_plugin::HoverSpec;
#[allow(unused_imports)]
use semio_plugin::InteractionDefinition;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::MediaError;
#[allow(unused_imports)]
use semio_plugin::MergeMode;
#[allow(unused_imports)]
use semio_plugin::NoDraft;
#[allow(unused_imports)]
use semio_plugin::NoDraftMutation;
#[allow(unused_imports)]
use semio_plugin::SelectionMethod;
#[allow(unused_imports)]
use semio_plugin::SelectionMode;
#[allow(unused_imports)]
use semio_plugin::SelectionSpec;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::editor::animate::{ANIMATE_PRESENTATION_RETAINED_TOOL_IDS, ANIMATE_PRESENTATION_CONFIG_VALUE_BYTES, ANIMATE_PRESENTATION_CONFIG_STEP_BYTES, ANIMATE_PRESENTATION_RETAINED_PUBLICATION_CONTRACTS, AnimatePresentationConfigPreparationFactory, AnimatePresentationConfigPreparation, AnimatePresentationConfigByteCounter};
pub(crate) mod context {
    use crate::editor::animate::*;
use crate::{editor::animate::commands::add_tile, editor::animate::commands::canvas_pointer_down, editor::animate::commands::clear_tiles, editor::animate::commands::copy_prompt, editor::animate::commands::delete_selection, editor::animate::commands::delete_tile, editor::animate::commands::engagement_input, editor::animate::commands::engagement_submit, editor::animate::commands::export_video_from_deck, editor::animate::commands::no_operation, editor::animate::commands::patch_tile_crops, editor::animate::commands::rename_tiles, editor::animate::commands::reset_grid, editor::animate::commands::seed_grid, editor::animate::commands::set_active_example, editor::animate::commands::set_frame, editor::animate::commands::set_source};
use crate::editor::animate::config::PresentationConfigMutation;
use crate::editor::animate::modes::main;
use crate::editor::animate::modes::main::windows::tile_editor;
use crate::{default_presentation_snapshot, PRESENTATION_DOCUMENT_SCHEMA};
use semio_plugin::ActionKind;
use semio_plugin::EditorApp;
use semio_plugin::Effect;
use semio_plugin::Fault;
use semio_plugin::HierarchyProvider;
use semio_plugin::Media;
use semio_plugin::MediaPayload;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, new_app_with_registry_and_members, settle_registered_typed_operation};
    use semio_plugin::{InvocationResult, PluginApp, VcsArtifactApp, ViewModel};

    type MountedPresentationApp = VcsArtifactApp<EditorApp<AnimatePresentationPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>;

    /// 🔒️ Self-closing app handle: every registry-backed app owns Stores that must retire through the
    /// bounded close protocol before drop (`artifact store reached Drop without its exact terminal-empty
    /// shallow-shell witness`), so `Drop` runs `close_registered_fixture_app` for every test that returns
    /// early — a panicking test leaves the witness alone so the FIRST failure stays the reported one.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct PresentationApp(pub MountedPresentationApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

    impl std::ops::Deref for PresentationApp {
        type Target = MountedPresentationApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for PresentationApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for PresentationApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    /// ✏️ `AnimatePresentationPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
    /// `ArtifactApp` — `EditorApp<AnimatePresentationPlayApp>` (SDK adapter, contract §2.1) is the real
    /// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way `PluginBuilder::editor::<E>`
    /// builds it.
    /// 🧪️ The app instance every test builds — registry-backed, because there is no other kind.
    /// `EditorApp<AnimatePresentationPlayApp>` publishes a `bounded_first_step_tool_proofs!` roster, and
    /// `with_registry_on_bus` joins that roster against the registry's `Migrated` tool ids
    /// (`AppActionRegistry::validate_tool_job_rows`): an empty registry declares none of them, so the
    /// registry-LESS `VcsArtifactApp::new` fails construction outright with
    /// `interactive-job.catalog-authority … generated_migrated=false, migrated={}`.
    pub async fn presentation_app() -> PresentationApp {
        presentation_app_with_registry().await
    }
    
    /// 🧪️ Adapts `create_animate_presentation_app`'s `AppDefinition` (contract §2.4) into the
    /// `App { definition, examples }` shape `new_app_with_registry`/
    /// `context::assert_declared_actions_bridge_to_commands` still expect — framework test context gap, not
    /// modifiable here (`🧰️framework/**` is outside this packet's lease).
    fn animate_presentation_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_animate_presentation_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("animate", AnimatePresentationPlayApp, animate_presentation_app_manifest_for_tests, "../..");
    
    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
    pub async fn presentation_app_with_registry() -> PresentationApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry_and_members::<EditorApp<AnimatePresentationPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(animate_presentation_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        PresentationApp(app, scope)
    }
    
    /// 🧾️ A SETTLED dispatch: a mounted app answers first and publishes afterwards, so every caller
    /// must drive the same bounded continuation and ACK protocol the plugin host drives
    /// (`settle_registered_typed_operation`) before reading the snapshot back — and must apply the
    /// `LoadDocument` effects the host would apply. Without the `bind_instance_id`/settle pair every
    /// typed command is refused with `interactive-job.live-instance`.
    pub async fn dispatch(app: &mut PresentationApp, command: PresentationCommand) -> InvocationResult {
        let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let settled = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle");
        result.requested_effects.extend(settled.effects);
        for effect in &result.requested_effects {
            if let Effect::LoadDocument { pack, spr } = effect {
                let files = store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() };
                semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("test host applies load-document effect");
            }
        }
        result
    }

    /// 🚦️ The fault a refused command answers, whichever door raises it: admission (`dispatch_typed`) or the retained
    /// job's own step (surfaced by the settle the host drives).
    pub async fn dispatch_refusal(app: &mut PresentationApp, command: PresentationCommand) -> semio_framework_job::OriginalTurnFailure {
        match semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await {
            Err(fault) => fault,
            Ok(_) => match settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await {
                Err(failure) => failure.into(),
                Ok(_) => panic!("the command is refused while it runs"),
            },
        }
    }

    /// ↩️ An `undo`/`redo` verb is a FRAMEWORK-RESERVED job, not a typed command: admitted, then
    /// committed through its reserved job, then published — all three steps or the projection never moves.
    pub async fn history_verb(app: &mut PresentationApp, action: &str) {
        semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, action, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }
    
    /// 🖼️ Renders one body and PROJECTS it, the way `🏛️architect`, `✒️writer` and `🖨️raster` all do.
    ///
    /// 🔑️ It used to read the tree back off `format!("{:?}", ..)`. Every node KEY and every LABEL is a
    /// `UiText` — a fixed-capacity buffer whose `Debug` is not its string — so a substring search for
    /// `"animate.presentation.play.catalogue.templates"`, `"tile-r0-c0"`, `"Tile templates"` or the
    /// document schema could never match, while a search for an enum variant name like `Canvas2d`
    /// still did. `project_and_retire_fixture_tree` is the framework's own projection (and it RETIRES
    /// the rendered tree, which the `Debug` route leaked).
    pub async fn render(app: &mut PresentationApp, body_key: &str) -> String {
        render_with_view(app, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await
    }

    /// 🌍️ [`render`] under an explicit `ViewModel` — the locale lives there, so a label law that wants
    /// German has to pass one (the default view model resolves NATIVE English).
    pub async fn render_with_view(app: &mut PresentationApp, body_key: &str, view_state: &ViewModel) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, view_state, app.1.cx()).await.expect("render JSON")
    }
}

use crate::editor::animate::*;
use crate::editor::animate::support::*;

//#region 🧪️RetainedCommandEnvelope
#[test]
fn retained_command_fixture_matches_exact_routes_and_serde_json_boundaries() {
    use semio_framework_value::{FromValue, ToValue};
    use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory as _;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json")).expect("language-neutral retained fixture");
    let migrated: Vec<&str> = fixture["routes"].as_array().expect("routes").iter().filter(|row| row["disposition"] == "Migrated").map(|row| row["id"].as_str().expect("route id")).collect();
    assert_eq!(migrated, ANIMATE_PRESENTATION_RETAINED_TOOL_IDS);
    assert_eq!(ANIMATE_PRESENTATION_RETAINED_PUBLICATION_CONTRACTS.len(), migrated.len());
    assert_eq!(fixture["limits"]["configValueBytes"].as_u64(), Some(ANIMATE_PRESENTATION_CONFIG_VALUE_BYTES as u64));
    assert_eq!(fixture["limits"]["storeStepBytes"].as_u64(), Some(ANIMATE_PRESENTATION_CONFIG_STEP_BYTES as u64));
    let factory = AnimatePresentationConfigPreparationFactory;
    for case in fixture["boundaryCases"].as_array().expect("boundary cases") {
        let value = "x".repeat(case["bytes"].as_u64().expect("byte count") as usize);
        let mutation = PresentationConfigMutation::SetEngagementInput(crate::editor::animate::config::SetEngagementInput { value });
        let value = serde_json::Value::from(mutation.to_value());
        let encoded = serde_json::to_vec(&value).expect("third-party JSON encode");
        let decoded: serde_json::Value = serde_json::from_slice(&encoded).expect("third-party JSON decode");
        let decoded = PresentationConfigMutation::from_value(decoded.into()).expect("typed mutation decode");
        assert_eq!(decoded, mutation);
        assert_eq!(factory.preflight(&decoded, store::os_store::store_schema::HistoryLane::Document).is_ok(), case["accepted"].as_bool().expect("admission oracle"));
    }
}

#[test]
fn retained_config_cancel_and_cleanup_respect_the_production_grant() {
    use std::io::Write as _;
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    use store::os_store::one_item::{ArtifactStoreOneItemGrant, ArtifactStoreOneItemPreparationStep};
    use store::os_store::one_item_publication::ArtifactStoreOneItemPreparation as _;
    let value = "x".repeat(ANIMATE_PRESENTATION_CONFIG_VALUE_BYTES);
    let mut preparation = AnimatePresentationConfigPreparation::detached(PresentationConfigMutation::SetEngagementInput(crate::editor::animate::config::SetEngagementInput { value }));
    let mut allow = |_| true;
    let mut receiving = semio_framework_value::NativeDecodeControl::new(65_536, &mut allow);
    let page = ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4_096, maximum_capacity_bytes: 4_096, maximum_release_bytes: 4_096, maximum_depth: 8 };
    assert!(matches!(preparation.advance(0, ArtifactStoreOneItemGrant { maximum_items: 0, ..page }, &mut receiving), Ok(ArtifactStoreOneItemPreparationStep::Blocked)));
    assert!(matches!(preparation.advance(0, ArtifactStoreOneItemGrant { maximum_copy_bytes: ANIMATE_PRESENTATION_CONFIG_STEP_BYTES - 1, ..page }, &mut receiving), Ok(ArtifactStoreOneItemPreparationStep::Blocked)));
    preparation.cancel();
    assert!(matches!(preparation.advance(0, page, &mut receiving), Ok(ArtifactStoreOneItemPreparationStep::Blocked)));
    assert!(!preparation.has_pending_receiving_recovery());
    preparation.begin_close();
    assert!(matches!(preparation.advance(0, page, &mut receiving), Ok(ArtifactStoreOneItemPreparationStep::Blocked)));
    assert!(!preparation.terminal_is_empty());
    let mut bank = semio_framework_test_original_snapshot_owners::original_bank();
    let mut turns = 0;
    while !preparation.terminal_is_empty() {
        let copy = preparation.next_close_copy_byte_demand().expect("copy demand").max(4_096);
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: preparation.next_close_capacity_byte_demand(copy).expect("capacity demand"),
            maximum_release_bytes: preparation.next_close_release_byte_demand().expect("release demand"),
            maximum_depth: preparation.next_close_depth_demand().expect("depth demand").max(1),
        };
        let (poll, _) = semio_framework_value_testing_admission::bank_run(&mut bank, grant, 1 << 20, |effect| preparation.close_step(effect));
        if let RetainedWorkPoll::Complete(turn) = poll {
            assert!(turn.result.expect("one owner per fully granted turn").progress().fits(grant));
        }
        turns += 1;
        assert!(turns < 64, "the close ladder terminates");
    }
    let (poll, _) = semio_framework_value_testing_admission::bank_run(&mut bank, semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4_096, maximum_capacity_bytes: 4_096, maximum_release_bytes: 4_096, maximum_depth: 8 }, 1 << 20, |effect| preparation.close_step(effect));
    assert!(matches!(poll, RetainedWorkPoll::Complete(turn) if matches!(turn.result, Ok(semio_framework_value::RetainedCloneStep::Complete(_)))));
    let mut counter = AnimatePresentationConfigByteCounter { bytes: 0 };
    assert_eq!(counter.write(&[0; 4_096]).expect("maximum serialized envelope"), 4_096);
    assert!(counter.write(&[0]).is_err());
}
//#endregion 🧪️RetainedCommandEnvelope

use crate::editor::animate::unit_tests::context::presentation_app;
use protocol::OpText;
use semio_plugin::artifact_app_laws::meta;
use semio_plugin::PluginApp;

#[semio_framework_async_macros::async_test]
async fn deck_schema_is_animate_presentation() {
    assert_eq!(default_presentation_snapshot().schema, PRESENTATION_DOCUMENT_SCHEMA);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trip_through_the_wrapper() {
    let mut app = presentation_app().await;
    context::dispatch(&mut app, PresentationCommand::SeedGrid(seed_grid::SeedGrid { rows: 2, columns: 2 })).await;
    assert_eq!(crate::presentation_working_scene(&app.snapshot().expect("projection")).1.len(), 4);
    context::history_verb(&mut app, "undo").await;
    assert!(crate::presentation_working_scene(&app.snapshot().expect("projection")).1.is_empty());
    context::history_verb(&mut app, "redo").await;
    assert_eq!(crate::presentation_working_scene(&app.snapshot().expect("projection")).1.len(), 4);
}

#[semio_framework_async_macros::async_test]
async fn render_unknown_body_key_reports_it_by_name() {
    use semio_plugin::ViewModel;
    let mut app = presentation_app().await;
    let debug_str = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, "some.unknown.body", &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render unknown");
    assert!(debug_str.contains("Unknown body: some.unknown.body"));
}

/// 🪪️ App-level actions are resolved into each window at read time (`semio_framework::window_kind_actions`),
/// not cloned into `WindowKindDefinition::actions`, which holds only a window's OWN declarations.
#[semio_framework_async_macros::async_test]
async fn app_manifest_declares_expected_operations_and_shell_actions() {
    use semio_plugin::ActionKind;
    let definition = create_animate_presentation_app();
    let actions: Vec<&semio_plugin::ActionDefinition> = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).collect();
    let operation_ids: Vec<&str> = actions.iter().filter(|action| matches!(action.kind, ActionKind::Mutation)).map(|action| action.id.as_str()).chain(definition.commands.iter().filter(|command| matches!(command.kind, ActionKind::Mutation)).map(|command| command.id.as_str())).collect();
    for expected in ["seedGrid", "addTile", "deleteTile", "deleteSelection", "renameTiles", "patchTileCrops", "setSource", "setFrame", "setActiveExample", "clearTiles", "engagementSubmit"] {
        assert!(operation_ids.contains(&expected), "missing declared operation {expected}");
    }
    assert!(definition.commands.iter().any(|command| command.id == "exportVideoFromDeck" && matches!(command.kind, ActionKind::Shell)));
    assert!(actions.iter().any(|action| action.id == "engagementInput" && matches!(action.kind, ActionKind::View)));
}

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = format!("{:?}", create_animate_presentation_app());
    assert!(json.contains(tile_editor::PRESENTATION_PLAY_WINDOW_MAIN), "window kind missing from the manifest: {json}");
    assert!(json.contains(main::PRESENTATION_PLAY_MODE_MAIN), "mode missing from the manifest");
    for body in [PRESENTATION_PLAY_BODY_ARTIFACT, PRESENTATION_PLAY_BODY_CATALOGUE, PRESENTATION_PLAY_BODY_DETAILS] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains(PRESENTATION_DOCUMENT_SCHEMA), "artifact kind missing from the manifest");
}

/// 🕹️ The `tiles` domain is declared `HierarchyProvider::Flat`, non-transitive, broadcast, and
/// bound to the tile-editor window (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
#[semio_framework_async_macros::async_test]
async fn the_manifest_declares_the_tiles_interaction_domain() {
    let definition = create_animate_presentation_app();
    let domain = definition.interactions.iter().find(|interaction| interaction.id == PRESENTATION_INTERACTION_DOMAIN).expect("tiles interaction domain declared");
    assert!(matches!(domain.hierarchy, HierarchyProvider::Flat));
    assert!(domain.selection.broadcast);
    assert!(!domain.selection.transitive);
    let canvas_window = definition.window_kinds.iter().find(|window| window.id == tile_editor::PRESENTATION_PLAY_WINDOW_MAIN).expect("tile-editor window declared");
    assert!(canvas_window.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == PRESENTATION_INTERACTION_DOMAIN));
}
//#endregion 🔖️ManifestSanity

/// 🧬️ Two independent instances start empty, apply DISJOINT edits (A adds a tile, B sets the
/// source), and exchanging operations over a `MemoryBackbone` converges both sides to contain BOTH
/// edits — impossible with whole-document snapshots, which would clobber one another.
/// `artifact_app_laws::assert_two_registered_instances_converge` replayed over this crate's
/// `SemioMembers` harness: the law's registered twin builds member-less apps, whose genesis refuses the
/// derived `s.stdio.semio@v1/presentation`/`animation` children (the dag precedent).
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_edits_via_backbone() {
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, settle_registered_typed_operation};
    fn probe(app: &context::PresentationApp) -> (String, usize) {
        let (source, tiles) = crate::presentation_working_scene(&app.snapshot().expect("projection"));
        (source.kind, tiles.len())
    }
    let mut source = crate::default_figure_tile_source();
    source.kind = "video".into();
    let mut instance_a = context::presentation_app_with_registry().await;
    let mut instance_b = context::presentation_app_with_registry().await;
    let receiver = meta("actor-a").instance_id;
    instance_a.bind_instance_id(receiver).await;
    instance_b.bind_instance_id(receiver).await;
    let (backbone_a, backbone_b) = store::os_store::backbone::MemoryBackbone::pair("mem://animate-presentation-convergence", "mem://animate-presentation-convergence").await;
    instance_a.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_a)).await.expect("attach a");
    instance_b.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_b)).await.expect("attach b");
    let genesis = probe(&instance_a);
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut instance_a.0, &PresentationCommand::AddTile(add_tile::AddTile { crop: Some(crate::FigureTileFrame { x: 0.0, y: 0.0, width: 0.3, height: 0.3 }) }), &meta("actor-a"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a applies its edit");
    settle_registered_typed_operation(&mut instance_a.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a's edit publishes");
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut instance_b.0, &PresentationCommand::SetSource(set_source::SetSource { source }), &meta("actor-b"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b applies its edit");
    settle_registered_typed_operation(&mut instance_b.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b's edit publishes");
    instance_a.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a folds b's events");
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's events");
    assert_eq!(probe(&instance_a), probe(&instance_b), "both instances must converge on the same snapshot");
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance_a.0, "commitCheckpoint", None, &meta("actor-a"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("a commits a checkpoint");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance_a.0, admitted, instance_a.1.cx()).await.expect("a's checkpoint commit settles");
    settle_registered_typed_operation(&mut instance_a.0, receiver, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a's checkpoint publication settles");
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's checkpoint");
    assert_eq!(probe(&instance_a), probe(&instance_b), "a replicated checkpoint keeps both instances converged");
    assert_ne!(probe(&instance_a), genesis, "the replicated edits must actually land, not converge on the untouched genesis");
    instance_a.detach_backbone().await.expect("a releases its backbone");
    instance_b.detach_backbone().await.expect("b releases its backbone");
    close_registered_fixture_app(&mut instance_a.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, instance_a.1.cx()).expect("original caller paid app close");
    close_registered_fixture_app(&mut instance_b.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, instance_b.1.cx()).expect("original caller paid app close");
}

//#region 🔖️PortTests
#[semio_framework_async_macros::async_test]
async fn presentation_io_declares_frames_in_and_document_ports() {
    let ports = AnimatePresentationPlayApp::io().expect("io").all_ports().await;
    assert!(ports.iter().any(|port| port.id == "artifact:in"));
    assert!(ports.iter().any(|port| port.id == "artifact:out"));
    assert!(ports.iter().any(|port| port.id == "frames:in"));
}

#[semio_framework_async_macros::async_test]
async fn import_media_frames_in_inserts_a_new_tile() {
    use semio_plugin::{Media, MediaClass, MediaForm, MediaPayload, MediaType};
    let mut app = context::presentation_app_with_registry().await;
    let before = crate::presentation_working_scene(&app.snapshot().expect("projection")).1.len();
    let frame_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("name".to_string(), semio_framework_pack_json::Value::from("hero-frame")), ("src".to_string(), semio_framework_pack_json::Value::from("/frames/hero.png"))]));
    let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: frame_json } };
    semio_plugin::artifact_app_laws::import_media(&mut app.0, "frames:in", media, &meta("local"), app.1.cx()).await.expect("import frames:in");
    let (_, after_tiles) = crate::presentation_working_scene(&app.snapshot().expect("projection"));
    assert_eq!(after_tiles.len(), before + 1);
    assert_eq!(after_tiles.last().expect("imported tile").name, "hero-frame");
}

#[semio_framework_async_macros::async_test]
async fn import_media_frames_in_places_repeated_imports_in_distinct_cells() {
    use semio_plugin::{Media, MediaClass, MediaForm, MediaPayload, MediaType};
    let mut app = context::presentation_app_with_registry().await;
    for _ in 0..2 {
        let frame_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("name".to_string(), semio_framework_pack_json::Value::from("frame"))]));
        let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: frame_json } };
        semio_plugin::artifact_app_laws::import_media(&mut app.0, "frames:in", media, &meta("local"), app.1.cx()).await.expect("import frames:in");
    }
    let (_, tiles) = crate::presentation_working_scene(&app.snapshot().expect("projection"));
    assert_eq!(tiles.len(), 2);
    assert_ne!(tiles[0].crop, tiles[1].crop, "repeated imports land in distinct cells");
}

#[semio_framework_async_macros::async_test]
async fn import_media_rejects_unknown_port() {
    use semio_plugin::{Media, MediaClass, MediaForm, MediaPayload, MediaType};
    let mut app = context::presentation_app_with_registry().await;
    let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster }, payload: MediaPayload::Structured { schema: "2d.image".into(), json: "{}".into() } };
    assert!(semio_plugin::artifact_app_laws::import_media(&mut app.0, "not-a-port", media, &meta("local"), app.1.cx()).await.is_err());
}

#[semio_framework_async_macros::async_test]
async fn empty_presentation_snapshot_has_no_tiles() {
    let snapshot = crate::standards::v1::subsets::any::schema::empty_presentation_snapshot();
    assert!(crate::presentation_working_scene(&snapshot).1.is_empty());
}

/// 🌱️ Relocated from the former artifact-tree `⚙️engine`'s own tests (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) alongside `presentation_io`'s relocation to
/// this file's `🔖️Io` region.
#[semio_framework_async_macros::async_test]
async fn presentation_io_declares_the_frames_in_port() {
    let io = presentation_io();
    assert_eq!(io.artifact_schema, PRESENTATION_DOCUMENT_SCHEMA);
    assert_eq!(io.ports.len(), 1);
    let port = &io.ports[0];
    assert_eq!(port.id, "frames:in");
    assert_eq!(port.kind_id.as_deref(), Some("2d.image"));
    assert_eq!(port.direction, semio_plugin::MediaPortDirection::In);
    assert_eq!(port.multiplicity, semio_plugin::PortMultiplicity::Many);
    assert!(!port.required);
}

#[semio_framework_async_macros::async_test]
async fn frame_import_placement_is_deterministic_and_non_overlapping() {
    let first = next_frame_tile_crop(0);
    let second = next_frame_tile_crop(1);
    assert_ne!(first, second);
    assert_eq!(next_frame_tile_id(0), "frame-1");
    assert_eq!(next_frame_tile_id(1), "frame-2");
    assert_eq!(next_frame_tile_crop(0), first);
}
//#endregion 🔖️PortTests

//#region 🔖️CommandSurfaceTests
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every
/// row's wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to
/// hold.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), PRESENTATION_COMMAND_ROW_COUNT, "every PresentationCommand row must be covered by every_command()");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword. This is what
/// a missing `#[dsl(keyword = ..)]` on a payload struct silently breaks (the record prints with no
/// keyword at all and no longer parses).
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_wire_keyword() {
    let expected_keywords: [(&str, &str); PRESENTATION_COMMAND_ROW_COUNT] = [
        ("seedGrid", "seed-grid"),
        ("addTile", "add-tile"),
        ("deleteTile", "delete-tile"),
        ("deleteSelection", "delete-selection"),
        ("renameTiles", "rename-tiles"),
        ("patchTileCrops", "patch-tile-crops"),
        ("setSource", "set-source"),
        ("setFrame", "set-frame"),
        ("setActiveExample", "set-active-example"),
        ("clearTiles", "clear-tiles"),
        ("engagementSubmit", "engagement-submit"),
        ("resetGrid", "reset-grid"),
        ("engagementInput", "engagement-input"),
        ("canvasPointerDown", "canvas-pointer-down"),
        ("noMutation", "no-op"),
        ("copyPrompt", "copy-prompt"),
        ("exportVideoFromDeck", "export-video-from-deck"),
        ("exportDeck", "export-deck"),
        ("loadDeckRequest", "load-deck-request"),
        ("importDeckFile", "import-deck-file"),
    ];
    for (command, (id, keyword)) in every_command().into_iter().zip(expected_keywords) {
        assert_eq!(command.command_id(), id);
        let printed = OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), keyword, "wire keyword drifted for command {id}: {printed:?}");
    }
}

/// ⚖️ The rows whose `Option` fields make `None`/`Some` distinct wire cases, pinned to the exact
/// bytes captured from the pre-merge `presentation_protocol` crate. A regression here is a real format
/// break, not a test-fixture mismatch.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let with_crop = PresentationCommand::AddTile(add_tile::AddTile { crop: Some(crate::FigureTileFrame { x: 0.1, y: 0.1, width: 0.2, height: 0.2 }) });
    let without_crop = PresentationCommand::AddTile(add_tile::AddTile { crop: None });
    assert!(OpText::print_op(&with_crop).starts_with("add-tile"));
    assert!(OpText::print_op(&without_crop).starts_with("add-tile"));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&with_crop);
    semio_os_store_test_support::assert_op_text_binary_equivalence(&without_crop);

    let with_layer = PresentationCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { layer_id: Some("t1".into()) });
    let without_layer = PresentationCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { layer_id: None });
    semio_os_store_test_support::assert_op_text_binary_equivalence(&with_layer);
    semio_os_store_test_support::assert_op_text_binary_equivalence(&without_layer);
}

/// 🔢️ The declared `PresentationCommand` row count. It was 18 while a `setLocale` row existed; the
/// locale moved to the window config and the row was dropped, so the count belongs in ONE place that
/// both the uniqueness law and the wire-keyword table read.
pub(crate) const PRESENTATION_COMMAND_ROW_COUNT: usize = 20;

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(crate) fn every_command() -> Vec<PresentationCommand> {
    vec![
        PresentationCommand::SeedGrid(seed_grid::SeedGrid { rows: 2, columns: 3 }),
        PresentationCommand::AddTile(add_tile::AddTile { crop: Some(crate::FigureTileFrame { x: 0.1, y: 0.1, width: 0.2, height: 0.2 }) }),
        PresentationCommand::DeleteTile(delete_tile::DeleteTile { id: "t1".into() }),
        PresentationCommand::DeleteSelection(delete_selection::DeleteSelection {}),
        PresentationCommand::RenameTiles(rename_tiles::RenameTiles { ids: vec!["t1".into(), "t2".into()], value: "Hero".into() }),
        PresentationCommand::PatchTileCrops(patch_tile_crops::PatchTileCrops { ids: vec!["t1".into()], field: "width".into(), value: 0.4 }),
        PresentationCommand::SetSource(set_source::SetSource { source: crate::default_figure_tile_source() }),
        PresentationCommand::SetFrame(set_frame::SetFrame { frame: crate::FigureTileFrame { x: 0.0, y: 0.0, width: 1.0, height: 1.0 } }),
        PresentationCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }),
        PresentationCommand::ClearTiles(clear_tiles::ClearTiles {}),
        PresentationCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: "2x2".into() }),
        PresentationCommand::ResetGrid(reset_grid::ResetGrid {}),
        PresentationCommand::EngagementInput(engagement_input::EngagementInput { value: "add".into() }),
        PresentationCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { layer_id: Some("t1".into()) }),
        PresentationCommand::NoOperation(no_operation::NoOperation {}),
        PresentationCommand::CopyPrompt(copy_prompt::CopyPrompt {}),
        PresentationCommand::ExportVideoFromDeck(export_video_from_deck::ExportVideoFromDeck { scene_json: "{}".into() }),
        PresentationCommand::ExportDeck(export_deck::ExportDeck { format: "pptx".into(), payload: String::new() }),
        PresentationCommand::LoadDeckRequest(load_deck_request::LoadDeckRequest {}),
        PresentationCommand::ImportDeckFile(import_deck_file::ImportDeckFile { name: "deck.md".into(), payload: "# One".into() }),
    ]
}
//#endregion 🔖️CommandSurfaceTests

//#region 🔖️ExampleArchiveLoad
/// 🚪️ The browser host answers the boot `setActiveExample`'s `Effect::LoadDocument` by handing the
/// pack/spr pair back through the document archive door with an empty member roster (`ShellHost`
/// `loadDocumentPair`); every composed `#[child]` slot must then be derived through
/// `genesis_child_pack`, or the closure completes `Incomplete` and the load is refused
/// (`document-archive-replacement.closure-rejected`).
#[semio_framework_async_macros::async_test]
async fn demo_example_load_settles_through_the_host_document_archive_door() {
    use semio_plugin::artifact_app_laws;
    let mut app = context::presentation_app_with_registry().await;
    let instance = 7;
    app.bind_instance_id(instance).await;
    let meta = semio_plugin::ActionMeta { instance_id: instance, ..artifact_app_laws::meta("fixture") };
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &PresentationCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("example dispatch");
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut identity = artifact_app_laws::fixture_identity();
    let output = artifact_app_laws::settle_registered_typed_operation(&mut app.0, instance, policy, &mut identity, app.1.cx())
        .await.expect("the demo example publishes");
    let (parent_pack, parent_spr) = output.effects.into_iter().find_map(|effect| match effect {
        semio_plugin::kernel::Effect::LoadDocument { pack, spr } => Some((pack, spr)),
        _ => None,
    }).expect("the demo example publishes a document load");
    let archive = protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() };
    artifact_app_laws::admit_document_archive_load(&mut app.0, 91, archive, app.1.cx()).expect("archive admission");
    artifact_app_laws::settle_document_archive_load(&mut app.0, 91, &mut identity, app.1.cx())
        .await.expect("archive reaches Ready and its acknowledgement settles");
    let snapshot = app.snapshot().expect("loaded snapshot");
    for (slot, child_id) in [("presentation", snapshot.presentation.child_id.clone()), ("animation", snapshot.animation.child_id.clone())] {
        assert!(app.child_store(slot, &child_id).await.is_some(), "the genesis-derived {slot} member is live after the load");
    }
    let (source, tiles) = crate::presentation_working_scene(&snapshot);
    assert!(!tiles.is_empty(), "the demo example must survive the archive door with its tile crops, not an empty deck");
    assert!(!source.src.is_empty(), "the demo example must survive the archive door with its source figure");
    let derived = crate::genesis_presentation_child_pack(&snapshot, "presentation", &snapshot.presentation.child_id).expect("the loaded snapshot still derives its own presentation member");
    let deck = <semio_s_artifact_stdio_semio_presentation::schema::snapshot::SemioPresentationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&derived).expect("the derived presentation member decodes");
    assert_eq!(deck.slides.len(), tiles.len(), "the genesis-derived deck must carry one slide per loaded tile");
    assert!(!deck.masters.is_empty(), "the genesis-derived deck must carry the loaded source figure as its master");
    artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}
//#endregion 🔖️ExampleArchiveLoad
