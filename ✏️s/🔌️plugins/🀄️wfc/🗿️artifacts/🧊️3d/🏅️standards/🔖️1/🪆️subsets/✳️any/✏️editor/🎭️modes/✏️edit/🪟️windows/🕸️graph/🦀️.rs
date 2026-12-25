//! 🕸️ WFC `wfc-graph` window — the slot/adjacency canvas, on `SurfaceKind::NodeGraph`.
//!
//! ⚠️ **THIS FILE WAS COPIED FROM `wfc2d` (slice A5)** and `wfc3d` now extends its command forms with the third axis
//! (`z`, `depth`), the only divergence. It is written to be copyable: it knows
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
use std::collections::{BTreeMap, BTreeSet};
use store::Viewport2d;

//#region 🔖️Constants
/// 🪪️ The window kind id both `wfc2d` and `wfc3d` declare — one window kind, two artifacts.
pub const WFC_GRAPH_WINDOW: &str = "wfc-graph";
pub const WFC_GRAPH_BODY: &str = "wfc.graph";
const WFC_GRAPH_SURFACE: &str = "wfc.graph";
/// 🎯️ The interaction domain the canvas picks into.
pub const WFC_GRAPH_DOMAIN: &str = "slot";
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

//#region 🔖️Run
/// 🚦️ Where the solve shown on the canvas stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GraphRunPhase {
    #[default]
    Idle,
    Solving,
    Paused,
    Finished,
}

/// 🖍️ What the solve says about the slots, by slot id: the tile it collapsed to or the candidates still open, the slot
/// decided last, the slots the wave narrowed, the contradiction and the undone choices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphRun {
    pub phase: GraphRunPhase,
    pub collapsed: BTreeMap<String, String>,
    pub open: BTreeMap<String, u32>,
    pub active: Option<String>,
    pub wave: BTreeSet<String>,
    pub conflict: Option<String>,
    pub undone: BTreeSet<String>,
}
//#endregion 🔖️Run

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

fn z_arg() -> ActionArgDef {
    ActionArgDef::number("z", LocalizedLabel::native("Elevation (Z)", "Höhe über Grund (Z)")).default_value(&0.0)
}

fn depth_arg() -> ActionArgDef {
    ActionArgDef::number("depth", LocalizedLabel::native("Depth", "Tiefe")).default_value(&1.0)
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
        ActionArgDef::select("heuristic", LocalizedLabel::native("Heuristic", "Heuristik"), vec![
            ActionArgOption::new("weighted-entropy", LocalizedLabel::native("Weighted entropy", "Gewichtete Entropie")),
            ActionArgOption::new("mrv", LocalizedLabel::native("Minimum remaining values", "Minimale verbleibende Werte")),
            ActionArgOption::new("scanline", LocalizedLabel::native("Scanline", "Zeilenweise")),
        ]).default_value(&"weighted-entropy"),
        ActionArgDef::number("maxBacktracks", LocalizedLabel::native("Backtrack budget (blank: unlimited)", "Rücksprung-Budget (leer: unbegrenzt)")),
        ActionArgDef::select("restart", LocalizedLabel::native("Restart schedule", "Neustartplan"), vec![
            ActionArgOption::new("never", LocalizedLabel::native("Never", "Nie")),
            ActionArgOption::new("fixed", LocalizedLabel::native("Fixed", "Fest")),
            ActionArgOption::new("geometric", LocalizedLabel::native("Geometric", "Geometrisch")),
            ActionArgOption::new("luby", LocalizedLabel::native("Luby", "Luby")),
        ]).default_value(&"never"),
        ActionArgDef::number("restartBase", LocalizedLabel::native("Restart base (blank for never)", "Neustart-Basis (leer bei nie)")),
        ActionArgDef::number("restartFactor", LocalizedLabel::native("Restart factor (geometric only)", "Neustart-Faktor (nur geometrisch)")),
        ActionArgDef::number("maxAttempts", LocalizedLabel::native("Attempts", "Versuche")).default_value(&1.0),
    ]
}

