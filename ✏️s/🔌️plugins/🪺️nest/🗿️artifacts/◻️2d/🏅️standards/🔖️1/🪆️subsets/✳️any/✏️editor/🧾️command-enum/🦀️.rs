//! 🧾️ The editor's commands, their action ids, publication lanes and the retained job that runs one of them.

use super::*;

//#region 🔖️Command
/// ✏️ One variant per intent; keyboard variants of one intent share a variant and differ by action id.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Nest2dEditorCommand {
    #[dsl(key = "add-part")]
    AddPart { id: String, label: Option<String>, width: f64, height: f64, quantity: u64 },
    #[dsl(key = "delete-part")]
    DeletePart { id: String },
    #[dsl(key = "change-part")]
    ChangePart { id: String, field: String, value: String },
    #[dsl(key = "add-stock")]
    AddStock { id: String, label: Option<String>, width: f64, height: f64, quantity: u64, cost: f64 },
    #[dsl(key = "delete-stock")]
    DeleteStock { id: String },
    #[dsl(key = "change-stock")]
    ChangeStock { id: String, field: String, value: String },
    #[dsl(key = "change-rules")]
    ChangeRules { field: String, value: String },
    #[dsl(key = "move-placements")]
    MovePlacements { keys: Vec<String>, dx: f64, dy: f64 },
    #[dsl(key = "nudge")]
    Nudge { direction: String, far: bool },
    #[dsl(key = "rotate-placements")]
    RotatePlacements { keys: Vec<String>, degrees: f64 },
    #[dsl(key = "rotate-quarter")]
    RotateQuarter { clockwise: bool },
    #[dsl(key = "mirror")]
    Mirror { keys: Vec<String> },
    #[dsl(key = "align")]
    Align { edge: String },
    #[dsl(key = "distribute")]
    Distribute { horizontal: bool },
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
    #[dsl(key = "measure")]
    Measure { ax: f64, ay: f64, bx: f64, by: f64 },
    #[dsl(key = "cancel-gesture")]
    CancelGesture,
    #[dsl(key = "canvasPointerDown")]
    CanvasPointerDown { x: f64, y: f64, shift: bool, command: bool },
    #[dsl(key = "canvasPointerMove")]
    CanvasPointerMove { x: f64, y: f64 },
    #[dsl(key = "canvasPointerUp")]
    CanvasPointerUp { x: f64, y: f64, cancelled: bool },
    #[dsl(key = "setCamera")]
    ChangeCamera { x: f64, y: f64, zoom: f64 },
    #[dsl(key = "import-document")]
    ImportDocument { format: String, content: String },
    #[dsl(key = "export-document")]
    ExportDocument { format: String },
    #[dsl(key = "export-report")]
    ExportReport { format: String, language: String },
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    #[dsl(key = "nest-start")]
    NestStart,
    #[dsl(key = "canvas-drag-over")]
    CanvasDragOver { x: f64, y: f64, width: f64, height: f64 },
    #[dsl(key = "canvas-drag-leave")]
    CanvasDragLeave,
    #[dsl(key = "canvas-drop")]
    CanvasDrop { x: f64, y: f64, width: f64, height: f64, data: String },
    #[dsl(key = "request-import")]
    RequestImport { format: String },
}

