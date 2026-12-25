//! 🕸️ Graph view, args and gestures: the graph view, the editor, the command argument readers, the graph gestures and node graph edit, the example document and the guards. See [`super`].

use super::*;
use crate::editor::wfc2d::collapse_view::{contradiction_words, caption, Wfc2dCollapseView, Wfc2dSlotState};

//#region 🔖️GraphView
/// 📦️ The widest and the only height of a slot's node as the graph engine lays it out, and the room kept beside and below it.
const GRAPH_NODE: [f64; 2] = [220.0, 58.0];
const GRAPH_GAP: [f64; 2] = [60.0, 20.0];
/// 🧮️ The most slots whose tightest neighbour decides the scale.
const GRAPH_SCALE_SAMPLES: usize = 64;

/// 🔭️ Canvas world units per document unit on the slot graph: the median over the slots of what each needs so that its
/// node clears its tightest neighbour. It reads positions only, so a run or a selection never moves a node, and
/// `wfc2d_drag_tool` divides a released drag by the same figure.
pub fn wfc2d_graph_scale(document: &Wfc2dSnapshot) -> f64 {
    let room = [GRAPH_NODE[0] + GRAPH_GAP[0], GRAPH_NODE[1] + GRAPH_GAP[1]];
    let mut needs: Vec<f64> = document
        .slots
        .iter()
        .step_by(document.slots.len().div_ceil(GRAPH_SCALE_SAMPLES).max(1))
        .filter_map(|slot| document.slots.iter().map(|other| (room[0] / (other.x - slot.x).abs()).min(room[1] / (other.y - slot.y).abs())).filter(|need| need.is_finite()).reduce(f64::max))
        .collect();
    needs.sort_by(f64::total_cmp);
    needs.get(needs.len() / 2).copied().unwrap_or_else(|| room[0] / document.slots.first().map_or(1.0, |slot| slot.width.max(1.0)))
}

/// 🕸️ The `wfc-graph` window's whole view of this document — see that window's own doc comment for
/// why the projection lives here and not there (so `wfc3d` can copy the window file verbatim).
pub struct Wfc2dGraphView<'a>(pub &'a Wfc2dSnapshot);

impl graph::SlotGraphView for Wfc2dGraphView<'_> {
    fn graph_slots(&self) -> Vec<graph::GraphSlotView> {
        let scale = wfc2d_graph_scale(self.0);
        self.0
            .slots
            .iter()
            .map(|slot| graph::GraphSlotView {
                id: slot.id.clone(),
                x: slot.x * scale,
                y: slot.y * scale,
                width: slot.width * scale,
                height: slot.height * scale,
                pinned_tile_id: slot.pinned_tile_id.clone(),
            })
            .collect()
    }
    fn graph_edges(&self) -> Vec<graph::GraphEdgeView> {
        self.0.edges.iter().map(|edge| graph::GraphEdgeView { id: edge.id.clone(), from_slot_id: edge.from_slot_id.clone(), to_slot_id: edge.to_slot_id.clone(), relation: edge.relation.clone() }).collect()
    }
}

/// 🔤️ The characters of a caption the widest node still draws whole.
const CAPTION_CHARACTERS: usize = 20;
/// 🔣️ The characters the signs, their space and the ellipsis may take beside a selected slot's whole name.
const CAPTION_SIGN_CHARACTERS: usize = 6;

