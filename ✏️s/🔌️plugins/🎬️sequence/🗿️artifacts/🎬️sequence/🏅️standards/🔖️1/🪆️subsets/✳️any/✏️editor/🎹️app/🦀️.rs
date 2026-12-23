//! 🎹️ Sequence play app: the proof catalogs, the `ArtifactEditor` impl and the manifest stitch.

use crate::editor::sequence::panels::catalogue as catalogue_panel;
use crate::editor::sequence::panels::document as document_panel;
use crate::editor::sequence::panels::inspection as inspection_panel;
use semio_plugin::{ActionArgDef, ActionArgOption, ActionKind, CommandDefinition, AppActionRegistry, AppDefinition, AppIo, ArtifactEditor, ArtifactView, ConfigView, ContextMenuItemSpec, ContextMenuRequest, DomainTopology, DraftView, DslValue, Editor, Emit, Fault, GranularityDefinition, HierarchyProvider, HoverSpec, InteractionDefinition, InteractionRef, InteractionTopology, Media, MediaError, MediaPayload, MergeMode, NoConfig, NoConfigMutation, NoDraft, NoDraftMutation, SelectionMethod, SelectionMode, SelectionSpec, TopologyNode};
use std::collections::BTreeMap;
use semio_framework_artifact_reference::Dialect;
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::app::InteractionView;
use semio_ui_locale::{Label, LocalizedLabel};
use crate::{SEQUENCE_DOCUMENT_SCHEMA, SequenceSnapshot, SequenceStep, SequenceWorkingScene, StepParams};
use crate::mutations::SequenceMutation;
use crate::editor::sequence::modes::edit::windows::script::transient::SequenceScriptWindowTransient;
use crate::editor::sequence::commands::step::{add_step, add_step_dropped, add_step_to_slot, delete_selection, move_step, remove_step, set_step_collapsed, set_step_params};
use crate::editor::sequence::modes::edit::windows::{compiled, main, script};
use crate::editor::sequence::commands::connection::{connect_steps, disconnect_steps};
use crate::editor::sequence::modes::edit;
use crate::editor::sequence::edit_rules;
use semio_framework_pack_json::json;
use semio_framework_pack_json as json;
use crate::editor::sequence::commands::node_graph::{node_graph_edit, set_viewport};
use crate::editor::sequence::commands::layout::{reorganize, set_orientation};
use crate::editor::sequence::commands::playback::{run_command, stop_command};
use crate::editor::sequence::terminology::sequence_play_labels;
use crate::editor::sequence::commands::example::set_active_example;
use crate::editor::sequence::commands::media::{export_sequence, import_sequence_file, load_sequence_request, SEQUENCE_FILE_RAW_BYTES, SEQUENCE_IMPORT_EXTENSIONS};
use crate::editor::sequence::panels::document::SEQUENCE_PLAY_BODY_ARTIFACT;
use crate::editor::sequence::panels::catalogue::SEQUENCE_PLAY_BODY_CATALOGUE;
use crate::editor::sequence::modes::edit::windows::compiled::SEQUENCE_PLAY_BODY_COMPILED;
use crate::editor::sequence::panels::inspection::SEQUENCE_PLAY_BODY_INSPECTOR;
use crate::editor::sequence::modes::edit::windows::main::SEQUENCE_PLAY_BODY_MAIN;
use crate::editor::sequence::modes::edit::windows::script::SEQUENCE_PLAY_BODY_SCRIPT;
use crate::editor::sequence::import::{SEQUENCE_IMPORT_TOOL_ID, SequenceImportJob};
use crate::editor::sequence::editor_vocabulary::{SEQUENCE_INTERACTION_GRANULARITY, SEQUENCE_INTERACTION_STEPS, sequence_child_leaves_emit, sequence_fault, sequence_fault_notices, sequence_host_snapshot_from_children, sequence_io, sequence_working_scene_from_children};
use crate::editor::sequence::persistent::{SEQUENCE_PERSISTENT_MAXIMUM_UNITS, SEQUENCE_PERSISTENT_TOOL_IDS, SequencePersistentJobFactory, SequencePersistentWork};
use crate::editor::sequence::retained::{SEQUENCE_RETAINED_ARTIFACT_TOOL_IDS, SEQUENCE_RETAINED_CONFIG_TOOL_IDS, SEQUENCE_RETAINED_EXAMPLE_MAXIMUM_UNITS, SEQUENCE_RETAINED_EXAMPLE_TOOL_IDS, SEQUENCE_RETAINED_IMPORT_RAW_BYTES, SEQUENCE_RETAINED_IMPORT_TOOL_IDS, SEQUENCE_RETAINED_MAXIMUM_UNITS, SEQUENCE_RETAINED_RAW_BYTES, SEQUENCE_STORE_MAXIMUM_SCENE_ITEMS, SequenceCommand, SequenceRetainedArtifactJobFactory, SequenceRetainedArtifactWork, SequenceRetainedConfigJobFactory, SequenceRetainedConfigWork, SequenceRetainedExampleJobFactory, SequenceRetainedExampleWork, SequenceRetainedImportJobFactory, sequence_retained_artifact_command_admitted, sequence_retained_config_command_admitted, sequence_retained_example_command_admitted};
use crate::editor::sequence::host::max_serial_in_snapshot;