impl protocol::OpBinary for Nest2dEditorCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = NEST_2D_RETAINED_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🪪️ The action id one command dispatches as; an unknown keyboard direction falls back to the first id of its family and is refused by dispatch.
pub fn nest2d_command_id(command: &Nest2dEditorCommand) -> &'static str {
    match command {
        Nest2dEditorCommand::AddPart { .. } => "add-part",
        Nest2dEditorCommand::DeletePart { .. } => "delete-part",
        Nest2dEditorCommand::ChangePart { .. } => "change-part",
        Nest2dEditorCommand::AddStock { .. } => "add-stock",
        Nest2dEditorCommand::DeleteStock { .. } => "delete-stock",
        Nest2dEditorCommand::ChangeStock { .. } => "change-stock",
        Nest2dEditorCommand::ChangeRules { .. } => "change-rules",
        Nest2dEditorCommand::MovePlacements { .. } => "move-placements",
        Nest2dEditorCommand::Nudge { direction, far: false } if direction == "left" => "nudge-left",
        Nest2dEditorCommand::Nudge { direction, far: true } if direction == "left" => "nudge-left-far",
        Nest2dEditorCommand::Nudge { direction, far: false } if direction == "right" => "nudge-right",
        Nest2dEditorCommand::Nudge { direction, far: true } if direction == "right" => "nudge-right-far",
        Nest2dEditorCommand::Nudge { direction, far: false } if direction == "up" => "nudge-up",
        Nest2dEditorCommand::Nudge { direction, far: true } if direction == "up" => "nudge-up-far",
        Nest2dEditorCommand::Nudge { direction, far: false } if direction == "down" => "nudge-down",
        Nest2dEditorCommand::Nudge { direction, far: true } if direction == "down" => "nudge-down-far",
        Nest2dEditorCommand::RotatePlacements { .. } => "rotate-placements",
        Nest2dEditorCommand::RotateQuarter { clockwise: false } => "rotate-left",
        Nest2dEditorCommand::RotateQuarter { clockwise: true } => "rotate-right",
        Nest2dEditorCommand::Mirror { .. } => "mirror",
        Nest2dEditorCommand::Align { edge } if edge == "left" => "align-left",
        Nest2dEditorCommand::Align { edge } if edge == "right" => "align-right",
        Nest2dEditorCommand::Align { edge } if edge == "top" => "align-top",
        Nest2dEditorCommand::Align { edge } if edge == "bottom" => "align-bottom",
        Nest2dEditorCommand::Align { edge } if edge == "centre-x" => "align-centre-x",
        Nest2dEditorCommand::Align { edge } if edge == "centre-y" => "align-centre-y",
        Nest2dEditorCommand::Distribute { horizontal: true } => "distribute-horizontal",
        Nest2dEditorCommand::Distribute { horizontal: false } => "distribute-vertical",
        Nest2dEditorCommand::Compact { .. } => "compact",
        Nest2dEditorCommand::FillRemaining => "fill-remaining",
        Nest2dEditorCommand::Duplicate { .. } => "duplicate",
        Nest2dEditorCommand::Unplace { .. } => "unplace",
        Nest2dEditorCommand::Pin { .. } => "pin",
        Nest2dEditorCommand::Unpin { .. } => "unpin",
        Nest2dEditorCommand::PinAll => "pin-all",
        Nest2dEditorCommand::UnpinAll => "unpin-all",
        Nest2dEditorCommand::ClearUnpinned => "clear-unpinned",
        Nest2dEditorCommand::SelectStep { forward: true } => "select-next",
        Nest2dEditorCommand::SelectStep { forward: false } => "select-previous",
        Nest2dEditorCommand::ToggleSetting { setting } if setting == "pin-on-drop" => "toggle-pin-on-drop",
        Nest2dEditorCommand::ToggleSetting { setting } if setting == "snapping" => "toggle-snapping",
        Nest2dEditorCommand::ToggleSetting { setting } if setting == "labels" => "toggle-labels",
        Nest2dEditorCommand::SetTool { tool } if tool == "transform" => "tool-transform",
        Nest2dEditorCommand::SetTool { tool } if tool == "measure" => "tool-measure",
        Nest2dEditorCommand::Measure { .. } => "measure",
        Nest2dEditorCommand::CancelGesture => "cancel-gesture",
        Nest2dEditorCommand::CanvasPointerDown { .. } => "canvasPointerDown",
        Nest2dEditorCommand::CanvasPointerMove { .. } => "canvasPointerMove",
        Nest2dEditorCommand::CanvasPointerUp { .. } => "canvasPointerUp",
        Nest2dEditorCommand::ChangeCamera { .. } => "setCamera",
        Nest2dEditorCommand::ImportDocument { .. } => "import-document",
        Nest2dEditorCommand::ExportDocument { .. } => "export-document",
        Nest2dEditorCommand::ExportReport { .. } => "export-report",
        Nest2dEditorCommand::SetActiveExample { .. } => "setActiveExample",
        Nest2dEditorCommand::NestStart => "nest-start",
        Nest2dEditorCommand::CanvasDragOver { .. } => "canvasDragOver",
        Nest2dEditorCommand::CanvasDragLeave => "canvasDragLeave",
        Nest2dEditorCommand::CanvasDrop { .. } => "canvasDrop",
        Nest2dEditorCommand::RequestImport { .. } => "request-import",
        Nest2dEditorCommand::Nudge { .. } => "nudge-left",
        Nest2dEditorCommand::Align { .. } => "align-left",
        Nest2dEditorCommand::ToggleSetting { .. } => "toggle-labels",
        Nest2dEditorCommand::SetTool { .. } => "tool-transform",
    }
}
//#endregion 🔖️Command