/// 🧱️ The graph verbs every window of the artifact resolves: whole-artifact commands, every one `Migrated`.
pub fn commands() -> Vec<CommandDefinition> {
    let mut commands = vec![
            command("create-slot", "Create Slot", "Slot erstellen", vec![slot_arg(), x_arg(), y_arg(), z_arg(), width_arg(), height_arg(), depth_arg()]),
            command("delete-slot", "Delete Slot", "Slot löschen", vec![slot_arg()]),
            command("move-slot", "Move Slot", "Slot verschieben", vec![slot_arg(), x_arg(), y_arg(), z_arg()]),
            command("resize-slot", "Resize Slot", "Slot skalieren", vec![slot_arg(), width_arg(), height_arg(), depth_arg()]),
            command("connect-slots", "Connect Slots", "Slots verbinden", vec![
                ActionArgDef::text("id", LocalizedLabel::native("Adjacency", "Nachbarschaft")).required(),
                ActionArgDef::text("fromSlotId", LocalizedLabel::native("From Slot", "Von Slot")).required(),
                ActionArgDef::text("toSlotId", LocalizedLabel::native("To Slot", "Zu Slot")).required(),
                ActionArgDef::text("relation", LocalizedLabel::native("Relation", "Relation")),
            ]),
            command("disconnect-slots", "Disconnect Slots", "Slots trennen", vec![ActionArgDef::text("id", LocalizedLabel::native("Adjacency", "Nachbarschaft")).required()]),
            command("pin-slot", "Pin Slot", "Slot anheften", vec![slot_arg(), ActionArgDef::text("tileId", LocalizedLabel::native("Tile", "Kachel"))]),
            command("unpin-slot", "Unpin Slot", "Slot freigeben", vec![slot_arg()]),
            command("change-seed", "Change Seed", "Seed ändern", vec![ActionArgDef::number("seed", LocalizedLabel::native("Seed", "Seed")).default_value(&0.0)]),
            command("change-solver", "Change Solver", "Solver ändern", solver_args()).describe(semio_ui_locale::LocalizedLabel::native("Changes how the three-dimensional collapse searches for a solution, such as the heuristic, the backtracking limit and the random seed.", "Ändert, wie der dreidimensionale Kollaps nach einer Lösung sucht, etwa Heuristik, Rücksetzgrenze und Zufallsstartwert.")),
    ];
    for command in &mut commands {
        command.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    }
    commands
}
//#endregion 🔖️Definition

//#region 🔖️Projection
/// 🏷️ A node's caption: the slot id and its state in words, never by colour alone. Kept short on purpose: a window
/// body's owned text is capacity-bounded, and one oversized admission fails the WHOLE surface refresh, not just this row.
fn node_label(slot: &GraphSlotView, run: &GraphRun, locale: semio_ui_locale::Locale) -> String {
    let word = |en, de| semio_plugin::surface_name(locale, en, de);
    let mut label = slot.id.clone();
    if run.conflict.as_ref() == Some(&slot.id) {
        label = format!("{label} · {}", word("Contradiction", "Widerspruch"));
    } else if let Some(tile) = &slot.pinned_tile_id {
        label = format!("{label} · 📌 {}: {tile}", word("Pinned", "Angeheftet"));
    } else if let Some(tile) = run.collapsed.get(&slot.id) {
        label = format!("{label} · {}: {tile}", word("Collapsed", "Kollabiert"));
    } else if let Some(count) = run.open.get(&slot.id) {
        label = format!("{label} · {}: {count}", word("Candidates", "Kandidaten"));
    }
    if run.active.as_ref() == Some(&slot.id) {
        label = format!("▶ {label} · {}", word("just decided", "gerade entschieden"));
    }
    if run.undone.contains(&slot.id) {
        label = format!("{label} · {}", word("undone", "zurückgenommen"));
    }
    if label.len() > 96 {
        label.truncate((0..=93).rev().find(|at| label.is_char_boundary(*at)).unwrap_or(0));
        label.push_str("...");
    }
    label
}

/// 📶️ The `status_json` the node graph reads its status badges from; `None` when no slot has one.
pub fn status_json(run: &GraphRun, locale: semio_ui_locale::Locale) -> Option<String> {
    let mut rows = serde_json::Map::new();
    for slot in &run.wave {
        rows.insert(slot.clone(), serde_json::json!({ "status": "queued" }));
    }
    if let Some(slot) = &run.active {
        rows.insert(slot.clone(), serde_json::json!({ "status": "computing" }));
    }
    if let Some(slot) = &run.conflict {
        rows.insert(slot.clone(), serde_json::json!({ "status": "error", "message": semio_plugin::surface_name(locale, "No candidate is left.", "Kein Kandidat ist übrig.") }));
    }
    (!rows.is_empty()).then(|| serde_json::Value::Object(rows).to_string())
}