//#region 🔖️SequencePlayApp
/// 🧪️ Stateless app shell; exact window owners hold graph preferences and run output.
#[derive(Default)]
pub struct SequencePlayApp;

//#region 🧾️ProofCatalogs
struct SequenceArtifactProofs;
impl SequenceArtifactProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SequencePlayApp>,
        owner_file: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎹️app/🦀️.rs",
        controller: "s.sequence.sequence@1/*#editor",
        artifact_schema: "sequence.sequence",
        factory: "SequenceRetainedArtifactJobFactory",
        factory_type: SequenceRetainedArtifactJobFactory,
        tools: {
            "addStep" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "addStepToSlot" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "addStepDropped" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "removeStep" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "deleteSelection" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "moveStep" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "connectSteps" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "disconnectSteps" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "setStepParams" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
            "setStepCollapsed" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 65_536, 2_000, 1, 1),
        }
    }
}

struct SequencePersistentProofs;
impl SequencePersistentProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SequencePlayApp>,
        owner_file: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎹️app/🦀️.rs",
        controller: "s.sequence.sequence@1/*#editor",
        artifact_schema: "sequence.sequence",
        factory: "SequencePersistentJobFactory",
        factory_type: SequencePersistentJobFactory,
        tools: {
            "reorganize" => semio_framework::ToolExecutionContract::resumable(4_096, 66_049, 1, 65_536, 7_500, 1, 1),
            "nodeGraphEdit" => semio_framework::ToolExecutionContract::resumable(4_096, 66_049, 1, 65_536, 7_500, 1, 1),
            "run" => semio_framework::ToolExecutionContract::resumable(4_096, 66_049, 1, 65_536, 7_500, 1, 1),
        }
    }
}

struct SequenceConfigProofs;
impl SequenceConfigProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SequencePlayApp>,
        owner_file: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎹️app/🦀️.rs",
        controller: "s.sequence.sequence@1/*#editor",
        artifact_schema: "sequence.sequence",
        factory: "SequenceRetainedConfigJobFactory",
        factory_type: SequenceRetainedConfigJobFactory,
        tools: {
            "setViewport" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 4_096, 2_000, 1, 1),
            "setOrientation" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 4_096, 2_000, 1, 1),
            "stop" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 4_096, 2_000, 1, 1),
        }
    }
}

struct SequenceExampleProofs;
impl SequenceExampleProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SequencePlayApp>,
        owner_file: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎹️app/🦀️.rs",
        controller: "s.sequence.sequence@1/*#editor",
        artifact_schema: "sequence.sequence",
        factory: "SequenceRetainedExampleJobFactory",
        factory_type: SequenceRetainedExampleJobFactory,
        tools: {
            "setActiveExample" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 262_144, 7_500, 1, 1),
            "exportSequence" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 262_144, 7_500, 1, 1),
            "loadSequenceRequest" => semio_framework::ToolExecutionContract::resumable(4_096, 2, 1, 262_144, 7_500, 1, 1),
        }
    }
}
struct SequenceImportProofs;
impl SequenceImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<SequencePlayApp>,
        owner_file: "✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎹️app/🦀️.rs",
        controller: "s.sequence.sequence@1/*#editor",
        artifact_schema: "sequence.sequence",
        factory: "SequenceRetainedImportJobFactory",
        factory_type: SequenceRetainedImportJobFactory,
        tools: {
            "importSequenceFile" => semio_framework::ToolExecutionContract::resumable(131_072, 2, 1, 65_536, 7_500, 1, 1),
        }
    }
}
//#endregion 🧾️ProofCatalogs

impl ArtifactEditor for SequencePlayApp {
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = SequenceSnapshot;
    type Mutation = SequenceMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = SequenceCommand;

