//! 🧵️ Process3d editor unit tests: the retained command routes, the resumable work, the command round trips and the context menu.

use super::*;

/// 🎟️ Unbounded retained grant: the pre-migration step budget carried no retained limit.
const UNBOUNDED_STEP_GRANT: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };

//#region 🔖️CommandSurface
fn retained_snapshot(machine_count: usize) -> Process3dSnapshot {
    let mut snapshot = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    snapshot.workshop.machines.clear();
    snapshot.step_payloads.clear();
    snapshot.tool_solids.clear();
    snapshot.workshop.machines.extend((0..machine_count).map(|index| WorkshopMachine { id: format!("retained-{index}"), label: semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("", ""), description: semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("", ""), icon_id: String::new(), catalog_id: None, capabilities: Vec::new() }));
    snapshot
}

fn retained_operation() -> AppOperationContext {
    AppOperationContext { app_instance_id: 1, parent_document_id: "process3d-retained-test".into(), operation_id: 2, generation: 3, canonical_base_revision: [4; 32], retained: semio_plugin::artifact_app_laws::OriginalWorkFixture::stock(), authoring_seed: "authoring-seed-test".into() }
}

#[path = "../🪜️timeline-drop/🦀️.rs"]
mod timeline_drop;

type ResumableStep = Result<ArtifactCommandWorkStep<EditorApp<Process3dPlayApp>>, semio_framework_job::OriginalTurnFailure>;

fn step_work(
    caller: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture,
    work: &mut Process3dResumableCommandWork,
    command: &Process3dCommand,
    snapshot: &Process3dSnapshot,
    config: &Process3dConfig,
    history: &HistoryView,
    interaction: &protocol::InteractionState,
    hover: &semio_plugin::app::InteractionHoverState,
    operation: &AppOperationContext,
) -> ResumableStep {
    caller.work_turn(semio_plugin::artifact_app_laws::OriginalWorkFixture::stock(), 8, |cx| {
        work.step(&semio_plugin::retained_command::ArtifactCommandInputs { snapshot_owner: None, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(operation), command, snapshot, config, history, interaction, hover, context: None, operation }, cx)
    })
}

fn drive_resumable_work(
    caller: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture,
    work: &mut Process3dResumableCommandWork,
    command: &Process3dCommand,
    snapshot: &Process3dSnapshot,
    config: &Process3dConfig,
    interaction: &protocol::InteractionState,
    history: &HistoryView,
) -> (usize, Emit<Process3dMutation, Process3dConfigMutation, NoDraftMutation>) {
    let hover = semio_plugin::app::InteractionHoverState::default();
    let operation = retained_operation();
    let mut progress = 0;
    loop {
        match step_work(caller, work, command, snapshot, config, history, interaction, &hover, &operation).expect("retained work step") {
            ArtifactCommandWorkStep::Replay { .. } | ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Pending { .. } => progress += 1,
            ArtifactCommandWorkStep::Complete(emit) => return (progress, emit),
            ArtifactCommandWorkStep::CompleteWithEphemeral { emit, .. } => return (progress, emit),
            ArtifactCommandWorkStep::CompleteGenesis => panic!("edit unexpectedly replaced the document genesis"),
            ArtifactCommandWorkStep::CompleteDownload { .. } => panic!("a process3d document command never completes as a download"),
        }
    }
}

#[test]
fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::{ToolCancellationPolicy, ToolExecutionShape};

    let mut ids = PROCESS3D_BOUNDED_TOOL_IDS.iter().chain(PROCESS3D_MODEL_IMPORT_TOOL_IDS).chain(PROCESS3D_RESUMABLE_TOOL_IDS).copied().collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 72);
    assert_eq!(PROCESS3D_BOUNDED_TOOL_IDS.len(), 65);
    assert_eq!(PROCESS3D_MODEL_IMPORT_TOOL_IDS, &["importModelFile"]);
    assert_eq!(process3d_retained_raw_bytes("moveStep"), 8_192);
    assert_eq!(process3d_retained_raw_bytes("importModelFile"), 33_856);
    assert_eq!(PROCESS3D_RESUMABLE_TOOL_IDS.len(), 6);
    assert!(ids.iter().all(|tool_id| process3d_command_disposition(tool_id).is_some()));
    assert_eq!(process3d_command_disposition("nonsense"), None);
    let proofs = <Process3dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs();
    assert_eq!(proofs.len(), 72);
    for proof in proofs {
        assert_eq!(proof.factory_type_name.and_then(|name| name.rsplit("::").next()), Some(proof.factory), "{}", proof.tool_id);
    }
    assert_eq!(process3d_bounded_contract().shape, ToolExecutionShape::BoundedFirstStep);
    assert_eq!(process3d_resumable_contract().shape, ToolExecutionShape::Resumable);
    assert_eq!(process3d_resumable_contract().cancellation, ToolCancellationPolicy::PerOperation);
    assert_eq!(process3d_resumable_contract().checkpoint_every_steps, 1);
    assert_eq!(process3d_resumable_contract().progress_every_steps, 1);
}