/// 🌊️ What the graph shows over the authored slots: a caption its node can draw (a selected slot always keeps its whole name), the state icon and status, the picked ids and the edges the wave passes.
pub fn wfc2d_graph_overlay(document: &Wfc2dSnapshot, view: &Wfc2dCollapseView, selection: &[String], locale: semio_ui_locale::Locale) -> graph::GraphOverlay {
    let marks = document
        .slots
        .iter()
        .zip(&view.slots)
        .map(|(slot, state)| {
            let picked = selection.contains(&slot.id);
            let room = if picked { CAPTION_CHARACTERS.max(slot.id.chars().count() + CAPTION_SIGN_CHARACTERS) } else { CAPTION_CHARACTERS };
            let icon = match state.state {
                Wfc2dSlotState::Contradiction => "triangle-alert",
                Wfc2dSlotState::Pinned => "lock",
                Wfc2dSlotState::Collapsed => "square-check",
                Wfc2dSlotState::Open | Wfc2dSlotState::Restricted => "square-dashed",
            };
            let status = match state {
                state if state.state == Wfc2dSlotState::Contradiction => graph::GraphNodeStatus::Contradiction(contradiction_words(locale, state.count)),
                state if state.active => graph::GraphNodeStatus::Active,
                state if state.wave => graph::GraphNodeStatus::Wave,
                _ => graph::GraphNodeStatus::Idle,
            };
            (slot.id.clone(), graph::GraphNodeMark { caption: caption(state, room), icon: Some(icon), status })
        })
        .collect();
    graph::GraphOverlay { marks, selection: selection.to_vec(), highlighted: view.wave_edges.clone() }
}
//#endregion 🔖️GraphView

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct Wfc2dEditor;

//#region 🔖️Args
/// 🔑️ The value of `key`; an edited control that names `key` in `field` sends it as `value`.
pub(super) fn arg<'a>(args: Option<&'a semio_framework_value::DslValue>, key: &str) -> Option<&'a semio_framework_value::DslValue> {
    match args {
        Some(semio_framework_value::DslValue::Object(entries)) => {
            let edited = entries.iter().any(|(name, value)| name == "field" && matches!(value, semio_framework_value::DslValue::String(field) if field == key));
            let name = if edited { "value" } else { key };
            entries.iter().find(|(found, _)| found == name).map(|(_, value)| value)
        }
        _ => None,
    }
}

pub(super) fn arg_f64(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: f64) -> f64 {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::Number(number)) => number.as_f64(),
        Some(semio_framework_value::DslValue::String(text)) => text.parse().unwrap_or(fallback),
        _ => fallback,
    }
}

pub(super) fn arg_u64(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: u64) -> u64 {
    let value = arg_f64(args, key, fallback as f64);
    if value.is_finite() && value >= 0.0 {
        value as u64
    } else {
        fallback
    }
}

pub(super) fn arg_bool(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: bool) -> bool {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::Bool(value)) => *value,
        Some(semio_framework_value::DslValue::String(text)) => text == "true",
        _ => fallback,
    }
}

pub(super) fn arg_string(args: Option<&semio_framework_value::DslValue>, key: &str) -> String {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::String(text)) => text.clone(),
        Some(other) => semio_framework_pack_json::to_json_string(other),
        None => String::new(),
    }
}

/// 📚️ An id list argument: a JSON array of strings or one comma-separated string.
pub(super) fn arg_list(args: Option<&semio_framework_value::DslValue>, key: &str) -> Vec<String> {
    let parts: Vec<String> = match arg(args, key) {
        Some(semio_framework_value::DslValue::Array(values)) => values.iter().filter_map(|value| match value { semio_framework_value::DslValue::String(text) => Some(text.clone()), _ => None }).collect(),
        Some(semio_framework_value::DslValue::String(text)) => text.split(',').map(str::to_string).collect(),
        _ => Vec::new(),
    };
    parts.into_iter().map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect()
}

