//! 🧾️ The editor's commands, their action ids, publication lanes and the retained job that runs one of them.

use super::*;
use crate::schema::mutations::move_placements::MovePlacements;

//#region 🔖️Command
/// ✏️ One variant per intent; keyboard variants of one intent share a variant and differ by action id.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Nest3dEditorCommand {
    #[dsl(key = "add-part")]
    AddPart { id: String, label: Option<String>, width: f64, depth: f64, height: f64, quantity: u64, mass: f64 },
    #[dsl(key = "delete-part")]
    DeletePart { id: String },
    #[dsl(key = "change-part")]
    ChangePart { id: String, field: String, value: String },
    #[dsl(key = "add-container")]
    AddContainer { id: String, label: Option<String>, width: f64, depth: f64, height: f64, quantity: u64, cost: f64 },
    #[dsl(key = "delete-container")]
    DeleteContainer { id: String },
    #[dsl(key = "change-container")]
    ChangeContainer { id: String, field: String, value: String },
    #[dsl(key = "add-obstacle")]
    AddObstacle { id: String, value: String },
    #[dsl(key = "change-obstacle")]
    ChangeObstacle { id: String, obstacle: String, field: String, value: String },
    #[dsl(key = "delete-obstacle")]
    DeleteObstacle { id: String, value: String },
    #[dsl(key = "change-rules")]
    ChangeRules { field: String, value: String },
    #[dsl(key = "place-waiting")]
    PlaceWaiting { key: String, value: String },
    #[dsl(key = "move-placements")]
    MovePlacements { keys: Vec<String>, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "translate-selection")]
    TranslateSelection { ids: Vec<String>, dx: f64, dy: f64, dz: f64, phase: Option<String>, reason: Option<String> },
    #[dsl(key = "rotate-selection")]
    RotateSelection { ids: Vec<String>, ax: f64, ay: f64, az: f64, angle: f64, phase: Option<String>, reason: Option<String> },
    #[dsl(key = "nudge")]
    Nudge { direction: String, far: bool },
    #[dsl(key = "rotate-placements")]
    RotatePlacements { keys: Vec<String>, degrees: f64, axis: String },
    #[dsl(key = "rotate-quarter")]
    RotateQuarter { turn: String },
    #[dsl(key = "mirror")]
    Mirror { keys: Vec<String>, axis: String },
    #[dsl(key = "align")]
    Align { edge: String },
    #[dsl(key = "distribute")]
    Distribute { axis: String },
    #[dsl(key = "compact")]
    Compact { keys: Vec<String> },
    #[dsl(key = "fill-remaining")]
    FillRemaining,
    #[dsl(key = "duplicate")]
    Duplicate { keys: Vec<String> },
    #[dsl(key = "unplace")]
    Unplace { keys: Vec<String> },
    #[dsl(key = "pin")]
    Pin { keys: Vec<String> },
    #[dsl(key = "unpin")]
    Unpin { keys: Vec<String> },
    #[dsl(key = "pin-all")]
    PinAll,
    #[dsl(key = "unpin-all")]
    UnpinAll,
    #[dsl(key = "clear-unpinned")]
    ClearUnpinned,
    #[dsl(key = "select-step")]
    SelectStep { forward: bool },
    #[dsl(key = "toggle-setting")]
    ToggleSetting { setting: String },
    #[dsl(key = "set-tool")]
    SetTool { tool: String },
    #[dsl(key = "toggle-hold")]
    ToggleHold,
    #[dsl(key = "measure")]
    Measure { ax: f64, ay: f64, az: f64, bx: f64, by: f64, bz: f64 },
    #[dsl(key = "measure-selection")]
    MeasureSelection,
    #[dsl(key = "cancel-gesture")]
    CancelGesture,
    #[dsl(key = "set-camera")]
    SetCamera { position: Vec<f64>, target: Vec<f64> },
    #[dsl(key = "orbit")]
    Orbit { step: String },
    #[dsl(key = "section")]
    Section { step: String },
    #[dsl(key = "load-step")]
    LoadStep { step: String, value: u64 },
    #[dsl(key = "set-waiting-page")]
    SetWaitingPage { value: u64 },
    #[dsl(key = "import-document")]
    ImportDocument { format: String, content: String, id: String, quantity: u64, scale: f64 },
    #[dsl(key = "import-target")]
    ImportTarget { format: String, content: String, id: String, quantity: u64, scale: f64 },
    #[dsl(key = "export-document")]
    ExportDocument { format: String, language: String },
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    #[dsl(key = "nest-start")]
    NestStart,
}

impl protocol::OpBinary for Nest3dEditorCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = NEST_3D_RETAINED_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🪪️ The action id one command dispatches as; an unknown keyboard direction falls back to the first id of its family and is refused by dispatch.
pub fn nest3d_command_id(command: &Nest3dEditorCommand) -> &'static str {
    use Nest3dEditorCommand as C;
    match command {
        C::AddPart { .. } => "add-part",
        C::DeletePart { .. } => "delete-part",
        C::ChangePart { .. } => "change-part",
        C::AddContainer { .. } => "add-container",
        C::DeleteContainer { .. } => "delete-container",
        C::ChangeContainer { .. } => "change-container",
        C::AddObstacle { .. } => "add-obstacle",
        C::ChangeObstacle { .. } => "change-obstacle",
        C::DeleteObstacle { .. } => "delete-obstacle",
        C::ChangeRules { .. } => "change-rules",
        C::PlaceWaiting { .. } => "place-waiting",
        C::MovePlacements { .. } => "move-placements",
        C::TranslateSelection { .. } => "translateSelection",
        C::RotateSelection { .. } => "rotateSelection",
        C::Nudge { direction, far: false } if direction == "left" => "nudge-left",
        C::Nudge { direction, far: true } if direction == "left" => "nudge-left-far",
        C::Nudge { direction, far: false } if direction == "right" => "nudge-right",
        C::Nudge { direction, far: true } if direction == "right" => "nudge-right-far",
        C::Nudge { direction, far: false } if direction == "back" => "nudge-back",
        C::Nudge { direction, far: true } if direction == "back" => "nudge-back-far",
        C::Nudge { direction, far: false } if direction == "front" => "nudge-front",
        C::Nudge { direction, far: true } if direction == "front" => "nudge-front-far",
        C::Nudge { direction, far: false } if direction == "up" => "nudge-up",
        C::Nudge { direction, far: true } if direction == "up" => "nudge-up-far",
        C::Nudge { direction, far: false } if direction == "down" => "nudge-down",
        C::Nudge { direction, far: true } if direction == "down" => "nudge-down-far",
        C::RotatePlacements { .. } => "rotate-placements",
        C::RotateQuarter { turn } if turn == "left" => "rotate-left",
        C::RotateQuarter { turn } if turn == "right" => "rotate-right",
        C::RotateQuarter { turn } if turn == "tip" => "rotate-tip",
        C::Mirror { .. } => "mirror",
        C::Align { edge } if edge == "left" => "align-left",
        C::Align { edge } if edge == "right" => "align-right",
        C::Align { edge } if edge == "front" => "align-front",
        C::Align { edge } if edge == "back" => "align-back",
        C::Align { edge } if edge == "bottom" => "align-bottom",
        C::Align { edge } if edge == "top" => "align-top",
        C::Align { edge } if edge == "centre-x" => "align-centre-x",
        C::Align { edge } if edge == "centre-y" => "align-centre-y",
        C::Distribute { axis } if axis == "x" => "distribute-x",
        C::Distribute { axis } if axis == "y" => "distribute-y",
        C::Distribute { axis } if axis == "z" => "distribute-z",
        C::Compact { .. } => "compact",
        C::FillRemaining => "fill-remaining",
        C::Duplicate { .. } => "duplicate",
        C::Unplace { .. } => "unplace",
        C::Pin { .. } => "pin",
        C::Unpin { .. } => "unpin",
        C::PinAll => "pin-all",
        C::UnpinAll => "unpin-all",
        C::ClearUnpinned => "clear-unpinned",
        C::SelectStep { forward: true } => "select-next",
        C::SelectStep { forward: false } => "select-previous",
        C::ToggleSetting { setting } if setting == "pin-on-drop" => "toggle-pin-on-drop",
        C::ToggleSetting { setting } if setting == "snapping" => "toggle-snapping",
        C::ToggleSetting { setting } if setting == "labels" => "toggle-labels",
        C::SetTool { tool } if tool == "transform" => "tool-transform",
        C::SetTool { tool } if tool == "measure" => "tool-measure",
        C::ToggleHold => "toggle-hold",
        C::Measure { .. } => "measure",
        C::MeasureSelection => "measure-selection",
        C::CancelGesture => "cancel-gesture",
        C::SetCamera { .. } => "setCamera",
        C::Orbit { step } if step == "left" => "orbit-left",
        C::Orbit { step } if step == "right" => "orbit-right",
        C::Orbit { step } if step == "up" => "orbit-up",
        C::Orbit { step } if step == "down" => "orbit-down",
        C::Orbit { step } if step == "in" => "zoom-in",
        C::Orbit { step } if step == "out" => "zoom-out",
        C::Orbit { step } if step == "frame" => "frame-all",
        C::Section { step } if step == "x" => "section-x",
        C::Section { step } if step == "y" => "section-y",
        C::Section { step } if step == "z" => "section-z",
        C::Section { step } if step == "forward" => "section-forward",
        C::Section { step } if step == "back" => "section-back",
        C::Section { step } if step == "off" => "section-off",
        C::LoadStep { step, .. } if step == "next" => "load-step-next",
        C::LoadStep { step, .. } if step == "previous" => "load-step-previous",
        C::LoadStep { step, .. } if step == "all" => "load-step-all",
        C::LoadStep { step, .. } if step == "set" => "set-load-step",
        C::SetWaitingPage { .. } => "set-waiting-page",
        C::ImportDocument { .. } => "import-document",
        C::ImportTarget { .. } => "import-target",
        C::ExportDocument { .. } => "export-document",
        C::SetActiveExample { .. } => "setActiveExample",
        C::NestStart => "nest-start",
        C::Nudge { .. } => "nudge-left",
        C::RotateQuarter { .. } => "rotate-left",
        C::Align { .. } => "align-left",
        C::Distribute { .. } => "distribute-x",
        C::ToggleSetting { .. } => "toggle-labels",
        C::SetTool { .. } => "tool-transform",
        C::Orbit { .. } => "frame-all",
        C::Section { .. } => "section-off",
        C::LoadStep { .. } => "load-step-all",
    }
}
//#endregion 🔖️Command