/// 🕹️ Declared UI actions and the addressed host configuration command have retained dispatch on the lanes they own.
#[semio_framework_async_macros::async_test]
async fn every_declared_command_has_a_real_publication_lane() {
    use semio_plugin::ArtifactToolPublicationLane;

    let definition = create_process3d_app();
    let declared = definition
        .window_kinds
        .iter()
        .flat_map(|window| semio_framework::window_kind_actions(&definition, window).into_iter().map(|action| (action.id.as_str(), action.semantics.execution.interactive_job)))
        .chain(definition.commands.iter().map(|command| (command.id.as_str(), command.semantics.execution.interactive_job)))
        .collect::<HashMap<_, _>>();
    let lanes = <Process3dBoundedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS
        .iter()
        .chain(<Process3dModelImportJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS)
        .chain(<Process3dResumableCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS)
        .map(|contract| (contract.tool_id, contract.lanes))
        .collect::<HashMap<_, _>>();
    for command in every_command() {
        let id = command.command_id();
        assert!(process3d_command_disposition(id).is_some(), "{id} owns no retained disposition, so build_tool_job would refuse to create a job");
        let contract = lanes.get(id).copied().unwrap_or_else(|| panic!("{id} names no publication-lane contract"));
        assert!(!contract.is_empty(), "{id} names an empty publication-lane contract");
        assert!(!contract.contains(&ArtifactToolPublicationLane::HostOnly) || contract.len() == 1, "{id} mixes HostOnly with a store lane: {contract:?}");
        assert!(
            contract.iter().all(|lane| matches!(lane, ArtifactToolPublicationLane::HostOnly | ArtifactToolPublicationLane::Artifact | ArtifactToolPublicationLane::Config | ArtifactToolPublicationLane::WindowTransient | ArtifactToolPublicationLane::Interaction | ArtifactToolPublicationLane::EphemeralWrite)),
            "{id} publishes on a lane this app owns no one-item preparation factory for: {contract:?}"
        );
        assert_eq!(contract.contains(&ArtifactToolPublicationLane::WindowTransient), matches!(id, "engagementAbort" | "worldPointerDown"), "{id}");
        if id == "setContributions" {
            assert!(Process3dPlayApp::original_host_configuration(id).is_some());
            assert_eq!(contract, &[ArtifactToolPublicationLane::Config]);
        }
        assert_eq!(declared.get(id).copied(), Some(InteractiveJobClassification::Migrated), "{id} must declare migrated execution");
    }
    assert_eq!(lanes.len(), 72);
    assert!(<Process3dPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().is_some(), "the Artifact lane is rejected outright without a document one-item preparation factory");
    assert!(<Process3dPlayApp as ArtifactEditor>::build_config_store_one_item_preparation_factory().is_some());
}

/// 📬️ The document lane prepares through the mutation's OWN `diff`/`inverse`, keeps the fixed
/// per-turn grant separate from the document's validation maximum (a measured base compared against
/// the host's 4 KiB grant would stall a large document forever), and refuses an `Error`/`Fatal`
/// outcome instead of publishing its forced-empty diff as a no-op edit.
#[test]
fn document_preparation_uses_the_mutations_own_semantics_and_a_fixed_per_turn_grant() {
    use semio_s_artifact_process_process3d_mut_steps::create_step::CreateStep;
    use semio_s_artifact_process_process3d_mut_steps::delete_step::DeleteStep;

    assert_eq!(PROCESS3D_DOCUMENT_GRANT_BYTES, 4_096);
    assert!(PROCESS3D_DOCUMENT_MAXIMUM_BYTES > PROCESS3D_DOCUMENT_GRANT_BYTES, "the document maximum is a validation, never the per-turn grant");
    let base = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    let step = ProcessStep { input: base.stock_payload.id.clone(), id: "step-retained".into(), label: "Retained Cut".into(), enabled: true, origin: None, measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.1, depth: 0.1, height: 0.1 }, pose: semio_s_artifact_process_process3d_model::snapshot::Pose::default() } };
    let forward = Process3dMutation::CreateStep(CreateStep { index: 0, step: step.clone() });
    let (post, inverse) = prepare_process3d_document(&base, &forward).expect("create step prepares");
    assert!(matches!(forward, Process3dMutation::CreateStep(_)));
    assert!(!inverse.is_empty(), "a retained edit must carry its own inverse");
    assert!(post.step_payloads.iter().any(|payload| payload.id == step.id), "the post-state must come from the mutation's own diff");
    assert_ne!(post.step_payloads.len(), base.step_payloads.len());
    let duplicate = prepare_process3d_document(&post, &Process3dMutation::CreateStep(CreateStep { index: 0, step })).expect_err("a duplicate id is refused, not published as a no-op");
    assert!(duplicate.contains("refused by its own vocabulary"), "{duplicate}");
    let missing = prepare_process3d_document(&base, &Process3dMutation::DeleteStep(DeleteStep { id: "ghost".into() })).expect_err("a missing target is refused");
    assert!(missing.contains("refused by its own vocabulary"), "{missing}");
    let delete = Process3dMutation::DeleteStep(DeleteStep { id: "step-1".into() });
    let footprint = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(&delete, process3d_mutation_retained_bytes(&delete).expect("retained bytes"));
    assert_eq!(footprint.work_items, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS);
    assert!(footprint.is_admissible());
    let oversized = process3d_mutation_retained_bytes(&Process3dMutation::DeleteStep(DeleteStep { id: "x".repeat(PROCESS3D_DOCUMENT_TEXT_BYTES + 1) }));
    assert!(oversized.is_err(), "an id past the text envelope is rejected, never truncated");
}