/// 🏷️ An optional string argument: absent or empty answers `None`, so a rule with no relation scope
/// and a rule whose relation is the empty string cannot be confused.
pub(super) fn arg_optional_string(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<String> {
    let value = arg_string(args, key);
    (!value.is_empty()).then_some(value)
}

/// 🆔️ A fresh `{prefix}-{n}` id, the lowest `n` from 1 `taken` does not claim.
pub(super) fn wfc2d_fresh_id(prefix: &str, taken: impl Fn(&str) -> bool) -> Result<String, Fault> {
    (1..=u64::MAX).map(|index| format!("{prefix}-{index}")).find(|candidate| !taken(candidate)).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.id.taken"), format!("every {prefix} id is taken")))
}

/// 🖼️ The media an authoring verb names: a `shape` (`empty`, `square`, `diamond`, `triangle`, `bitmap`) painted in `color` (`#rrggbb` or `#rrggbbaa`).
/// A blank shape is `empty`; a shape with a blank colour is the neutral slate.
pub(super) fn wfc2d_authored_media(shape: &str, color: &str) -> Result<Wfc2dTileMedia, Fault> {
    use crate::schema::snapshot::{Wfc2dBitmapMedia, Wfc2dColor, Wfc2dPathSegment, Wfc2dSegmentTo, Wfc2dVectorMedia, Wfc2dVectorPath};
    let invalid = |what: &str, value: &str| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.media.invalid"), format!("wfc2d media {what} '{value}' is not valid"));
    if shape.is_empty() || shape == "empty" {
        return Ok(Wfc2dTileMedia::Empty);
    }
    let digits = color.trim_start_matches('#');
    let digits = if digits.is_empty() { "94a3b8" } else { digits };
    let channel = |at: usize| digits.get(at..at + 2).and_then(|pair| u32::from_str_radix(pair, 16).ok());
    let fill = match digits.len() {
        6 | 8 if digits.is_ascii() => match (channel(0), channel(2), channel(4), if digits.len() == 8 { channel(6) } else { Some(255) }) {
            (Some(r), Some(g), Some(b), Some(a)) => Wfc2dColor { r, g, b, a },
            _ => return Err(invalid("color", color)),
        },
        _ => return Err(invalid("color", color)),
    };
    let polygon = |points: &[[f64; 2]]| {
        let mut segments: Vec<Wfc2dPathSegment> = points.iter().enumerate().map(|(index, to)| if index == 0 { Wfc2dPathSegment::Move(Wfc2dSegmentTo { to: *to }) } else { Wfc2dPathSegment::Line(Wfc2dSegmentTo { to: *to }) }).collect();
        segments.push(Wfc2dPathSegment::Close);
        Wfc2dTileMedia::Vector(Wfc2dVectorMedia { paths: vec![Wfc2dVectorPath { segments, fill: Some(fill), stroke: None, stroke_width: 0.0 }] })
    };
    match shape {
        "square" => Ok(polygon(&[[0.05, 0.05], [0.95, 0.05], [0.95, 0.95], [0.05, 0.95]])),
        "diamond" => Ok(polygon(&[[0.5, 0.05], [0.95, 0.5], [0.5, 0.95], [0.05, 0.5]])),
        "triangle" => Ok(polygon(&[[0.5, 0.05], [0.95, 0.95], [0.05, 0.95]])),
        "bitmap" => Ok(Wfc2dTileMedia::Bitmap(Wfc2dBitmapMedia { width: 1, height: 1, palette: vec![fill], pixels: "AA==".into() })),
        other => Err(invalid("shape", other)),
    }
}

/// 🪟️ The localized text of a body key no window declares.
pub(super) fn wfc2d_unknown_body(body_key: &str, locale: semio_ui_locale::Locale) -> String {
    match locale {
        semio_ui_locale::Locale::En => format!("Unknown view: {body_key}"),
        semio_ui_locale::Locale::De => format!("Unbekannte Ansicht: {body_key}"),
    }
}
//#endregion 🔖️Args

//#region 🕹️GraphGestures
/// 🆔️ A fresh edge id for a wire the canvas just drew — `{from}-{to}`, suffixed until it is free, so
/// the same gesture repeated twice cannot collide with the edge it already made.
pub(super) fn wfc2d_fresh_edge_id(document: &Wfc2dSnapshot, from: &str, to: &str) -> String {
    let base = format!("{from}-{to}");
    if !document.edges.iter().any(|edge| edge.id == base) {
        return base;
    }
    let mut index = 2u32;
    loop {
        let candidate = format!("{base}-{index}");
        if !document.edges.iter().any(|edge| edge.id == candidate) {
            return candidate;
        }
        index += 1;
    }
}

/// 🕹️ What ONE `nodeGraphEdit` batch asks for: the wire and slot edits the gesture drew, cut or deleted (`prepared`), and
/// the node-drag records of the slots it moved (canvas units).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wfc2dGraphGesture {
    pub prepared: Vec<Wfc2dMutation>,
    pub records: Vec<NodeDragRecord>,
}

