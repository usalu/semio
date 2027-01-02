//! 🧾️ The editor's commands, their action ids, publication lanes and the retained job that runs one of them.

use super::*;
use semio_framework_value::{FromValue, ToValue};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;

//#region 🔖️Command
/// ✏️ One variant per intent; keyboard variants of one intent share a variant and differ by action id.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Nest2dEditorCommand {
    #[dsl(key = "add-part")]
    AddPart { id: String, label: Option<String>, width: f64, height: f64, quantity: u64 },
    #[dsl(key = "delete-part")]
    DeletePart { id: String },
    #[dsl(key = "change-part")]
    ChangePart { id: String, field: String, value: String, expected_value: Option<String> },
    #[dsl(key = "add-stock")]
    AddStock { id: String, label: Option<String>, width: f64, height: f64, quantity: u64, cost: f64 },
    #[dsl(key = "delete-stock")]
    DeleteStock { id: String },
    #[dsl(key = "change-stock")]
    ChangeStock { id: String, field: String, value: String, expected_value: Option<String> },
    #[dsl(key = "change-rules")]
    ChangeRules { field: String, value: String, expected_value: Option<String> },
    #[dsl(key = "place-part")]
    PlacePart { id: String, stock: String, sheet: String, copy: Option<String>, x: Option<String>, y: Option<String> },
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
    #[dsl(key = "canvasPointerLeave")]
    CanvasPointerLeave,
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
        Nest2dEditorCommand::PlacePart { .. } => "place-part",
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
        Nest2dEditorCommand::CanvasPointerLeave => "canvasPointerLeave",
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
const NEST_2D_RETAINED_PAYLOAD_SCHEMA: &str = "nest.nest2d.tool-command.v1";
/// 📥️ The largest command payload: an imported file.
pub const NEST_2D_RETAINED_RAW_BYTES: usize = 1 << 23;
/// 📬️ The largest command output: a replaced document and its inverse.
pub const NEST_2D_RETAINED_OUTPUT_BYTES: usize = 1 << 25;
const NEST_2D_RETAINED_WORK_ITEMS: usize = 4_096;

macro_rules! retained_tool_roster {
    ($($id:literal => [$($lane:ident),+]),+ $(,)?) => {
        /// 🧵️ Every verb a pane may dispatch.
        pub const NEST_2D_RETAINED_TOOL_IDS: &[&str] = &[$($id),+];
        const NEST_2D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] =
            &[$(ArtifactToolPublicationContract { tool_id: $id, lanes: &[$(ArtifactToolPublicationLane::$lane),+] }),+];
    };
}

retained_tool_roster! {
    "add-part" => [Artifact],
    "delete-part" => [Artifact],
    "change-part" => [Artifact],
    "add-stock" => [Artifact],
    "delete-stock" => [Artifact],
    "change-stock" => [Artifact],
    "change-rules" => [Artifact],
    "place-part" => [Artifact, Presence],
    "move-placements" => [Artifact],
    "nudge-left" => [Artifact],
    "nudge-left-far" => [Artifact],
    "nudge-right" => [Artifact],
    "nudge-right-far" => [Artifact],
    "nudge-up" => [Artifact],
    "nudge-up-far" => [Artifact],
    "nudge-down" => [Artifact],
    "nudge-down-far" => [Artifact],
    "rotate-placements" => [Artifact],
    "rotate-left" => [Artifact],
    "rotate-right" => [Artifact],
    "mirror" => [Artifact],
    "align-left" => [Artifact],
    "align-right" => [Artifact],
    "align-top" => [Artifact],
    "align-bottom" => [Artifact],
    "align-centre-x" => [Artifact],
    "align-centre-y" => [Artifact],
    "distribute-horizontal" => [Artifact],
    "distribute-vertical" => [Artifact],
    "compact" => [Artifact],
    "fill-remaining" => [Artifact],
    "duplicate" => [Artifact],
    "unplace" => [Artifact],
    "pin" => [Artifact],
    "unpin" => [Artifact],
    "pin-all" => [Artifact],
    "unpin-all" => [Artifact],
    "clear-unpinned" => [Artifact],
    "select-next" => [Presence],
    "select-previous" => [Presence],
    "toggle-pin-on-drop" => [Config],
    "toggle-snapping" => [Config],
    "toggle-labels" => [Config],
    "tool-transform" => [Config, Transient, Presence],
    "tool-measure" => [Config, Transient, Presence],
    "measure" => [Transient],
    "cancel-gesture" => [Transient, Presence],
    "canvasPointerDown" => [Transient, Presence],
    "canvasPointerMove" => [Transient, Presence],
    "canvasPointerLeave" => [Presence],
    "canvasPointerUp" => [Artifact, Transient, Presence],
    "setCamera" => [Config],
    "canvasDragOver" => [Transient],
    "canvasDragLeave" => [Transient],
    "canvasDrop" => [Artifact, Transient, Presence],
    "request-import" => [HostOnly],
    "import-document" => [Artifact],
    "export-document" => [HostOnly],
    "export-report" => [HostOnly],
    "setActiveExample" => [Artifact],
    "nest-start" => [HostOnly],
}

pub use semio_s_artifact_nest_2d_editor_model::catalogue::NEST_2D_ACTIONS;

fn retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(NEST_2D_RETAINED_RAW_BYTES, NEST_2D_RETAINED_WORK_ITEMS, 1, NEST_2D_RETAINED_OUTPUT_BYTES, 7_500)
}

/// 🧷️ The saved comparison rows and visible grab poses for one drag.
#[derive(Clone, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
struct DragOrigin {
    authored: Vec<Nest2dPlacement>,
    grabbed: Vec<Nest2dPlacement>,
    part_sources: Vec<String>,
    stock_sources: Vec<DragStockSource>,
    pins: std::collections::BTreeMap<String, bool>,
}

#[derive(Clone, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
struct DragStockSource { id: String, geometry: String }