//#region 🧵️Retained
/// 🧵️ Every verb a pane may dispatch.
pub const NEST_3D_RETAINED_TOOL_IDS: &[&str] = &[
    "add-part",
    "delete-part",
    "change-part",
    "add-container",
    "delete-container",
    "change-container",
    "add-obstacle",
    "change-obstacle",
    "delete-obstacle",
    "change-rules",
    "place-waiting",
    "move-placements",
    "translateSelection",
    "rotateSelection",
    "nudge-left",
    "nudge-left-far",
    "nudge-right",
    "nudge-right-far",
    "nudge-back",
    "nudge-back-far",
    "nudge-front",
    "nudge-front-far",
    "nudge-up",
    "nudge-up-far",
    "nudge-down",
    "nudge-down-far",
    "rotate-placements",
    "rotate-left",
    "rotate-right",
    "rotate-tip",
    "mirror",
    "align-left",
    "align-right",
    "align-front",
    "align-back",
    "align-bottom",
    "align-top",
    "align-centre-x",
    "align-centre-y",
    "distribute-x",
    "distribute-y",
    "distribute-z",
    "compact",
    "fill-remaining",
    "duplicate",
    "unplace",
    "pin",
    "unpin",
    "pin-all",
    "unpin-all",
    "clear-unpinned",
    "select-next",
    "select-previous",
    "toggle-pin-on-drop",
    "toggle-snapping",
    "toggle-labels",
    "tool-transform",
    "tool-measure",
    "toggle-hold",
    "measure",
    "measure-selection",
    "cancel-gesture",
    "setCamera",
    "orbit-left",
    "orbit-right",
    "orbit-up",
    "orbit-down",
    "zoom-in",
    "zoom-out",
    "frame-all",
    "section-x",
    "section-y",
    "section-z",
    "section-forward",
    "section-back",
    "section-off",
    "load-step-next",
    "load-step-previous",
    "load-step-all",
    "set-load-step",
    "set-waiting-page",
    "import-document",
    "import-target",
    "export-document",
    "setActiveExample",
    "nest-start",
];

const NEST_3D_RETAINED_PAYLOAD_SCHEMA: &str = "nest.nest3d.tool-command.v1";
/// 📥️ The largest command payload: an imported file.
pub const NEST_3D_RETAINED_RAW_BYTES: usize = 1 << 23;
/// 📬️ The largest command output: a replaced document and its inverse.
pub const NEST_3D_RETAINED_OUTPUT_BYTES: usize = 1 << 25;
const NEST_3D_RETAINED_WORK_ITEMS: usize = 4_096;

const NEST_3D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "add-part", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "delete-part", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-part", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "add-container", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "delete-container", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-container", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "add-obstacle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-obstacle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "delete-obstacle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-rules", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "place-waiting", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "move-placements", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "nudge-left", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-left-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-right", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-right-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-back", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-back-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-front", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-front-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-up", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-up-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-down", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-down-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-placements", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-left", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-right", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-tip", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "mirror", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-left", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-right", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-front", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-back", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-bottom", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-top", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-centre-x", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-centre-y", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "distribute-x", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "distribute-y", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "distribute-z", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "compact", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "fill-remaining", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicate", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "unplace", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "pin", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "unpin", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "pin-all", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "unpin-all", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "clear-unpinned", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "select-next", lanes: &[ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "select-previous", lanes: &[ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "toggle-pin-on-drop", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "toggle-snapping", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "toggle-labels", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "tool-transform", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "tool-measure", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "toggle-hold", lanes: &[ArtifactToolPublicationLane::Transient, ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "measure", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "measure-selection", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "cancel-gesture", lanes: &[ArtifactToolPublicationLane::Transient, ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "orbit-left", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "orbit-right", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "orbit-up", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "orbit-down", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "zoom-in", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "zoom-out", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "frame-all", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "section-x", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "section-y", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "section-z", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "section-forward", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "section-back", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "section-off", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "load-step-next", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "load-step-previous", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "load-step-all", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "set-load-step", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "set-waiting-page", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "import-document", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "import-target", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "export-document", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nest-start", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