/// 🕹️ Reads ONE `nodeGraphEdit` batch of the closed node-graph record vocabulary (design §13.3, schema
/// `🧰️framework/🔨️modules/🛠️tool-machine/🧬️schema/🔣️node-graph-edit-rows`) in row order, each row to its intent leaf: `move` → the drag
/// record (relative `drag-slots`), `connect` → `connect-slots` between two slots, `disconnect` → `disconnect-slots` of an
/// adjacency, `delete` → the named adjacencies cut and the named slots deleted (each cascading its own wires). A
/// malformed row refuses the whole batch by name; so do `setSlider` and `insertPort`, because a wfc slot graph has no
/// inline sliders and no variadic ports. A row whose target the document no longer holds (a wire already drawn, an
/// adjacency already cut) leaves nothing.
pub fn wfc2d_node_graph_edit(document: &Wfc2dSnapshot, operations_json: &str) -> Result<Wfc2dGraphGesture, Fault> {
    let refuse = |reason: String| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.node-graph.row"), format!("nodeGraphEdit refusal: {reason}"));
    let args: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(&format!("{{\"operations\":{operations_json}}}"), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refuse(format!("the operations are not JSON: {error}")))?;
    let rows = node_graph_edit_rows(&args).map_err(refuse)?;
    let mut gesture = Wfc2dGraphGesture::default();
    for row in rows {
        match row {
            NodeGraphEditRow::Move(record) => gesture.records.push(record),
            NodeGraphEditRow::Connect { source_node_id, target_node_id, .. } => {
                if let Some(edge) = wfc2d_new_wire(document, &gesture.prepared, &source_node_id, &target_node_id) {
                    gesture.prepared.push(connect_slots(edge));
                }
            }
            NodeGraphEditRow::Disconnect { synapse_id } => wfc2d_cut_wire(document, &mut gesture.prepared, synapse_id),
            NodeGraphEditRow::Delete { node_ids, synapse_ids } => {
                for synapse_id in synapse_ids {
                    wfc2d_cut_wire(document, &mut gesture.prepared, synapse_id);
                }
                for node_id in node_ids {
                    if document.slots.iter().any(|slot| slot.id == node_id) && !gesture.prepared.iter().any(|leaf| matches!(leaf, Wfc2dMutation::DeleteSlot(gone) if gone.id == node_id)) {
                        gesture.prepared.push(delete_slot(node_id));
                    }
                }
            }
            NodeGraphEditRow::SetSlider { widget_id, .. } => return Err(refuse(format!("the wfc slot graph has no inline slider {widget_id:?}"))),
            NodeGraphEditRow::InsertPort { node_id, .. } => return Err(refuse(format!("wfc slot {node_id:?} has fixed ports"))),
            NodeGraphEditRow::Author(row) => return Err(refuse(format!("the wfc slot graph has no operation {:?}", row.operation()))),
        }
    }
    Ok(gesture)
}

/// ✂️ Cuts the adjacency `id` names, once per gesture, when the document holds it.
fn wfc2d_cut_wire(document: &Wfc2dSnapshot, prepared: &mut Vec<Wfc2dMutation>, id: String) {
    if document.edges.iter().any(|edge| edge.id == id) && !prepared.iter().any(|leaf| matches!(leaf, Wfc2dMutation::DisconnectSlots(cut) if cut.id == id)) {
        prepared.push(disconnect_slots(id));
    }
}