//#region 🧵️Retained
/// 🧵️ Every verb a pane may dispatch.
pub const NEST_2D_RETAINED_TOOL_IDS: &[&str] = &[
    "add-part",
    "delete-part",
    "change-part",
    "add-stock",
    "delete-stock",
    "change-stock",
    "change-rules",
    "move-placements",
    "nudge-left",
    "nudge-left-far",
    "nudge-right",
    "nudge-right-far",
    "nudge-up",
    "nudge-up-far",
    "nudge-down",
    "nudge-down-far",
    "rotate-placements",
    "rotate-left",
    "rotate-right",
    "mirror",
    "align-left",
    "align-right",
    "align-top",
    "align-bottom",
    "align-centre-x",
    "align-centre-y",
    "distribute-horizontal",
    "distribute-vertical",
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
    "measure",
    "cancel-gesture",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "setCamera",
    "canvasDragOver",
    "canvasDragLeave",
    "canvasDrop",
    "request-import",
    "import-document",
    "export-document",
    "export-report",
    "setActiveExample",
    "nest-start",
];

const NEST_2D_RETAINED_PAYLOAD_SCHEMA: &str = "nest.nest2d.tool-command.v1";
/// 📥️ The largest command payload: an imported file.
pub const NEST_2D_RETAINED_RAW_BYTES: usize = 1 << 23;
/// 📬️ The largest command output: a replaced document and its inverse.
pub const NEST_2D_RETAINED_OUTPUT_BYTES: usize = 1 << 25;
const NEST_2D_RETAINED_WORK_ITEMS: usize = 4_096;

