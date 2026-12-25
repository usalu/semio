//! 🧾️ The editor's commands, their action ids, publication lanes and the retained job that runs one of them.

use super::*;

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
    #[dsl(key = "change-rules")]
    ChangeRules { field: String, value: String },
    #[dsl(key = "move-placements")]
    MovePlacements { keys: Vec<String>, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "translate-selection")]
    TranslateSelection { ids: Vec<String>, dx: f64, dy: f64, dz: f64 },
    #[dsl(key = "rotate-selection")]
    RotateSelection { ids: Vec<String>, ax: f64, ay: f64, az: f64, angle: f64 },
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
    #[dsl(key = "import-document")]
    ImportDocument { format: String, content: String, id: String, quantity: u64, scale: f64 },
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
        C::ChangeRules { .. } => "change-rules",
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
        C::ImportDocument { .. } => "import-document",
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
    "change-rules",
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
    "import-document",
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
    ArtifactToolPublicationContract { tool_id: "change-rules", lanes: &[ArtifactToolPublicationLane::Artifact] },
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
    ArtifactToolPublicationContract { tool_id: "import-document", lanes: &[ArtifactToolPublicationLane::Artifact] },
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
    ("duplicate", "Duplicate", "Duplizieren", "Raises the quantity of the selected parts and places the new copies beside the originals.", "Erhöht die Anzahl der gewählten Teile und legt die neuen Stücke daneben."),
    ("unplace", "Unplace", "Herausnehmen", "Takes the selected copies out of their containers.", "Nimmt die gewählten Stücke aus ihren Behältern."),
    ("pin", "Pin", "Fixieren", "Pins the selected copies so no run moves them.", "Fixiert die gewählten Stücke, sodass kein Lauf sie verschiebt."),
    ("unpin", "Unpin", "Lösen", "Releases the pins of the selected copies.", "Löst die Fixierung der gewählten Stücke."),
    ("pin-all", "Pin All", "Alle fixieren", "Pins every placed copy.", "Fixiert jedes platzierte Stück."),
    ("unpin-all", "Unpin All", "Alle lösen", "Releases every pin.", "Löst jede Fixierung."),
    ("clear-unpinned", "Clear Unpinned", "Nicht fixierte entfernen", "Takes every unpinned copy out of its container.", "Nimmt jedes nicht fixierte Stück aus seinem Behälter."),
    ("select-next", "Select Next Copy", "Nächstes Stück wählen", "Selects the copy after the selected one.", "Wählt das Stück nach dem gewählten."),
    ("select-previous", "Select Previous Copy", "Vorheriges Stück wählen", "Selects the copy before the selected one.", "Wählt das Stück vor dem gewählten."),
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
    ("set-load-step", "Set Loading Step", "Ladeschritt setzen", "Set Loading Step.", "Ladeschritt setzen."),
    ("import-document", "Import", "Importieren", "Replaces the document from JSON or adds a part from an STL or OBJ file.", "Ersetzt das Dokument aus JSON oder ergänzt ein Teil aus einer STL- oder OBJ-Datei."),
    ("export-document", "Export", "Exportieren", "Downloads the layout as JSON, STL, OBJ or 3MF, the packing list as CSV, or the report.", "Lädt die Anordnung als JSON, STL, OBJ oder 3MF, die Packliste als CSV oder den Bericht herunter."),
    ("setActiveExample", "Set Active Example", "Aktives Beispiel festlegen", "Replaces the document with a bundled example.", "Ersetzt das Dokument durch ein mitgeliefertes Beispiel."),
    ("nest-start", "Start Nesting", "Verschachteln starten", "Starts the nest tool run.", "Startet den Verschachtelungslauf."),
];

fn retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(NEST_3D_RETAINED_RAW_BYTES, NEST_3D_RETAINED_WORK_ITEMS, 1, NEST_3D_RETAINED_OUTPUT_BYTES, 7_500)
}

/// 🧵️ The one bounded work step every route runs: the pure [`dispatch`].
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

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Nest3dEditor>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Nest3dEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
            if self.completed || nest3d_command_id(input.command) != self.tool_id {
                return Err(refusal("nest3d.retained.route", "the bounded work rejects an undeclared or completed route"));
            }
            let empty = Nest3dTransient::default();
            let transient: &Nest3dTransient = input.context.map_or(&empty, |context| context.transient.as_ref());
            let view = input.context.and_then(|context| context.view_state.as_deref());
            let selection = input.interaction.selection.get(DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
            let config = armed(input.config, view.and_then(|view| view.active_tool_id.as_deref()));
            let session = Session { document: input.snapshot, config: &config, transient, selection: &selection, window_id: view.and_then(|view| view.window_id.as_deref().or(view.focused_window_id.as_deref())), locale: view.map(|view| view.locale) };
            let outcome = dispatch(input.command, &session)?;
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