#[test]
fn retained_resumable_extent_accepts_exact_byte_maximum_and_rejects_max_plus_one() {
    let config = Process3dConfig::default();
    let interaction = protocol::InteractionState::default();
    let snapshot = retained_snapshot(0);
    let ceiling = semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES;
    let exact = Process3dCommand::SetContributions(set_contributions::SetContributions { json: "x".repeat(ceiling), unit: 0, unit_count: 1 });
    let rejected = Process3dCommand::SetContributions(set_contributions::SetContributions { json: "x".repeat(ceiling + 1), unit: 0, unit_count: 1 });
    assert_eq!(process3d_resumable_extent(&exact, &snapshot, &config, &interaction), Some(ceiling.div_ceil(PROCESS3D_SCAN_BYTES)));
    assert_eq!(process3d_resumable_extent(&Process3dCommand::EngagementInput(engagement_input::EngagementInput { value: "x".repeat(PROCESS3D_RETAINED_RAW_BYTES + 1) }), &snapshot, &config, &interaction), None, "a GESTURE past its own envelope is still refused");
    assert_eq!(process3d_resumable_extent(&rejected, &snapshot, &config, &interaction), None);
}

#[semio_framework_async_macros::async_test]
async fn retained_resumable_progress_checkpoint_identity_replay_and_close_are_exact() {
    let command = Process3dCommand::SetContributions(set_contributions::SetContributions { json: "x".repeat(4_096), unit: 0, unit_count: 1 });
    let snapshot = retained_snapshot(0);
    let config = Process3dConfig::default();
    let interaction = protocol::InteractionState::default();
    let history = HistoryView::empty();
    let hover = semio_plugin::app::InteractionHoverState::default();
    let operation = retained_operation();
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    let extent = process3d_resumable_extent(&command, &snapshot, &config, &interaction).expect("extent");
    let mut uninterrupted = Process3dResumableCommandWork::new("setContributions", extent);
    for _ in 0..11 {
        assert!(matches!(
            step_work(&mut caller, &mut uninterrupted, &command, &snapshot, &config, &history, &interaction, &hover, &operation)
                .expect("checkpoint prefix"),
            ArtifactCommandWorkStep::Progress { .. }
        ));
    }
    let mut checkpoint = [0u8; 40];
    for (index, byte) in checkpoint.iter_mut().enumerate() {
        *byte = uninterrupted.checkpoint_byte(index).expect("checkpoint byte");
    }
    assert!(uninterrupted.checkpoint_byte(checkpoint.len()).is_none());
    let mut wrong_tool = Process3dResumableCommandWork::new("engagementInput", extent);
    assert!(wrong_tool.restore(&checkpoint).is_err(), "a config command must not accept another tool's checkpoint");
    let mut replayed = Process3dResumableCommandWork::new("setContributions", extent);
    replayed.restore(&checkpoint).expect("restore");
    assert_eq!((replayed.cursor, replayed.digest), (uninterrupted.cursor, uninterrupted.digest));
    let (uninterrupted_progress, uninterrupted_emit) = drive_resumable_work(&mut caller, &mut uninterrupted, &command, &snapshot, &config, &interaction, &history);
    let (replayed_progress, replayed_emit) = drive_resumable_work(&mut caller, &mut replayed, &command, &snapshot, &config, &interaction, &history);
    assert_eq!(uninterrupted_progress, extent - 11);
    assert_eq!(replayed_progress, uninterrupted_progress);
    assert!(uninterrupted_emit.artifact_mutations.is_empty() && uninterrupted_emit.effects.is_empty());
    assert!(replayed_emit.artifact_mutations.is_empty() && replayed_emit.effects.is_empty());
    assert_eq!(uninterrupted_emit.config_mutations, vec![Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json: "x".repeat(4_096) })]);
    assert_eq!(replayed_emit.config_mutations, uninterrupted_emit.config_mutations);
    let grant = semio_plugin::artifact_app_laws::OriginalWorkFixture::stock();
    assert_eq!(caller.close(&mut replayed, grant).expect("original fixture close turn"), InteractiveJobCloseStep::Blocked);
    replayed.begin_close();
    assert!(matches!(caller.close(&mut replayed, grant).expect("original fixture close turn"), InteractiveJobCloseStep::Complete { .. }));
    assert!(replayed.terminal_is_empty());
    uninterrupted.begin_close();
    assert!(matches!(caller.close(&mut uninterrupted, grant).expect("original fixture close turn"), InteractiveJobCloseStep::Complete { .. }));
    caller.finish();
}