impl DragOrigin {
    fn part_sources(document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> Vec<String> {
        let parts: std::collections::BTreeSet<_> = rows.iter().map(|row| row.part_id.as_str()).collect();
        parts.into_iter().filter_map(|id| crate::schema::snapshot::part(document, id)).map(|part| crate::schema::snapshot::inventory_row_source(&format!("{:?}", (&part.id, &part.outline, &part.holes, &part.orientation, part.mirrorable, part.grain_degrees, part.spacing)))).collect()
    }

    fn stock_geometry(stock: &Nest2dStock) -> String {
        crate::schema::snapshot::inventory_row_source(&format!("{:?}", (&stock.outline, &stock.holes, &stock.zones, &stock.margin, stock.grain_degrees)))
    }

    fn new(document: &Nest2dSnapshot, authored: Vec<Nest2dPlacement>, grabbed: Vec<Nest2dPlacement>, may_change_sheet: bool) -> Self {
        let part_sources = Self::part_sources(document, &grabbed);
        let original_sheets: std::collections::BTreeSet<_> = grabbed.iter().map(|row| row.stock_id.as_str()).collect();
        let mut stock_sources: Vec<_> = document.stock.iter().filter(|stock| may_change_sheet || original_sheets.contains(stock.id.as_str()))
            .map(|stock| DragStockSource { id: stock.id.clone(), geometry: Self::stock_geometry(stock) }).collect();
        stock_sources.sort_by(|a, b| a.id.cmp(&b.id));
        Self { authored, grabbed, part_sources, stock_sources, pins: Default::default() }
    }

    fn pin_for(&self, row: &Nest2dPlacement) -> Option<bool> {
        if self.pins.is_empty() { return None; }
        self.pins.get(&scene::interaction::copy_id(&row.part_id, row.copy)).copied()
    }

    fn apply_pins(&self, rows: &mut [Nest2dPlacement]) {
        if self.pins.is_empty() { return; }
        for row in rows {
            if let Some(pinned) = self.pin_for(row) { row.pinned = pinned; }
        }
    }

    fn sources_match(&self, document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> bool {
        self.part_sources == Self::part_sources(document, &self.grabbed) && self.stock_sources_match(document, rows)
    }

    fn stock_sources_match(&self, document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) -> bool {
        let sheet_ids: std::collections::BTreeSet<_> = rows.iter().map(|row| row.stock_id.as_str()).collect();
        sheet_ids.into_iter().all(|id| {
            let Ok(index) = self.stock_sources.binary_search_by(|source| source.id.as_str().cmp(id)) else { return false };
            crate::schema::snapshot::stock(document, id).is_some_and(|stock| self.stock_sources[index].geometry == Self::stock_geometry(stock))
        })
    }
}

struct DragTool {
    verb: String,
    seed: String,
    base: String,
    transaction: Option<protocol::TransactionRef>,
    leaf: Option<Nest2dMutation>,
    origin: Option<DragOrigin>,
}

impl semio_framework_tool_machine::GestureTool for DragTool {
    type Gesture = semio_framework_tool_machine::GestureState<Nest2dMutation>;
    type Tick = (Option<DragOrigin>, Nest2dMutation);
    type Mutation = Nest2dMutation;
    const BASE_BOUND: bool = false;

    fn start(verb: &str, seed: &str, base: &str) -> Result<Self, semio_framework_tool_machine::ToolRefusal> {
        Ok(Self { verb: verb.into(), seed: seed.into(), base: base.into(), transaction: None, leaf: None, origin: None })
    }
    fn resume(gesture: &Self::Gesture) -> Result<Self, semio_framework_tool_machine::ToolRefusal> {
        let [(_, leaf)] = gesture.entries.as_slice() else { return Err(semio_framework_tool_machine::ToolRefusal::Closed) };
        let origin = if matches!(gesture.verb.as_str(), "nest2d-drag" | "nest2d-turn") {
            Some(DragOrigin::from_value(gesture.context.clone()).map_err(|_| semio_framework_tool_machine::ToolRefusal::Closed)?)
        } else {
            None
        };
        Ok(Self { verb: gesture.verb.clone(), seed: gesture.authoring_seed.clone(), base: gesture.base_revision.clone(), transaction: Some(gesture.transaction.clone()), leaf: Some(leaf.clone()), origin })
    }
    fn verb(&self) -> &str { &self.verb }
    fn base_revision(&self) -> &str { &self.base }
    fn abort(&mut self, _: semio_framework_tool_machine::ToolAbortReason) { self.transaction = None; self.leaf = None; self.origin = None; }
    fn send(&mut self, phase: semio_framework_tool_machine::GesturePhase, tick: Option<Self::Tick>) -> Result<semio_framework_tool_machine::ToolStep<Self::Mutation>, semio_framework_tool_machine::ToolRefusal> {
        use semio_framework_tool_machine::{GesturePhase, ToolStep};
        if let Some((origin, leaf)) = tick {
            if let Some(origin) = origin {
                if let Some(initial) = &mut self.origin {
                    if self.verb == "nest2d-drag" && !origin.pins.is_empty() { initial.pins = origin.pins; }
                } else {
                    self.origin = Some(origin);
                }
            }
            self.leaf = Some(leaf);
        }
        let Some(leaf) = self.leaf.clone() else { return Ok(ToolStep::Idle) };
        let transaction = self.transaction.clone().unwrap_or_else(|| protocol::TransactionRef::mint(&semio_framework::kernel::ActorId(self.seed.as_str().into()), &semio_framework::kernel::HybridLogicalTimestamp { actor: 0, physical_ms: 1, logical: 0 }, "s.nest.nest2d@1/*#editor#canvasPointerDown"));
        if phase == GesturePhase::Stream {
            self.transaction = Some(transaction);
            Ok(ToolStep::Open)
        } else {
            self.transaction = None;
            self.leaf = None;
            Ok(ToolStep::Committed(transaction, vec![leaf]))
        }
    }
    fn persist(self) -> Option<Self::Gesture> {
        Some(semio_framework_tool_machine::GestureState { states: vec!["streaming".into()], verb: self.verb, press: String::new(), authoring_seed: self.seed, base_revision: self.base, transaction: self.transaction?, entries: vec![("leaf".into(), self.leaf?)], context: self.origin.map_or(semio_framework_value::DslValue::Null, |origin| origin.to_value()) })
    }
}

#[cfg(test)]
mod drag_tests {
    use super::*;
    use semio_framework_tool_machine::{GesturePhase, GestureTool, ToolStep};

    #[test]
    fn gesture_checks_geometry_without_blocking_unrelated_metadata() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let mut document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let rows = vec![document.placements[0].clone()];
        let origin = DragOrigin::new(&document, rows.clone(), rows.clone(), true);
        let index = document.parts.iter().position(|part| part.id == rows[0].part_id).unwrap();
        document.parts[index].label = Some("peer label".into());
        document.parts[index].quantity += 1;
        assert!(origin.sources_match(&document, &rows));
        document.parts[index].outline.start[0] += 1.0;
        assert!(!origin.sources_match(&document, &rows));
        document.parts[index].outline.start[0] -= 1.0;
        let stock = document.stock.iter_mut().find(|stock| stock.id == rows[0].stock_id).unwrap();
        let Nest2dStockOutline::Rectangle(size) = &mut stock.outline else { panic!("expected rectangle") };
        size.width += 1.0;
        assert!(!origin.sources_match(&document, &rows));
    }

    #[test]
    fn held_sheet_pin_intent_survives_motion_and_preserves_peer_guards() {
        let geometry: serde_json::Value = serde_json::from_str(include_str!("../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🛠️tools/sheet-drag-pin.json")).unwrap();
        let seed: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&geometry["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for case in fixture.as_array().unwrap() {
            let mut document = seed.clone();
            let mut row = document.placements[0].clone();
            row.pinned = case["authored"].as_bool().unwrap();
            document.placements = vec![row.clone()];
            let leaf = |row| Nest2dMutation::MovePlacements(MovePlacements { placements: vec![row] });
            let mut tool = DragTool::start("nest2d-drag", "actor", "").unwrap();
            let mut origin = DragOrigin::new(&document, vec![row.clone()], vec![row.clone()], true);
            assert!(matches!(tool.send(GesturePhase::Stream, Some((Some(origin.clone()), leaf(row.clone())))).unwrap(), ToolStep::Open));
            if let Some(pinned) = case["intent"].as_bool() {
                origin.pins.insert(operations::instance_target(&row.key()), pinned);
                let mut staging = [row.clone()];
                origin.apply_pins(&mut staging);
                assert!(matches!(tool.send(GesturePhase::Stream, Some((Some(origin), leaf(staging[0].clone())))).unwrap(), ToolStep::Open));
            }
            let state = tool.persist().unwrap();
            let origin = DragOrigin::from_value(state.context.clone()).unwrap();
            assert_eq!(origin.authored, vec![row.clone()]);
            assert_eq!(origin.pin_for(&row), case["intent"].as_bool());
            match case["remoteChange"].as_str().unwrap() {
                "none" => {},
                "pin" => document.placements[0].pinned = !row.pinned,
                "pose" => document.placements[0].pose.x += 1.0,
                "stock" => document.placements[0].stock_copy += 1,
                "missing" => document.placements.clear(),
                reason => panic!("unknown authored change {reason}"),
            }
            let mut rows = origin.grabbed.clone();
            operations::reconcile_drag_rows(&document, &origin.authored, &mut rows);
            let moved = case["moved"].as_bool().unwrap();
            let accepted = !rows.is_empty() && !case["cancelled"].as_bool().unwrap() && (moved || !origin.pins.is_empty());
            assert_eq!(accepted, case["accepted"].as_bool().unwrap(), "{case}");
            let mut resumed = DragTool::resume(&state).unwrap();
            if !accepted {
                resumed.abort(semio_framework_tool_machine::ToolAbortReason::Tool);
                assert!(resumed.persist().is_none());
                continue;
            }
            if moved {
                rows[0].pose.x += 2.0;
                rows[0].pinned |= case["dropPin"].as_bool().unwrap();
            }
            origin.apply_pins(&mut rows);
            assert_eq!(Some(rows[0].pinned), case["finalPin"].as_bool(), "{case}");
            let ToolStep::Committed(transaction, mutations) = resumed.send(GesturePhase::Commit, Some((None, leaf(rows.remove(0))))).unwrap() else { panic!("the original drag did not commit") };
            assert_eq!(transaction, state.transaction);
            assert_eq!(mutations.len(), 1);
        }
    }

    #[test]
    fn streamed_linear_plan_is_held_then_committed_or_aborted() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/linear-group.json")).unwrap();
        let curve = fixture["curve"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect();
        let expected = Nest2dLinearSnapshot { curve, ..Default::default() };
        let mut replacement = expected.clone();
        replacement.curve[1][0] += fixture["shift"].as_f64().unwrap();
        let leaf = Nest2dMutation::ChangeLinear(crate::schema::mutations::change_linear::ChangeLinear { expected, replacement });
        let mut tool = DragTool::start("nest2d-linear-drag", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((None, leaf.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert_eq!(state.entries[0].1, leaf);
        let mut resumed = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, rows) = resumed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected a commit") };
        assert_eq!(rows, vec![leaf]);
        let mut cancelled = DragTool::resume(&state).unwrap();
        cancelled.abort(semio_framework_tool_machine::ToolAbortReason::Tool);
        assert!(cancelled.persist().is_none());
    }

    #[test]
    fn streamed_stock_shape_is_held_then_committed_or_aborted() {
        let expected = Nest2dRectangle { width: 100.0, height: 50.0 };
        let rectangle = Nest2dRectangle { width: 120.0, height: 60.0 };
        let leaf = Nest2dMutation::ResizeStock(crate::schema::mutations::resize_stock::ResizeStock { id: "sheet".into(), expected, rectangle });
        let mut tool = DragTool::start("nest2d-stock-resize", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((None, leaf.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert_eq!(state.entries[0].1, leaf);
        let mut resumed = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, rows) = resumed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected a commit") };
        assert_eq!(rows, vec![leaf]);
        let mut cancelled = DragTool::resume(&state).unwrap();
        cancelled.abort(semio_framework_tool_machine::ToolAbortReason::Tool);
        assert!(cancelled.persist().is_none());
    }

    #[test]
    fn streamed_placement_is_held_then_committed() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🛠️tools/live-placement.json")).unwrap();
        let row: Nest2dPlacement = semio_framework_pack_json::from_json_str(&fixture["placement"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let origin = DragOrigin { authored: Vec::new(), grabbed: vec![row.clone()], part_sources: Vec::new(), stock_sources: Vec::new() };
        let mut moved = row;
        moved.pose.x += 1.0;
        let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: vec![moved] });
        let mut tool = DragTool::start("nest2d-drag", "actor", "").unwrap();
        assert!(matches!(tool.send(GesturePhase::Stream, Some((Some(origin.clone()), leaf.clone()))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        assert_eq!(state.entries[0].1, leaf);
        let mut resumed = DragTool::resume(&state).unwrap();
        assert!(matches!(resumed.send(GesturePhase::Stream, Some((None, leaf.clone()))).unwrap(), ToolStep::Open));
        let state = resumed.persist().unwrap();
        let restored = DragOrigin::from_value(state.context.clone()).unwrap();
        assert_eq!(restored.grabbed, origin.grabbed);
        assert_eq!(restored.authored, origin.authored);
        let mut resumed = DragTool::resume(&state).unwrap();
        let ToolStep::Committed(_, rows) = resumed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected a commit") };
        assert_eq!(rows, vec![leaf]);
    }
    #[test]
    fn streamed_turn_retains_origin_and_commits_or_aborts_once() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/live-turn.json")).unwrap();
        let row: Nest2dPlacement = semio_framework_pack_json::from_json_str(&serde_json::from_str::<serde_json::Value>(include_str!("../🧪️tests/🧫️fixtures/🛠️tools/live-placement.json")).unwrap()["placement"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let origin = DragOrigin { authored: vec![row.clone()], grabbed: vec![row.clone()], part_sources: Vec::new(), stock_sources: Vec::new() };
        let mut tool = DragTool::start("nest2d-turn", "actor", "").unwrap();
        let start = Nest2dMutation::MovePlacements(MovePlacements { placements: vec![row.clone()] });
        assert!(matches!(tool.send(GesturePhase::Stream, Some((Some(origin), start))).unwrap(), ToolStep::Open));
        let state = tool.persist().unwrap();
        let mut resumed = DragTool::resume(&state).unwrap();
        let mut rotated = row.clone(); rotated.pose.angle += fixture["turnDegrees"].as_f64().unwrap();
        let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: vec![rotated] });
        assert!(matches!(resumed.send(GesturePhase::Stream, Some((None, leaf.clone()))).unwrap(), ToolStep::Open));
        let moved = resumed.persist().unwrap();
        let restored = DragOrigin::from_value(moved.context.clone()).unwrap();
        assert_eq!(restored.authored, vec![row.clone()]);
        assert_eq!(restored.grabbed, vec![row]);
        let mut committed = DragTool::resume(&moved).unwrap();
        let ToolStep::Committed(_, rows) = committed.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one commit") };
        assert_eq!(rows, vec![leaf]);
        let mut cancelled = DragTool::resume(&moved).unwrap();
        cancelled.abort(semio_framework_tool_machine::ToolAbortReason::Tool);
        assert!(cancelled.persist().is_none());
    }

    #[test]
    fn turn_stream_uses_absolute_press_angle_in_solver_hold() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/live-turn.json")).unwrap();
        let scene: serde_json::Value = serde_json::from_str(include_str!("../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let mut document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&scene["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let point = |name: &str| [fixture[name][0].as_f64().unwrap(), fixture[name][1].as_f64().unwrap()];
        let keys = vec![crate::scene::interaction::copy_id("a", 0)];
        let grabbed = operations::targets(&document, &keys);
        document.placements.clear();
        let origin = DragOrigin { authored: Vec::new(), grabbed: grabbed.clone(), part_sources: Vec::new(), stock_sources: Vec::new() };
        let mut tool = DragTool::start("nest2d-turn", "actor", "").unwrap();
        let initial = Nest2dMutation::MovePlacements(MovePlacements { placements: grabbed.clone() });
        assert!(matches!(tool.send(GesturePhase::Stream, Some((Some(origin), initial))).unwrap(), ToolStep::Open));
        for (point_name, expected) in [("to", "turnDegrees"), ("second", "secondDegrees")] {
            let (degrees, rows) = turn_at(&document, &grabbed, point("pivot"), point("from"), point(point_name), false);
            assert_eq!(degrees, fixture[expected].as_f64().unwrap());
            let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
            assert!(matches!(tool.send(GesturePhase::Stream, Some((None, leaf))).unwrap(), ToolStep::Open));
            let state = tool.persist().unwrap();
            let held = tools::nest::session::drag_rows(&[&state.entries[0].1]);
            assert_eq!(held.len(), 1);
            assert_eq!(held[0].pose.angle, fixture[expected].as_f64().unwrap());
            tool = DragTool::resume(&state).unwrap();
        }
        let ToolStep::Committed(_, rows) = tool.send(GesturePhase::Commit, None).unwrap() else { panic!("expected one commit") };
        assert_eq!(tools::nest::session::drag_rows(&[&rows[0]])[0].pose.angle, fixture["secondDegrees"].as_f64().unwrap());
    }

    #[test]
    fn pointer_press_turn_stream_feeds_solver_from_original_pose() {
        let source: serde_json::Value = serde_json::from_str(include_str!("../../🖼️scene/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&source["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let config = Nest2dConfig { snapping: false, ..Default::default() };
        let transient = Nest2dTransient::default();
        let keys = vec![crate::scene::interaction::copy_id("a", 0)];
        let session = Session { document: &document, config: &config, transient: &transient, selection: &keys, held_reservations: &[], preview: &[], linear: None, linear_provisional: false, nest_run: None, window_id: Some("window"), locale: Some(Locale::En) };
        let projection = session.projection();
        let selected = [Nest2dInstanceKey { part_id: "a".into(), copy: 0 }].into();
        let handle = scene::rotate_handle(&scene::shapes_in(&document, &projection.sheets), &selected, projection.fit.scale).unwrap();
        let [x, y] = projection.fit.canvas(handle.knob);
        let pressed = dispatch(&Nest2dEditorCommand::CanvasPointerDown { x, y, shift: false, command: false }, &session).unwrap();
        let [Nest2dTransientMutation::SetGesture(gesture), ..] = pressed.transient.as_slice() else { panic!("expected turn press") };
        assert_eq!(gesture.drag_keys, keys);
        let [px, py] = gesture.turn.as_slice() else { panic!("expected pivot") };
        let [fx, fy] = gesture.drag_from.as_slice() else { panic!("expected press") };
        let pivot = [*px, *py]; let from = [*fx, *fy];
        let dx = from[0] - pivot[0]; let dy = from[1] - pivot[1];
        let grabbed = operations::targets(&document, &keys);
        let origin = DragOrigin { authored: grabbed.clone(), grabbed: grabbed.clone(), part_sources: Vec::new(), stock_sources: Vec::new() };
        let mut tool = DragTool::start("nest2d-turn", "actor", "").unwrap();
        let initial = Nest2dMutation::MovePlacements(MovePlacements { placements: grabbed });
        assert!(matches!(tool.send(GesturePhase::Stream, Some((Some(origin), initial))).unwrap(), ToolStep::Open));
        for (point, expected) in [([pivot[0] - dy, pivot[1] + dx], 90.0), ([pivot[0] - dx, pivot[1] - dy], 180.0)] {
            let (degrees, rows) = turn_at(&document, &operations::targets(&document, &keys), pivot, from, point, false);
            assert!((degrees - expected).abs() < 1e-8);
            let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
            assert!(matches!(tool.send(GesturePhase::Stream, Some((None, leaf))).unwrap(), ToolStep::Open));
            let state = tool.persist().unwrap();
            let held = tools::nest::session::drag_rows(&[&state.entries[0].1]);
            assert!((held[0].pose.angle - expected).abs() < 1e-8);
            tool = DragTool::resume(&state).unwrap();
        }
        assert!(matches!(tool.send(GesturePhase::Commit, None).unwrap(), ToolStep::Committed(_, _)));
    }

}

fn drive_stock_resize(input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, session: &Session<'_>, outcome: &mut Outcome) -> Result<(), Fault> {
    use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
    let Some(context) = input.context else { return Ok(()) };
    let slot = context.gesture();
    let seed = &input.operation.authoring_seed;
    if matches!(input.command, Nest2dEditorCommand::CanvasPointerDown { .. }) {
        let gesture = outcome.transient.iter().find_map(|mutation| match mutation {
            Nest2dTransientMutation::SetGesture(gesture) if gesture.drag_keys.first().is_some_and(|key| key.starts_with("stock-resize:")) => Some(gesture),
            _ => None,
        });
        if let Some(gesture) = gesture {
            if let [x, y] = gesture.drag_from.as_slice() {
                if let Some(leaf) = dispatch_commands::stock_resize_leaf(session.document, &gesture.drag_keys, &gesture.drag_linear_base, [*x, *y], [*x, *y]) {
                    slot.drive::<DragTool>(None, "nest2d-stock-resize", GesturePhase::Stream, Some((None, leaf)), seed)?;
                }
            }
        }
        return Ok(());
    }
    if slot.open().filter(|gesture| gesture.verb == "nest2d-stock-resize").is_none() { return Ok(()); }
    let (at, phase) = match input.command {
        Nest2dEditorCommand::CanvasPointerMove { x, y } => ([*x, *y], GesturePhase::Stream),
        Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false } => ([*x, *y], GesturePhase::Commit),
        Nest2dEditorCommand::CanvasPointerUp { cancelled: true, .. } | Nest2dEditorCommand::CancelGesture | Nest2dEditorCommand::SetTool { .. } => {
            slot.drive::<DragTool>(None, "nest2d-stock-resize", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            outcome.emit.artifact_mutations.clear();
            return Ok(());
        }
        _ => return Ok(()),
    };
    let projection = session.projection();
    let point = projection.fit.layout(at);
    let [x, y] = session.transient.drag_from.as_slice() else {
        slot.drive::<DragTool>(None, "nest2d-stock-resize", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    };
    let origin = [*x, *y];
    let leaf = dispatch_commands::stock_resize_leaf(session.document, &session.transient.drag_keys, &session.transient.drag_linear_base, origin, point);
    if leaf.is_none() && phase == GesturePhase::Stream {
        if let [x, y] = session.transient.drag_to.as_slice() {
            if let Some(previous) = dispatch_commands::stock_resize_leaf(session.document, &session.transient.drag_keys, &session.transient.drag_linear_base, origin, [*x, *y]) {
                slot.drive::<DragTool>(None, "nest2d-stock-resize", GesturePhase::Stream, Some((None, previous)), seed)?;
                if let Some(Nest2dTransientMutation::SetGesture(gesture)) = outcome.transient.iter_mut().find(|mutation| matches!(mutation, Nest2dTransientMutation::SetGesture(_))) {
                    gesture.drag_to.clone_from(&session.transient.drag_to);
                }
                return Ok(());
            }
        }
    }
    if leaf.is_none() || (phase == GesturePhase::Commit && (point[0] - origin[0]).hypot(point[1] - origin[1]) * projection.fit.scale < 2.0) {
        slot.drive::<DragTool>(None, "nest2d-stock-resize", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    let leaf = leaf.unwrap();
    let committed = slot.drive::<DragTool>(None, "nest2d-stock-resize", phase, Some((None, leaf)), seed)?;
    if phase == GesturePhase::Commit {
        outcome.emit.artifact_mutations.clear();
        if let Some((transaction, mutations)) = committed {
            outcome.emit = if seed.is_empty() { Emit::mutations(mutations) } else { Emit::commit_transaction(transaction, mutations) };
        }
    }
    Ok(())
}

fn drive_linear_drag(input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, session: &Session<'_>, outcome: &mut Outcome) -> Result<(), Fault> {
    use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
    let Some(context) = input.context else { return Ok(()) };
    let slot = context.gesture();
    let seed = &input.operation.authoring_seed;
    if matches!(input.command, Nest2dEditorCommand::CanvasPointerDown { .. }) {
        let gesture = outcome.transient.iter().find_map(|mutation| match mutation {
            Nest2dTransientMutation::SetGesture(gesture) if gesture.drag_keys.first().is_some_and(|key| key.starts_with("linear:")) => Some(gesture),
            _ => None,
        });
        if let Some(gesture) = gesture {
            if let [x, y] = gesture.drag_from.as_slice() {
                let point = [*x, *y];
                if let Some(leaf) = dispatch_commands::linear_drag_begin(session.document, &gesture.drag_keys, &gesture.drag_linear_base, &gesture.drag_linear_distances, point) {
                    slot.drive::<DragTool>(None, "nest2d-linear-drag", GesturePhase::Stream, Some((None, leaf)), seed)?;
                }
            }
        }
        return Ok(());
    }
    let open = slot.open().is_some_and(|gesture| gesture.verb == "nest2d-linear-drag");
    if !open && !(matches!(input.command, Nest2dEditorCommand::CanvasPointerMove { .. })
        && session.transient.drag_keys.first().is_some_and(|key| key.starts_with("linear:"))) { return Ok(()); }
    let (at, phase) = match input.command {
        Nest2dEditorCommand::CanvasPointerMove { x, y } => ([*x, *y], GesturePhase::Stream),
        Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false } => ([*x, *y], GesturePhase::Commit),
        Nest2dEditorCommand::CanvasPointerUp { cancelled: true, .. } | Nest2dEditorCommand::CancelGesture | Nest2dEditorCommand::SetTool { .. } => {
            slot.drive::<DragTool>(None, "nest2d-linear-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            outcome.emit.artifact_mutations.clear();
            return Ok(());
        }
        _ => return Ok(()),
    };
    let projection = session.projection();
    let point = projection.fit.layout(at);
    let [x, y] = session.transient.drag_from.as_slice() else {
        slot.drive::<DragTool>(None, "nest2d-linear-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    };
    let origin = [*x, *y];
    let edit = operations::linear::linear_drag_edit(session.document, &session.transient.drag_keys, &session.transient.drag_linear_base, &session.transient.drag_linear_distances, origin, point);
    if phase == GesturePhase::Stream && (matches!(edit, Some(None)) || (edit.is_none() && dispatch_commands::staged_tolerance(&session.transient.drag_linear_distances).is_some())) {
        if open { slot.drive::<DragTool>(None, "nest2d-linear-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?; }
        return Ok(());
    }
    let leaf = edit.flatten();
    if leaf.is_none() && phase == GesturePhase::Stream && dispatch_commands::linear_drag_base(session.document, &session.transient.drag_keys, &session.transient.drag_linear_base).is_some() {
        if let [x, y] = session.transient.drag_to.as_slice() {
            if let Some(previous) = dispatch_commands::linear_drag_leaf(session.document, &session.transient.drag_keys, &session.transient.drag_linear_base, &session.transient.drag_linear_distances, origin, [*x, *y]) {
                slot.drive::<DragTool>(None, "nest2d-linear-drag", GesturePhase::Stream, Some((None, previous)), seed)?;
                if let Some(Nest2dTransientMutation::SetGesture(gesture)) = outcome.transient.iter_mut().find(|mutation| matches!(mutation, Nest2dTransientMutation::SetGesture(_))) {
                    gesture.drag_to.clone_from(&session.transient.drag_to);
                }
                return Ok(());
            }
        }
    }
    if !open && leaf.is_none() { return Ok(()); }
    if leaf.is_none() || (phase == GesturePhase::Commit && (point[0] - origin[0]).hypot(point[1] - origin[1]) * projection.fit.scale < 2.0) {
        slot.drive::<DragTool>(None, "nest2d-linear-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    let committed = slot.drive::<DragTool>(None, "nest2d-linear-drag", phase, Some((None, leaf.unwrap())), seed)?;
    if phase == GesturePhase::Commit {
        outcome.emit.artifact_mutations.clear();
        if let Some((transaction, mutations)) = committed {
            outcome.emit = if seed.is_empty() { Emit::mutations(mutations) } else { Emit::commit_transaction(transaction, mutations) };
        }
    }
    Ok(())
}

fn turn_at(document: &Nest2dSnapshot, grabbed: &[Nest2dPlacement], pivot: [f64; 2], from: [f64; 2], point: [f64; 2], snapping: bool) -> (f64, Vec<Nest2dPlacement>) {
    operations::turn_grabbed(document, grabbed, scene::turn_degrees(pivot, from, point), snapping)
}

fn drive_turn(input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, session: &Session<'_>, outcome: &mut Outcome) -> Result<(), Fault> {
    use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
    let Some(context) = input.context else { return Ok(()) };
    let slot = context.gesture();
    let seed = &input.operation.authoring_seed;
    if matches!(input.command, Nest2dEditorCommand::CanvasPointerDown { .. }) {
        let keys = outcome.transient.iter().find_map(|mutation| match mutation {
            Nest2dTransientMutation::SetGesture(gesture) if !gesture.drag_keys.is_empty() && !gesture.turn.is_empty() => Some(&gesture.drag_keys),
            _ => None,
        });
        if let Some(keys) = keys {
            let rows = operations::targets(&session.displayed_document(), keys);
            if !rows.is_empty() {
                let origin = DragOrigin::new(session.document, operations::targets(session.document, keys), rows.clone(), false);
                let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
                slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Stream, Some((Some(origin), leaf)), seed)?;
            }
        }
        return Ok(());
    }
    let Some(open) = slot.open().filter(|gesture| gesture.verb == "nest2d-turn") else { return Ok(()) };
    let [(_, Nest2dMutation::MovePlacements(held))] = open.entries.as_slice() else { return Ok(()) };
    let (at, phase) = match input.command {
        Nest2dEditorCommand::CanvasPointerMove { x, y } => ([*x, *y], GesturePhase::Stream),
        Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false } => ([*x, *y], GesturePhase::Commit),
        Nest2dEditorCommand::CanvasPointerUp { cancelled: true, .. } | Nest2dEditorCommand::CancelGesture | Nest2dEditorCommand::SetTool { .. } => {
            slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            outcome.emit.artifact_mutations.clear();
            return Ok(());
        }
        _ => return Ok(()),
    };
    let origin_state = DragOrigin::from_value(open.context.clone()).map_err(|_| refusal("nest2d.gesture.invalid", "the turn origin is missing"))?;
    if !origin_state.sources_match(session.document, &origin_state.grabbed) {
        slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    let authored = origin_state.authored.clone();
    let mut grabbed = origin_state.grabbed.clone();
    let count = grabbed.len();
    let remaining: std::collections::BTreeSet<_> = held.placements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    grabbed.retain(|row| remaining.contains(&(row.part_id.as_str(), row.copy)) && crate::inferences::conversion::engine_placement(session.document, row).is_some());
    operations::reconcile_drag_rows(session.document, &authored, &mut grabbed);
    let (pivot, from) = match (session.transient.turn.as_slice(), session.transient.drag_from.as_slice()) {
        ([px, py], [x, y]) => ([*px, *py], [*x, *y]),
        _ => {
            slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
            return Ok(());
        }
    };
    if count == 0 || remaining.len() != count || grabbed.len() != count {
        slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    let point = session.projection().fit.layout(at);
    let (degrees, mut rows) = turn_at(session.document, &grabbed, pivot, from, point, session.config.snapping);
    if phase == GesturePhase::Commit && degrees.rem_euclid(360.0).abs() < 1e-9 {
        slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    if rows.len() != count {
        slot.drive::<DragTool>(None, "nest2d-turn", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    if phase == GesturePhase::Commit && session.config.pin_on_drop { rows.iter_mut().for_each(|row| row.pinned = true); }
    let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
    let committed = slot.drive::<DragTool>(None, "nest2d-turn", phase, Some((None, leaf)), seed)?;
    if phase == GesturePhase::Commit {
        outcome.emit.artifact_mutations.clear();
        if let Some((transaction, mutations)) = committed {
            let rows = mutations.into_iter().flat_map(|mutation| match mutation { Nest2dMutation::MovePlacements(moved) => moved.placements, _ => Vec::new() }).collect();
            let guarded = operations::guarded_moves(session.document, rows);
            if !guarded.is_empty() { outcome.emit = if seed.is_empty() { Emit::mutations(guarded) } else { Emit::commit_transaction(transaction, guarded) }; }
        }
    }
    Ok(())
}

fn drive_drag_pin(
    input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, session: &Session<'_>, outcome: &mut Outcome,
    open: &semio_framework_tool_machine::GestureState<Nest2dMutation>, held: &MovePlacements, keys: &[String], pinned: bool,
) -> Result<(), Fault> {
    use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
    let keys = if keys.is_empty() { session.selection } else { keys };
    let requested: std::collections::BTreeSet<_> = keys.iter().filter_map(|id| operations::parse_instance(id)).collect();
    let matched: std::collections::BTreeSet<_> = held.placements.iter().map(Nest2dPlacement::key).filter(|key| requested.contains(key)).collect();
    if matched.is_empty() { return Ok(()); }
    let Some(context) = input.context else { return Ok(()) };
    let slot = context.gesture();
    let seed = &input.operation.authoring_seed;
    let mut origin = DragOrigin::from_value(open.context.clone()).map_err(|_| refusal("nest2d.gesture.invalid", "the drag origin is missing"))?;
    let mut baseline = origin.grabbed.clone();
    operations::reconcile_drag_rows(session.document, &origin.authored, &mut baseline);
    if baseline.is_empty() || !origin.sources_match(session.document, &held.placements) {
        slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    for key in &matched { origin.pins.insert(operations::instance_target(key), pinned); }
    let mut rows = held.placements.clone();
    origin.apply_pins(&mut rows);
    let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
    slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Stream, Some((Some(origin), leaf)), seed)?;
    let mutations = std::mem::take(&mut outcome.emit.artifact_mutations);
    outcome.emit.artifact_mutations = mutations.into_iter().filter_map(|mutation| match mutation {
        Nest2dMutation::ChangeCopyStates(mut batch) => {
            batch.changes.retain(|change| !matched.contains(&change.key));
            (!batch.changes.is_empty()).then(|| Nest2dMutation::ChangeCopyStates(operations::copy_state_batch(session.document, batch.changes)))
        }
        other => Some(other),
    }).collect();
    Ok(())
}

fn drive_drag(input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, session: &Session<'_>, outcome: &mut Outcome) -> Result<(), Fault> {
    use semio_framework_tool_machine::{GesturePhase, ToolAbortReason};
    let Some(context) = input.context else { return Ok(()) };
    let slot = context.gesture();
    let seed = &input.operation.authoring_seed;
    if matches!(input.command, Nest2dEditorCommand::CanvasPointerDown { .. }) {
        let keys = outcome.transient.iter().find_map(|mutation| match mutation {
            Nest2dTransientMutation::SetGesture(gesture) if !gesture.drag_keys.is_empty() && gesture.turn.is_empty() => Some(&gesture.drag_keys),
            _ => None,
        });
        if let Some(keys) = keys {
            let rows = operations::targets(&session.displayed_document(), keys);
            if !rows.is_empty() {
                let origin = DragOrigin::new(session.document, operations::targets(session.document, keys), rows.clone(), true);
                let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
                slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Stream, Some((Some(origin), leaf)), seed)?;
            }
        }
        return Ok(());
    }
    let Some(open) = slot.open().filter(|gesture| gesture.verb == "nest2d-drag") else { return Ok(()) };
    let [(_, Nest2dMutation::MovePlacements(held))] = open.entries.as_slice() else { return Ok(()) };
    let (at, phase) = match input.command {
        Nest2dEditorCommand::Pin { keys } => return drive_drag_pin(input, session, outcome, &open, held, keys, true),
        Nest2dEditorCommand::Unpin { keys } => return drive_drag_pin(input, session, outcome, &open, held, keys, false),
        Nest2dEditorCommand::CanvasPointerMove { x, y } => ([*x, *y], GesturePhase::Stream),
        Nest2dEditorCommand::CanvasPointerUp { x, y, cancelled: false } => ([*x, *y], GesturePhase::Commit),
        Nest2dEditorCommand::CanvasPointerUp { cancelled: true, .. } | Nest2dEditorCommand::CancelGesture | Nest2dEditorCommand::SetTool { .. } => {
            slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
            outcome.emit.artifact_mutations.clear();
            return Ok(());
        }
        _ => return Ok(()),
    };
    let projection = session.projection();
    let point = projection.fit.layout(at);
    let origin = match session.transient.drag_from.as_slice() { [x, y] => [*x, *y], _ => point };
    let origin_state = DragOrigin::from_value(open.context.clone()).map_err(|_| refusal("nest2d.gesture.invalid", "the drag origin is missing"))?;
    let stationary = phase == GesturePhase::Commit && (point[0] - origin[0]).hypot(point[1] - origin[1]) * projection.fit.scale < 2.0;
    if stationary && origin_state.pins.is_empty() {
        slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        outcome.emit.artifact_mutations.clear();
        return Ok(());
    }
    if !origin_state.sources_match(session.document, &origin_state.grabbed) {
        slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    let authored = origin_state.authored.clone();
    let mut grabbed = origin_state.grabbed.clone();
    let count = grabbed.len();
    let remaining: std::collections::BTreeSet<_> = held.placements.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
    grabbed.retain(|row| remaining.contains(&(row.part_id.as_str(), row.copy)) && crate::inferences::conversion::engine_placement(session.document, row).is_some());
    operations::reconcile_drag_rows(session.document, &authored, &mut grabbed);
    if count == 0 || remaining.len() != count || grabbed.len() != count {
        slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    let intent = if phase == GesturePhase::Commit {
        operations::DragIntent::Drop { pin: session.config.pin_on_drop, snap: session.config.snapping }
    } else {
        operations::DragIntent::Preview
    };
    let displayed = if matches!(intent, operations::DragIntent::Drop { snap: true, .. }) && grabbed.len() == 1 {
        scene::with_preview(session.document, session.preview, &Default::default())
    } else {
        std::borrow::Cow::Borrowed(session.document)
    };
    let mut rows = if stationary { grabbed } else { operations::drag_positions_at(&displayed, &projection.sheets, &grabbed, origin, point, intent) };
    if rows.len() != count || !origin_state.stock_sources_match(session.document, &rows) {
        slot.drive::<DragTool>(None, "nest2d-drag", GesturePhase::Abort(ToolAbortReason::Tool), None, seed)?;
        *outcome = dispatch(&Nest2dEditorCommand::CancelGesture, session)?;
        return Ok(());
    }
    if stationary {
        rows.retain(|row| origin_state.pin_for(row).is_some());
        for row in &mut rows {
            if origin_state.pin_for(row) == Some(false) {
                if let Some(placed) = authored.iter().find(|placed| placed.part_id == row.part_id && placed.copy == row.copy) {
                    *row = placed.clone();
                }
            }
        }
    }
    origin_state.apply_pins(&mut rows);
    let leaf = Nest2dMutation::MovePlacements(MovePlacements { placements: rows });
    let committed = slot.drive::<DragTool>(None, "nest2d-drag", phase, Some((None, leaf)), seed)?;
    if phase == GesturePhase::Commit {
        outcome.emit.artifact_mutations.clear();
        if let Some((transaction, mutations)) = committed {
            let rows = mutations.into_iter().flat_map(|mutation| match mutation {
                Nest2dMutation::MovePlacements(moved) => moved.placements,
                _ => Vec::new(),
            }).collect();
            let guarded = operations::guarded_moves(session.document, rows);
            if !guarded.is_empty() {
                outcome.emit = if seed.is_empty() { Emit::mutations(guarded) } else { Emit::commit_transaction(transaction, guarded) };
            }
        }
    }
    Ok(())
}

fn adopts_solver_pin(command: &Nest2dEditorCommand, active_tool: &str) -> bool {
    matches!(command, Nest2dEditorCommand::Pin { .. } | Nest2dEditorCommand::PinAll) ||
        (active_tool == tools::pin::TOOL_ID && matches!(command, Nest2dEditorCommand::CanvasPointerUp { cancelled: false, .. }))
}

pub(super) fn reads_solver_preview(command: &Nest2dEditorCommand, curve: bool, nest_run: Option<tools::nest::RunKind>) -> bool {
    use Nest2dEditorCommand as C;
    if matches!(command, C::FillRemaining) {
        return !curve && nest_run != Some(tools::nest::RunKind::SheetFill);
    }
    !matches!(command,
        C::AddPart { .. } | C::DeletePart { .. } | C::ChangePart { .. }
        | C::AddStock { .. } | C::DeleteStock { .. } | C::ChangeStock { .. } | C::ChangeRules { .. }
        | C::Unpin { .. } | C::UnpinAll | C::ClearUnpinned | C::SelectStep { .. }
        | C::ToggleSetting { .. } | C::SetTool { .. } | C::Measure { .. } | C::CancelGesture
        | C::CanvasPointerLeave | C::CanvasPointerUp { cancelled: true, .. } | C::CanvasDragLeave | C::ChangeCamera { .. }
        | C::RequestImport { .. } | C::ImportDocument { .. } | C::ExportDocument { .. }
        | C::SetActiveExample { .. }
    )
}

fn pins_only_held_drag(input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, selection: &[String]) -> bool {
    let (Nest2dEditorCommand::Pin { keys } | Nest2dEditorCommand::Unpin { keys }) = input.command else { return false };
    let Some(open) = input.context.and_then(|context| context.gesture().open()).filter(|open| open.verb == "nest2d-drag") else { return false };
    let [(_, Nest2dMutation::MovePlacements(held))] = open.entries.as_slice() else { return false };
    let keys = if keys.is_empty() { selection } else { keys };
    if keys.is_empty() { return false; }
    let held: std::collections::BTreeSet<_> = held.placements.iter().map(Nest2dPlacement::key).collect();
    keys.iter().all(|id| operations::parse_instance(id).is_some_and(|key| held.contains(&key)))
}

fn has_frozen_drag(command: &Nest2dEditorCommand, transient: &Nest2dTransient) -> bool {
    matches!(command, Nest2dEditorCommand::CanvasPointerMove { .. }) &&
        !transient.drag_keys.is_empty() &&
        scene::frozen_projection_fit(&transient.projection_stock, &transient.projection_copy,
            &transient.projection_fit, &transient.projection_offsets).is_some()
}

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

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Nest2dEditor>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Nest2dEditor>>, semio_framework_job::OriginalTurnFailure> {
        if self.completed || nest2d_command_id(input.command) != self.tool_id {
            return Err(refusal("nest2d.retained.route", "the bounded work rejects an undeclared or completed route").into());
        }
        let view = input.context.and_then(|context| context.view_state.as_deref());
        let active_tool = view.and_then(|view| view.active_tool_id.as_deref()).unwrap_or(input.config.active_tool.as_str());
        let adopts_pin = adopts_solver_pin(input.command, active_tool);
        if adopts_pin {
            if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "pin-source", preview: &[] });
            }
            cx.consume_fuel(1);
            input.snapshot_read.validate_current(input.snapshot, cx)?;
        }
        let original: Result<_, Fault> = (|| {
            let empty = Nest2dTransient::default();
            let transient: &Nest2dTransient = input.context.map_or(&empty, |context| context.transient.as_ref());
            let selection = input.interaction.selection.get(DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
            let config = armed(input.config, view.and_then(|view| view.active_tool_id.as_deref()));
            let original_run = input.context.and_then(|context| context.original_tool_run());
            let nest_run = tools::nest::active_kind(original_run.as_ref());
            let held_drag_pin = pins_only_held_drag(input, &selection);
            let has_active_payload = adopts_pin && !held_drag_pin && nest_run.is_some() && original_run.as_ref().is_some_and(|run| run.payload.is_some());
            let run = if !held_drag_pin && reads_solver_preview(input.command, input.snapshot.rules.linear.is_some(), nest_run) && !has_frozen_drag(input.command, transient) {
                tools::nest::run_view_for_revision(original_run, Some(input.operation.canonical_base_revision))
            } else {
                None
            };
            if adopts_pin && has_active_payload && run.is_none() {
                let message = view.map(|state| state.locale).map_or(
                    "The solver preview changed. Try pinning again. / Die Solver-Vorschau hat sich geändert. Bitte erneut fixieren.",
                    |locale| semio_plugin::surface_name(locale, "The solver preview changed. Try pinning again.", "Die Solver-Vorschau hat sich geändert. Bitte erneut fixieren."),
                );
                return Err(refusal("nest2d.pin.preview-stale", message));
            }
            let preview = run.as_ref().map_or(&[][..], |run| {
                if matches!(input.command, Nest2dEditorCommand::FillRemaining) { &run.best } else { run.displayed_rows() }
            });
            let session = Session { document: input.snapshot, config: &config, transient, selection: &selection, preview, held_reservations: run.as_ref().map_or(&[][..], |run| run.held_reservations_in_targets.as_slice()), linear: run.as_ref().and_then(|run| super::dispatch_commands::linear_command_preview(run, input.command)), linear_provisional: run.as_ref().is_some_and(|run| run.linear_provisional), nest_run, window_id: view.and_then(|view| view.window_id.as_deref().or(view.focused_window_id.as_deref())), locale: view.map(|view| view.locale) };
            let release = Nest2dEditorCommand::CancelGesture;
            let handled_release = matches!(input.command, Nest2dEditorCommand::CanvasPointerUp { .. })
                && input.context.is_some_and(|context| context.gesture().open().is_some_and(|gesture| matches!(gesture.verb.as_str(), "nest2d-drag" | "nest2d-linear-drag" | "nest2d-turn")));
            let mut outcome = if held_drag_pin { Outcome::default() } else { dispatch(if handled_release { &release } else { input.command }, &session)? };
            if adopts_pin && run.as_ref().is_some_and(|run| operations::adopts_reported_overlap(&outcome.emit.artifact_mutations, &run.overlapping)) {
                let message = session.locale.map_or(
                    "The suggested placement overlaps another part. / Die vorgeschlagene Platzierung schneidet ein anderes Teil.",
                    |locale| semio_plugin::surface_name(locale, "The suggested placement overlaps another part.", "Die vorgeschlagene Platzierung schneidet ein anderes Teil."),
                );
                return Err(refusal("nest2d.pin.preview-overlap", message));
            }
            drive_turn(input, &session, &mut outcome)?;
            drive_linear_drag(input, &session, &mut outcome)?;
            drive_stock_resize(input, &session, &mut outcome)?;
            drive_drag(input, &session, &mut outcome)?;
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