/// 📰️ The line above the canvas: where the run stands, how far it is and which slot it decided last.
pub fn run_caption(view: &impl SlotGraphView, run: &GraphRun, locale: semio_ui_locale::Locale) -> String {
    let word = |en, de| semio_plugin::surface_name(locale, en, de);
    let slots = view.graph_slots();
    let pinned = slots.iter().filter(|slot| slot.pinned_tile_id.is_some()).count();
    let collapsed = slots.iter().filter(|slot| slot.pinned_tile_id.is_none() && run.collapsed.contains_key(&slot.id)).count();
    let phase = if run.conflict.is_some() {
        word("Contradiction", "Widerspruch")
    } else {
        match run.phase {
            GraphRunPhase::Idle => word("No run", "Kein Lauf"),
            GraphRunPhase::Solving => word("Solving", "Löst"),
            GraphRunPhase::Paused => word("Paused", "Pausiert"),
            GraphRunPhase::Finished => word("Finished", "Fertig"),
        }
    };
    let mut caption = format!("{phase} · {}: {collapsed} · {}: {pinned} · {}: {}", word("Collapsed", "Kollabiert"), word("Pinned", "Angeheftet"), word("Slots", "Slots"), slots.len());
    if let Some(slot) = &run.active {
        caption = format!("{caption} · {}: {slot}", word("last", "zuletzt"));
    }
    caption
}

fn port(node_id: &str, port_id: &str, label: &str) -> NodeGraphPortRecord {
    NodeGraphPortRecord { id: format!("{node_id}@{port_id}"), label: Some(label.to_string()), ..Default::default() }
}

/// 🕸️ Projects a slot graph onto the canvas' own record types — one node per slot at its authored
/// rectangle, one edge per adjacency.
pub fn graph_records(view: &impl SlotGraphView, run: &GraphRun, locale: semio_ui_locale::Locale) -> (Vec<NodeGraphNodeRecord>, Vec<NodeGraphEdgeRecord>) {
    let slots = view.graph_slots();
    let nodes: Vec<NodeGraphNodeRecord> = slots
        .iter()
        .map(|slot| NodeGraphNodeRecord {
            id: slot.id.clone(),
            label: Some(node_label(slot, run, locale)),
            x: slot.x,
            y: slot.y,
            width: if slot.width > 0.0 { slot.width } else { 1.0 },
            height: if slot.height > 0.0 { slot.height } else { 1.0 },
            inputs: vec![port(&slot.id, WFC_GRAPH_PORT_IN, "adjacent")],
            outputs: vec![port(&slot.id, WFC_GRAPH_PORT_OUT, "adjacent")],
            icon: Some("square-dashed".into()),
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
/// 🕹️ Renders the editable slot graph in the shared domain. `selection` holds the picked targets, `slot:<id>` and
/// `edge:<id>`, so every pane highlights the same things without the window owning selection state.
pub fn render(view: &impl SlotGraphView, camera: GraphCamera, selection: &[String], run: &GraphRun, locale: semio_ui_locale::Locale) -> UiAssemblyResult<BuiltNode> {
    use semio_ui_contract::*;
    let (nodes, edges) = graph_records(view, run, locale);
    let viewport = Viewport2d { x: camera.x, y: camera.y, zoom: camera.zoom };
    let picked = |prefix: &str| selection.iter().filter_map(|target| target.strip_prefix(prefix).map(str::to_string)).collect::<Vec<_>>();
    let domain = NodeGraphInteractionDomain { id: WFC_GRAPH_DOMAIN.into(), node_target_prefix: "slot:".into(), edge_target_prefix: "edge:".into(), handle_target_prefix: "port:".into() };
    let scene = scene_surface(
        WFC_GRAPH_SURFACE,
        semio_ui_contract::SurfaceKind::NodeGraph,
        &NodeGraphScene { editable: Some(true), selection: picked("slot:"), highlighted: picked("edge:"), interaction_domain: Some(domain), status_json: status_json(run, locale), ..NodeGraphScene::base(nodes, edges, viewport) },
        semio_plugin::surface_name(locale, "Slot graph", "Slot-Graph"),
        None,
    )?;
    let message = run_caption(view, run, locale);
    let caption = text(Label::try_from(message.as_str()).map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.status.label"))?)
        .try_id("wfc.graph.status").map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.status.id"))?
        .try_label(message.as_str()).map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.status.aria"))?
        .try_build().map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.status.build"))?;
    column().grow(true).try_id("wfc.graph.body").map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.body.id"))?
        .try_children(vec![caption, scene]).map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.body.children"))?
        .try_build().map_err(|_| semio_plugin::ui_assembly_error("wfc-graph.body.build"))
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
