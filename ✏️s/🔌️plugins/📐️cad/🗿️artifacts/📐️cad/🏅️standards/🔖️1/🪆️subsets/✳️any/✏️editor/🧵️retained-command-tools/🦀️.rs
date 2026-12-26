//! 🧵️ Retained command tools of the CAD play app: the tool ids, publication contracts, retained reduce and the command job factory. See [`super`].

use super::*;
use semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN;
use semio_s_artifact_cad_cad_kit::CadInteractionSnapshot;
use semio_s_artifact_cad_cad_kit::{artifact_store_preparation::admit_cad_snapshot, config_store_preparation::admit_cad_config};
use semio_s_artifact_cad_cad_modes::windows::config::addressed;

#[path = "➕️add-object/🦀️.rs"]
mod add_object_work;
pub(super) use add_object_work::CadAddObjectWork;

#[path = "🪆️child-edit/🦀️.rs"]
mod child_edit_work;
pub use child_edit_work::{CAD_CHILD_EDIT_AUTHORITY_REFUSED, CAD_CHILD_EDIT_CHILD_STALE, CAD_CHILD_EDIT_PANE_UNCOMPOSED, cad_child_edit_fault};
pub(super) use child_edit_work::{CadChildEditWork, ChildEditSource};

#[path = "📥️import-file/🦀️.rs"]
mod import_file_work;
pub(super) use import_file_work::CadImportFileWork;

#[path = "📂️import-picker/🦀️.rs"]
mod import_picker_work;
pub(super) use import_picker_work::CadImportPickerWork;
pub use import_picker_work::CAD_PICKER_STEP_WORK;

#[path = "📤️export/🦀️.rs"]
mod export_work;
pub(super) use export_work::CadExportWork;

//#region 🔖️PlayApp
//#region 🧵️RetainedCommands
// 🤝️ `engagementSubmit`/`engagementPossibleSelect`/`worldPointerDown`/`worldPointerUp` are admitted against the document like every object
// gesture: an interaction step that reaches its commit state lands child leaves on the panes' model children (Child)
// besides the addressed window's engagement transient (WindowTransient, design §17.4, §20.15).
const CAD_RETAINED_ARTIFACT_TOOL_IDS: &[&str] = &["dragAnnotation", "patchAnnotation", "deleteAnnotation", "renameConstructionPlane", "deleteConstructionPlane", "addNode", "renameNode", "addLayer", "renameLayer", "setLayerColor", "setLayerMaterial", "setLayerHidden", "setLayerLocked", "moveLayer", "deleteLayer", "patchCadPlayReference", "setReferenceHidden", "setReferenceLocked", "addObject", "patchObject", "patchSelection", "deleteObject", "duplicateObject", "groupSelection", "ungroupSelection", "translateSelection", "rotateSelection", "scaleSelection", "engagementSubmit", "engagementPossibleSelect", "worldPointerDown", "worldPointerUp", "worldToolPick", "applyTransformation", "hideSelection", "hideOthers", "showAll", "lockSelection", "unlockSelection", "unlockAll"];

const CAD_RETAINED_CONFIG_TOOL_IDS: &[&str] = &[
    "setConstructionPlane",
    "setCamera",
    "setProjection",
    "setProjectionParam",
    "setDislocateOption",
    "setNodeSelection",
    "setReferenceSelection",
    "referenceHover",
    "toggleSun",
    "setSunAzimuth",
    "setSunElevation",
    "setSunIntensity",
    "setContributions",
    "setActiveExample",
    "importCadFile",
    "setStandardView",
    "zoomExtents",
    "zoomSelection",
    "setDisplayMode",
    "setPickFilter",
    "setSectionPlane",
    "setSnap",
    "setGridStep",
    "isolateSelection",
    "endIsolation",
];

/// 🪆️ The tools whose emit edits existing composed pane children: each runs the ONE retained child-edit work (`importCadFile` runs it after its own file admission).
pub const CAD_RETAINED_CHILD_EDIT_TOOL_IDS: &[&str] = &["patchObject", "patchSelection", "deleteObject", "duplicateObject", "groupSelection", "ungroupSelection", "translateSelection", "rotateSelection", "scaleSelection", "engagementSubmit", "engagementPossibleSelect", "worldPointerDown", "worldPointerUp", "worldToolPick", "applyTransformation", "hideSelection", "hideOthers", "showAll", "lockSelection", "unlockSelection", "unlockAll"];

/// 🫧️ The engagement steps that commit nothing: they publish only the addressed window's transient (design §17.4).
const CAD_RETAINED_ENGAGEMENT_TOOL_IDS: &[&str] = &["startTool", "engagementInput", "engagementRepeatLast", "engagementAbort", "worldPointerMove"];

/// 📤️ The exports read the scene and hand the host a download; they touch no store.
const CAD_RETAINED_EXPORT_TOOL_IDS: &[&str] = &["saveSelected", "saveInPlay", "saveCurrent"];