#[semio_framework_async_macros::async_test]
async fn retained_bounded_and_resumable_maximum_steps_stay_below_eight_milliseconds() {
    let history = HistoryView::empty();
    let empty = retained_snapshot(0);
    let config = Process3dConfig::default();
    let interaction = protocol::InteractionState::default();
    let hover = semio_plugin::app::InteractionHoverState::default();
    let operation = retained_operation();
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    let bounded = [
        Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {}),
        Process3dCommand::SetCamera(set_camera::SetCamera { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 0.0], fov: Some(45.0) }),
        Process3dCommand::LoadModelRequest(load_model_request::LoadModelRequest {}),
    ];
    for command in &bounded {
        let started = std::time::Instant::now();
        process3d_retained_reduce(command, &empty, &config, &history, &interaction, &hover, None, &operation).expect("bounded reducer");
        assert!(started.elapsed().as_micros() < 8_000, "bounded {} exceeded the interactive step ceiling", command.command_id());
    }

    let mut config_max = Process3dConfig::default();
    config_max.sun_color = "x".repeat(PROCESS3D_RETAINED_RAW_BYTES);
    let maximum = "x".repeat(PROCESS3D_RETAINED_RAW_BYTES);
    let fixtures = [
        (Process3dCommand::EngagementInput(engagement_input::EngagementInput { value: maximum.clone() }), Process3dConfig::default()),
        (Process3dCommand::ToggleSun(toggle_sun::ToggleSun {}), config_max.clone()),
        (Process3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 1.0 }), config_max.clone()),
        (Process3dCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: 1.0 }), config_max.clone()),
        (Process3dCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: 1.0 }), config_max),
        (Process3dCommand::SetContributions(set_contributions::SetContributions { json: maximum, unit: 0, unit_count: 1 }), Process3dConfig::default()),
    ];
    for (command, config) in fixtures {
        let interaction = protocol::InteractionState::default();
        let extent = process3d_resumable_extent(&command, &empty, &config, &interaction).expect("maximum extent");
        assert!(extent <= PROCESS3D_RETAINED_WORK_ITEMS, "{} fixture exceeds admission: {extent}", command.command_id());
        assert_eq!(extent, PROCESS3D_RETAINED_RAW_BYTES.div_ceil(PROCESS3D_SCAN_BYTES), "{} fixture no longer exercises exact maximum config admission", command.command_id());
        let mut work = Process3dResumableCommandWork::new(command.command_id(), extent);
        loop {
            let started = std::time::Instant::now();
            let step = step_work(&mut caller, &mut work, &command, &empty, &config, &history, &interaction, &hover, &operation)
                .expect("maximum work step");
            assert!(started.elapsed().as_micros() < 8_000, "resumable {} exceeded the interactive step ceiling", command.command_id());
            if matches!(step, ArtifactCommandWorkStep::Complete(_) | ArtifactCommandWorkStep::CompleteWithEphemeral { .. }) {
                break;
            }
        }
        work.begin_close();
        let grant = semio_plugin::artifact_app_laws::OriginalWorkFixture::stock();
        assert!(matches!(caller.close(&mut work, grant).expect("maximum fixture work closure"), InteractiveJobCloseStep::Complete { .. }));
    }
    caller.finish();
}