    const DIALECT: Dialect = crate::SEQUENCE_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SEQUENCE_DOCUMENT_SCHEMA;

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("sequence.child.projection"), error.to_string()))
    }

    /// 🔔️ The localized notices of the editor's own refusal codes (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        sequence_fault_notices()
    }

    /// 🌱️ The derivable `content` member — see `crate::genesis_sequence_child_pack`.
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_sequence_child_pack(snapshot, slot, child_id)
    
})())
}

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<main::config::SequenceMainWindowConfigOwner>()
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<script::transient::SequenceScriptWindowTransientOwner>()
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        SequenceArtifactProofs::bounded_first_step_tool_proofs()
            .into_iter()
            .chain(SequencePersistentProofs::bounded_first_step_tool_proofs())
            .chain(SequenceConfigProofs::bounded_first_step_tool_proofs())
            .chain(SequenceExampleProofs::bounded_first_step_tool_proofs())
            .chain(SequenceImportProofs::bounded_first_step_tool_proofs())
            .collect()
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(SequenceRetainedArtifactJobFactory::new(&controller))?;
        registry.register(SequencePersistentJobFactory::new(&controller))?;
        registry.register(SequenceRetainedConfigJobFactory::new(&controller))?;
        registry.register(SequenceRetainedExampleJobFactory::new(&controller))?;
        registry.register(SequenceRetainedImportJobFactory::new(&controller))
    }

    /// 🎞️ `import-media` is the only reserved route Sequence owns. The framework registers the
    /// reserved factory but never a concrete importer, so every inbound `steps:in` delivery is routed
    /// exclusively through this builder (`dispatch_import_media` → `build_artifact_reserved_media_job`);
    /// `copy`/`cut`/`paste` stay on the framework's own reserved factories.
    fn build_reserved_tool_job(request:&mut Option<semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<Self>>>,output:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if output.is_some(){return semio_plugin::app::admit_reserved_work::<semio_plugin::EditorApp<Self>,SequenceImportJob>(request,output,construction,cx)}
        let original=request.as_ref().ok_or_else(||semio_framework_value::ValueError::invariant("Sequence original reserved request is absent"))?;
        if original.tool_id.as_str()!=SEQUENCE_IMPORT_TOOL_ID{return Ok(false)}
        if !original.raw_wire.is_empty(){return Err(semio_framework_value::ValueError::invariant("Sequence reserved import requires decoded media").into())}
        if !matches!(original.input.as_ref(),Some(semio_plugin::ArtifactReservedToolInput::Media{..})){return Err(semio_framework_value::ValueError::invariant("Sequence reserved import media is absent").into())}
        semio_plugin::app::admit_reserved_work::<semio_plugin::EditorApp<Self>,SequenceImportJob>(request,output,construction,cx)
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let artifact_route = SEQUENCE_RETAINED_ARTIFACT_TOOL_IDS.contains(&original.tool_id.as_str());
        let config_route = SEQUENCE_RETAINED_CONFIG_TOOL_IDS.contains(&original.tool_id.as_str());
        let persistent_route = SEQUENCE_PERSISTENT_TOOL_IDS.contains(&original.tool_id.as_str());
        let example_route = SEQUENCE_RETAINED_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str());
        let import_route = SEQUENCE_RETAINED_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str());
        if !artifact_route && !config_route && !persistent_route && !example_route && !import_route {
            return Ok(false);
        }
        let persistent_admitted = match original.command.as_ref() {
            SequenceCommand::NodeGraphEdit(payload) => payload.operations_json.len() <= SEQUENCE_RETAINED_RAW_BYTES,
            SequenceCommand::Reorganize(_) | SequenceCommand::Run(_) => true,
            _ => false,
        };
        if original.command.command_id() != original.tool_id
            || ((artifact_route || import_route) && !sequence_retained_artifact_command_admitted(&original.command))
            || (config_route && !sequence_retained_config_command_admitted(&original.command))
            || (persistent_route && !persistent_admitted)
            || (example_route && !sequence_retained_example_command_admitted(&original.command))
        {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Sequence command does not match its exact retained route or payload envelope").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, SequenceCommand::command_id, if import_route { SEQUENCE_RETAINED_IMPORT_RAW_BYTES } else { SEQUENCE_RETAINED_RAW_BYTES }, if persistent_route {
                SEQUENCE_PERSISTENT_MAXIMUM_UNITS
            } else if artifact_route || import_route {
                SEQUENCE_STORE_MAXIMUM_SCENE_ITEMS
            } else if example_route {
                SEQUENCE_RETAINED_EXAMPLE_MAXIMUM_UNITS
            } else {
                SEQUENCE_RETAINED_MAXIMUM_UNITS
            }, false, |request| { let operation_context = semio_plugin::AppOperationContext { retained: request.retained,
            app_instance_id: request.app_instance_id,
            parent_document_id: request.parent_document_id.clone(),
            operation_id: request.operation.operation.0,
            generation: request.operation.generation.0,
            canonical_base_revision: request.canonical_base_revision,
            authoring_seed: request.authoring_seed.clone(),
        }; if persistent_route {
            (Box::new(SequencePersistentWork::new(tool_id, &operation_context)) as Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<SequencePlayApp>>>)
        } else if artifact_route || import_route {
            (Box::new(SequenceRetainedArtifactWork::new(tool_id, &operation_context)) as Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<SequencePlayApp>>>)
        } else if example_route {
            (Box::new(SequenceRetainedExampleWork::new(tool_id, &operation_context)) as Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<SequencePlayApp>>>)
        } else {
            (Box::new(SequenceRetainedConfigWork::new(tool_id, &operation_context)) as Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<SequencePlayApp>>>)
        } })
    }

    fn reference_birth()->Option<fn()->Result<SequenceSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::snapshot::schema::default_persisted_snapshot())
    })}

    fn io() -> Option<AppIo> {
        Some(sequence_io())
    }

    /// 🎞️ `steps:in` (Wave-2 port recipe): inserts incoming computation results as a new step at the
    /// far right of the flow — an object payload becomes that step's params verbatim, a bare
    /// scalar/array is wrapped under a single `"value"` key. Never mutates anything directly (matches
    /// every other `import_media` override): the caller (a headless runner or the UI) applies the
    /// returned `create-step` mutation through the ordinary, undoable document store.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, SequenceSnapshot>) -> Result<Emit<SequenceMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        if port != "steps:in" {
            return Err(MediaError::NotImplemented);
        }
        let MediaPayload::Structured { json, .. } = &media.payload else {
            return Err(MediaError::Payload(port.to_string(), "steps:in importer only accepts a Structured (JSON) payload".into()));
        };
        let value = json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        let params_value = if value.as_object().is_some() { value } else { json!({ "value": value }) };
        let params: StepParams = semio_framework_pack_json::from_json_str(&params_value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        let live = sequence_host_snapshot_from_children(doc.snapshot, &doc.children).map_err(|error| MediaError::Payload(port.to_string(), format!("{error:?}")))?;
        let id = format!("step-{}", max_serial_in_snapshot(&live).max(100) + 1);
        let x = live.steps.iter().map(|step| step.x).fold(0.0_f64, f64::max) + if live.steps.is_empty() { 0.0 } else { 280.0 };
        let mut edit = edit_rules::SceneEdit::new(SequenceWorkingScene { steps: live.steps.clone(), edges: live.edges.clone() });
        edit.insert_step(SequenceStep { id, kind: "computation.import".into(), params, x, y: 0.0, slot: None, collapsed: false });
        Ok(sequence_child_leaves_emit(doc.snapshot, edit.leaves))
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// `app_commands!`'s generated `command_id()`.
    fn command_id(command: &SequenceCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Maps a host action id + its staged args onto `SequenceCommand`. The React/wgpu shells
    /// still dispatch `{action, args}` while the guest channel is typed-only, and the trait default
    /// refuses EVERY id (`app.command.unsupported`) — without this bridge no Actions-pane row, no
    /// palette drop and no graph gesture ever reached `handle`. Key aliases mirror the shells' own
    /// vocabularies (`value`/`id`, `nodeId`, `sourceNodeId`) rather than adding shell-side shims.
    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<SequenceCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let text_arg = |keys: &[&str]| keys.iter().find_map(|key| args.and_then(|value| value.get(key)).and_then(DslValue::as_str).map(str::to_string));
        let number_arg = |keys: &[&str]| keys.iter().find_map(|key| args.and_then(|value| value.get(key)).and_then(DslValue::as_f64)).unwrap_or_default();
        let json_arg = |key: &str, fallback: &str| args.and_then(|value| value.get(key)).map_or_else(|| fallback.to_string(), json::to_json_string);
        match action {
            "addStep" => Ok(SequenceCommand::AddStep(add_step::AddStep { kind: text_arg(&["kind", "value"]).unwrap_or_else(|| "computation.import".into()), x: number_arg(&["x"]), y: number_arg(&["y"]) })),
            "addStepToSlot" => Ok(SequenceCommand::AddStepToSlot(add_step_to_slot::AddStepToSlot {
                kind: text_arg(&["kind", "value"]).unwrap_or_else(|| "computation.import".into()),
                x: number_arg(&["x"]),
                y: number_arg(&["y"]),
                owner: text_arg(&["owner"]).unwrap_or_default(),
                slot_name: text_arg(&["slotName", "slot_name", "slot"]).unwrap_or_default(),
            })),
            "addStepDropped" => Ok(SequenceCommand::AddStepDropped(add_step_dropped::AddStepDropped {
                kind: text_arg(&["kind", "value"]).unwrap_or_else(|| "computation.import".into()),
                x: number_arg(&["x"]),
                y: number_arg(&["y"]),
                picked_step_id: text_arg(&["pickedStepId", "picked_step_id"]),
            })),
            "removeStep" => Ok(SequenceCommand::RemoveStep(remove_step::RemoveStep { id: text_arg(&["id", "stepId", "value"]).unwrap_or_default() })),
            "deleteSelection" => Ok(SequenceCommand::DeleteSelection(delete_selection::DeleteSelection {})),
            "moveStep" => Ok(SequenceCommand::MoveStep(move_step::MoveStep { node_id: text_arg(&["nodeId", "node_id", "id"]).unwrap_or_default(), x: number_arg(&["x"]), y: number_arg(&["y"]) })),
            "connectSteps" => Ok(SequenceCommand::ConnectSteps(connect_steps::ConnectSteps { source_node_id: text_arg(&["sourceNodeId", "source_node_id", "from"]).unwrap_or_default(), target_node_id: text_arg(&["targetNodeId", "target_node_id", "to"]).unwrap_or_default() })),
            "disconnectSteps" => Ok(SequenceCommand::DisconnectSteps(disconnect_steps::DisconnectSteps { from_id: text_arg(&["fromId", "from_id", "from"]).unwrap_or_default(), to_id: text_arg(&["toId", "to_id", "to"]).unwrap_or_default() })),
            "setStepParams" => Ok(SequenceCommand::SetStepParams(set_step_params::SetStepParams { id: text_arg(&["id", "stepId"]).unwrap_or_default(), params_json: json_arg("params", "null") })),
            "setStepCollapsed" => Ok(SequenceCommand::SetStepCollapsed(set_step_collapsed::SetStepCollapsed { id: text_arg(&["id", "stepId", "value"]).unwrap_or_default() })),
            "reorganize" => Ok(SequenceCommand::Reorganize(reorganize::Reorganize { orientation: text_arg(&["orientation"]) })),
            "nodeGraphEdit" => Ok(SequenceCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations_json: json_arg("operations", "[]") })),
            "setOrientation" => Ok(SequenceCommand::SetOrientation(set_orientation::SetOrientation { value: text_arg(&["value", "orientation"]).unwrap_or_else(|| "horizontal".into()) })),
            "run" => Ok(SequenceCommand::Run(run_command::Run {})),
            "stop" => Ok(SequenceCommand::Stop(stop_command::Stop {})),
            "setViewport" => {
                let value = args.and_then(|value| value.get("camera")).or_else(|| args.and_then(|value| value.get("viewport"))).cloned().ok_or_else(|| sequence_fault("sequence.viewport.camera", "sequence setViewport requires a camera"))?;
                Ok(SequenceCommand::SetViewport(set_viewport::SetViewport { camera: semio_framework_value::FromValue::from_value(value).map_err(|error| sequence_fault("sequence.viewport.camera", format!("invalid sequence setViewport camera: {error}")))? }))
            }
            "exportSequence" => Ok(SequenceCommand::ExportSequence(export_sequence::ExportSequence { format: text_arg(&["format", "value"]).unwrap_or_else(|| "json".into()) })),
            "loadSequenceRequest" => Ok(SequenceCommand::LoadSequenceRequest(load_sequence_request::LoadSequenceRequest {})),
            "importSequenceFile" => Ok(SequenceCommand::ImportSequenceFile(import_sequence_file::ImportSequenceFile { name: text_arg(&["name"]).unwrap_or_default(), payload: text_arg(&["payload"]).unwrap_or_default() })),
            "setActiveExample" => Ok(SequenceCommand::SetActiveExample(set_active_example::SetActiveExample {
                example_id: text_arg(&["exampleId", "example_id", "id", "value"]).unwrap_or_else(|| crate::examples::demo::ID.into()),
            })),
            other => Err(sequence_fault("sequence.action.unhandled", format!("sequence: unhandled action id {other}"))),
        }
    }

    /// 🕹️ `deleteSelection`/`nodeGraphEdit` read the "steps" interaction domain directly (bypassing
    /// the `app_commands!`-generated `dispatch`, whose per-row `$module::handle(payload, doc, cfg)`
    /// signature is framework-fixed and has no `interaction` slot) — ticket
    /// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM.
    fn handle(
        command: &SequenceCommand,
        doc: &ArtifactView<'_, SequenceSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<SequenceMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            SequenceCommand::DeleteSelection(payload) => delete_selection::apply(payload, doc, cfg, interaction),
            _ => command.dispatch(doc, cfg),
        }
    }

    /// 🕹️ `steps`'s `HierarchyProvider::Topology` — every step is registered at the "step"
    /// granularity, parented to its control-flow slot owner (`SlotRef.owner`) when nested inside a
    /// `then`/`else`/`body` slot, or as a root otherwise — mirrors the document panel's own nesting
    /// (`build_step_tree_item`) so a deleted step's id auto-prunes out of the live selection.
    fn interaction_topology(doc: &ArtifactView<'_, SequenceSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let ordered = sequence_working_scene_from_children(doc.snapshot, &doc.children)
            .map(|scene| scene.steps.iter().map(|step| TopologyNode { id: step.id.clone(), granularity: "step".into(), parent: step.slot.as_ref().map(|slot| slot.owner.clone()) }).collect())
            .unwrap_or_default();
        let mut domains = BTreeMap::new();
        domains.insert(SEQUENCE_INTERACTION_STEPS.to_string(), DomainTopology { ordered });
        InteractionTopology { domains }
    
})())
}

    fn render(body_key: &str, doc: &ArtifactView<'_, SequenceSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let live = sequence_host_snapshot_from_children(doc.snapshot, &doc.children)
            .map_err(|error| semio_plugin::PluginAssemblyError::new("sequence.child-content", format!("{error:?}")))?;
        let config = main::config::current(cfg);
        let transient = SequenceScriptWindowTransient::default();
        let labels = sequence_play_labels(view_state);
        match body_key {
            SEQUENCE_PLAY_BODY_MAIN => main::render(&live, &config, view_state.locale),
            SEQUENCE_PLAY_BODY_SCRIPT => script::render(&live, &transient, view_state.locale),
            SEQUENCE_PLAY_BODY_COMPILED => compiled::render(&live, view_state.locale),
            SEQUENCE_PLAY_BODY_ARTIFACT => document_panel::render(&live, labels, &semio_plugin::TreeWindows::for_body(view_state, SEQUENCE_PLAY_BODY_ARTIFACT)),
            SEQUENCE_PLAY_BODY_CATALOGUE => catalogue_panel::render(&live, labels, &semio_plugin::TreeWindows::for_body(view_state, SEQUENCE_PLAY_BODY_CATALOGUE)),
            SEQUENCE_PLAY_BODY_INSPECTOR => inspection_panel::render(&live, &[], labels),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "sequence diagnostic admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }

    /// 🕹️ `context_menu` carries no `InteractionView` (same gap as `render` above — see ticket
    /// 26/08/14's w3b-summary.md), so the selection-dependent rows built by
    /// `sequence_context_menu_items` below always take the "nothing selected" branch here rather than
    /// reading a stale/wrong selection.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, SequenceSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        _interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        let live = sequence_host_snapshot_from_children(doc.snapshot, &doc.children)
            .map_err(|error| semio_plugin::PluginAssemblyError::new("sequence.child-content", format!("{error:?}")))?;
        let config = main::config::current(cfg);
        let transient = script::transient::current(transient);
        let labels = sequence_play_labels(view_state);
        match body_key {
            SEQUENCE_PLAY_BODY_MAIN => main::render(&live, &config, view_state.locale),
            SEQUENCE_PLAY_BODY_SCRIPT => script::render(&live, &transient, view_state.locale),
            SEQUENCE_PLAY_BODY_COMPILED => compiled::render(&live, view_state.locale),
            SEQUENCE_PLAY_BODY_ARTIFACT => document_panel::render(&live, labels, &semio_plugin::TreeWindows::for_body(view_state, SEQUENCE_PLAY_BODY_ARTIFACT)),
            SEQUENCE_PLAY_BODY_CATALOGUE => catalogue_panel::render(&live, labels, &semio_plugin::TreeWindows::for_body(view_state, SEQUENCE_PLAY_BODY_CATALOGUE)),
            SEQUENCE_PLAY_BODY_INSPECTOR => inspection_panel::render(&live, &[], labels),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "sequence diagnostic admission failed")),
        }.map(semio_plugin::built_to_component_tree)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn context_menu(request: &ContextMenuRequest, _doc: &ArtifactView<'_, SequenceSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        sequence_context_menu_items(registry, view_state, &crate::editor::sequence::modes::edit::windows::main::config::current(_cfg).orientation, request.surface.as_ref(), &[])
    }
}

