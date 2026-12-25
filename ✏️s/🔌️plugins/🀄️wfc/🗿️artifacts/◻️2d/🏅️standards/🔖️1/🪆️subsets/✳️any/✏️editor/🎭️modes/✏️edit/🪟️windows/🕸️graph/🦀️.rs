//! 🕸️ WFC `wfc-graph` window — the slot/adjacency canvas, on `SurfaceKind::NodeGraph`.
//!
//! ⚠️ **THIS FILE IS COPIED VERBATIM BY `wfc3d` (slice A5).** It is written to be copyable: it knows
//! NOTHING about `Wfc2dSnapshot`. Its whole view of a document is the local `SlotGraphView` trait
//! plus the two plain `GraphSlotView`/`GraphEdgeView` structs below — "slots with id/x/y/width/
//! height/pinned, and edges between them". `wfc3d` implements the same trait over `Wfc3dSnapshot`
//! (projecting `x`/`y` and dropping `z`) and copies this file unchanged, keeping the SAME window
//! kind id, the SAME body key constant names and the SAME action ids, so both artifacts present one
//! window to the shell. Anything artifact-specific belongs in the caller, never here.
//!
//! Gesture → mutation contract (the caller wires it; this file only declares the actions):
//! - dragging a node → ONE `move-slot` per gesture, never one per pointer tick (mid-drag frames ride
//!   the window transient, per "Per-Frame State Belongs In Window Transient");
//! - a connect gesture between two ports → ONE `connect-slots` carrying a fresh edge id;
//! - selecting a node and invoking `pin-slot`/`unpin-slot` → the pin verbs, using the pane's own
//!   armed tile (`Wfc2dConfig::active_tile_id`).
//!
//! Every node carries exactly one input port `adjacent-in` and one output port `adjacent-out`: the
//! adjacency graph is undirected, so the two ports exist only to give the canvas something to drag a
//! wire between. Edge direction on screen is the authored `from`→`to`, which the solver symmetrises.

use semio_framework::InteractiveJobClassification;
use semio_plugin::scene_surface;
use semio_plugin::ActionArgDef;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::NodeGraphEdgeRecord;
use semio_ui_declaration::ui::NodeGraphInteractionDomain;
use semio_plugin::NodeGraphNodeRecord;
use semio_plugin::NodeGraphPortRecord;
use semio_plugin::NodeGraphScene;
use semio_plugin::SurfaceKind;
use semio_plugin::UiAssemblyResult;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use store::Viewport2d;

//#region 🔖️Constants
/// 🪪️ The window kind id both `wfc2d` and `wfc3d` declare — one window kind, two artifacts.
pub const WFC_GRAPH_WINDOW: &str = "wfc-graph";
pub const WFC_GRAPH_BODY: &str = "wfc.graph";
const WFC_GRAPH_SURFACE: &str = "wfc.graph";
/// 🔌️ The single in/out port pair every slot node carries.
pub const WFC_GRAPH_PORT_IN: &str = "adjacent-in";
pub const WFC_GRAPH_PORT_OUT: &str = "adjacent-out";
//#endregion 🔖️Constants

//#region 🔖️View
/// 📍 One slot, as this window needs it — deliberately NOT the artifact's own slot type.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphSlotView {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub pinned_tile_id: Option<String>,
}

/// 🔗 One adjacency edge, as this window needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphEdgeView {
    pub id: String,
    pub from_slot_id: String,
    pub to_slot_id: String,
    pub relation: String,
}

/// 🚦️ What the node's status badge shows while a run works on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum GraphNodeStatus {
    #[default]
    Idle,
    Active,
    Wave,
    Contradiction(String),
}

/// 🏷️ What the caller knows about one node beyond its rectangle: the line it shows, its icon and its status.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphNodeMark {
    pub caption: String,
    pub icon: Option<&'static str>,
    pub status: GraphNodeStatus,
}

/// 🌊️ The transient layer over the authored graph: node marks by slot id, the picked ids and the edges a wave passes over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphOverlay {
    pub marks: std::collections::BTreeMap<String, GraphNodeMark>,
    pub selection: Vec<String>,
    pub highlighted: Vec<String>,
}