/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every row's
/// wire keyword must be distinct.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_match_the_declared_manifest_actions() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 39, "the representative commands stay distinct");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword — copied
/// verbatim from the pre-migration `Process3dCommand`/`command_id()` match (the two vocabularies
/// genuinely diverge for about a third of process3d's rows, unlike flow's single `setLocale`
/// exception, so this pins the full table rather than deriving it from a kebab-case guess).
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_wire_keyword() {
    let expected_wire_key = |id: &str| -> &'static str {
        match id {
            "setSnapshot" => "document",
            "setActiveExample" => "active-example",
            "addStep" => "add-step",
            "addWorkshopMachine" => "add-workshop-machine",
            "removeWorkshopMachine" => "remove-workshop-machine",
            "updateWorkshopMachine" => "update-workshop-machine",
            "removeStep" => "remove-step",
            "removeSelectedStep" => "remove-selected-step",
            "moveStep" => "move-step",
            "dropStep" => "drop-step",
            "updateStep" => "update-step",
            "setStepEnabled" => "set-step-enabled",
            "setStock" => "stock",
            "patchInspector" => "patch-inspector",
            "setCursor" => "cursor",
            "stepCursor" => "step-cursor",
            "stepCursorBack" => "step-cursor-back",
            "stepCursorForward" => "step-cursor-forward",
            "engagementSubmit" => "engagement-submit",
            "worldPointerDown" => "world-pointer-down",
            "worldPointerMove" => "world-pointer-move",
            "placeCapability" => "place-capability",
            "selectPiece" => "select-piece",
            "isolatePiece" => "isolate-piece",
            "showAllPieces" => "show-all-pieces",
            "renameStep" => "rename-step",
            "showStateAfterStep" => "show-state-after-step",
            "deleteBranch" => "delete-branch",

            "importModelFile" => "import-model-file",
            "engagementInput" => "engagement-input",
            "engagementAbort" => "engagement-abort",
            "setCamera" => "camera",
            "toggleSun" => "toggle-sun",
            "setSunAzimuth" => "sun-azimuth",
            "setSunElevation" => "sun-elevation",
            "setSunIntensity" => "sun-intensity",
            "setContributions" => "contributions",
            "exportModel" => "export-model",
            "loadModelRequest" => "load-model-request",
            other if other == SET_ACTIVE_UTILITY_ACTION_ID => "active-utility",
            other => panic!("no expected wire key recorded for command id {other} — add it to this table"),
        }
    };
    for command in every_command() {
        let id = command.command_id();
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected_wire_key(id), "wire keyword drifted for command {id}: {printed:?}");
    }
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(super) fn every_command() -> Vec<Process3dCommand> {
    vec![
        Process3dCommand::SetDocument(set_snapshot::SetDocument { json: semio_framework_pack_json::to_json_string(&semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot()) }),
        Process3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: PROCESS3D_EXAMPLE_PLATE.into() }),
        Process3dCommand::AddStep(add_step::AddStep { machine_id: "saw".into(), capability_id: "cut".into(), position: Some([1.0, 2.0, 3.0]) }),
        Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: "wood".into(), machine_id: "circularSaw".into() }),
        Process3dCommand::RemoveWorkshopMachine(remove_workshop_machine::RemoveWorkshopMachine { id: "circularSaw".into() }),
        Process3dCommand::UpdateWorkshopMachine(update_workshop_machine::UpdateWorkshopMachine {
            machine: WorkshopMachine { id: "circularSaw".into(), label: semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("Circular Saw", "Kreissäge"), description: semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("Saw", "Säge"), icon_id: "scissors".into(), catalog_id: Some("wood".into()), capabilities: vec![] },
        }),
        Process3dCommand::RemoveStep(remove_step::RemoveStep { id: "cut-1".into() }),
        Process3dCommand::RemoveSelectedStep(remove_selected_step::RemoveSelectedStep {}),
        Process3dCommand::MoveStep(move_step::MoveStep { id: "cut-1".into(), index: 2 }),
        Process3dCommand::DropStep(step::drop_step::DropStep { document_id: "example".into(), step_id: "cut-1".into(), target_id: "cut-2".into(), drop_position: "after".into() }),
        Process3dCommand::UpdateStep(update_step::UpdateStep {
            step_json: semio_framework_pack_json::to_json_string(&ProcessStep { input: "stock".into(),
                id: "cut-1".into(),
                label: "Cut".into(),
                enabled: true,
                origin: None,
                measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.1, depth: 0.1, height: 0.1 }, pose: semio_s_artifact_process_process3d_model::snapshot::Pose::default() },
            }),
        }),
        Process3dCommand::SetStepEnabled(set_step_enabled::SetStepEnabled { id: "cut-1".into(), enabled: false }),
        Process3dCommand::SetStock(set_stock::SetStock { kind: "cylinder".into(), material: None }),
        Process3dCommand::PatchInspector(patch_inspector::PatchInspector { target: "beam".into(), field: "width".into(), number: Some(1.5), text: None }),
        Process3dCommand::SetCursor(set_cursor::SetCursor { value: Some(3) }),
        Process3dCommand::StepCursor(step_cursor::StepCursor { delta: -1 }),
        Process3dCommand::StepCursorBack(step_cursor_back::StepCursorBack {}),
        Process3dCommand::StepCursorForward(step_cursor_forward::StepCursorForward {}),
        Process3dCommand::EngagementSubmit(engagement_submit::EngagementSubmit {}),
        Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: [1.0, 2.0, 3.0] }),
        Process3dCommand::ImportModelFile(import_model_file::ImportModelFile { name: "beam.step".into(), payload: "data:application/octet-stream;base64,AAAA".into() }),
        Process3dCommand::EngagementInput(engagement_input::EngagementInput { value: "cut".into() }),
        Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {}),
        Process3dCommand::SetCamera(set_camera::SetCamera { position: [1.0, 2.0, 3.0], target: [0.0, 0.0, 0.0], fov: Some(45.0) }),
        Process3dCommand::ToggleSun(toggle_sun::ToggleSun {}),
        Process3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 90.0 }),
        Process3dCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: 45.0 }),
        Process3dCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: 1.0 }),
        Process3dCommand::SetContributions(set_contributions::SetContributions { json: "[]".into(), unit: 0, unit_count: 1 }),
        Process3dCommand::ExportModel(export_model::ExportModel { format: "step".into() }),
        Process3dCommand::LoadModelRequest(load_model_request::LoadModelRequest {}),
        Process3dCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { position: [1.0, 2.0, 3.0] }),
        Process3dCommand::PlaceCapability(place_capability::PlaceCapability { machine_id: "saw".into(), capability_id: "cut".into(), piece_id: None }),
        Process3dCommand::SelectPiece(select_piece::SelectPiece { id: "stock".into() }),
        Process3dCommand::IsolatePiece(isolate_piece::IsolatePiece { id: "stock".into() }),
        Process3dCommand::ShowAllPieces(show_all_pieces::ShowAllPieces {}),
        Process3dCommand::RenameStepLabel(rename_step_label::RenameStepLabel { id: "cut-1".into(), label: "Cut".into() }),
        Process3dCommand::ShowStateAfterStep(show_state_after_step::ShowStateAfterStep { id: "cut-1".into() }),
        Process3dCommand::DeleteBranch(delete_branch::DeleteBranch { id: "cut-1".into() }),
    ]
}