/// 🗂️ The action catalogue: `(id, English, German, English description, German description)`.
pub const NEST_3D_ACTIONS: &[(&str, &str, &str, &str, &str)] = &[
    ("add-part", "Add Part", "Teil hinzufügen", "Declares a box part with id, size in millimetres, quantity and mass in kilograms.", "Legt ein quaderförmiges Teil mit Id, Maßen in Millimetern, Anzahl und Masse in Kilogramm an."),
    ("delete-part", "Delete Part", "Teil löschen", "Deletes a part together with its placed copies.", "Löscht ein Teil samt seinen platzierten Stücken."),
    ("change-part", "Change Part", "Teil ändern", "Sets one field of a part.", "Setzt ein Feld eines Teils."),
    ("add-container", "Add Container", "Behälter hinzufügen", "Declares a box container with id, inner size in millimetres, quantity and cost.", "Legt einen quaderförmigen Behälter mit Id, Innenmaßen in Millimetern, Anzahl und Kosten an."),
    ("delete-container", "Delete Container", "Behälter löschen", "Deletes a container together with the copies placed in it.", "Löscht einen Behälter samt den darin platzierten Stücken."),
    ("change-container", "Change Container", "Behälter ändern", "Sets one field of a container.", "Setzt ein Feld eines Behälters."),
    ("add-obstacle", "Add Obstacle", "Hindernis hinzufügen", "Adds one box obstacle to a container.", "Fügt einem Behälter ein quaderförmiges Hindernis hinzu."),
    ("change-obstacle", "Change Obstacle", "Hindernis ändern", "Changes one box obstacle.", "Ändert ein quaderförmiges Hindernis."),
    ("delete-obstacle", "Delete Obstacle", "Hindernis löschen", "Deletes one obstacle.", "Löscht ein Hindernis."),
    ("change-rules", "Change Rules", "Regeln ändern", "Sets one packing rule.", "Setzt eine Packregel."),
    ("move-placements", "Move Copies", "Stücke verschieben", "Moves the named or selected copies by a millimetre offset as one step.", "Verschiebt die genannten oder gewählten Stücke in einem Schritt um einen Versatz in Millimetern."),
    ("translateSelection", "Drag Selection", "Auswahl ziehen", "", ""),
    ("rotateSelection", "Turn Selection", "Auswahl drehen", "", ""),
    ("nudge-left", "Nudge Left", "Nach links schieben", "Moves the selected copies 1 mm left.", "Schiebt die gewählten Stücke 1 mm nach links."),
    ("nudge-left-far", "Nudge Left Far", "Nach links schieben weit", "Moves the selected copies 10 mm left.", "Schiebt die gewählten Stücke 10 mm nach links."),
    ("nudge-right", "Nudge Right", "Nach rechts schieben", "Moves the selected copies 1 mm right.", "Schiebt die gewählten Stücke 1 mm nach rechts."),
    ("nudge-right-far", "Nudge Right Far", "Nach rechts schieben weit", "Moves the selected copies 10 mm right.", "Schiebt die gewählten Stücke 10 mm nach rechts."),
    ("nudge-back", "Nudge Back", "Nach hinten schieben", "Moves the selected copies 1 mm back.", "Schiebt die gewählten Stücke 1 mm nach hinten."),
    ("nudge-back-far", "Nudge Back Far", "Nach hinten schieben weit", "Moves the selected copies 10 mm back.", "Schiebt die gewählten Stücke 10 mm nach hinten."),
    ("nudge-front", "Nudge Front", "Nach vorne schieben", "Moves the selected copies 1 mm front.", "Schiebt die gewählten Stücke 1 mm nach vorne."),
    ("nudge-front-far", "Nudge Front Far", "Nach vorne schieben weit", "Moves the selected copies 10 mm front.", "Schiebt die gewählten Stücke 10 mm nach vorne."),
    ("nudge-up", "Nudge Up", "Nach oben schieben", "Moves the selected copies 1 mm up.", "Schiebt die gewählten Stücke 1 mm nach oben."),
    ("nudge-up-far", "Nudge Up Far", "Nach oben schieben weit", "Moves the selected copies 10 mm up.", "Schiebt die gewählten Stücke 10 mm nach oben."),
    ("nudge-down", "Nudge Down", "Nach unten schieben", "Moves the selected copies 1 mm down.", "Schiebt die gewählten Stücke 1 mm nach unten."),
    ("nudge-down-far", "Nudge Down Far", "Nach unten schieben weit", "Moves the selected copies 10 mm down.", "Schiebt die gewählten Stücke 10 mm nach unten."),
    ("rotate-placements", "Rotate Copies", "Stücke drehen", "Turns the named or selected copies by an angle in degrees about the x, y or z axis through their centres.", "Dreht die genannten oder gewählten Stücke um einen Winkel in Grad um die x-, y- oder z-Achse durch ihre Mitte."),
    ("rotate-left", "Rotate 90° Left", "90° nach links drehen", "Rotate 90° Left for the selected copies.", "90° nach links drehen: die gewählten Stücke."),
    ("rotate-right", "Rotate 90° Right", "90° nach rechts drehen", "Rotate 90° Right for the selected copies.", "90° nach rechts drehen: die gewählten Stücke."),
    ("rotate-tip", "Tip 90°", "Um 90° kippen", "Tip 90° for the selected copies.", "Um 90° kippen: die gewählten Stücke."),
    ("mirror", "Mirror Arrangement", "Anordnung spiegeln", "Mirrors where the selected copies stand across the middle of their container.", "Spiegelt die Standorte der gewählten Stücke an der Mitte ihres Behälters."),
    ("align-left", "Align Left", "Ausrichten: links", "Lines the selected copies of each container up: left.", "Richtet die gewählten Stücke je Behälter aus: links."),
    ("align-right", "Align Right", "Ausrichten: rechts", "Lines the selected copies of each container up: right.", "Richtet die gewählten Stücke je Behälter aus: rechts."),
    ("align-front", "Align Front", "Ausrichten: vorne", "Lines the selected copies of each container up: front.", "Richtet die gewählten Stücke je Behälter aus: vorne."),
    ("align-back", "Align Back", "Ausrichten: hinten", "Lines the selected copies of each container up: back.", "Richtet die gewählten Stücke je Behälter aus: hinten."),
    ("align-bottom", "Align Bottom", "Ausrichten: unten", "Lines the selected copies of each container up: bottom.", "Richtet die gewählten Stücke je Behälter aus: unten."),
    ("align-top", "Align Top", "Ausrichten: oben", "Lines the selected copies of each container up: top.", "Richtet die gewählten Stücke je Behälter aus: oben."),
    ("align-centre-x", "Align Centres x", "Ausrichten: mittig x", "Lines the selected copies of each container up: centres x.", "Richtet die gewählten Stücke je Behälter aus: mittig x."),
    ("align-centre-y", "Align Centres y", "Ausrichten: mittig y", "Lines the selected copies of each container up: centres y.", "Richtet die gewählten Stücke je Behälter aus: mittig y."),
    ("distribute-x", "Distribute along x", "Entlang x verteilen", "Spaces at least three selected copies per container evenly along x.", "Verteilt mindestens drei gewählte Stücke je Behälter gleichmäßig entlang x."),
    ("distribute-y", "Distribute along y", "Entlang y verteilen", "Spaces at least three selected copies per container evenly along y.", "Verteilt mindestens drei gewählte Stücke je Behälter gleichmäßig entlang y."),
    ("distribute-z", "Distribute along z", "Entlang z verteilen", "Spaces at least three selected copies per container evenly along z.", "Verteilt mindestens drei gewählte Stücke je Behälter gleichmäßig entlang z."),
    ("compact", "Compact", "Verdichten", "Pushes unpinned copies towards the floor corner as far as the rules allow.", "Schiebt nicht fixierte Stücke so weit zur Bodenecke, wie die Regeln erlauben."),
    ("fill-remaining", "Place Remaining Copies", "Übrige Stücke platzieren", "Places the waiting copies around the existing layout without moving it.", "Platziert die wartenden Stücke um die bestehende Anordnung, ohne diese zu verschieben."),
    ("duplicate", "Duplicate", "Duplizieren", "Copies selected stock. Duplicates of packed copies start beside the originals.", "Kopiert ausgewählte Stücke. Kopien platzierter Stücke starten neben den Originalen."),
    ("unplace", "Unplace", "Herausnehmen", "Takes the selected copies out of their containers.", "Nimmt die gewählten Stücke aus ihren Behältern."),
    ("place-waiting", "Place waiting copy", "Wartendes Stück platzieren", "Places one waiting copy at explicit target coordinates.", "Platziert ein wartendes Stück an angegebenen Zielkoordinaten."),
    ("pin", "Pin", "Fixieren", "Pins the selected copies so no run moves them.", "Fixiert die gewählten Stücke, sodass kein Lauf sie verschiebt."),
    ("unpin", "Unpin", "Lösen", "Releases the pins of the selected copies.", "Löst die Fixierung der gewählten Stücke."),
    ("pin-all", "Pin All", "Alle fixieren", "Pins every placed copy.", "Fixiert jedes platzierte Stück."),
    ("unpin-all", "Unpin All", "Alle lösen", "Releases every pin.", "Löst jede Fixierung."),
    ("clear-unpinned", "Clear Unpinned", "Nicht fixierte entfernen", "Takes every unpinned copy out of its container.", "Nimmt jedes nicht fixierte Stück aus seinem Behälter."),
    ("select-next", "Select Next Copy", "Nächstes Stück wählen", "Selects the next stock copy, including waiting copies.", "Wählt das nächste Stück im Bestand, auch wartende Stücke."),
    ("select-previous", "Select Previous Copy", "Vorheriges Stück wählen", "Selects the previous stock copy, including waiting copies.", "Wählt das vorige Stück im Bestand, auch wartende Stücke."),
    ("toggle-pin-on-drop", "Toggle Pin on Drop", "Beim Ablegen fixieren umschalten", "Toggle Pin on Drop.", "Beim Ablegen fixieren umschalten."),
    ("toggle-snapping", "Toggle Snapping", "Einrasten umschalten", "Toggle Snapping.", "Einrasten umschalten."),
    ("toggle-labels", "Toggle Labels", "Beschriftungen umschalten", "Toggle Labels.", "Beschriftungen umschalten."),
    ("tool-transform", "Move and Rotate Tool", "Werkzeug Verschieben und Drehen", "Arms the move and rotate tool.", "Aktiviert das Werkzeug Verschieben und Drehen."),
    ("tool-measure", "Measure Tool", "Werkzeug Messen", "Arms the measure tool.", "Aktiviert das Werkzeug Messen."),
    ("toggle-hold", "Hold or Release Selection", "Auswahl halten oder loslassen", "Shows the other people which copies you are working on, until released.", "Zeigt den anderen, an welchen Stücken du arbeitest, bis du sie loslässt."),
    ("measure", "Measure Distance", "Abstand messen", "Shows the distance between two points in millimetres.", "Zeigt den Abstand zwischen zwei Punkten in Millimetern."),
    ("measure-selection", "Measure between Selection", "Zwischen Auswahl messen", "Shows the distance between the centres of the first two selected copies.", "Zeigt den Abstand zwischen den Mitten der ersten beiden gewählten Stücke."),
    ("cancel-gesture", "Cancel Gesture", "Geste abbrechen", "Releases held copies and removes the measuring tape.", "Lässt gehaltene Stücke los und entfernt das Maßband."),
    ("setCamera", "Set Camera", "Kamera setzen", "", ""),
    ("orbit-left", "Orbit Left", "Nach links drehen (Kamera)", "Orbit Left.", "Nach links drehen (Kamera)."),
    ("orbit-right", "Orbit Right", "Nach rechts drehen (Kamera)", "Orbit Right.", "Nach rechts drehen (Kamera)."),
    ("orbit-up", "Orbit Up", "Kamera heben", "Orbit Up.", "Kamera heben."),
    ("orbit-down", "Orbit Down", "Kamera senken", "Orbit Down.", "Kamera senken."),
    ("zoom-in", "Zoom In", "Vergrößern", "Zoom In.", "Vergrößern."),
    ("zoom-out", "Zoom Out", "Verkleinern", "Zoom Out.", "Verkleinern."),
    ("frame-all", "Frame All", "Alles zeigen", "Frame All.", "Alles zeigen."),
    ("section-x", "Section along x", "Schnitt entlang x", "Section along x.", "Schnitt entlang x."),
    ("section-y", "Section along y", "Schnitt entlang y", "Section along y.", "Schnitt entlang y."),
    ("section-z", "Section along z", "Schnitt entlang z", "Section along z.", "Schnitt entlang z."),
    ("section-forward", "Move Section Forward", "Schnitt vorwärts", "Move Section Forward.", "Schnitt vorwärts."),
    ("section-back", "Move Section Back", "Schnitt zurück", "Move Section Back.", "Schnitt zurück."),
    ("section-off", "Section Off", "Schnitt aus", "Section Off.", "Schnitt aus."),
    ("load-step-next", "Next Loading Step", "Nächster Ladeschritt", "Next Loading Step.", "Nächster Ladeschritt."),
    ("load-step-previous", "Previous Loading Step", "Vorheriger Ladeschritt", "Previous Loading Step.", "Vorheriger Ladeschritt."),
    ("load-step-all", "Show Whole Load", "Ganze Ladung zeigen", "Show Whole Load.", "Ganze Ladung zeigen."),
    ("set-waiting-page", "Waiting copies page", "Seite wartender Stücke", "Select a page of waiting copies.", "Seite wartender Stücke wählen."),
    ("set-load-step", "Set Loading Step", "Ladeschritt setzen", "Set Loading Step.", "Ladeschritt setzen."),
    ("import-document", "Import", "Importieren", "Replaces the document from JSON or adds a part from an STL or OBJ file.", "Ersetzt das Dokument aus JSON oder ergänzt ein Teil aus einer STL- oder OBJ-Datei."),
    ("import-target", "Import Mesh Target", "Netzziel importieren", "Adds a closed STL or OBJ mesh as a packing target.", "Fügt ein geschlossenes STL- oder OBJ-Netz als Packziel hinzu."),
    ("export-document", "Export", "Exportieren", "Downloads the layout as JSON, STL, OBJ or 3MF, the packing list as CSV, or the report.", "Lädt die Anordnung als JSON, STL, OBJ oder 3MF, die Packliste als CSV oder den Bericht herunter."),
    ("setActiveExample", "Set Active Example", "Aktives Beispiel festlegen", "Replaces the document with a bundled example.", "Ersetzt das Dokument durch ein mitgeliefertes Beispiel."),
    ("nest-start", "Start Nesting", "Verschachteln starten", "Starts the nest tool run.", "Startet den Verschachtelungslauf."),
];

