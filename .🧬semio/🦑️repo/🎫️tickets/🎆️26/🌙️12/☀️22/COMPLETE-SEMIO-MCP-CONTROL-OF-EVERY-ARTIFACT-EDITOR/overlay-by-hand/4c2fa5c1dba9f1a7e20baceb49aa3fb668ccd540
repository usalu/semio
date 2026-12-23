//! 🧰️ Examples and graph editing of the WFC 3D editor: the example snapshots and the wire and slot graph edit gestures. See [`super`].

use super::*;

//#region 🔖️Editor
//#region 🔖️Examples
/// 📚️ Every bundled example the navbar picker offers, as `(id, snapshot)` — the ONE roster
/// `setActiveExample` resolves against, in the order `crate::examples::sources()` declares them.
pub const WFC_3D_EXAMPLE_IDS: [&str; 3] = [crate::examples::two_room_corridor::ID, crate::examples::wall_roof_facade_strip::ID, crate::examples::tower_stack::ID];

/// 📚️ The document one example id names. An EMPTY id is the shell's own "the app's default document"
/// (the picker's `No example` row and the boot announcement both send it), so it names the boot
/// example rather than faulting — but `setActiveExample` treats it as "change nothing", never as a reload; an id this artifact never registered faults instead of silently
/// opening a blank document.
pub fn example_snapshot(example_id: &str) -> Result<Wfc3dSnapshot, Fault> {
    match example_id {
        "" => Ok(crate::examples::two_room_corridor::snapshot()),
        id if id == crate::examples::two_room_corridor::ID => Ok(crate::examples::two_room_corridor::snapshot()),
        id if id == crate::examples::wall_roof_facade_strip::ID => Ok(crate::examples::wall_roof_facade_strip::snapshot()),
        id if id == crate::examples::tower_stack::ID => Ok(crate::examples::tower_stack::snapshot()),
        other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.example.unknown"), format!("wfc3d has no example '{other}'"))),
    }
}

/// 🔁️ The leaves that turn `current` into `next`, as ONE undoable edit: the seed and solver settings, then every wire, rule, slot and tile
/// `current` holds is removed (wires first so no slot cascades, rules before the tiles they name), then `next`'s tiles,
/// rules, slots and wires are created at their canonical positions. Nothing when the two are already equal, so re-picking
/// the document the pane holds leaves no history row, and an example switch can always be undone.
pub fn replace_document_mutations(current: &Wfc3dSnapshot, next: &Wfc3dSnapshot) -> Vec<Wfc3dMutation> {
    if current == next {
        return Vec::new();
    }
    let sorted = |ids: Vec<&String>| -> Vec<String> {
        let mut ids: Vec<String> = ids.into_iter().cloned().collect();
        ids.sort();
        ids
    };
    let mut leaves = Vec::new();
    if current.seed != next.seed {
        leaves.push(change_seed(next.seed));
    }
    if current.solver != next.solver {
        leaves.push(change_solver(next.solver.clone()));
    }
    leaves.extend(current.edges.iter().map(|edge| disconnect_slots(edge.id.clone())));
    leaves.extend(current.rules.iter().map(|rule| delete_rule(rule.id.clone())));
    leaves.extend(current.slots.iter().map(|slot| delete_slot(slot.id.clone())));
    leaves.extend(current.tiles.iter().map(|tile| delete_tile(tile.id.clone())));
    for (index, id) in sorted(next.tiles.iter().map(|tile| &tile.id).collect()).into_iter().enumerate() {
        if let Some(tile) = next.tiles.iter().find(|tile| tile.id == id) {
            leaves.push(create_tile(index, tile.clone()));
        }
    }
    for (index, id) in sorted(next.rules.iter().map(|rule| &rule.id).collect()).into_iter().enumerate() {
        if let Some(rule) = next.rules.iter().find(|rule| rule.id == id) {
            leaves.push(create_rule(index, rule.clone()));
        }
    }
    for (index, id) in sorted(next.slots.iter().map(|slot| &slot.id).collect()).into_iter().enumerate() {
        if let Some(slot) = next.slots.iter().find(|slot| slot.id == id) {
            leaves.push(create_slot(index, slot.clone()));
        }
    }
    for (index, id) in sorted(next.edges.iter().map(|edge| &edge.id).collect()).into_iter().enumerate() {
        if let Some(edge) = next.edges.iter().find(|edge| edge.id == id) {
            leaves.push(connect_slots(index, edge.clone()));
        }
    }
    leaves
}
//#endregion 🔖️Examples

//#region 🔖️GraphEdit
/// 🕸️ The `operations` array a `nodeGraphEdit` dispatch carries, as JSON text. Both graph canvases —
/// the wasm dag surface and React Flow — speak this one vocabulary (`move`/`connect`/`disconnect`),
/// so the command carries it verbatim and the document-aware mapping happens in
/// [`graph_edit_mutations`], where `z` and the edge roster are actually readable.
pub fn graph_operations_json(args: Option<&semio_framework_value::DslValue>) -> String {
    args.and_then(|value| value.get("operations")).map_or_else(|| "[]".into(), |operations| serde_json::Value::from(operations).to_string())
}

/// 🕹️ What ONE `nodeGraphEdit` batch asks for: the wire and slot edits the gesture drew, cut or deleted (`prepared`), and
/// the node-drag records of the slots it moved (canvas units).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wfc3dGraphGesture {
    pub prepared: Vec<Wfc3dMutation>,
    pub records: Vec<NodeDragRecord>,
}