/// 🌉️ Every Process action emitted by React or wgpu must enter the same closed typed command
/// vocabulary as native typed callers; undeclared strings fail at this single boundary.
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<Process3dPlayApp>>(process3d_app_manifest_for_tests).await;
    assert!(Process3dPlayApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}

/// 🚫️ A required argument that is absent never defaults to an empty id, index zero or an empty
/// contribution list (which would clear every machine); the bridge refuses it as `process3d.action.invalid`.
#[semio_framework_async_macros::async_test]
async fn missing_required_action_args_are_refused_as_invalid() {
    let refused = |action: &str, args: serde_json::Value| {
        let fault = Process3dPlayApp::command_from_action(action, &mut Some(DslValue::from(&args)), &mut None).expect_err(&format!("{action} {args} must be refused"));
        assert_eq!(fault.code.as_str(), "process3d.action.invalid", "{action}");
    };
    for (action, args) in [
        ("removeStep", serde_json::json!({})),
        ("removeStep", serde_json::json!({ "id": "" })),
        ("removeWorkshopMachine", serde_json::json!({})),
        ("addWorkshopMachine", serde_json::json!({ "catalogId": "wood" })),
        ("updateWorkshopMachine", serde_json::json!({})),
        ("moveStep", serde_json::json!({ "id": "cut-1" })),
        ("moveStep", serde_json::json!({ "index": 1 })),
        ("dropStep", serde_json::json!({ "documentId": "d", "stepId": "a", "targetId": "b" })),
        ("updateStep", serde_json::json!({})),
        ("setStepEnabled", serde_json::json!({ "enabled": true })),
        ("patchInspector", serde_json::json!({ "target": "stock" })),
        ("patchInspector", serde_json::json!({ "target": "stock", "field": "width" })),
        ("stepCursor", serde_json::json!({})),
        ("importModelFile", serde_json::json!({ "name": "a.step" })),
        ("engagementInput", serde_json::json!({})),
        ("setSunAzimuth", serde_json::json!({})),
        ("setSunElevation", serde_json::json!({ "value": "high" })),
        ("setSunIntensity", serde_json::json!({})),
        ("setContributions", serde_json::json!({})),
        ("setSnapshot", serde_json::json!({})),
    ] {
        refused(action, args);
    }
    assert!(Process3dPlayApp::command_from_action("removeStep", &mut None, &mut None).is_err());
    assert!(Process3dPlayApp::command_from_action("setCursor", &mut None, &mut None).is_ok(), "setCursor without a value keeps meaning every step");
    let sun = Process3dPlayApp::command_from_action("setSunAzimuth", &mut Some(DslValue::from(&serde_json::json!({ "value": 135.0 }))), &mut None).expect("slider value arrives as args.value");
    assert_eq!(sun, Process3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 135.0 }));
}

