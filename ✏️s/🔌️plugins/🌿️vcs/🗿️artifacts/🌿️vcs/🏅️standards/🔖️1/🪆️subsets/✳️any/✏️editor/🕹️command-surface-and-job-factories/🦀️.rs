//! 🕹️ Command surface of the VCS play app: the aggregated command enum, the app type, the bounded and resumable publication contracts and the retained tool job factories. See [`super`].

use super::*;

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `VcsPlayApp::Command` — the SOLE dispatch surface for the vcs demo app's own behavior. The six
    /// history actions (undo/redo/commitCheckpoint/createAlternative/switchAlternative/checkoutCheckpoint)
    /// never reach here — `VcsArtifactApp` intercepts those itself as host mechanics, not app behavior
    /// (see `shooting_protocol::ShootingCommand`'s identical doc). Field shapes mirror each action's old
    /// JSON `args` object exactly. **Row order is the binary variant ordinal: appending is safe,
    /// reordering is a wire-format break.**
    pub enum VcsCommand for VcsSnapshot, VcsDemoMutation, VcsDemoConfig, VcsDemoConfigMutation {
        "incrementCounter" as "increment-counter" => increment_counter::IncrementCounter,
        "renameVcs" as "rename-vcs" => rename_vcs::RenameVcs,
        "changeCounter" as "change-counter" => change_counter::ChangeCounter,
        "changeStatus" as "change-status" => change_status::ChangeStatus,
        "changeNotes" as "change-notes" => change_notes::ChangeNotes,
        "textEdit" as "text-edit" => text_edit::TextEdit,
        "edit" as "edit" => edit_command::Edit,
        "noOperation" as "no-operation" => no_operation::NoOperation,
        "canvasPointerDown" as "canvas-pointer-down" => canvas_pointer_down::CanvasPointerDown,
        "canvasPointerMove" as "canvas-pointer-move" => canvas_pointer_move::CanvasPointerMove,
        "canvasPointerUp" as "canvas-pointer-up" => canvas_pointer_up::CanvasPointerUp,
        "canvasWheel" as "canvas-wheel" => canvas_wheel::CanvasWheel,
        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
        "exportFile" as "export-file" => export_file::ExportFile,
        "importFileRequest" as "import-file-request" => import_file_request::ImportFileRequest,
        "importFile" as "import-file" => import_file::ImportFile,
    }
}
//#endregion 🔖️Commands

//#region 🔖️VcsPlayApp
/// 🧪️ B1: unit struct — the former `VcsPlayApp::selected_checkpoint_ids` `RefCell` field passed through
/// `crate::editor::vcs::config::VcsDemoConfig` before becoming the framework-owned "history" interaction
/// domain (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM, see `VCS_INTERACTION_HISTORY`'s
/// doc comment); the config no longer duplicates host-owned view preferences.
#[derive(Default)]
pub struct VcsPlayApp;

//#region 🧵️RetainedCommands
pub const VCS_BOUNDED_TOOL_IDS: &[&str] = &["incrementCounter", "renameVcs", "changeCounter", "changeStatus", "changeNotes", "noOperation", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasWheel", "setActiveExample"];

pub const VCS_RESUMABLE_TOOL_IDS: &[&str] = &["textEdit", "edit"];

pub const VCS_FILE_TOOL_IDS: &[&str] = &["exportFile", "importFileRequest", "importFile"];

/// 🧱️ An opened file as one data url plus its name and the pack framing.
pub const VCS_FILE_COMMAND_RAW_BYTES: usize = VCS_FILE_PAYLOAD_BYTES + VCS_BOUNDED_RAW_BYTES;

/// 📤️ The largest publication of a file command: an exported data url or the mutations of one import.
pub const VCS_FILE_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

pub const VCS_FILE_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "exportFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importFileRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importFile", lanes: &[ArtifactToolPublicationLane::Artifact] },
];

const VCS_BOUNDED_PAYLOAD_SCHEMA: &str = "vcs.vcs.tool-command.v1";

pub const VCS_BOUNDED_RAW_BYTES: usize = 8_192;

pub const VCS_BOUNDED_WORK_ITEMS: usize = 1;

pub const VCS_EDIT_MAXIMUM_TAGS: usize = 4_096;

pub const VCS_EDIT_MAXIMUM_OUTPUT_BYTES: usize = 16_384;

pub const VCS_EDIT_MAXIMUM_WORK_ITEMS: usize = 16_400;

pub const VCS_BOUNDED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "incrementCounter", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "renameVcs", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "changeCounter", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "changeStatus", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "changeNotes", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "noOperation", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasWheel", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

pub const VCS_RESUMABLE_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] =
    &[ArtifactToolPublicationContract { tool_id: "textEdit", lanes: &[ArtifactToolPublicationLane::Artifact] }, ArtifactToolPublicationContract { tool_id: "edit", lanes: &[ArtifactToolPublicationLane::Artifact] }];