/// 🕸️ Reads one released gesture of the closed node-graph record vocabulary (design §13.3, schema
/// `🧰️framework/🔨️modules/🛠️tool-machine/🧬️schema/🔣️node-graph-edit-rows`) — ONE `Emit`, so a drag is ONE undoable edit rather than one
/// per pointer tick.
///
/// - `move` is the drag record; it becomes a relative `drag-slots` in document units with `dz = 0` — the graph canvas
///   is a plan and never saw the third axis, so a drag cannot flatten a stack.
/// - `connect` mints a deterministic edge id from its endpoints and leaves nothing when that adjacency already exists,
///   because a duplicate id is a fatal mutation invariant, not a second edge.
/// - `disconnect` addresses an existing edge by id and leaves nothing when it is already gone.
/// - `delete` cuts the named adjacencies and deletes the named slots (each cascading its own wires).
/// - A malformed row refuses the whole batch by name; so do `setSlider` and `insertPort`, because a wfc slot graph has
///   no inline sliders and no variadic ports.
pub fn graph_edit_gesture(document: &Wfc3dSnapshot, operations_json: &str) -> Result<Wfc3dGraphGesture, Fault> {
    let refuse = |reason: String| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.node-graph.row"), format!("nodeGraphEdit refusal: {reason}"));
    let args: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(&format!("{{\"operations\":{operations_json}}}"), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refuse(format!("the operations are not JSON: {error}")))?;
    let rows = node_graph_edit_rows(&args).map_err(refuse)?;
    let mut edge_ids: Vec<String> = document.edges.iter().map(|edge| edge.id.clone()).collect();
    let mut gesture = Wfc3dGraphGesture::default();
    for row in rows {
        match row {
            NodeGraphEditRow::Move(record) => gesture.records.push(record),
            NodeGraphEditRow::Connect { source_node_id, target_node_id, .. } => {
                if let Some(connect) = new_wire(document, &mut edge_ids, &source_node_id, &target_node_id) {
                    gesture.prepared.push(connect);
                }
            }
            NodeGraphEditRow::Disconnect { synapse_id } => cut_wire(&mut edge_ids, &mut gesture.prepared, synapse_id),
            NodeGraphEditRow::Delete { node_ids, synapse_ids } => {
                for synapse_id in synapse_ids {
                    cut_wire(&mut edge_ids, &mut gesture.prepared, synapse_id);
                }
                for node_id in node_ids {
                    if document.slots.iter().any(|slot| slot.id == node_id) && !gesture.prepared.iter().any(|leaf| matches!(leaf, Wfc3dMutation::DeleteSlot(gone) if gone.id == node_id)) {
                        edge_ids.retain(|id| document.edges.iter().find(|edge| edge.id == *id).is_none_or(|edge| edge.from_slot_id != node_id && edge.to_slot_id != node_id));
                        gesture.prepared.push(delete_slot(node_id));
                    }
                }
            }
            NodeGraphEditRow::SetSlider { widget_id, .. } => return Err(refuse(format!("the wfc slot graph has no inline slider {widget_id:?}"))),
            NodeGraphEditRow::InsertPort { node_id, .. } => return Err(refuse(format!("wfc slot {node_id:?} has fixed ports"))),
        }
    }
    Ok(gesture)
}

/// ✂️ Cuts the adjacency `id` names, once per gesture, when the gesture still holds it.
fn cut_wire(edge_ids: &mut Vec<String>, prepared: &mut Vec<Wfc3dMutation>, id: String) {
    if edge_ids.contains(&id) {
        edge_ids.retain(|edge| edge != &id);
        prepared.push(disconnect_slots(id));
    }
}

/// 🧮️ The leaves one gesture means on `document` without a transaction — the wires and deletions first, then the drags.
pub fn graph_edit_mutations(document: &Wfc3dSnapshot, operations_json: &str) -> Result<Vec<Wfc3dMutation>, Fault> {
    let gesture = graph_edit_gesture(document, operations_json)?;
    let mut leaves = gesture.prepared;
    leaves.extend(drag::wfc3d_drag_leaves(document, &gesture.records, WFC_3D_GRAPH_UNIT));
    Ok(leaves)
}

/// 🔗 The `connect-slots` a wire from `from` to `to` adds, minting `edge-{from}-{to}` at its canonical index, or `None`
/// when either end is no slot, the wire loops, or the adjacency or id already exists.
fn new_wire(document: &Wfc3dSnapshot, edge_ids: &mut Vec<String>, from: &str, to: &str) -> Option<Wfc3dMutation> {
    if from.is_empty() || to.is_empty() || from == to {
        return None;
    }
    if !document.slots.iter().any(|slot| slot.id == from) || !document.slots.iter().any(|slot| slot.id == to) {
        return None;
    }
    if document.edges.iter().any(|edge| (edge.from_slot_id == from && edge.to_slot_id == to) || (edge.from_slot_id == to && edge.to_slot_id == from)) {
        return None;
    }
    let id = format!("edge-{from}-{to}");
    if edge_ids.contains(&id) {
        return None;
    }
    let connect = connect_slots(canonical_insertion_index(edge_ids.iter().cloned(), &id), SlotEdge { id: id.clone(), from_slot_id: from.to_string(), to_slot_id: to.to_string(), relation: WFC_3D_DEFAULT_RELATION.into() });
    edge_ids.push(id);
    edge_ids.sort();
    Some(connect)
}
//#endregion 🔖️GraphEdit

/// 📐️ A slot extent or tile weight the UI left at zero still has to be positive, or the mutation's
/// own invariant guard refuses it — the editor supplies the honest unit default rather than emitting
/// a command it knows will be rejected.
pub(super) fn positive_or(value: f64) -> f64 {
    if value > 0.0 {
        value
    } else {
        1.0
    }
}
//#endregion 🔖️Editor