/// 🗂️ Grouped disclosure: `run`/`stop`/`addStep` stay top-level (the most frequent verbs);
/// `reorganize` folds into the `transform` group and a single-node hit's `setStepCollapsed` folds
/// into the `selection` group; `deleteSelection` stays a direct destructive item last —
/// `organize_context_menu` (applied automatically at the `VcsArtifactApp::context_menu` funnel)
/// sorts the groups into `RIBBON_PARENT_CATEGORIES` order and inserts the pre-destructive separator
/// itself. Factored out of `ArtifactApp::context_menu` (which carries no `InteractionView` — ticket
/// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM) so a test can exercise the selection-dependent
/// rows directly with a real `selected` slice, matching `space`'s own precedent.
pub fn sequence_context_menu_items(registry: &AppActionRegistry, view_state: &semio_plugin::ViewModel, orientation: &str, surface: Option<&semio_plugin::ContextMenuSurfaceTarget>, selected: &[String]) -> Vec<ContextMenuItemSpec> {
    use semio_plugin::{node_graph_delete_selection_spec, selection_domains_from_surface, Menu, NodeGraphDeleteDispatch};
    let is_de = view_state.locale == semio_ui_locale::Locale::De;

    let (nodes, edges) = selection_domains_from_surface(surface, selected, &[]);

    let mut menu = Menu::of(registry, view_state).action("run").action("stop").command("addStep").group("transform", |m| m.command_args("reorganize", semio_framework_value::DslValue::object([("orientation".to_string(), semio_framework_value::DslValue::String(orientation.to_string()))])));

    if nodes.len() == 1 {
        let id = nodes[0].clone();
        menu = menu.group("selection", |m| {
            m.item(ContextMenuItemSpec {
                id: "setStepCollapsed".into(),
                label: Some(if is_de { "Schritt einklappen".into() } else { "Toggle Collapsed".into() }),
                icon: Some("chevrons-up-down".into()),
                action: Some("setStepCollapsed".into()),
                args: Some(json::to_dsl_value(&json!({ "id": id }))),
                ..Default::default()
            })
        });
    }

    menu.item(node_graph_delete_selection_spec(semio_plugin::delete_selection().resolve(view_state.terminology, view_state.locale), view_state, &nodes, &edges, NodeGraphDeleteDispatch::Direct)).build()
}
//#endregion 🔖️SequencePlayApp