fn vcs_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(VCS_BOUNDED_RAW_BYTES, 32, 32, 16_384, 7_500)
}

pub(crate) fn vcs_file_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(VCS_FILE_COMMAND_RAW_BYTES, 32, 32, VCS_FILE_OUTPUT_BYTES, 7_500)
}

pub fn vcs_file_extent(command: &VcsCommand, _snapshot: &VcsSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    let bytes = match command {
        VcsCommand::ExportFile(payload) => payload.format.len(),
        VcsCommand::ImportFileRequest(_) => 0,
        VcsCommand::ImportFile(payload) => payload.name.len().checked_add(payload.payload.len())?,
        _ => return None,
    };
    (bytes <= VCS_FILE_COMMAND_RAW_BYTES).then_some(VCS_BOUNDED_WORK_ITEMS)
}

fn vcs_resumable_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(VCS_BOUNDED_RAW_BYTES, VCS_EDIT_MAXIMUM_WORK_ITEMS, 1, VCS_EDIT_MAXIMUM_OUTPUT_BYTES, 7_500, 1, 1)
}

pub fn vcs_bounded_extent(command: &VcsCommand, _snapshot: &VcsSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    let bytes = match command {
        VcsCommand::IncrementCounter(_) | VcsCommand::NoOperation(_) | VcsCommand::CanvasPointerDown(_) | VcsCommand::CanvasPointerUp(_) | VcsCommand::CanvasWheel(_) => 0,
        VcsCommand::CanvasPointerMove(payload) => payload.samples.len().checked_mul(2 * size_of::<f64>())?,
        VcsCommand::RenameVcs(payload) => payload.title.len(),
        VcsCommand::ChangeCounter(_) => 0,
        VcsCommand::ChangeStatus(payload) => payload.status.len(),
        VcsCommand::ChangeNotes(payload) => payload.notes.len(),
        VcsCommand::SetActiveExample(payload) if payload.example_id.len() <= 256 => 0,
        VcsCommand::SetActiveExample(_) => return None,
        VcsCommand::TextEdit(_) | VcsCommand::Edit(_) | VcsCommand::ExportFile(_) | VcsCommand::ImportFileRequest(_) | VcsCommand::ImportFile(_) => return None,
    };
    (bytes <= VCS_BOUNDED_RAW_BYTES).then_some(VCS_BOUNDED_WORK_ITEMS)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
pub fn vcs_bounded_reduce(
    command: &VcsCommand,
    snapshot: &VcsSnapshot,
    config: &VcsDemoConfig,
    history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<VcsPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<VcsDemoMutation, VcsDemoConfigMutation, NoDraftMutation>, Fault> {
    let view = context.and_then(|context| context.view_state.as_deref());
    match command {
        VcsCommand::ExportFile(payload) => return export_file::export(payload, snapshot, view),
        VcsCommand::ImportFile(payload) => return import_file::import(payload, snapshot, view),
        _ => {}
    }
    command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None })
}

pub fn vcs_edit_text(command: &VcsCommand) -> Option<&str> {
    match command {
        VcsCommand::TextEdit(payload) => Some(&payload.text),
        VcsCommand::Edit(payload) => Some(&payload.text),
        _ => None,
    }
}

pub fn vcs_edit_extent(command: &VcsCommand, snapshot: &VcsSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    let text = vcs_edit_text(command)?;
    (text.len() <= VCS_BOUNDED_RAW_BYTES && snapshot.tags.len() <= VCS_EDIT_MAXIMUM_TAGS).then_some(VCS_EDIT_MAXIMUM_WORK_ITEMS)
}

pub struct VcsBoundedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl VcsBoundedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: VCS_BOUNDED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for VcsBoundedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<VcsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<VcsPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        VCS_BOUNDED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        vcs_bounded_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: VCS_BOUNDED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for VcsBoundedCommandJobFactory {
    type Owner = EditorApp<VcsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = VCS_BOUNDED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = VCS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = VCS_BOUNDED_PUBLICATION_CONTRACTS;
}

pub struct VcsResumableCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl VcsResumableCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: VCS_RESUMABLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for VcsResumableCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<VcsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<VcsPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        VCS_BOUNDED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        vcs_resumable_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: VCS_BOUNDED_RAW_BYTES, checkpoint_resume: true);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for VcsResumableCommandJobFactory {
    type Owner = EditorApp<VcsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = VCS_RESUMABLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = VCS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = VCS_RESUMABLE_PUBLICATION_CONTRACTS;
}
pub struct VcsFileCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl VcsFileCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: VCS_FILE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for VcsFileCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<VcsPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<VcsPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        VCS_BOUNDED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        vcs_file_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: VCS_FILE_COMMAND_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for VcsFileCommandJobFactory {
    type Owner = EditorApp<VcsPlayApp>;
    const TOOL_IDS: &'static [&'static str] = VCS_FILE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = VCS_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = VCS_FILE_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️VcsPlayApp