fn retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(NEST_3D_RETAINED_RAW_BYTES, NEST_3D_RETAINED_WORK_ITEMS, 1, NEST_3D_RETAINED_OUTPUT_BYTES, 7_500)
}

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
struct DragBodyProjection { offset: [f64; 3], min: [f64; 3], max: [f64; 3], staged: bool }

#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
enum DragOrigin {
    Placements { placements: MovePlacements, baseline: String, geometry_source: String, child_identity: Option<u64>, child_references: Option<String>, projection: Option<Vec<DragBodyProjection>> },
    Primitive { id: String, shape: ContainerShape3d },
    Mesh { id: String, source_id: String, scale: [f64; 3], min: [f64; 3], max: [f64; 3], child_identity: Option<u64> },
}

impl DragOrigin {
    fn target(container: &Container3d, children: Option<&semio_plugin::ChildContentView>) -> Option<Self> {
        let id = container.id.clone();
        match &container.shape {
            ContainerShape3d::Box { .. } | ContainerShape3d::Cylinder { .. } => Some(Self::Primitive { id, shape: container.shape.clone() }),
            ContainerShape3d::Mesh { positions, indices, source_id, scale } => {
                use crate::schema::snapshot::{mesh_bounds, mesh_source_id};
                let (min, max) = mesh_bounds(positions)?;
                if mesh_source_id(positions, indices) != *source_id { return None; }
                Some(Self::Mesh { id, source_id: source_id.clone(), scale: *scale, min, max, child_identity: None })
            }
            ContainerShape3d::MeshChild { child, scale } => {
                let children = children?;
                let mesh = crate::viewer::nest3d::children::viewer_mesh(children, "containers", child)?;
                let (min, max) = crate::schema::snapshot::mesh_bounds(&mesh.positions)?;
                let (source_id, _) = container.shape.mesh_scale_source()?;
                Some(Self::Mesh { id, source_id, scale: *scale, min, max, child_identity: Some(children.identity_digest()) })
            }
        }
    }

    fn target_matches(&self, document: &Nest3dSnapshot, children: Option<&semio_plugin::ChildContentView>) -> bool {
        match self {
            Self::Primitive { id, shape } => document.container(id).is_some_and(|current| &current.shape == shape),
            Self::Mesh { id, source_id, scale, child_identity, .. } => {
                child_identity.is_none_or(|expected| children.is_some_and(|children| children.identity_digest() == expected))
                    && document.container(id).and_then(|current| current.shape.mesh_scale_source()).is_some_and(|(source, current)| source == *source_id && current == *scale)
            }
            Self::Placements { .. } => false,
        }
    }

    fn target_leaf(&self, document: &Nest3dSnapshot, delta: [f64; 3], children: Option<&semio_plugin::ChildContentView>, commit: bool) -> Option<Nest3dMutation> {
        use crate::schema::mutations::{resize_container::ResizeContainer, scale_mesh_container::ScaleMeshContainer};
        if !self.target_matches(document, children) { return None; }
        match self {
            Self::Primitive { id, shape } => {
                let mut current = document.container(id)?.clone();
                current.shape = resized_target(shape, delta)?;
                current.validate().ok()?;
                Some(Nest3dMutation::ResizeContainer(ResizeContainer { id: id.clone(), expected: shape.clone(), shape: current.shape }))
            }
            Self::Mesh { id, source_id, scale, min, max, child_identity } => {
                let next = std::array::from_fn(|axis| {
                    let extent = max[axis] - min[axis];
                    if delta[axis] == 0.0 { scale[axis] } else { (extent * scale[axis] + delta[axis] / UNIT) / extent }
                });
                if (0..3).any(|axis| {
                    let upper = min[axis] + (max[axis] - min[axis]) * next[axis];
                    !next[axis].is_finite() || next[axis] <= 0.0 || !upper.is_finite() || upper <= min[axis]
                }) { return None; }
                if commit && child_identity.is_some() {
                    let ContainerShape3d::MeshChild { child, .. } = &document.container(id)?.shape else { return None };
                    let mesh = crate::viewer::nest3d::children::viewer_mesh(children?, "containers", child)?;
                    if !crate::schema::snapshot::valid_mesh_geometry(&mesh.positions, &mesh.indices, next) { return None; }
                }
                Some(Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: id.clone(), expected_source_id: source_id.clone(), expected_scale: *scale, scale: next }))
            }
            Self::Placements { .. } => None,
        }
    }
}

fn target_edit_changes_shape(mutation: &Nest3dMutation) -> bool {
    match mutation {
        Nest3dMutation::ResizeContainer(change) => change.expected != change.shape,
        Nest3dMutation::ScaleMeshContainer(change) => change.expected_scale != change.scale,
        _ => false,
    }
}

/// 🧵️ A cumulative drag with one replaceable held leaf.
struct DragTool {
    verb: String,
    seed: String,
    base: String,
    transaction: Option<protocol::TransactionRef>,
    origin: Option<DragOrigin>,
    leaf: Option<Nest3dMutation>,
}

impl semio_framework_tool_machine::GestureTool for DragTool {
    type Gesture = semio_framework_tool_machine::GestureState<Nest3dMutation>;
    type Tick = (DragOrigin, Nest3dMutation);
    type Mutation = Nest3dMutation;
    const BASE_BOUND: bool = false;

    fn start(verb: &str, seed: &str, base: &str) -> Result<Self, semio_framework_tool_machine::ToolRefusal> {
        Ok(Self { verb: verb.into(), seed: seed.into(), base: base.into(), transaction: None, origin: None, leaf: None })
    }
    fn resume(gesture: &Self::Gesture) -> Result<Self, semio_framework_tool_machine::ToolRefusal> {
        use semio_framework_value::FromValue;
        let [(_, leaf)] = gesture.entries.as_slice() else { return Err(semio_framework_tool_machine::ToolRefusal::Closed) };
        let origin = DragOrigin::from_value(gesture.context.clone()).map_err(|_| semio_framework_tool_machine::ToolRefusal::Closed)?;
        Ok(Self { verb: gesture.verb.clone(), seed: gesture.authoring_seed.clone(), base: gesture.base_revision.clone(), transaction: Some(gesture.transaction.clone()), origin: Some(origin), leaf: Some(leaf.clone()) })
    }
    fn verb(&self) -> &str { &self.verb }
    fn base_revision(&self) -> &str { &self.base }
    fn abort(&mut self, _: semio_framework_tool_machine::ToolAbortReason) { self.transaction = None; self.origin = None; self.leaf = None; }
    fn send(&mut self, phase: semio_framework_tool_machine::GesturePhase, tick: Option<Self::Tick>) -> Result<semio_framework_tool_machine::ToolStep<Self::Mutation>, semio_framework_tool_machine::ToolRefusal> {
        use semio_framework_tool_machine::{GesturePhase, ToolStep};
        if let Some((origin, leaf)) = tick { self.origin.get_or_insert(origin); self.leaf = Some(leaf); }
        let Some(leaf) = self.leaf.clone() else { return Ok(ToolStep::Idle) };
        let transaction = self.transaction.clone().unwrap_or_else(|| protocol::TransactionRef::mint(&semio_framework::kernel::ActorId(self.seed.as_str().into()), &semio_framework::kernel::HybridLogicalTimestamp { actor: 0, physical_ms: 1, logical: 0 }, &format!("s.nest.nest3d@1/*#editor#{}", self.verb)));
        if phase == GesturePhase::Stream { self.transaction = Some(transaction); Ok(ToolStep::Open) }
        else { self.transaction = None; self.leaf = None; Ok(ToolStep::Committed(transaction, vec![leaf])) }
    }
    fn persist(self) -> Option<Self::Gesture> {
        use semio_framework_value::ToValue;
        Some(semio_framework_tool_machine::GestureState { states: vec!["streaming".into()], verb: self.verb, press: String::new(), authoring_seed: self.seed, base_revision: self.base, transaction: self.transaction?, entries: vec![("leaf".into(), self.leaf?)], context: self.origin?.to_value() })
    }
}