const NEST_2D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "add-part", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "delete-part", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-part", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "add-stock", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "delete-stock", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-stock", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "change-rules", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "move-placements", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-left", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-left-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-right", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-right-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-up", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-up-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-down", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nudge-down-far", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-placements", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-left", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "rotate-right", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "mirror", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-left", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-right", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-top", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-bottom", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-centre-x", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "align-centre-y", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "distribute-horizontal", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "distribute-vertical", lanes: &[ArtifactToolPublicationLane::Artifact] },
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
    ArtifactToolPublicationContract { tool_id: "measure", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "cancel-gesture", lanes: &[ArtifactToolPublicationLane::Transient, ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::Transient, ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::Transient, ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Transient, ArtifactToolPublicationLane::Presence] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "canvasDragOver", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "canvasDragLeave", lanes: &[ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "canvasDrop", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "request-import", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "import-document", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "export-document", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "export-report", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "nest-start", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

/// 🗂️ The action catalogue: `(id, English, German, English description, German description)`.
pub const NEST_2D_ACTIONS: &[(&str, &str, &str, &str, &str)] = &[
    ("add-part", "Add Part", "Teil hinzufügen", "Declares a rectangular part with the given id, size in millimetres and quantity.", "Legt ein rechteckiges Teil mit Id, Maßen in Millimetern und Anzahl an."),
    ("delete-part", "Delete Part", "Teil löschen", "Deletes a part together with its placed copies.", "Löscht ein Teil samt seinen platzierten Stücken."),
    ("change-part", "Change Part", "Teil ändern", "Sets one field of a part.", "Setzt ein Feld eines Teils."),
    ("add-stock", "Add Stock", "Material hinzufügen", "Declares a rectangular stock piece with the given id, size in millimetres, quantity and cost.", "Legt ein rechteckiges Materialstück mit Id, Maßen in Millimetern, Anzahl und Kosten an."),
    ("delete-stock", "Delete Stock", "Material löschen", "Deletes a stock piece together with the copies placed on it.", "Löscht ein Materialstück samt den darauf platzierten Stücken."),
    ("change-stock", "Change Stock", "Material ändern", "Sets one field of a stock piece.", "Setzt ein Feld eines Materialstücks."),
    ("change-rules", "Change Rules", "Regeln ändern", "Sets one nesting rule.", "Setzt eine Verschachtelungsregel."),
    ("move-placements", "Move Copies", "Stücke verschieben", "Shifts the named or selected copies by a millimetre offset as one step.", "Verschiebt die genannten oder gewählten Stücke in einem Schritt um einen Versatz in Millimetern."),
    ("nudge-left", "Nudge Left", "Nach links schieben", "Shifts the selected copies 1 mm left.", "Schiebt die gewählten Stücke 1 mm nach links."),
    ("nudge-left-far", "Nudge Left Far", "Nach links schieben weit", "Shifts the selected copies 10 mm left.", "Schiebt die gewählten Stücke 10 mm nach links."),
    ("nudge-right", "Nudge Right", "Nach rechts schieben", "Shifts the selected copies 1 mm right.", "Schiebt die gewählten Stücke 1 mm nach rechts."),
    ("nudge-right-far", "Nudge Right Far", "Nach rechts schieben weit", "Shifts the selected copies 10 mm right.", "Schiebt die gewählten Stücke 10 mm nach rechts."),
    ("nudge-up", "Nudge Up", "Nach oben schieben", "Shifts the selected copies 1 mm up.", "Schiebt die gewählten Stücke 1 mm nach oben."),
    ("nudge-up-far", "Nudge Up Far", "Nach oben schieben weit", "Shifts the selected copies 10 mm up.", "Schiebt die gewählten Stücke 10 mm nach oben."),
    ("nudge-down", "Nudge Down", "Nach unten schieben", "Shifts the selected copies 1 mm down.", "Schiebt die gewählten Stücke 1 mm nach unten."),
    ("nudge-down-far", "Nudge Down Far", "Nach unten schieben weit", "Shifts the selected copies 10 mm down.", "Schiebt die gewählten Stücke 10 mm nach unten."),
    ("rotate-placements", "Rotate Copies", "Stücke drehen", "Turns the named or selected copies by an angle in degrees about their centres.", "Dreht die genannten oder gewählten Stücke um einen Winkel in Grad um ihre Mitte."),
    ("rotate-left", "Rotate 90° Left", "90° nach links drehen", "Turns the selected copies 90 degrees counter-clockwise.", "Dreht die gewählten Stücke um 90 Grad gegen den Uhrzeigersinn."),
    ("rotate-right", "Rotate 90° Right", "90° nach rechts drehen", "Turns the selected copies 90 degrees clockwise.", "Dreht die gewählten Stücke um 90 Grad im Uhrzeigersinn."),
    ("mirror", "Mirror", "Spiegeln", "Mirrors the selected copies whose part allows it.", "Spiegelt die gewählten Stücke, deren Teil das erlaubt."),
    ("align-left", "Align Left", "Ausrichten: links", "Lines the selected copies of each sheet up: left.", "Richtet die gewählten Stücke je Tafel aus: links."),
    ("align-right", "Align Right", "Ausrichten: rechts", "Lines the selected copies of each sheet up: right.", "Richtet die gewählten Stücke je Tafel aus: rechts."),
    ("align-top", "Align Top", "Ausrichten: oben", "Lines the selected copies of each sheet up: top.", "Richtet die gewählten Stücke je Tafel aus: oben."),
    ("align-bottom", "Align Bottom", "Ausrichten: unten", "Lines the selected copies of each sheet up: bottom.", "Richtet die gewählten Stücke je Tafel aus: unten."),
    ("align-centre-x", "Align Horizontal Centres", "Ausrichten: horizontal mittig", "Lines the selected copies of each sheet up: horizontal centres.", "Richtet die gewählten Stücke je Tafel aus: horizontal mittig."),
    ("align-centre-y", "Align Vertical Centres", "Ausrichten: vertikal mittig", "Lines the selected copies of each sheet up: vertical centres.", "Richtet die gewählten Stücke je Tafel aus: vertikal mittig."),
    ("distribute-horizontal", "Distribute Horizontally", "Horizontal verteilen", "Spaces at least three selected copies per sheet evenly from left to right.", "Verteilt mindestens drei gewählte Stücke je Tafel gleichmäßig von links nach rechts."),
    ("distribute-vertical", "Distribute Vertically", "Vertikal verteilen", "Spaces at least three selected copies per sheet evenly from bottom to top.", "Verteilt mindestens drei gewählte Stücke je Tafel gleichmäßig von unten nach oben."),
    ("compact", "Compact", "Verdichten", "Pushes unpinned copies towards the start corner as far as the rules allow.", "Schiebt nicht fixierte Stücke so weit zur Startecke, wie die Regeln erlauben."),
    ("fill-remaining", "Place Remaining Copies", "Übrige Stücke platzieren", "Places the unplaced copies around the existing layout without moving it.", "Platziert die nicht platzierten Stücke um die bestehende Anordnung, ohne diese zu verschieben."),
    ("duplicate", "Duplicate", "Duplizieren", "Raises the quantity of the selected copies' parts and places the new copies beside them.", "Erhöht die Anzahl der Teile der gewählten Stücke und legt die neuen Stücke daneben."),
    ("unplace", "Unplace", "Vom Material nehmen", "Takes the selected copies off their sheets.", "Nimmt die gewählten Stücke von ihren Tafeln."),
    ("pin", "Pin", "Fixieren", "Pins the selected copies so no run moves them.", "Fixiert die gewählten Stücke, sodass kein Lauf sie verschiebt."),
    ("unpin", "Unpin", "Lösen", "Releases the pins of the selected copies.", "Löst die Fixierung der gewählten Stücke."),
    ("pin-all", "Pin All", "Alle fixieren", "Pins every placed copy.", "Fixiert jedes platzierte Stück."),
    ("unpin-all", "Unpin All", "Alle lösen", "Releases every pin.", "Löst jede Fixierung."),
    ("clear-unpinned", "Clear Unpinned", "Nicht fixierte entfernen", "Takes every unpinned copy off its sheet.", "Nimmt jedes nicht fixierte Stück von seiner Tafel."),
    ("select-next", "Select Next Copy", "Nächstes Stück wählen", "Selects the placed copy after the selected one.", "Wählt das platzierte Stück nach dem gewählten."),
    ("select-previous", "Select Previous Copy", "Vorheriges Stück wählen", "Selects the placed copy before the selected one.", "Wählt das platzierte Stück vor dem gewählten."),
    ("toggle-pin-on-drop", "Toggle Pin on Drop", "Beim Ablegen fixieren umschalten", "Switches whether a dropped copy is pinned.", "Schaltet um, ob ein abgelegtes Stück fixiert wird."),
    ("toggle-snapping", "Toggle Snapping", "Einrasten umschalten", "Switches snapping of drags and rotations.", "Schaltet das Einrasten beim Ziehen und Drehen um."),
    ("toggle-labels", "Toggle Labels", "Beschriftungen umschalten", "Switches the part labels on the canvas.", "Schaltet die Teilebeschriftungen auf der Zeichenfläche um."),
    ("tool-transform", "Move and Rotate Tool", "Werkzeug Verschieben und Drehen", "Arms picking and dragging on the canvas.", "Aktiviert Wählen und Ziehen auf der Zeichenfläche."),
    ("tool-measure", "Measure Tool", "Werkzeug Messen", "Arms measuring on the canvas.", "Aktiviert das Messen auf der Zeichenfläche."),
    ("measure", "Measure Distance", "Abstand messen", "Shows the distance between two layout points.", "Zeigt den Abstand zwischen zwei Punkten der Anordnung."),
    ("cancel-gesture", "Cancel Gesture", "Geste abbrechen", "Drops the running drag and the measuring tape.", "Verwirft das laufende Ziehen und das Maßband."),
    ("canvasPointerDown", "Press on the Layout", "Anordnung drücken", "", ""),
    ("canvasPointerMove", "Drag on the Layout", "Auf der Anordnung ziehen", "", ""),
    ("canvasPointerUp", "Release on the Layout", "Auf der Anordnung loslassen", "", ""),
    ("setCamera", "Change Camera", "Kamera ändern", "", ""),
    ("canvasDragOver", "Drag a Part over the Layout", "Teil über die Anordnung ziehen", "", ""),
    ("canvasDragLeave", "Leave the Layout while Dragging", "Anordnung beim Ziehen verlassen", "", ""),
    ("canvasDrop", "Drop a Part on the Layout", "Teil auf der Anordnung ablegen", "", ""),
    ("request-import", "Import File", "Datei importieren", "Opens a file chooser and imports the picked JSON, SVG, DXF or CSV file.", "Öffnet eine Dateiauswahl und importiert die gewählte JSON-, SVG-, DXF- oder CSV-Datei."),
    ("import-document", "Import", "Importieren", "Replaces or extends the document from a JSON, SVG, DXF or CSV file.", "Ersetzt oder ergänzt das Dokument aus einer JSON-, SVG-, DXF- oder CSV-Datei."),
    ("export-document", "Export Document", "Dokument exportieren", "Downloads the document as JSON, SVG, DXF or CSV.", "Lädt das Dokument als JSON, SVG, DXF oder CSV herunter."),
    ("export-report", "Export Report", "Bericht exportieren", "Downloads the nesting report as JSON or text.", "Lädt den Verschachtelungsbericht als JSON oder Text herunter."),
    ("setActiveExample", "Set Active Example", "Aktives Beispiel festlegen", "Replaces the document with a bundled example.", "Ersetzt das Dokument durch ein mitgeliefertes Beispiel."),
    ("nest-start", "Start Nesting", "Verschachteln starten", "Starts the nest tool run.", "Startet den Verschachtelungslauf."),
];

fn retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(NEST_2D_RETAINED_RAW_BYTES, NEST_2D_RETAINED_WORK_ITEMS, 1, NEST_2D_RETAINED_OUTPUT_BYTES, 7_500)
}

/// 🧵️ The one bounded work step every route runs: the pure [`dispatch`].
pub(super) struct Nest2dCommandWork {
    tool_id: &'static str,
    completed: bool,
}

impl Nest2dCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, completed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Nest2dEditor>> for Nest2dCommandWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &Nest2dEditorCommand,
        _snapshot: &Nest2dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Nest2dEditor>>>,
    ) -> Option<usize> {
        (!self.completed && nest2d_command_id(command) == self.tool_id).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Nest2dEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
            if self.completed || nest2d_command_id(input.command) != self.tool_id {
                return Err(refusal("nest2d.retained.route", "the bounded work rejects an undeclared or completed route"));
            }
            let empty = Nest2dTransient::default();
            let transient: &Nest2dTransient = input.context.map_or(&empty, |context| context.transient.as_ref());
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
pub struct Nest2dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Nest2dRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: NEST_2D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Nest2dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Nest2dEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Nest2dEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        NEST_2D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: NEST_2D_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for Nest2dRetainedCommandJobFactory {
    type Owner = EditorApp<Nest2dEditor>;
    const TOOL_IDS: &'static [&'static str] = NEST_2D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = NEST_2D_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = NEST_2D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️Retained