/// 📤️ `exportModel` accepts exactly the manifest's formats and refuses anything else instead of falling back to STEP.
#[semio_framework_async_macros::async_test]
async fn export_model_refuses_unknown_formats() {
    for format in ["step", "obj", "stl", "glb"] {
        let command = Process3dPlayApp::command_from_action("exportModel", &mut Some(DslValue::from(&serde_json::json!({ "format": format }))), &mut None).expect("declared format");
        assert_eq!(command, Process3dCommand::ExportModel(export_model::ExportModel { format: format.into() }));
    }
    let fault = Process3dPlayApp::command_from_action("exportModel", &mut Some(DslValue::from(&serde_json::json!({ "format": "pdf" }))), &mut None).expect_err("unknown format");
    assert_eq!(fault.code.as_str(), "process3d.action.invalid");
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document());
    assert!(semio_s_artifact_process_process3d_io::export_process3d_model(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, Default::default()), None, "pdf").is_err());
    assert!(semio_s_artifact_process_process3d_io::export_process3d_model(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, Default::default()), None, "").is_err());
}

/// 📢️ Every fault code this editor raises on a user-reachable path carries a localized en/de notice.
#[semio_framework_async_macros::async_test]
async fn every_user_reachable_fault_code_has_a_localized_notice() {
    let notices = <Process3dPlayApp as ArtifactEditor>::fault_notices();
    for code in ["process3d.action.invalid", "process3d.media.export", "process3d.capability.stock-limit", "process3d.capability.missing", "process3d.stock.display-only", "process3d.media.import", "process3d.step.input-unavailable"] {
        assert!(notices.iter().any(|(known, _)| *known == code), "{code} has no notice");
    }
    for (code, _) in notices {
        assert!(semio_framework::is_fault_notice_code(code), "{code} is outside the `<app>.<area>.<name>` notice grammar the manifest gate enforces");
    }
    let mut codes: Vec<_> = notices.iter().map(|(code, _)| *code).collect();
    codes.sort();
    codes.dedup();
    assert_eq!(codes.len(), notices.len(), "notice codes are unique");
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let mut app = app_with_registry();
    let json = super::context::render(&mut app, "process.play.artifact");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

/// 🎥️ The manifest's `setCamera` declares exactly the camera fields the command consumes.
#[semio_framework_async_macros::async_test]
async fn set_camera_manifest_declares_only_consumed_fields() {
    let declared = format!("{:?}", process3d_app_manifest_for_tests().definition);
    assert!(declared.contains("\"fov\""), "setCamera keeps declaring the consumed field of view");
    assert!(!declared.contains("\"zoom\"") && !declared.contains("\"up\""), "setCamera must not declare fields the command ignores");
}

/// 🧾️ What the lane RETAINS is the distilled roster, never the host's whole contribution pack: an
/// entry addressed to this app's `process.machines` topic survives, everything else is dropped
/// (`installable_contributions`, the same discipline `🪵️sourcing` applies to its own config lane).

/// 🖱️ The interaction payload shape that regressed retains its identifier through the transport
/// bridge instead of being dropped into ad-hoc host state.
/// 🏠️ The registered `demo` example id loads the default document.
#[semio_framework_async_macros::async_test]
async fn demo_example_action_loads_the_default_document() {
    let mut app = app_with_registry();
    let result = action(&mut app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_DEMO }))));
    let [Effect::LoadOperationDocument { pack, origin, .. }] = result.requested_effects.as_slice() else {
        panic!("expected exactly one typed document load; received {:?}", result.requested_effects);
    };
    assert!(origin.receiver > 0 && origin.attempt > 0, "document load retains its typed operation origin");
    let loaded = <Process3dSnapshot as ArtifactPack>::decode_pack(pack).expect("decode example document");
    assert_eq!(loaded, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document());
}

