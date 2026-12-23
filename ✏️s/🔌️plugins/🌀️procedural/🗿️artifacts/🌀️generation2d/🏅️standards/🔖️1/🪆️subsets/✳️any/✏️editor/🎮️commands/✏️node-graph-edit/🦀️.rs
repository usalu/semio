//! 🕸️ Generation2d command — `node-graph-edit`: the one verb both node-graph hosts dispatch for graph edits.
#![allow(clippy::result_large_err)]

use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfigMutation;
use semio_s_artifact_procedural_2d_mutations::host_connect_ports;
use semio_s_artifact_procedural_2d_mutations::host_disconnect;
use semio_s_artifact_procedural_2d_mutations::host_insert_port;
use semio_s_artifact_procedural_2d_mutations::host_remove_widget;
use semio_s_artifact_procedural_2d_model::with_host;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_procedural_2d_mut_widgets::change_slider_value;
use semio_s_artifact_procedural_2d_mut_widgets::move_nodes;

use semio_framework_tool_machine::{node_drag_emit, node_graph_edit_rows, NodeDragRecord, NodeGraphEditRow, NodePortSide};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_framework_artifact_flow_flow::FlowHostSnapshot;
use semio_os_flow::{FlowEvalSession, FlowHost};
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "node-graph-edit")]
pub struct NodeGraphEdit {
    pub operations_json: String,
}

/// 🧾️ The rows of one `nodeGraphEdit` batch through the ONE shared closed decoder (`🛠️tool-machine`
/// [`node_graph_edit_rows`], design §13.3): a whole-fixture host-snapshot row, an ambient-selection delete, an absolute
/// move, an unknown operation or any malformed row refuses the whole batch before anything is authored.
pub fn rows(payload: &NodeGraphEdit) -> Result<Vec<NodeGraphEditRow>, Fault> {
    let operations = semio_framework_pack_json::parse(&payload.operations_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| Fault::from(format!("nodeGraphEdit operations are not JSON: {error}")))?;
    node_graph_edit_rows(&semio_framework_value::DslValue::object([("operations".to_string(), semio_framework_pack_json::to_dsl_value(&operations))])).map_err(Fault::from)
}

/// ✂️ Cuts the wire `synapse_id`. When operator kinds are not yet contributed, the host rebuild can drop unresolved wires
/// before the cut runs; the canvas still names the document synapse, so that cut lands as a document-level
/// `disconnect-synapse`. A wire neither holds is refused.
fn cut(host: &mut FlowHost, host_snapshot: &FlowHostSnapshot, synapse_id: &str) -> Result<Vec<Generation2dMutation>, String> {
    match host_disconnect(host, synapse_id) {
        Ok(leaves) => Ok(leaves),
        Err(_) if host_snapshot.synapses.iter().any(|synapse| synapse.id == synapse_id) => Ok(vec![semio_s_artifact_procedural_2d_mut_synapses::disconnect_synapse(synapse_id.to_string())]),
        Err(error) => Err(error),
    }
}