/// 🧩️ The ONLY contract this window has with a document. An artifact implements it by projecting its
/// own slots/edges; nothing else about the snapshot is reachable from here.
pub trait SlotGraphView {
    fn graph_slots(&self) -> Vec<GraphSlotView>;
    fn graph_edges(&self) -> Vec<GraphEdgeView>;
}

/// 🎥️ The pane's camera, passed in rather than read from any particular config type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphCamera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Default for GraphCamera {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, zoom: 1.0 }
    }
}
//#endregion 🔖️View

//#region 🔖️Definition
/// 🏷️ One command row plus the argument form the Actions pane stages for it. A verb that names an
/// entity and offers NO form is dispatched with an EMPTY id the moment its row is activated — the
/// caller then either mints an edit against nothing or is refused, and either way the pane reads as
/// inert. Every argument here is artifact-agnostic (ids and plain numbers), so `wfc3d` still copies
/// this file verbatim.
pub fn command(id: &'static str, en: &'static str, de: &'static str, args: Vec<ActionArgDef>) -> CommandDefinition {
    CommandDefinition { args, ..CommandDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), "document", ActionKind::Mutation) }
}

fn slot_arg() -> ActionArgDef {
    ActionArgDef::text("id", LocalizedLabel::native("Slot", "Slot")).required()
}

fn x_arg() -> ActionArgDef {
    ActionArgDef::number("x", LocalizedLabel::native("X", "X")).default_value(&0.0)
}

fn y_arg() -> ActionArgDef {
    ActionArgDef::number("y", LocalizedLabel::native("Y", "Y")).default_value(&0.0)
}

fn width_arg() -> ActionArgDef {
    ActionArgDef::number("width", LocalizedLabel::native("Width", "Breite")).default_value(&1.0)
}

fn height_arg() -> ActionArgDef {
    ActionArgDef::number("height", LocalizedLabel::native("Height", "Höhe")).default_value(&1.0)
}

/// 🧱️ Stitched into the editor manifest by the artifact's own `create_*_editor`. Every verb is
/// `Migrated`: a `BatchOnly` verb never reaches interactive dispatch and would be dead in the pane.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WFC_GRAPH_WINDOW.into(),
        label: LocalizedLabel::native("Graph", "Graph"),
        body_key: WFC_GRAPH_BODY.into(),
        surface_kind: SurfaceKind::NodeGraph,
        icon_id: "network".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
        interactions: Vec::new(),
    }
}

/// ⚙️ The solver settings form: select and number fields, each labelled in both languages; blank numbers mean unlimited or unset.
fn solver_args() -> Vec<ActionArgDef> {
    use semio_plugin::ActionArgOption;
    vec![
        ActionArgDef::select("heuristic", LocalizedLabel::native("Heuristic", "Slotwahl"), vec![
            ActionArgOption::new("weighted-entropy", LocalizedLabel::native("Weighted entropy", "Gewichtete Entropie")),
            ActionArgOption::new("mrv", LocalizedLabel::native("Minimum remaining values", "Minimale verbleibende Werte")),
            ActionArgOption::new("scanline", LocalizedLabel::native("Scanline", "Zeilenweise")),
        ]).default_value(&"weighted-entropy"),
        ActionArgDef::number("maxBacktracks", LocalizedLabel::native("Backtrack budget (blank: unlimited)", "Rücksprungbudget (leer = unbegrenzt)")),
        ActionArgDef::select("restart", LocalizedLabel::native("Restart schedule", "Neustartplan"), vec![
            ActionArgOption::new("never", LocalizedLabel::native("Never", "Nie")),
            ActionArgOption::new("fixed", LocalizedLabel::native("Fixed", "Fest")),
            ActionArgOption::new("geometric", LocalizedLabel::native("Geometric", "Geometrisch")),
            ActionArgOption::new("luby", LocalizedLabel::native("Luby", "Luby-Folge")),
        ]).default_value(&"never"),
        ActionArgDef::number("restartBase", LocalizedLabel::native("Restart base (blank for never)", "Neustart-Basis (leer = nie)")),
        ActionArgDef::number("restartFactor", LocalizedLabel::native("Restart factor (geometric only)", "Neustart-Faktor (nur geometrisch)")),
        ActionArgDef::number("maxAttempts", LocalizedLabel::native("Attempts", "Versuche")).default_value(&1.0),
    ]
}