#[cfg(test)]
mod drag_tests {
    use super::*;
    use semio_framework_tool_machine::{GesturePhase, GestureTool, ToolAbortReason, ToolStep};
    use semio_framework_value::FromValue;

    #[test]
    fn target_resize_matches_shared_vectors_and_rejects_invalid_size() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🎭️modes/✏️edit/🛠️tools/🪺️nest/🧪️tests/🧫️fixtures/🔣️target-resize.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let values = |key: &str| case[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>();
            let size = values("size");
            let delta = values("delta");
            let expected = values("expected");
            let shape = if case["kind"] == "box" { ContainerShape3d::Box { width: size[0], depth: size[1], height: size[2] } } else { ContainerShape3d::Cylinder { radius: size[0], height: size[1] } };
            let shape = resized_target(&shape, [delta[0], delta[1], delta[2]]).unwrap();
            let actual = match shape { ContainerShape3d::Box { width, depth, height } => vec![width, depth, height], ContainerShape3d::Cylinder { radius, height } => vec![radius, height], _ => unreachable!() };
            assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9));
        }
        let shape = resized_target(&ContainerShape3d::Box { width: 10.0, depth: 10.0, height: 10.0 }, [-0.02, 0.0, 0.0]).unwrap();
        assert!(Container3d { id: "target".into(), shape, ..Container3d::default() }.validate().is_err());
    }

    #[test]
    fn staged_origin_keeps_its_guard_after_a_peer_places_the_copy() {
        use crate::schema::{mutations::move_placements::MovePlacements, snapshot::Placement3d};
        let staged = Placement3d { part_id: "a".into(), copy: 1, ..Default::default() };
        let origin = MovePlacements { placements: vec![staged.clone()] };
        let mut placed = staged;
        placed.container_id = "bin".into();
        let leaf = Nest3dMutation::MovePlacements(MovePlacements { placements: vec![placed.clone()] });
        let document = Nest3dSnapshot { placements: vec![placed.clone()], ..Default::default() };
        let guarded = operations::guard_changes(&document, vec![leaf], &staged_placement_keys(&origin));
        let [Nest3dMutation::ChangePlacements(batch)] = guarded.as_slice() else { panic!("expected a guard") };
        assert_eq!(batch.changes[0].expected, None);
        assert_eq!(batch.changes[0].replacement.as_ref(), Some(&placed));
    }

    #[test]
    fn drag_baseline_allows_only_pin_changes_for_entire_group() {
        use crate::schema::snapshot::Placement3d;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/drag-peer-baseline.json")).unwrap();
        let row = |v: &serde_json::Value| Placement3d { part_id: v["id"].as_str().unwrap().into(), copy: v["copy"].as_u64().unwrap() as u32, container_id: v["target"].as_str().unwrap().into(), pose: crate::schema::snapshot::Pose3d { x: v["x"].as_f64().unwrap(), ..Default::default() }, pinned: v["pinned"].as_bool().unwrap(), ..Default::default() };
        let prior = Nest3dSnapshot { placements: fixture["baseline"].as_array().unwrap().iter().map(&row).collect(), ..Default::default() };
        let grabbed = MovePlacements { placements: fixture["selected"].as_array().unwrap().iter().map(|v| Placement3d { part_id: v["id"].as_str().unwrap().into(), copy: v["copy"].as_u64().unwrap() as u32, ..Default::default() }).collect() };
        let baseline = placement_baseline_source(&grabbed, &prior);
        for case in fixture["cases"].as_array().unwrap() {
            let document = Nest3dSnapshot { placements: case["rows"].as_array().unwrap().iter().map(&row).collect(), ..Default::default() };
            assert_eq!(placement_baseline_matches(&grabbed, &baseline, &document), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn peer_reservation_change_invalidates_an_open_drag() {
        let waiting = crate::schema::snapshot::Placement3d { part_id: "part".into(), ..Default::default() };
        let key = waiting.placement_key();
        let grabbed = MovePlacements { placements: vec![waiting] };
        let mut document = Nest3dSnapshot::default();
        let available = placement_baseline_source(&grabbed, &document);
        document.waiting_reservations.push(key);
        assert!(!placement_baseline_matches(&grabbed, &available, &document));
        let reserved = placement_baseline_source(&grabbed, &document);
        document.waiting_reservations.clear();
        assert!(!placement_baseline_matches(&grabbed, &reserved, &document));
    }

    #[test]
    fn peer_shape_changes_fence_spatial_drops_but_metadata_changes_do_not() {
        use crate::schema::snapshot::{Part3d, Placement3d, Shape3d};
        let row = Placement3d { part_id: "part".into(), container_id: "target".into(), ..Default::default() };
        let grabbed = MovePlacements { placements: vec![row] };
        let mut document = Nest3dSnapshot {
            parts: vec![Part3d { id: "part".into(), quantity: 1, ..Default::default() }],
            containers: vec![Container3d { id: "target".into(), quantity: 1, ..Default::default() }],
            ..Default::default()
        };
        let source = placement_geometry_source(&grabbed, &document);
        document.parts[0].quantity += 1;
        document.containers[0].cost += 2.0;
        assert_eq!(source, placement_geometry_source(&grabbed, &document));
        document.parts[0].shape = Shape3d::Box { width: 10.0, depth: 20.0, height: 30.0 };
        assert_ne!(source, placement_geometry_source(&grabbed, &document));
        document.parts[0].shape = Shape3d::default();
        document.containers[0].shape = ContainerShape3d::Cylinder { radius: 5.0, height: 20.0 };
        assert_ne!(source, placement_geometry_source(&grabbed, &document));
    }

    #[test]
    fn linked_part_drag_keeps_captured_geometry_through_retained_tool() {
        use crate::scene::{ViewerChildMesh, ViewerChildMeshes};
        use crate::schema::snapshot::{Part3d, Placement3d, Pose3d};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json")).unwrap();
        let drag: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linked-drag.json")).unwrap();
        let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
        let mut document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: 2, shape: Shape3d::MeshChild { child: child() }, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::Box { width: 20.0, depth: 20.0, height: 20.0 }, ..Default::default() }], placements: vec![Placement3d { part_id: "part".into(), container_id: "target".into(), pose: Pose3d { x: drag["placedX"].as_f64().unwrap(), y: 1.0, z: 1.0, ..Default::default() }, ..Default::default() }], ..Default::default() };
        document.rules.gravity = false;
        let mut children = ViewerChildMeshes::default(); children.parts.insert("part".into(), ViewerChildMesh { revision: [1; 32], positions: positions.clone(), indices: indices.clone() });
        let keys = vec!["copy:part#0".into()];
        let bodies = operations::chosen_with_children(&document, &document.placements, &keys, 0, &children);
        assert_eq!(bodies.len(), 1);
        let expected: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linked-drag-projection.json")).unwrap();
        let vector = |key: &str| -> [f64; 3] { serde_json::from_value(expected[key].clone()).unwrap() };
        let projection: Vec<_> = bodies.iter().map(|body| DragBodyProjection { offset: body.offset, min: body.min, max: body.max, staged: body.staged }).collect();
        assert_eq!((projection[0].offset, projection[0].min, projection[0].max), (vector("offset"), vector("min"), vector("max")));
        let grabbed = MovePlacements { placements: bodies.into_iter().map(|body| body.row).collect() };
        let baseline = placement_baseline_source(&grabbed, &document);
        let origin = DragOrigin::Placements { placements: grabbed.clone(), baseline, geometry_source: placement_geometry_source(&grabbed, &document), child_identity: Some(42), child_references: Some(linked_reference_source(&document)), projection: Some(projection.clone()) };
        let delta = [drag["deltaX"].as_f64().unwrap(), 0.0, 0.0];
        let changes = operations::drop_from_with_children(&document, &document.placements, &keys, delta, false, false, &grabbed.placements, &children, None);
        let projected = projected_bodies(&document, &document.placements, &grabbed.placements, &projection).unwrap();
        assert_eq!(operations::drop_projected(&document, &document.placements, projected.clone(), delta, false, false, &grabbed.placements, &ViewerChildMeshes::default(), None), changes);
        let by = axis_angle([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2).unwrap();
        assert_eq!(operations::turn_projected(projected, by, true), operations::turn_with_children(&document, &document.placements, &keys, by, true, &children));
        let mut shifted = document.clone();
        shifted.containers.insert(0, Container3d { id: "earlier".into(), quantity: 1, shape: ContainerShape3d::Box { width: 30.0, depth: 20.0, height: 20.0 }, ..Default::default() });
        assert!(projected_bodies(&shifted, &shifted.placements, &grabbed.placements, &projection).is_none());
        assert!(!operations::drop_from_with_children(&shifted, &shifted.placements, &keys, delta, false, false, &grabbed.placements, &children, None).is_empty());
        let [leaf] = changes.as_slice() else { panic!("expected linked move") };
        let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), leaf.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), origin);
        let mut resumed = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, leaves) = resumed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected commit") };
        let guarded = operations::guard_changes(&document, leaves, &[]);
        let [Nest3dMutation::ChangePlacements(batch)] = guarded.as_slice() else { panic!("expected one guarded batch") };
        assert_eq!(batch.changes[0].replacement.as_ref().unwrap().pose.x, drag["expectedX"].as_f64().unwrap());
        assert_eq!(batch.changes[0].expected.as_ref(), Some(&document.placements[0]));
        let problem = crate::problem::Nest3dProblem::with_linked_meshes(&document, |slot, _| match slot { crate::problem::LinkedMeshSlot::Part => Some((positions.as_slice(), indices.as_slice())), _ => None }).unwrap();
        assert!(problem.verify(&[batch.changes[0].replacement.clone().unwrap()]).is_empty());
        let waiting_keys = vec!["copy:part#1".into()];
        let waiting = operations::chosen_with_children(&document, &document.placements, &waiting_keys, 0, &children);
        assert_eq!(waiting.len(), 1); assert!(waiting[0].staged);
        let waiting_projection = vec![DragBodyProjection { offset: waiting[0].offset, min: waiting[0].min, max: waiting[0].max, staged: true }];
        let waiting_rows = vec![waiting[0].row.clone()];
        let waiting_fast = projected_bodies(&document, &document.placements, &waiting_rows, &waiting_projection).unwrap();
        let centre = waiting[0].centre();
        let delta = [0, 1, 2].map(|i| drag["waitingCentre"][i].as_f64().unwrap() - centre[i]);
        let placed = operations::drop_from_with_children(&document, &document.placements, &waiting_keys, delta, false, false, &[], &children, None);
        assert_eq!(operations::drop_projected(&document, &document.placements, waiting_fast, delta, false, false, &waiting_rows, &ViewerChildMeshes::default(), None), placed);
        let [Nest3dMutation::MovePlacements(moved)] = placed.as_slice() else { panic!("expected waiting copy drop") };
        assert_eq!(moved.placements[0].container_id, drag["target"].as_str().unwrap());
        let guarded = operations::guard_changes(&document, placed, &[waiting[0].row.placement_key()]);
        let [Nest3dMutation::ChangePlacements(batch)] = guarded.as_slice() else { panic!("expected guarded waiting placement") };
        assert!(batch.changes[0].expected.is_none());
        let missing = ViewerChildMeshes::default();
        assert!(operations::chosen_with_children(&document, &document.placements, &keys, 0, &missing).is_empty());
    }

    #[test]
    fn target_drag_streams_from_origin_and_commits_or_cancels() {
        let container = Container3d { id: "target".into(), shape: ContainerShape3d::Box { width: 100.0, depth: 80.0, height: 60.0 }, ..Container3d::default() };
        let origin = DragOrigin::target(&container, None).unwrap();
        let document = Nest3dSnapshot { containers: vec![container], ..Default::default() };
        let leaf = origin.target_leaf(&document, [0.02, 0.0, 0.0], None, true).unwrap();
        let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), leaf.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), origin);
        let mut committed = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, leaves) = committed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one target edit") };
        assert_eq!(leaves, vec![leaf]);
        let mut cancelled = DragTool::resume(&state).unwrap();
        cancelled.abort(ToolAbortReason::Tool);
        assert!(cancelled.persist().is_none());
    }

    #[test]
    fn mesh_target_drag_holds_a_compact_absolute_edit() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🧮️problem/🧪️tests/🧫️fixtures/mesh-scale.json")).unwrap();
        let authored: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
        let expected: [f64; 3] = serde_json::from_value(fixture["scale"].clone()).unwrap();
        let positions = authored.repeat(4096);
        let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
        let shape = ContainerShape3d::Mesh { positions, indices, source_id, scale: [1.0; 3] };
        let container = Container3d { id: "target".into(), shape, ..Container3d::default() };
        let origin = DragOrigin::target(&container, None).unwrap();
        let mut document = Nest3dSnapshot { containers: vec![container], ..Default::default() };
        let initial = origin.target_leaf(&document, [0.0; 3], None, true).unwrap();
        assert!(!target_edit_changes_shape(&initial));
        assert!(origin.target_leaf(&document, [-2.0 * UNIT, 0.0, 0.0], None, true).is_none());
        let leaf = origin.target_leaf(&document, [2.0, 6.0, -2.0].map(|delta| delta * UNIT), None, true).unwrap();
        let Nest3dMutation::ScaleMeshContainer(change) = &leaf else { panic!("expected a compact mesh edit") };
        assert_eq!(change.expected_scale, [1.0; 3]);
        assert_eq!(change.scale, expected);
        let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), initial))).unwrap(), ToolStep::Open));
        let mut tool = DragTool::resume(&tool.persist().unwrap()).unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((origin.clone(), leaf.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert!(semio_framework_pack_json::to_json_string(&state.context).len() < 512);
        assert!(semio_framework_pack_json::to_json_string(&state.entries[0].1).len() < 512);
        assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), origin);
        let mut committed = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, leaves) = committed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one mesh edit") };
        assert_eq!(leaves, vec![leaf]);
        let mut cancelled = DragTool::resume(&state).unwrap();
        cancelled.abort(ToolAbortReason::Tool);
        assert!(cancelled.persist().is_none());
        let ContainerShape3d::Mesh { scale, .. } = &mut document.containers[0].shape else { unreachable!() };
        *scale = [2.0; 3];
        assert!(origin.target_leaf(&document, [0.0; 3], None, true).is_none());
    }

    #[test]
    fn streamed_drag_freezes_origin_and_commits_one_leaf() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🎭️modes/✏️edit/🛠️tools/🪺️nest/🧪️tests/🧫️fixtures/🔣️drag-pin.json")).unwrap();
        let origin: Nest3dMutation = semio_framework_pack_json::from_json_str(&fixture["events"][1]["hold"][0].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let Nest3dMutation::MovePlacements(placements) = &origin else { unreachable!() };
        let grabbed = DragOrigin::Placements { placements: placements.clone(), baseline: String::new(), geometry_source: String::new(), child_identity: None, child_references: None, projection: None };
        let moved: Nest3dMutation = semio_framework_pack_json::from_json_str(&fixture["events"][3]["commit"][0].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut tool = DragTool::start("translateSelection", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((grabbed.clone(), origin))).unwrap(), ToolStep::Open));
        let mut tool = DragTool::resume(&tool.persist().unwrap()).unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((grabbed.clone(), moved.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert_eq!(DragOrigin::from_value(state.context.clone()).unwrap(), grabbed);
        assert_eq!(state.entries.len(), 1);
        let mut tool = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, leaves) = tool.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one committed leaf") };
        assert_eq!(leaves, vec![moved]);
        let mut cancelled = DragTool::resume(&state).unwrap();
        cancelled.abort(ToolAbortReason::Tool);
        assert!(cancelled.persist().is_none());
    }
}