/// 🔗️ The edge a wire from `from` to `to` adds, or `None` when either end is no slot, the wire loops, or the
/// adjacency already exists in the document or in this gesture.
fn wfc2d_new_wire(document: &Wfc2dSnapshot, prepared: &[Wfc2dMutation], from: &str, to: &str) -> Option<Wfc2dSlotEdge> {
    if from == to || !document.slots.iter().any(|slot| slot.id == from) || !document.slots.iter().any(|slot| slot.id == to) {
        return None;
    }
    let drawn = prepared.iter().any(|leaf| matches!(leaf, Wfc2dMutation::ConnectSlots(wire) if same_adjacency((&wire.edge.from_slot_id, &wire.edge.to_slot_id), (from, to))));
    if drawn || document.edges.iter().any(|edge| same_adjacency((&edge.from_slot_id, &edge.to_slot_id), (from, to))) {
        return None;
    }
    Some(Wfc2dSlotEdge { id: wfc2d_fresh_edge_id(document, from, to), from_slot_id: from.to_string(), to_slot_id: to.to_string(), relation: crate::schema::snapshot::WFC_2D_DEFAULT_RELATION.into() })
}

/// 🔗️ Whether two endpoint pairs name the SAME adjacency. `wfc-graph`'s two ports exist only to give
/// the canvas something to drag a wire between — the relation itself is undirected and the solver
/// symmetrises it, so `(a, b)` and `(b, a)` are one adjacency and never a removal plus an addition.
fn same_adjacency(left: (&str, &str), right: (&str, &str)) -> bool {
    (left.0 == right.0 && left.1 == right.1) || (left.0 == right.1 && left.1 == right.0)
}
//#endregion 🕹️GraphGestures

//#region 🗃️Examples
/// 🗃️ The document one registered example id names, or `None` for an id this subset never shipped —
/// the picker offers exactly `crate::examples::sources()`, so an unknown id is a real fault, not a
/// silent blank document.
pub fn wfc2d_example_document(example_id: &str) -> Option<Wfc2dSnapshot> {
    match if example_id.is_empty() { crate::examples::two_room_corridor::ID } else { example_id } {
        crate::examples::two_room_corridor::ID => Some(crate::examples::two_room_corridor::document()),
        crate::examples::wall_roof_facade_strip::ID => Some(crate::examples::wall_roof_facade_strip::document()),
        crate::examples::hex_ring::ID => Some(crate::examples::hex_ring::document()),
        crate::examples::terrain_ring::ID => Some(crate::examples::terrain_ring::document()),
        _ => None,
    }
}

//#endregion 🗃️Examples

//#region 🛂️Guards
/// 🛂️ Refuses a verb that names an entity the open document does not hold. A palette row carries a
/// STATIC argument default, so a default authored against one example reaches the guest unchanged
/// after the picker loads another — and a mutation against a missing id is either a fatal outcome the
/// ledger still journals or a silent no-op. Both read to a user as "the button did nothing"; a named
/// domain fault reads as what it is.
pub(super) fn require_slot(document: &Wfc2dSnapshot, id: &str) -> Result<(), Fault> {
    match document.slots.iter().any(|slot| slot.id == id) {
        true => Ok(()),
        false => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.slot.unknown-slot"), format!("this document declares no slot '{id}'"))),
    }
}

pub(super) fn require_tile(document: &Wfc2dSnapshot, id: &str) -> Result<(), Fault> {
    match document.tiles.iter().any(|tile| tile.id == id) {
        true => Ok(()),
        false => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.tile.unknown-tile"), format!("this document declares no tile '{id}'"))),
    }
}

pub(super) fn require_edge(document: &Wfc2dSnapshot, id: &str) -> Result<(), Fault> {
    match document.edges.iter().any(|edge| edge.id == id) {
        true => Ok(()),
        false => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.edge.unknown-edge"), format!("this document declares no adjacency '{id}'"))),
    }
}

pub(super) fn require_rule(document: &Wfc2dSnapshot, id: &str) -> Result<(), Fault> {
    match document.rules.iter().any(|rule| rule.id == id) {
        true => Ok(()),
        false => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.rule.unknown-rule"), format!("this document declares no rule '{id}'"))),
    }
}

pub(super) fn require_fresh(taken: bool, entity: &'static str, id: &str) -> Result<(), Fault> {
    match taken {
        false => Ok(()),
        true => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.id.taken"), format!("this document already holds a {entity} '{id}'"))),
    }
}
//#endregion 🛂️Guards
//#endregion 🔖️Editor