/// 🧾️ The leaves one decoded batch yields:
/// - `setSlider {widgetId, value}` — the inline slider overlay's value: the ABSOLUTE `change-slider-value` leaf. A dragged
///   knob carries its press as the dispatch's own top-level `gesture`/`commit`, so the framework scrub machine (design
///   §13.1) keeps every tick provisional and commits the release as ONE edit; this handler never reads a gesture.
/// - `move {gestureId, nodeIds, dx, dy}` — the node-graph gesture record of a released node drag (design §13.3): the
///   relative `move-nodes` leaf, committed through the ONE node-drag machine as ONE tool transaction.
/// - `connect`, `disconnect`, `insertPort`, `delete {nodeIds, synapseIds}` — structural edits by the ids they name, authored
///   as the id-keyed leaves of the graph they leave behind; a refused host edit refuses the batch.
fn apply_rows(doc: &ArtifactView<'_, Generation2dSnapshot>, rows: &[NodeGraphEditRow]) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation>, Fault> {
    if let Some(row) = rows.iter().find_map(|row| match row {
        NodeGraphEditRow::Author(row) => Some(row),
        _ => None,
    }) {
        return Err(Fault::from(format!("nodeGraphEdit refusal: the graph has no operation {:?}", row.operation())));
    }
    let host_snapshot = &doc.snapshot.host_snapshot;
    let structural = rows.iter().any(|row| matches!(row, NodeGraphEditRow::Connect { .. } | NodeGraphEditRow::Disconnect { .. } | NodeGraphEditRow::InsertPort { .. } | NodeGraphEditRow::Delete { .. }));
    let mut refusal = None;
    let mut leaves = Vec::new();
    if structural {
        let retired = with_host(host_snapshot, |host| {
            for row in rows {
                let produced = match row {
                    NodeGraphEditRow::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => host_connect_ports(host, source_node_id, source_port_id, target_node_id, target_port_id),
                    NodeGraphEditRow::Disconnect { synapse_id } => cut(host, host_snapshot, synapse_id),
                    NodeGraphEditRow::InsertPort { node_id, side, index } => host_insert_port(host, node_id, matches!(side, NodePortSide::Input), *index as usize),
                    NodeGraphEditRow::Delete { node_ids, synapse_ids } => {
                        let mut cuts = Vec::new();
                        let mut failed = None;
                        for synapse_id in synapse_ids {
                            match cut(host, host_snapshot, synapse_id) {
                                Ok(mut produced) => cuts.append(&mut produced),
                                Err(error) => {
                                    failed = Some(error);
                                    break;
                                }
                            }
                        }
                        for node_id in node_ids.iter().filter(|_| failed.is_none()) {
                            match host_remove_widget(host, node_id) {
                                Ok(mut produced) => cuts.append(&mut produced),
                                Err(error) => {
                                    failed = Some(error);
                                    break;
                                }
                            }
                        }
                        failed.map_or(Ok(cuts), Err)
                    }
                    NodeGraphEditRow::Move(_) | NodeGraphEditRow::SetSlider { .. } | NodeGraphEditRow::Author(_) => Ok(Vec::new()),
                };
                match produced {
                    Ok(mut produced) => leaves.append(&mut produced),
                    Err(error) => {
                        refusal = Some(error);
                        break;
                    }
                }
            }
        });
        if let Err(error) = retired {
            for leaf in leaves { leaf.retire_cold(); }
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("flow.retained"), error.into_message()));
        }
    }
    if let Some(reason) = refusal {
        for leaf in leaves {
            leaf.retire_cold();
        }
        return Err(Fault::from(format!("nodeGraphEdit refusal: {reason}")));
    }
    leaves.extend(rows.iter().filter_map(|row| match row {
        NodeGraphEditRow::SetSlider { widget_id, value } => slider_leaf(host_snapshot, widget_id, *value),
        _ => None,
    }));
    let records: Vec<NodeDragRecord> = rows.iter().filter_map(|row| match row {
        NodeGraphEditRow::Move(record) => Some(record.clone()),
        _ => None,
    }).collect();
    let sliders_only = !rows.is_empty() && rows.iter().all(|row| matches!(row, NodeGraphEditRow::SetSlider { .. }));
    let ui_scope = if sliders_only { slider_gesture_ui_scope() } else { UiDirtyScope::default() };
    if records.is_empty() {
        return Ok(Emit { artifact_mutations: leaves, ui_scope, ..Default::default() });
    }
    leaves.extend(generation2d_node_drag_leaves(host_snapshot, &records));
    let gesture = records.first().map_or(NODE_GRAPH_EDIT_VERB, |record| record.gesture_id.as_str());
    Ok(generation2d_node_drag_emit(doc, NODE_GRAPH_EDIT_VERB, gesture, leaves))
}