//#region 🔖️Manifest
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own
/// `definition()`. Only the leaf action/keybinding declarations (which have no dedicated `_def`
/// passthrough) are written out inline.
pub fn create_sequence_app() -> AppDefinition {
    Editor::builder(crate::SEQUENCE_DIALECT)
            .document(["semio", "sequence"])
            .artifact_kind(crate::artifact_kind())
            .icon_id("sequence")
            .mode_def(edit::definition())
            .default_mode_id(edit::SEQUENCE_PLAY_MODE_EDIT)
            .window_kind_def(main::definition())
            .window_kind_def(script::definition())
            .window_kind_def(compiled::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .command(CommandDefinition::bounded_catalog("addStep", LocalizedLabel::native("Add Step", "Schritt hinzufügen"), "document", ActionKind::Mutation))
            .mutation("addStepToSlot", LocalizedLabel::native("Add Step To Slot", "Schritt zu Slot hinzufügen"))
            .mutation("addStepDropped", LocalizedLabel::native("Add Step Dropped", "Schritt per Ablegen hinzufügen"))
            .action_audience("addStepDropped", semio_plugin::CapabilityAudience::Input)
            .mutation_command("removeStep", LocalizedLabel::native("Remove Step", "Schritt entfernen"), "document")
            .action_destructive("removeStep")
            .mutation_command("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "document")
            .action_destructive("deleteSelection")
            .mutation_command("moveStep", LocalizedLabel::native("Move Step", "Schritt verschieben"), "document")
            .mutation_command("connectSteps", LocalizedLabel::native("Connect Steps", "Schritte verbinden"), "document")
            .mutation_command("disconnectSteps", LocalizedLabel::native("Disconnect Steps", "Schritte trennen"), "document")
            .mutation_command("setStepParams", LocalizedLabel::native("Set Step Params", "Schrittparameter festlegen"), "document")
            .mutation_command("setStepCollapsed", LocalizedLabel::native("Set Step Collapsed", "Schritt einklappen"), "document")
            .command(CommandDefinition::new("reorganize", LocalizedLabel::native("Reorganize", "Neu anordnen"), "document", "rotate-cw", ActionKind::Mutation))
            .mutation("nodeGraphEdit", LocalizedLabel::native("Node Graph Edit", "Knotengraph bearbeiten"))
            .view_action("setViewport", LocalizedLabel::native("Node Graph Viewport", "Knotengraph-Ansicht"))
            .view_action("setOrientation", LocalizedLabel::native("Set Orientation", "Ausrichtung festlegen"))
            .view_command("run", LocalizedLabel::native("Run", "Ausführen"), "play")
            .view_command("stop", LocalizedLabel::native("Stop", "Stopp"), "play")
            .mutation_command("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document")
            .action_destructive("setActiveExample")
            .view_command("exportSequence", LocalizedLabel::native("Export Sequence…", "Sequenz exportieren…"), "download")
            .view_command("loadSequenceRequest", LocalizedLabel::native("Open File…", "Datei öffnen…"), "upload")
            .mutation("importSequenceFile", LocalizedLabel::native("Import Sequence File", "Sequenzdatei importieren"))
            .action_destructive("importSequenceFile")
            .command_args("exportSequence", vec![ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), crate::standards::v1::subsets::any::io::exchange::Format::ALL.iter().map(|format| { let (en, de) = format.labels(); ActionArgOption::new(format.extension(), LocalizedLabel::native(en, de)) }).collect()).default_value(&"csv")])
            .command_args("importSequenceFile", ActionArgDef::file_drop(&SEQUENCE_IMPORT_EXTENSIONS, SEQUENCE_FILE_RAW_BYTES))
            .command_args("reorganize", vec![
                ActionArgDef::select("orientation", LocalizedLabel::native("Orientation", "Ausrichtung"), vec![
                    ActionArgOption::new("leftRight", LocalizedLabel::native("Left to Right", "Links nach rechts")),
                    ActionArgOption::new("topBottom", LocalizedLabel::native("Top to Bottom", "Oben nach unten")),
                ]).default_value(&"leftRight"),
            ])
            .command_args("addStep", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Art"), vec![
                    ActionArgOption::new("state.set", LocalizedLabel::native("Set State", "Zustand setzen")),
                    ActionArgOption::new("log.print", LocalizedLabel::native("Print", "Ausgeben")),
                    ActionArgOption::new("control.if", LocalizedLabel::native("If", "Wenn")),
                    ActionArgOption::new("control.while", LocalizedLabel::native("While", "Solange")),
                    ActionArgOption::new("math.add", LocalizedLabel::native("Add", "Addieren")),
                ]).default_value(&"log.print"),
            ])
            .action_args("setOrientation", vec![
                ActionArgDef::select("orientation", LocalizedLabel::native("Orientation", "Ausrichtung"), vec![
                    ActionArgOption::new("leftRight", LocalizedLabel::native("Left to Right", "Links nach rechts")),
                    ActionArgOption::new("topBottom", LocalizedLabel::native("Top to Bottom", "Oben nach unten")),
                ]).required(),
            ])
            .action_interactive_job("exportSequence", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("loadSequenceRequest", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("importSequenceFile", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("exportSequence", LocalizedLabel::native("Writes the whole sequence to a downloaded file in the chosen format and names anything the format cannot hold.", "Schreibt die ganze Sequenz im gewählten Format in eine heruntergeladene Datei und nennt alles, was das Format nicht fassen kann."))
            .action_describe("loadSequenceRequest", LocalizedLabel::native("Opens the host's file picker for a sequence file, which then replaces the sequence.", "Öffnet die Dateiauswahl des Hosts für eine Sequenzdatei, die dann die Sequenz ersetzt."))
            .action_describe("importSequenceFile", LocalizedLabel::native("Replaces the sequence with the content of a csv, tsv, xlsx, Markdown, JSON or text file as one undoable edit.", "Ersetzt die Sequenz durch den Inhalt einer CSV-, TSV-, XLSX-, Markdown-, JSON- oder Textdatei als eine rückgängig machbare Änderung."))
            .action_interactive_job("addStep", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("addStepToSlot", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("addStepDropped", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("removeStep", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("moveStep", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("connectSteps", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("disconnectSteps", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("setStepParams", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("setStepCollapsed", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("reorganize", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("nodeGraphEdit", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("setOrientation", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("run", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("stop", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("setViewport", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", semio_plugin::InteractiveJobClassification::Migrated)
            .command_args("setActiveExample", vec![
                ActionArgDef::select("exampleId", LocalizedLabel::native("Example", "Beispiel"), vec![ActionArgOption::new(crate::examples::demo::ID, crate::examples::demo::label())])
                    .required()
                    .default_value(&crate::examples::demo::ID),
            ])
            .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .interaction(InteractionDefinition {
                id: SEQUENCE_INTERACTION_STEPS.into(),
                label: LocalizedLabel::native("Steps", "Schritte"),
                granularities: vec![GranularityDefinition { id: SEQUENCE_INTERACTION_GRANULARITY.into(), label: LocalizedLabel::native("Step", "Schritt"), icon_id: "box".into() }],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec::default(),
                selection: SelectionSpec {
                    modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                    methods: vec![SelectionMethod::Pick],
                    merges: vec![MergeMode::Replace],
                    transitive: false,
                    broadcast: true,
                },
            })
            .window_kind_interactions(main::SEQUENCE_PLAY_WINDOW_MAIN, vec![InteractionRef::new(SEQUENCE_INTERACTION_STEPS)])
            .window_kind_action_refs(main::SEQUENCE_PLAY_WINDOW_MAIN, vec![
                "nodeGraphEdit".into(), "setOrientation".into(), "setViewport".into(),
            ])
            .io(sequence_io())
            .action_describe("reorganize", LocalizedLabel::native("Lays out every step of the sequence automatically along the window's flow direction, overwriting their manual positions.", "Ordnet alle Schritte der Sequenz automatisch entlang der Flussrichtung des Fensters an und überschreibt ihre manuellen Positionen."))
            .action_describe("setOrientation", LocalizedLabel::native("Sets the flow direction (such as left to right or top to bottom) that Reorganize lays the steps out along; only the window's setting changes.", "Legt die Flussrichtung fest (etwa links nach rechts oder oben nach unten), entlang der Neu anordnen die Schritte auslegt; nur die Einstellung des Fensters ändert sich."))
            .action_describe("run", LocalizedLabel::native("Runs the sequence's compiled path once from its first step; the document is not changed.", "Führt den kompilierten Pfad der Sequenz einmal ab dem ersten Schritt aus; das Dokument ändert sich nicht."))
            .action_describe("stop", LocalizedLabel::native("Stops a running sequence; the document is not changed.", "Hält eine laufende Sequenz an; das Dokument ändert sich nicht."))
            .action_describe("addStep", LocalizedLabel::native("Adds a new step of the given kind to the sequence canvas at x, y.", "Fügt der Sequenzfläche an x, y einen neuen Schritt der angegebenen Art hinzu."))
            .action_describe("addStepToSlot", LocalizedLabel::native("Adds a new step of the given kind into a named slot of an owner step (such as the body of a loop) at x, y.", "Fügt einen neuen Schritt der angegebenen Art an x, y in einen benannten Slot eines Besitzerschritts ein (etwa den Rumpf einer Schleife)."))
            .action_describe("removeStep", LocalizedLabel::native("Removes one step by id from the sequence together with the flow edges attached to it.", "Entfernt einen Schritt anhand seiner Id samt der angeschlossenen Flusskanten aus der Sequenz."))
            .action_describe("deleteSelection", LocalizedLabel::native("Removes every currently selected step from the sequence together with their flow edges.", "Entfernt alle aktuell ausgewählten Schritte samt ihrer Flusskanten aus der Sequenz."))
            .action_describe("moveStep", LocalizedLabel::native("Moves one step to an absolute position x, y on the sequence canvas.", "Verschiebt einen Schritt an die absolute Position x, y der Sequenzfläche."))
            .action_describe("connectSteps", LocalizedLabel::native("Adds a flow edge from one step to another, so the second runs after the first.", "Fügt eine Flusskante von einem Schritt zu einem anderen hinzu, sodass der zweite nach dem ersten läuft."))
            .action_describe("disconnectSteps", LocalizedLabel::native("Removes the flow edge between two steps, so they no longer run in that order.", "Entfernt die Flusskante zwischen zwei Schritten, sodass sie nicht mehr in dieser Reihenfolge laufen."))
            .action_describe("setStepParams", LocalizedLabel::native("Replaces the parameters of one step with the given name-to-value map.", "Ersetzt die Parameter eines Schritts durch die angegebene Zuordnung von Namen zu Werten."))
            .action_describe("setStepCollapsed", LocalizedLabel::native("Collapses or expands one step on the canvas, hiding or showing its nested steps.", "Klappt einen Schritt auf der Fläche ein oder aus und verbirgt oder zeigt seine verschachtelten Schritte."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole sequence with the bundled demo sequence; any other example id changes nothing.", "Ersetzt die gesamte Sequenz durch die mitgelieferte Demo-Sequenz; jede andere Beispiel-Id ändert nichts."))
            .action_audience("nodeGraphEdit", semio_plugin::CapabilityAudience::Input)
            .action_audience("setViewport", semio_plugin::CapabilityAudience::Chrome)
            .action_destructive("reorganize")
            .build_definition()
}
//#endregion 🔖️Manifest