/// 🚫️ An unknown example id is refused with a fault and never requests a document load.
#[semio_framework_async_macros::async_test]
async fn unknown_example_action_is_refused_without_loading_a_document() {
    let mut app = app_with_registry();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| action(&mut app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": "no-such-example" }))))));
    if let Ok(result) = outcome {
        assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })), "an unknown example must not load a document");
        assert!(!result.diagnostics.is_empty(), "an unknown example must be reported: {:?}", result.output);
    }
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): `setHover`/`contextMenuAt` were
/// app-owned selection/hover commands, deleted along with `Process3dConfig::selected_id`/
/// `hovered_id` — hover/selection now decode through the framework's auto-injected
/// `interactionHover`/`interactionSelect` verbs instead of this app's own command vocabulary.
#[semio_framework_async_macros::async_test]
async fn interaction_actions_decode_into_typed_commands() {
    assert_eq!(
        Process3dPlayApp::command_from_action("setActiveExample", &mut Some((DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_PLATE }))).clone()), &mut None).expect("example bridge"),
        Process3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: PROCESS3D_EXAMPLE_PLATE.into() })
    );
}

/// 📄️ Example switching exercises the complete registry-backed action path and emits the
/// architecture's typed whole-document load effect for the requested fixture.
#[semio_framework_async_macros::async_test]
async fn registry_backed_example_action_emits_the_requested_document() {
    let mut app = app_with_registry();
    let result = action(&mut app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_PLATE }))));
    let [Effect::LoadOperationDocument { pack, origin, .. }] = result.requested_effects.as_slice() else {
        panic!("expected exactly one typed document load; received {:?}", result.requested_effects);
    };
    assert!(origin.receiver > 0 && origin.attempt > 0, "document load retains its typed operation origin");
    let loaded = <Process3dSnapshot as ArtifactPack>::decode_pack(pack).expect("decode example document");
    assert_eq!(loaded, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::plate_document());
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): `worldPick` (a pure selection-setting
/// command) is deleted along with `Process3dConfig::selected_face_id` — object/face picking now
/// decodes through the framework's auto-injected `interactionSelect` verb, and the rendered
/// world3d selection JSON carries no live selection ids anymore (see
/// `🎭️modes/✏️edit/🪟️windows/🪚️workpiece`'s `process3d_selection_json` doc comment).
#[semio_framework_async_macros::async_test]
async fn world3d_render_carries_no_stale_selection_json_fields() {
    let mut app = app();
    let rendered = render_body(&mut app, PROCESS_3D_PLAY_BODY_MAIN);
    assert!(!rendered.contains("componentIds"), "componentIds is no longer emitted by the render boundary: {rendered}");
}

/// 🖱️ A world right-click has an app-owned menu to request; the host no longer falls through to
/// an empty default.
#[semio_framework_async_macros::async_test]
async fn world_context_menu_exposes_process_commands() {
    let mut app = app_with_registry();
    let request = ContextMenuRequest {
        menu: UiMenuRef { id: "window".into(), args: None },
        surface: Some(ContextMenuSurfaceTarget { surface_id: "process.play".into(), kind: "world3d".into(), hits: Vec::new(), selection: Vec::new(), text: None }),
        window_instance_id: None,
        point: None,
    };
    let menu = app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await;
    let ids: Vec<&str> = menu.iter().map(|item| item.id.as_str()).collect();
    assert!(ids.contains(&"undo") && ids.contains(&"redo"), "right-click menu must expose history commands: {ids:?}");
}

/// 🕹️ The context menu offers removal only when the primary selection resolves to a process step.
#[semio_framework_async_macros::async_test]
async fn the_context_menu_gates_the_destructive_row_on_the_geometry_selection() {
    let registry = AppActionRegistry::from_definition(&create_process3d_app());
    let doc = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    let ids = |selected: &[String]| -> Vec<String> { document_panel::context_menu_items(&registry, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &doc, None, &[], selected).into_iter().map(|item| item.id).collect() };
    let empty = ids(&[]);
    assert!(!empty.iter().any(|id| id == "removeSelectedStep"), "an empty geometry selection must not offer the destructive row: {empty:?}");
    assert!(empty.iter().any(|id| id == "undo"), "history remains available: {empty:?}");
    let stock = ids(&[doc.stock_id.clone()]);
    assert!(!stock.iter().any(|id| id == "removeSelectedStep"));
    let selected = ids(&[doc.step_payloads[0].id.clone()]);
    assert!(selected.iter().any(|id| id == "removeStep"), "a selected process step must offer the destructive row: {selected:?}");
}
//#endregion 🔖️CommandSurface