/// 🔮️ The hop of a live result computes in its window's slot and hands the host the next hop; it touches no store.
const CAD_RETAINED_RESULT_TOOL_IDS: &[&str] = &["previewResult"];

pub const CAD_RETAINED_TOOL_IDS: &[&str] = &[
    "dragAnnotation",
    "patchAnnotation",
    "deleteAnnotation",
    "renameConstructionPlane",
    "deleteConstructionPlane",
    "setConstructionPlane",
    "addNode",
    "renameNode",
    "addLayer",
    "renameLayer",
    "setLayerColor",
    "setLayerMaterial",
    "setLayerHidden",
    "setLayerLocked",
    "moveLayer",
    "deleteLayer",
    "patchCadPlayReference",
    "setReferenceHidden",
    "setReferenceLocked",
    "addObject",
    "patchObject",
    "patchSelection",
    "deleteObject",
    "duplicateObject",
    "groupSelection",
    "ungroupSelection",
    "translateSelection",
    "rotateSelection",
    "scaleSelection",
    "engagementSubmit",
    "worldPointerDown",
    "worldPointerUp",
    "worldToolPick",
    "setCamera",
    "setProjection",
    "setProjectionParam",
    "setDislocateOption",
    "setNodeSelection",
    "setReferenceSelection",
    "referenceHover",
    "engagementInput",
    "engagementPossibleSelect",
    "engagementRepeatLast",
    "engagementAbort",
    "worldPointerMove",
    "previewResult",
    "toggleSun",
    "setSunAzimuth",
    "setSunElevation",
    "setSunIntensity",
    "setContributions",
    "setActiveExample",
    "loadRawRequest",
    "applyTransformation",
    "importCadFile",
    "saveSelected",
    "saveInPlay",
    "saveCurrent",
    "startTool",
    "setStandardView",
    "zoomExtents",
    "zoomSelection",
    "setDisplayMode",
    "setPickFilter",
    "setSectionPlane",
    "setSnap",
    "setGridStep",
    "isolateSelection",
    "endIsolation",
    "hideSelection",
    "hideOthers",
    "showAll",
    "lockSelection",
    "unlockSelection",
    "unlockAll",
];

pub const CAD_RETAINED_COMMAND_SCHEMA: &str = "cad.scene.tool-command.v1";

pub const CAD_RETAINED_RAW_BYTES: usize = 8_192;

pub(super) const CAD_RETAINED_WORK_ITEMS: usize = 1;

pub const CAD_RETAINED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "dragAnnotation", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "patchAnnotation", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteAnnotation", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "renameConstructionPlane", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteConstructionPlane", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setConstructionPlane", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "addNode", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "renameNode", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addLayer", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "renameLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setLayerColor", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setLayerMaterial", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setLayerHidden", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setLayerLocked", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "moveLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteLayer", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchCadPlayReference", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setReferenceHidden", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setReferenceLocked", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addObject", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "patchObject", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "patchSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "deleteObject", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "groupSelection", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "ungroupSelection", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicateObject", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "scaleSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "engagementSubmit", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldPointerUp", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldToolPick", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setProjection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setProjectionParam", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setDislocateOption", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setNodeSelection", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setReferenceSelection", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "referenceHover", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "engagementInput", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "engagementPossibleSelect", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "startTool", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "engagementRepeatLast", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "engagementAbort", lanes: &[ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "worldPointerMove", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "previewResult", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "toggleSun", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setSunAzimuth", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setSunElevation", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setSunIntensity", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "loadRawRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "applyTransformation", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "importCadFile", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "saveSelected", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "saveInPlay", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "saveCurrent", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setStandardView", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "zoomExtents", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "zoomSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setDisplayMode", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setPickFilter", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setSectionPlane", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setSnap", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setGridStep", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "isolateSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "endIsolation", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "hideSelection", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "hideOthers", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "showAll", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "lockSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "unlockSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "unlockAll", lanes: &[ArtifactToolPublicationLane::Child] },
];

/// 🧾️ The ONE execution contract every retained cad tool is admitted under. Its wire ceiling is
/// [`semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES`] because ONE of those tools —
/// `setContributions` — carries a host pack, not a gesture, and a factory declares one contract for
/// every tool it serves (`ArtifactOwnedToolJobFactory::execution_contract`), which the proof
/// catalogue must join exactly. Widening the ADMISSION does not widen what any gesture may actually
/// send: [`cad_retained_raw_bytes`] is what the payload reserves and what the wire factory refuses
/// past, per tool id.
pub(super) fn cad_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, 64, 1030, 16_384, 7_500, 64, 1)
}

/// 📏️ The raw-wire ceiling one retained tool id is admitted against — the twin of its registered
/// contract, which the wire factory and the payload builder must both honour or an admitted pack
/// is refused one layer deeper.
pub(super) fn cad_retained_raw_bytes(tool_id: &str) -> usize {
    if tool_id == "setContributions" || tool_id == "importCadFile" {
        semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES
    } else {
        CAD_RETAINED_RAW_BYTES
    }
}