fn resized_target(shape: &ContainerShape3d, delta: [f64; 3]) -> Option<ContainerShape3d> {
    let [dx, dy, dz] = delta.map(|d| d / UNIT);
    match shape {
        ContainerShape3d::Box { width, depth, height } => Some(ContainerShape3d::Box { width: width + dx, depth: depth + dy, height: height + dz }),
        ContainerShape3d::Cylinder { radius, height } => Some(ContainerShape3d::Cylinder { radius: radius + (dx + dy) / 2.0, height: height + dz }),
        _ => None,
    }
}

fn drive_drag(input: &ArtifactCommandInputs<'_, EditorApp<Nest3dEditor>>, session: &Session<'_>) -> Result<Option<Outcome>, Fault> {
    use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
    use semio_framework_value::FromValue;
    let (ids, phase, reason) = match input.command {
        Nest3dEditorCommand::TranslateSelection { ids, phase, reason, .. } | Nest3dEditorCommand::RotateSelection { ids, phase, reason, .. } => (ids, phase.as_deref(), reason.as_deref()),
        _ => return Ok(None),
    };
    let phase = GesturePhase::parse(phase, reason).ok_or_else(|| refusal("nest3d.gesture.phase", "unknown gesture phase"))?;
    if phase == GesturePhase::Once { return Ok(None); }
    let Some(context) = input.context else { return Err(refusal("nest3d.gesture.context", "a streamed gesture needs a window context")) };
    let slot = context.gesture();
    let seed = &input.operation.authoring_seed;
    let verb = nest3d_command_id(input.command);
    if matches!(phase, GesturePhase::Abort(_)) {
        slot.drive::<DragTool>(None, verb, phase, None, seed)?;
        return Ok(Some(Outcome::default()));
    }
    let selected = if ids.is_empty() { session.selection } else { ids.as_slice() };
    let original = slot.open().filter(|open| open.verb == verb).and_then(|open| DragOrigin::from_value(open.context.clone()).ok());
    let target_id = if let [id] = if ids.is_empty() { session.selection } else { ids.as_slice() } { id.strip_prefix("container:") } else { None };
    if let Nest3dEditorCommand::TranslateSelection { dx, dy, dz, .. } = input.command {
        let target = match original.as_ref() {
            Some(DragOrigin::Primitive { .. } | DragOrigin::Mesh { .. }) => original.clone(),
            Some(DragOrigin::Placements { .. }) => None,
            None => target_id.and_then(|id| session.document.container(id)).and_then(|container| DragOrigin::target(container, session.children)),
        };
        if let Some(origin) = target {
            let leaf = origin.target_leaf(session.document, [*dx, *dy, *dz], session.children, phase == GesturePhase::Commit);
            let Some(leaf) = leaf.filter(|leaf| phase != GesturePhase::Commit || target_edit_changes_shape(leaf)) else {
                if phase == GesturePhase::Commit || !origin.target_matches(session.document, session.children) {
                    slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
                }
                return Ok(Some(Outcome::default()));
            };
            let committed = slot.drive::<DragTool>(None, verb, phase, Some((origin, leaf)), seed)?;
            let mut outcome = Outcome::default();
            if let Some((transaction, mutations)) = committed {
                outcome.emit = if seed.is_empty() { Emit::mutations(mutations) } else { Emit::commit_transaction(transaction, mutations) };
            }
            return Ok(Some(outcome));
        }
    }
    let rows = session.preview_rows.unwrap_or(&session.document.placements);
    if original.is_none() && operations::waiting_selection_exceeds_limit(session.document, rows, selected) {
        return Err(refusal("nest3d.gesture.selection", "Select at most 200 waiting copies for one transform / Wähle höchstens 200 wartende Exemplare für eine Transformation"));
    }
    let has_linked = session.document.parts.iter().any(|part| matches!(&part.shape, Shape3d::MeshChild { .. })) || session.document.containers.iter().any(|container| matches!(&container.shape, ContainerShape3d::MeshChild { .. }));
    let cached = matches!(original.as_ref(), Some(DragOrigin::Placements { projection: Some(_), .. }));
    let mut geometry = if has_linked && !cached { session.children.map(|children| crate::viewer::nest3d::children::capture(session.document, children)) } else { None };
    let continuing = original.is_some();
    let origin = original.unwrap_or_else(|| {
        let selected = if ids.is_empty() { session.selection } else { ids };
        let bodies = match geometry.as_ref() { Some(children) => operations::chosen_with_children(session.document, rows, selected, session.transient.waiting_page, children), None => operations::chosen_on_waiting_page(session.document, rows, selected, session.transient.waiting_page) };
        let compact = has_linked && !bodies.is_empty() && bodies.iter().all(|body| !body.staged) && session.document.containers.iter().all(|container| !matches!(&container.shape, ContainerShape3d::MeshChild { .. })) && bodies.iter().all(|body| session.document.parts.get(body.part).is_some_and(|part| matches!(&part.shape, Shape3d::MeshChild { .. })));
        let projection = compact.then(|| bodies.iter().map(|body| DragBodyProjection { offset: body.offset, min: body.min, max: body.max, staged: body.staged }).collect());
        let placements: Vec<_> = bodies.into_iter().map(|body| body.row).collect();
        let placements = MovePlacements { placements };
        let baseline = placement_baseline_source(&placements, session.document);
        let child_identity = has_linked.then(|| session.children.map(|children| children.identity_digest())).flatten();
        let child_references = has_linked.then(|| linked_reference_source(session.document));
        let geometry_source = placement_geometry_source(&placements, session.document);
        DragOrigin::Placements { placements, baseline, geometry_source, child_identity, child_references, projection }
    });
    let DragOrigin::Placements { placements: grabbed, baseline, geometry_source, child_identity, child_references, projection } = &origin else { return Ok(Some(Outcome::default())) };
    if has_linked && !continuing {
        let requested: std::collections::BTreeSet<_> = selected.iter().filter_map(|id| crate::scene::parse_key(id)).collect();
        let found: std::collections::BTreeSet<_> = grabbed.placements.iter().map(|row| row.placement_key()).collect();
        if requested != found {
            slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            return Ok(Some(clear_drag(session.transient)));
        }
    }
    let linked = has_linked;
    if (linked && child_identity.is_none()) || child_identity.is_some_and(|expected| session.children.is_none_or(|children| children.identity_digest() != expected)) || child_references.as_ref().is_some_and(|expected| !linked || linked_reference_source(session.document) != *expected) {
        slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        return Ok(Some(clear_drag(session.transient)));
    }
    if !placement_baseline_matches(grabbed, baseline, session.document)
        || (phase == GesturePhase::Commit && placement_geometry_source(grabbed, session.document) != *geometry_source)
    {
        slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        return Ok(Some(clear_drag(session.transient)));
    }
    let staged = staged_placement_keys(grabbed);
    let committed: std::collections::BTreeMap<_, _> = session.document.placements.iter().map(|row| ((row.part_id.as_str(), row.copy), row.pinned)).collect();
    let grabbed: Vec<_> = grabbed.placements.iter().filter_map(|row| {
        let pinned = committed.get(&(row.part_id.as_str(), row.copy));
        let admitted = if row.container_id.is_empty() {
            pinned.is_none() && session.document.part(&row.part_id).is_some_and(|part| row.copy < part.quantity)
        } else {
            session.document.admits(row)
        };
        admitted.then(|| crate::schema::snapshot::Placement3d { pinned: pinned.copied().unwrap_or(false), ..row.clone() })
    }).collect();
    if grabbed.is_empty() || grabbed.len() != match &origin { DragOrigin::Placements { placements, .. } => placements.placements.len(), _ => 0 } {
        slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        return Ok(Some(clear_drag(session.transient)));
    }
    let keys: Vec<String> = grabbed.iter().map(|row| crate::scene::key_id(&row.placement_key())).collect();
    let grabbed_keys: std::collections::BTreeSet<_> = grabbed.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    let mut frozen: Vec<_> = rows.iter().filter(|row| !grabbed_keys.contains(&(row.part_id.as_str(), row.copy))).cloned().collect();
    frozen.extend(grabbed.iter().filter(|row| session.document.admits(row)).cloned());
    let projected = if let Some(projection) = projection {
        if projection.len() != grabbed.len() {
            slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            return Ok(Some(clear_drag(session.transient)));
        }
        let bodies = projected_bodies(session.document, &frozen, &grabbed, projection);
        if bodies.is_none() && geometry.is_none() { geometry = session.children.map(|children| crate::viewer::nest3d::children::capture(session.document, children)); }
        bodies
    } else { None };
    let commit = phase == GesturePhase::Commit;
    let translation = if let Nest3dEditorCommand::TranslateSelection { dx, dy, dz, .. } = input.command { [*dx, *dy, *dz].map(|d| d / UNIT) } else { [0.0; 3] };
    let problem = if commit && linked { session.children.and_then(|children| crate::problem::Nest3dProblem::with_child_content(session.document, children).ok()) } else { None };
    if commit && linked && problem.is_none() {
        slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        return Ok(Some(clear_drag(session.transient)));
    }
    let changes = match input.command {
        Nest3dEditorCommand::TranslateSelection { .. } => match (projected.as_ref(), geometry.as_ref()) {
            (Some(bodies), _) => operations::drop_projected(session.document, &frozen, bodies.clone(), translation, commit && session.config.pin_on_drop, commit && session.config.snapping, &grabbed, &crate::scene::ViewerChildMeshes::default(), problem.as_ref()),
            (None, Some(children)) => operations::drop_from_with_children(session.document, &frozen, &keys, translation, commit && session.config.pin_on_drop, commit && session.config.snapping, &grabbed, children, problem.as_ref()),
            (None, None) => operations::drop_from(session.document, &frozen, &keys, translation, commit && session.config.pin_on_drop, commit && session.config.snapping, &grabbed),
        },
        Nest3dEditorCommand::RotateSelection { ax, ay, az, angle, .. } => axis_angle([*ax, *ay, *az], *angle).map_or_else(Vec::new, |by| match (projected.as_ref(), geometry.as_ref()) {
            (Some(bodies), _) => operations::turn_projected(bodies.clone(), by, true),
            (None, Some(children)) => operations::turn_with_children(session.document, &frozen, &keys, by, true, children),
            (None, None) => operations::turn(session.document, &frozen, &keys, by, true),
        }),
        _ => Vec::new(),
    };
    if let Some(problem) = problem.as_ref() {
        let changed = match changes.as_slice() { [Nest3dMutation::MovePlacements(moved)] if moved.placements.len() == grabbed.len() => &moved.placements, _ => {
            slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            return Ok(Some(clear_drag(session.transient)));
        } };
        let mut candidate: std::collections::BTreeMap<_, _> = frozen.iter().map(|row| (row.placement_key(), row.clone())).collect();
        for row in changed { candidate.insert(row.placement_key(), row.clone()); }
        let preview_conflict = !problem.verify(&candidate.into_values().collect::<Vec<_>>()).is_empty();
        let mut committed: std::collections::BTreeMap<_, _> = session.document.placements.iter().map(|row| (row.placement_key(), row.clone())).collect();
        for row in changed { committed.insert(row.placement_key(), row.clone()); }
        if preview_conflict || !problem.verify(&committed.into_values().collect::<Vec<_>>()).is_empty() {
            slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            return Ok(Some(clear_drag(session.transient)));
        }
    }
    if commit && changes.is_empty() {
        slot.drive::<DragTool>(None, verb, GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        return Ok(Some(Outcome::default()));
    }
    let mut held: Vec<_> = grabbed.into_iter().filter(|row| !commit || session.document.admits(row)).map(|mut row| {
        if row.container_id.is_empty() {
            let position = [row.pose.x + translation[0], row.pose.y + translation[1], row.pose.z + translation[2]];
            if position.iter().all(|coordinate| coordinate.is_finite()) { [row.pose.x, row.pose.y, row.pose.z] = position; }
        }
        row
    }).collect();
    if let Some(Nest3dMutation::MovePlacements(changed)) = changes.into_iter().next() {
        let slots: std::collections::BTreeMap<_, _> = held.iter().enumerate().map(|(index, row)| (row.placement_key(), index)).collect();
        for row in changed.placements {
            if let Some(index) = slots.get(&row.placement_key()) { held[*index] = row; } else { held.push(row); }
        }
    }
    let leaf = Nest3dMutation::MovePlacements(MovePlacements { placements: held });
    let committed = slot.drive::<DragTool>(None, verb, phase, Some((origin, leaf)), seed)?;
    let mut outcome = Outcome::default();
    if let Some((transaction, mutations)) = committed {
        let mutations = operations::guard_changes(session.document, mutations, &staged);
        outcome.emit = if seed.is_empty() { Emit::mutations(mutations) } else { Emit::commit_transaction(transaction, mutations) };
        outcome.transient = vec![Nest3dTransientMutation::SetGesture(SetGesture { held: Vec::new(), measure: session.transient.measure.clone() })];
        outcome.presence = vec![Nest3dPresenceMutation::SetHeld { keys: Vec::new() }];
    }
    Ok(Some(outcome))
}

fn projected_bodies(document: &Nest3dSnapshot, rows: &[crate::schema::snapshot::Placement3d], grabbed: &[crate::schema::snapshot::Placement3d], projection: &[DragBodyProjection]) -> Option<Vec<crate::scene::Body>> {
    if grabbed.len() != projection.len() { return None; }
    let bins = crate::scene::bins_for(document, rows);
    grabbed.iter().zip(projection).map(|(row, saved)| {
        let offset = if saved.staged { saved.offset } else { crate::scene::bin_of(&bins, row)?.offset };
        if offset != saved.offset { return None; }
        Some(crate::scene::Body { id: crate::scene::key_id(&row.placement_key()), part: 0, row: row.clone(), staged: saved.staged, offset, min: saved.min, max: saved.max })
    }).collect()
}

fn clear_drag(transient: &Nest3dTransient) -> Outcome {
    Outcome { transient: vec![Nest3dTransientMutation::SetGesture(SetGesture { held: Vec::new(), measure: transient.measure.clone() })], presence: vec![Nest3dPresenceMutation::SetHeld { keys: Vec::new() }], ..Outcome::default() }
}

fn linked_reference_source(document: &Nest3dSnapshot) -> String {
    let mut references = Vec::new();
    for part in &document.parts {
        if matches!(&part.shape, Shape3d::MeshChild { .. }) { references.push(("part", part.id.as_str(), crate::schema::snapshot::inventory_row_source(&part.shape))); }
    }
    for container in &document.containers {
        if matches!(&container.shape, ContainerShape3d::MeshChild { .. }) { references.push(("container", container.id.as_str(), crate::schema::snapshot::inventory_row_source(&container.shape))); }
    }
    references.sort();
    let flattened: Vec<String> = references.into_iter().flat_map(|(kind, id, source)| [kind.to_owned(), id.to_owned(), source]).collect();
    crate::schema::snapshot::inventory_row_source(&flattened)
}

fn placement_geometry_source(grabbed: &MovePlacements, document: &Nest3dSnapshot) -> String {
    use crate::schema::snapshot::{inventory_row_source, mesh_source_id, Shape3d};
    use std::collections::BTreeSet;

    let part_ids: BTreeSet<_> = grabbed.placements.iter().map(|row| row.part_id.as_str()).collect();
    let target_ids: BTreeSet<_> = grabbed.placements.iter().map(|row| row.container_id.as_str()).filter(|id| !id.is_empty()).collect();
    let parts: Vec<_> = part_ids.into_iter().map(|id| document.part(id).map(|part| match &part.shape {
        Shape3d::Mesh { positions, indices } => mesh_source_id(positions, indices),
        shape => inventory_row_source(shape),
    })).collect();
    let targets: Vec<_> = target_ids.into_iter().map(|id| document.container(id).map(|target| match &target.shape {
        ContainerShape3d::Mesh { source_id, scale, .. } => inventory_row_source(&vec![source_id.clone(), inventory_row_source(scale)]),
        shape => inventory_row_source(shape),
    })).collect();
    inventory_row_source(&vec![inventory_row_source(&parts), inventory_row_source(&targets)])
}

fn placement_baseline_source(grabbed: &MovePlacements, document: &Nest3dSnapshot) -> String {
    let keys: std::collections::BTreeSet<_> = grabbed.placements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    let mut rows: Vec<_> = document.placements.iter().filter(|row| keys.contains(&(row.part_id.as_str(), row.copy))).cloned().collect();
    for row in &mut rows { row.pinned = false; }
    rows.sort_by(|a, b| (&a.part_id, a.copy).cmp(&(&b.part_id, b.copy)));
    let reservations: Vec<_> = document.waiting_reservations.iter().filter(|key| keys.contains(&(key.part_id.as_str(), key.copy))).cloned().collect();
    use crate::schema::snapshot::inventory_row_source;
    inventory_row_source(&vec![inventory_row_source(&rows), inventory_row_source(&reservations)])
}

fn placement_baseline_matches(grabbed: &MovePlacements, baseline: &str, document: &Nest3dSnapshot) -> bool {
    placement_baseline_source(grabbed, document) == baseline
}

fn staged_placement_keys(origin: &MovePlacements) -> Vec<crate::schema::snapshot::PlacementKey> {
    origin.placements.iter().filter(|row| row.container_id.is_empty()).map(|row| row.placement_key()).collect()
}

pub(super) struct Nest3dCommandWork {
    tool_id: &'static str,
    completed: bool,
}

impl Nest3dCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, completed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Nest3dEditor>> for Nest3dCommandWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &Nest3dEditorCommand,
        _snapshot: &Nest3dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Nest3dEditor>>>,
    ) -> Option<usize> {
        (!self.completed && nest3d_command_id(command) == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Nest3dEditor>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Nest3dEditor>>, semio_framework_job::OriginalTurnFailure> {
        if self.completed || nest3d_command_id(input.command) != self.tool_id {
            return Err(refusal("nest3d.retained.route", "the bounded work rejects an undeclared or completed route").into());
        }
        if dispatch_commands::adopts_solver_pin(input.command) {
            if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "pin-source", preview: &[] });
            }
            cx.consume_fuel(1);
            input.snapshot_read.validate_current(input.snapshot, cx)?;
        }
        let original: Result<_, Fault> = (|| {
            let empty = Nest3dTransient::default();
            let transient: &Nest3dTransient = input.context.map_or(&empty, |context| context.transient.as_ref());
            let view = input.context.and_then(|context| context.view_state.as_deref());
            let selection = input.interaction.selection.get(DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
            let config = armed(input.config, view.and_then(|view| view.active_tool_id.as_deref()));
            let original_run = input.context.and_then(|context| context.original_tool_run());
            let nest_run = tools::nest::active_kind(original_run.as_ref());
            let preview = dispatch_commands::preview_for_action(input.snapshot, input.command, &config, original_run, Some(input.operation.canonical_base_revision), view.map(|view| view.locale))?;
            let session = Session {
                document: input.snapshot,
                children: input.context.map(|context| context.children.as_ref()),
                config: &config,
                transient,
                selection: &selection,
                window_id: view.and_then(|view| view.window_id.as_deref().or(view.focused_window_id.as_deref())),
                locale: view.map(|view| view.locale),
                preview_placed: tools::nest::preview_placed(original_run),
                preview_rows: preview.as_ref().and_then(tools::nest::Nest3dRunView::placement_preview),
                preview_run: preview.as_ref(),
                nest_run,
            };
            let outcome = if matches!(input.command, Nest3dEditorCommand::SetWaitingPage { .. }) && input.context.is_some_and(|context| context.gesture().open().is_some()) {
                Outcome::default()
            } else {
                match drive_drag(input, &session)? { Some(outcome) => outcome, None => dispatch(input.command, &session)? }
            };
            self.completed = true;
            Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit: outcome.emit, ephemeral: EphemeralEmit { presence: outcome.presence, transient: outcome.transient, window_transient: Vec::new() } })
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

/// 🏭️ The app-owned retained command job factory.
pub struct Nest3dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Nest3dRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: NEST_3D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Nest3dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Nest3dEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Nest3dEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        NEST_3D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: NEST_3D_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for Nest3dRetainedCommandJobFactory {
    type Owner = EditorApp<Nest3dEditor>;
    const TOOL_IDS: &'static [&'static str] = NEST_3D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = NEST_3D_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = NEST_3D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️Retained