/// 🪪️ The verb a node-graph tool transaction is scoped by: `<appId>#nodeGraphEdit`.
pub const NODE_GRAPH_EDIT_VERB: &str = "nodeGraphEdit";

/// 🛠️ ONE tool transaction of `leaves` through the ONE node-drag machine of `🛠️tool-machine` (design §13.3): the ref
/// minted from the admission's authoring seed, the host clock and `<appId>#<verb>`, for the press `gesture`. A view
/// without command authority publishes the leaves plainly; nothing yielded is the empty emit (zero trace).
pub fn generation2d_node_drag_emit(doc: &ArtifactView<'_, Generation2dSnapshot>, verb: &str, gesture: &str, leaves: Vec<Generation2dMutation>) -> Emit<Generation2dMutation, Generation2dConfigMutation> {
    node_drag_emit(semio_s_artifact_procedural_2d_model::GENERATION2D_EDITOR_APP_ID, verb, doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), gesture, leaves).into()
}

/// 🎚️ The ABSOLUTE `change-slider-value` leaf of one `setSlider` row, or nothing for a widget that is no slider or the
/// value the slider already holds.
pub(crate) fn slider_leaf(host_snapshot: &FlowHostSnapshot, widget_id: &str, value: f64) -> Option<Generation2dMutation> {
    host_snapshot
        .widgets
        .iter()
        .any(|widget| matches!(widget, semio_framework_artifact_flow_flow::Widget::InputSlider { id, value: current, .. } if id == widget_id && *current != value))
        .then(|| change_slider_value(widget_id, value))
}

/// 🚚️ The `move-nodes` leaves `records` mean on `host_snapshot`, one per record that moves, each over the record's nodes the
/// graph holds — a record naming no widget, or one whose offset moves nothing, yields no leaf.
pub fn generation2d_node_drag_leaves(host_snapshot: &FlowHostSnapshot, records: &[NodeDragRecord]) -> Vec<Generation2dMutation> {
    records
        .iter()
        .filter(|record| record.moves())
        .filter_map(|record| {
            let ids: Vec<String> = record.node_ids.iter().filter(|id| host_snapshot.widgets.iter().any(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget) == id.as_str())).cloned().collect();
            (!ids.is_empty()).then(|| move_nodes(ids, record.dx, record.dy))
        })
        .collect()
}

/// 🐢️ What ONE slider tick invalidates: the graph that draws the knob, the preview that re-evaluates,
/// and the two panels that read the moved value back.
pub fn slider_gesture_ui_scope() -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: vec![
            semio_s_artifact_procedural_2d_mode_edit::windows::flow::GENERATION2D_PLAY_BODY_MAIN.to_string(),
            semio_s_artifact_procedural_2d_mode_edit::windows::preview::GENERATION2D_PLAY_BODY_PREVIEW.to_string(),
        ],
        panel_bodies: vec![
            semio_s_artifact_procedural_2d_editor_panels::inspection::GENERATION2D_PLAY_BODY_INSPECTION.to_string(),
            semio_s_artifact_procedural_2d_editor_panels::document::GENERATION2D_PLAY_BODY_ARTIFACT.to_string(),
        ],
        utilities: false,
        tools: false,
        engagements: false,
        measures: false,
        labels: false,
    }
}

/// 🕹️ The one entry every route takes — `app_commands!`'s generated dispatch and the retained reducer alike: the decoded
/// rows name every entity they edit, so no route reads an ambient selection.
pub fn handle(payload: &NodeGraphEdit, doc: &ArtifactView<'_, Generation2dSnapshot>, _cfg: &ConfigView<'_, Generation2dConfig>, _session: &mut FlowEvalSession) -> Result<Emit<Generation2dMutation, Generation2dConfigMutation>, Fault> {
    apply_rows(doc, &rows(payload)?)
}

//#region 🧪️Tests
//#endregion 🧪️Tests