pub(super) fn cad_retained_extent(command: &CadCommand, _snapshot: &CadSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    CAD_RETAINED_TOOL_IDS.contains(&command.command_id()).then_some(1)
}

/// 🧵️ One retained cad command over the operation's observed roots: the command's reducer over the dispatch context
/// the operation carries — the panes' composed model children the object writers decide against, the addressed
/// window's engagement transient in and its next state out (design §17.4, §20.15).
/// 🧾️ The document, config and dispatch context a retained command reads from the operation's observed roots.
fn cad_retained_dispatch_context<'a>(input: &ArtifactCommandInputs<'a, EditorApp<CadPlayApp>>) -> (ArtifactView<'a, CadSnapshot>, ConfigView<'a, CadConfig>, CadDispatchCtx) {
    let ArtifactCommandInputs { snapshot_owner: _, snapshot_read: _, command: _, snapshot, config, history, interaction, hover, context, operation } = *input;
    let doc = match context {
        Some(context) => ArtifactView::with_children(snapshot, history, (*context.children).clone()).bound_to_operation(operation.clone()),
        None => ArtifactView::with_operation(snapshot, history, operation.clone()),
    };
    let cfg = ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) };
    let selection = interaction.selection.get(CAD_INTERACTION_DOMAIN).cloned().unwrap_or_default();
    let hovered_ids = hover.get(CAD_INTERACTION_DOMAIN).filter(|hover| hover.channel == CadInteractionSnapshot::POINTER_CHANNEL).map(|hover| hover.ids.clone()).unwrap_or_default();
    let retained_interaction = CadInteractionSnapshot { granularity: selection.granularity.clone(), ids: selection.ids.clone(), anchor_id: selection.anchor_id, hovered_ids, peers: Vec::new() };
    let ctx = CadDispatchCtx::new(retained_interaction, context.and_then(|context| context.view_state.as_deref().cloned()), window_transient::from_snapshot(context.and_then(|context| context.window_transient.as_ref())));
    (doc, cfg, ctx)
}

fn cad_retained_reduce(input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>) -> Result<(Emit<CadMutation, CadConfigMutation, NoDraftMutation>, Option<CadWorldWindowTransient>), Fault> {
    let ArtifactCommandInputs { command, snapshot, config, .. } = *input;
    let (doc, cfg, mut ctx) = cad_retained_dispatch_context(input);
    let command_id = command.command_id();
    let emit = if CAD_RETAINED_ARTIFACT_TOOL_IDS.contains(&command_id) || CAD_RETAINED_EXPORT_TOOL_IDS.contains(&command_id) {
        admit_cad_snapshot(snapshot).map_err(Fault::from)?;
        command.dispatch(&doc, &cfg, &mut ctx)?
    } else if CAD_RETAINED_CONFIG_TOOL_IDS.contains(&command_id) {
        admit_cad_config(config).map_err(Fault::from)?;
        command.dispatch(&doc, &cfg, &mut ctx)?
    } else if CAD_RETAINED_ENGAGEMENT_TOOL_IDS.contains(&command_id) || CAD_RETAINED_RESULT_TOOL_IDS.contains(&command_id) {
        command.dispatch(&doc, &cfg, &mut ctx)?
    } else {
        return Err(Fault::from("cad-retained-route-mismatch"));
    };
    let emit = semio_s_artifact_cad_cad_kit::cad_admit_emit(snapshot, &doc.children, emit)?;
    Ok((emit, ctx.next_window_transient.take()))
}

/// 🧵️ The ONE retained work every cad tool runs ([`cad_retained_reduce`]): it completes with the addressed window's
/// next engagement transient as ephemeral local-only window state when the command changed it — a dispatch that
/// addresses no window (an agent, the palette) keeps none.
pub(super) struct CadRetainedCommandWork {
    pub(super) tool_id: &'static str,
    pub(super) consumed: bool,
}

impl ArtifactCommandWork<EditorApp<CadPlayApp>> for CadRetainedCommandWork {
    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &CadCommand, snapshot: &CadSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<CadPlayApp>>>) -> Option<usize> {
        cad_retained_extent(command, snapshot, interaction)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<CadPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<CadPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(Fault::from("cad-retained-work-repeated"));
        }
        self.consumed = true;
        let (emit, transient) = cad_retained_reduce(input)?;
        let view = input.context.and_then(|context| context.view_state.as_deref()).filter(|view| view.window_id.is_some());
        Ok(match (transient, view) {
            (Some(transient), Some(view)) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { window_transient: vec![window_transient::addressed(view, transient)?], ..Default::default() } },
            _ => ArtifactCommandWorkStep::Complete(emit),
        })
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub struct CadRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl CadRetainedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: CAD_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for CadRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<CadPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<CadPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        CAD_RETAINED_COMMAND_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        cad_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: |payload| payload.maximum_raw_bytes, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for CadRetainedCommandJobFactory {
    type Owner = EditorApp<CadPlayApp>;
    const TOOL_IDS: &'static [&'static str] = CAD_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = CAD_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = CAD_RETAINED_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️PlayApp