/// 🧱️ The graph verbs every window of the artifact resolves: whole-artifact commands, every one `Migrated`.
pub fn commands() -> Vec<CommandDefinition> {
    let mut commands = vec![
            command("create-slot", "Create Slot", "Slot erstellen", vec![slot_arg(), x_arg(), y_arg(), width_arg(), height_arg()]),
            command("delete-slot", "Delete Slot", "Slot löschen", vec![slot_arg()]),
            command("move-slot", "Move Slot", "Slot verschieben", vec![slot_arg(), x_arg(), y_arg()]),
            command("resize-slot", "Resize Slot", "Slot skalieren", vec![slot_arg(), width_arg(), height_arg()]),
            command("connect-slots", "Connect Slots", "Slots verbinden", vec![
                ActionArgDef::text("id", LocalizedLabel::native("Adjacency", "Nachbarschaft")).required(),
                ActionArgDef::text("fromSlotId", LocalizedLabel::native("From Slot", "Von Slot")).required(),
                ActionArgDef::text("toSlotId", LocalizedLabel::native("To Slot", "Zu Slot")).required(),
                ActionArgDef::text("relation", LocalizedLabel::native("Relation", "Relation")),
            ]),
            command("disconnect-slots", "Disconnect Slots", "Slots trennen", vec![ActionArgDef::text("id", LocalizedLabel::native("Adjacency", "Nachbarschaft")).required()]),
            command("pin-slot", "Pin Slot", "Slot anheften", vec![slot_arg(), ActionArgDef::text("tileId", LocalizedLabel::native("Tile", "Kachel"))]),
            command("unpin-slot", "Unpin Slot", "Slot freigeben", vec![slot_arg()]),
            command("change-seed", "Change Seed", "Startwert ändern", vec![ActionArgDef::number("seed", LocalizedLabel::native("Seed", "Startwert")).default_value(&0.0)]),
            command("change-solver", "Change Solver", "Löser ändern", solver_args()),
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Projection
/// 🏷️ A node's caption: the slot id, plus the pinned tile when the author fixed one. Kept short on
/// purpose — a window body's owned text is capacity-bounded, and one oversized admission fails the
/// WHOLE surface refresh, not just this row.
fn node_label(slot: &GraphSlotView) -> String {
    let mut label = match &slot.pinned_tile_id {
        Some(tile) => format!("{} 📌 {tile}", slot.id),
        None => slot.id.clone(),
    };
    if label.len() > 96 {
        label.truncate(93);
        label.push_str("...");
    }
    label
}

fn port(node_id: &str, port_id: &str, label: &str) -> NodeGraphPortRecord {
    NodeGraphPortRecord { id: format!("{node_id}@{port_id}"), label: Some(label.to_string()), ..Default::default() }
}

/// 📶️ The `status_json` the node graph reads its status badges from; `None` when nothing is running.
pub fn status_json(overlay: &GraphOverlay) -> Option<String> {
    use semio_framework_pack_json::{object, Value};
    let rows: Vec<(String, Value)> = overlay
        .marks
        .iter()
        .filter_map(|(id, mark)| {
            let text = |value: &str| Value::String(value.into());
            let row = match &mark.status {
                GraphNodeStatus::Idle => return None,
                GraphNodeStatus::Active => object([("status".into(), text("computing"))]),
                GraphNodeStatus::Wave => object([("status".into(), text("queued"))]),
                GraphNodeStatus::Contradiction(message) => object([("status".into(), text("error")), ("message".into(), text(message))]),
            };
            Some((id.clone(), row))
        })
        .collect();
    (!rows.is_empty()).then(|| semio_framework_pack_json::to_string(&object(rows)))
}

/// 🎯️ The picked nodes, or the picked edges when no node is picked: the canvas highlights one kind at a time.
pub fn graph_selection(view: &impl SlotGraphView, selection: &[String]) -> (Vec<String>, Option<&'static str>) {
    let slots = view.graph_slots();
    let nodes: Vec<String> = selection.iter().filter(|id| slots.iter().any(|slot| slot.id == **id)).cloned().collect();
    if !nodes.is_empty() {
        return (nodes, None);
    }
    let edges: Vec<String> = view.graph_edges().into_iter().map(|edge| edge.id).filter(|id| selection.iter().any(|picked| picked.strip_prefix("edge:") == Some(id.as_str()))).collect();
    let granularity = (!edges.is_empty()).then_some("edge");
    (edges, granularity)
}

/// 🕸️ Projects a slot graph onto the canvas' own record types — one node per slot at its authored
/// rectangle, one edge per adjacency.
pub fn graph_records(view: &impl SlotGraphView, overlay: &GraphOverlay) -> (Vec<NodeGraphNodeRecord>, Vec<NodeGraphEdgeRecord>) {
    let slots = view.graph_slots();
    let nodes: Vec<NodeGraphNodeRecord> = slots
        .iter()
        .map(|slot| NodeGraphNodeRecord {
            id: slot.id.clone(),
            label: Some(overlay.marks.get(&slot.id).map_or_else(|| node_label(slot), |mark| mark.caption.clone())),
            x: slot.x,
            y: slot.y,
            width: if slot.width > 0.0 { slot.width } else { 1.0 },
            height: if slot.height > 0.0 { slot.height } else { 1.0 },
            inputs: vec![port(&slot.id, WFC_GRAPH_PORT_IN, "adjacent")],
            outputs: vec![port(&slot.id, WFC_GRAPH_PORT_OUT, "adjacent")],
            icon: Some(overlay.marks.get(&slot.id).and_then(|mark| mark.icon).unwrap_or("square-dashed").into()),
            ..Default::default()
        })
        .collect();
    let edges: Vec<NodeGraphEdgeRecord> = view
        .graph_edges()
        .iter()
        .map(|edge| NodeGraphEdgeRecord {
            id: edge.id.clone(),
            source_node_id: edge.from_slot_id.clone(),
            source_port_id: format!("{}@{}", edge.from_slot_id, WFC_GRAPH_PORT_OUT),
            target_node_id: edge.to_slot_id.clone(),
            target_port_id: format!("{}@{}", edge.to_slot_id, WFC_GRAPH_PORT_IN),
            label: (!edge.relation.is_empty()).then(|| edge.relation.clone()),
        })
        .collect();
    (nodes, edges)
}
//#endregion 🔖️Projection

//#region 🔖️Render
/// 🕹️ Renders the editable slot graph; picks on it write the framework selection of `domain`, so the window owns no selection state.
pub fn render(view: &impl SlotGraphView, camera: GraphCamera, domain: &str, overlay: &GraphOverlay, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    scene_surface(WFC_GRAPH_SURFACE, semio_ui_contract::SurfaceKind::NodeGraph, &scene(view, camera, domain, overlay), semio_plugin::surface_name(locale, "Slot graph", "Slot-Graph"), None)
}

/// 🎬️ The node-graph scene of [`render`]: record ids are bare, the domain's prefixes turn them into selection targets.
pub fn scene(view: &impl SlotGraphView, camera: GraphCamera, domain: &str, overlay: &GraphOverlay) -> NodeGraphScene {
    let (nodes, edges) = graph_records(view, overlay);
    let viewport = Viewport2d { x: camera.x, y: camera.y, zoom: camera.zoom };
    let (selection, granularity) = graph_selection(view, &overlay.selection);
    NodeGraphScene {
        editable: Some(true),
        interaction_domain: Some(NodeGraphInteractionDomain { id: domain.into(), node_target_prefix: "slot:".into(), edge_target_prefix: "edge:".into(), handle_target_prefix: "handle:".into() }),
        selection,
        selection_granularity: granularity.map(str::to_string),
        highlighted: overlay.highlighted.clone(),
        status_json: status_json(overlay),
        ..NodeGraphScene::base(nodes, edges, viewport)
    }
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
