//! 🕸️ Generation3d command — `node-graph-edit`: the one verb both node-graph hosts dispatch for graph edits.
#![allow(clippy::result_large_err)]

use semio_s_artifact_procedural_3d_editor_config::Generation3dConfig;
use semio_s_artifact_procedural_3d_editor_config::Generation3dConfigMutation;
use semio_s_artifact_procedural_3d_mut_widgets::change_slider_value::change_slider_value;
use semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::{change_widget_input, WidgetInputValue};
use semio_s_artifact_procedural_3d_mut_widgets::move_nodes::move_nodes;
use semio_s_artifact_procedural_3d_mutations::Generation3dMutation;
use semio_s_artifact_procedural_3d_model::with_host;
use semio_s_artifact_procedural_3d_mutations::GraphEditor;
use semio_framework_tool_machine::{node_drag_emit, node_graph_edit_rows, NodeDragRecord, NodeGraphAuthoringRow, NodeGraphEditRow, NodePortSide};
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_framework_artifact_flow_flow::FlowHostSnapshot;
use semio_os_flow::FlowEvalSession;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "graph-edit")]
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

/// 🎛️ The input literal a typed `setNodeParam` value means; a reset or any other shape has none and refuses the batch.
fn param_input(value: &semio_framework_value::DslValue) -> Option<WidgetInputValue> {
    match value {
        semio_framework_value::DslValue::Bool(flag) => Some(WidgetInputValue::Boolean(*flag)),
        semio_framework_value::DslValue::String(text) => Some(WidgetInputValue::Text(text.clone())),
        _ => value.as_f64().map(WidgetInputValue::Number),
    }
}

/// 🧾️ The leaves one decoded batch yields:
/// - `setSlider {widgetId, value}` — the inline slider overlay's value: the ABSOLUTE `change-slider-value` leaf. A dragged
///   knob carries the press as the dispatch's own top-level `gesture`/`commit`, so the framework scrub machine (design
///   §13.1) keeps every tick provisional and commits the release as ONE edit; this handler never reads a gesture.
/// - `move {gestureId, nodeIds, dx, dy}` — the node-graph gesture record of a released node drag (design §13.3): the
///   relative `move-nodes` leaf, committed through the ONE node-drag machine as ONE tool transaction.
/// - `connect`, `disconnect`, `insertPort`, `delete {nodeIds, synapseIds}` — structural edits by the ids they name, authored
///   as the declared leaves each edit IS, cascades included (`GraphEditor`): a connect is the `disconnect-synapse` of the wire
///   its input drops and the `connect-synapse` of the new one, a port insertion the `update-widget` of the operator and the
///   `update-synapse` of every wire it renumbers, a delete the `disconnect-synapse` / `delete-widget-position` / `delete-widget`
///   of everything the node holds; a refused host edit refuses the batch.
fn apply_rows(doc: &ArtifactView<'_, Generation3dSnapshot>, rows: &[NodeGraphEditRow]) -> Result<Emit<Generation3dMutation, Generation3dConfigMutation>, Fault> {
    if let Some(row) = rows.iter().find_map(|row| match row {
        NodeGraphEditRow::Author(NodeGraphAuthoringRow::SetNodeParam { value, .. }) if param_input(value).is_some() => None,
        NodeGraphEditRow::Author(row) => Some(row),
        _ => None,
    }) {
        return Err(Fault::from(format!("nodeGraphEdit refusal: the graph has no operation {:?}", row.operation())));
    }
    let host_snapshot = &doc.snapshot.host_snapshot;
    let structural = rows.iter().any(|row| matches!(row, NodeGraphEditRow::Connect { .. } | NodeGraphEditRow::Disconnect { .. } | NodeGraphEditRow::InsertPort { .. } | NodeGraphEditRow::Delete { .. }));
    let mut leaves = if structural {
        with_host(host_snapshot, |host| {
            let mut editor = GraphEditor::new(host);
            for row in rows {
                let refused = |error: String| Fault::from(format!("nodeGraphEdit refusal: {error}"));
                match row {
                    NodeGraphEditRow::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => {
                        editor.connect_ports(source_node_id, source_port_id, target_node_id, target_port_id).map(drop).map_err(refused)?;
                    }
                    NodeGraphEditRow::Disconnect { synapse_id } => editor.disconnect(synapse_id).map_err(refused)?,
                    NodeGraphEditRow::InsertPort { node_id, side: NodePortSide::Input, index } => editor.add_input_port(node_id, *index as usize).map_err(refused)?,
                    NodeGraphEditRow::InsertPort { node_id, side: NodePortSide::Output, index } => editor.add_output_port(node_id, *index as usize).map_err(refused)?,
                    NodeGraphEditRow::Delete { node_ids, synapse_ids } => {
                        let held: Vec<&String> = synapse_ids.iter().filter(|id| editor.snapshot().synapses.iter().any(|synapse| synapse.id == **id)).collect();
                        for synapse_id in held {
                            editor.disconnect(synapse_id).map_err(refused)?;
                        }
                        for node_id in node_ids {
                            editor.remove_widget(node_id).map_err(refused)?;
                        }
                    }
                    NodeGraphEditRow::Move(_) | NodeGraphEditRow::SetSlider { .. } | NodeGraphEditRow::Author(_) => {}
                }
            }
            Ok::<_, Fault>(editor.finish())
        }).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("flow.retained"), error.into_message()))??
    } else {
        Vec::new()
    };
    leaves.extend(rows.iter().filter_map(|row| match row {
        NodeGraphEditRow::SetSlider { widget_id, value } => slider_leaf(host_snapshot, widget_id, *value),
        _ => None,
    }));
    leaves.extend(rows.iter().filter_map(|row| match row {
        NodeGraphEditRow::Author(NodeGraphAuthoringRow::SetNodeParam { node_id, key, value }) => param_input(value).map(|input| change_widget_input(node_id, key, input)),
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
    leaves.extend(generation3d_node_drag_leaves(host_snapshot, &records));
    let gesture = records.first().map_or("nodeGraphEdit", |record| record.gesture_id.as_str());
    Ok(node_drag_emit(semio_s_artifact_procedural_3d_model::GENERATION3D_EDITOR_APP_ID, "nodeGraphEdit", doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), gesture, leaves).into())
}

/// 🎚️ The ABSOLUTE `change-slider-value` leaf of one `setSlider` row, or nothing for a widget that is no slider or the
/// value the slider already holds.
pub(crate) fn slider_leaf(host_snapshot: &FlowHostSnapshot, widget_id: &str, value: f64) -> Option<Generation3dMutation> {
    host_snapshot
        .widgets
        .iter()
        .any(|widget| matches!(widget, semio_framework_artifact_flow_flow::Widget::InputSlider { id, value: current, .. } if id == widget_id && *current != value))
        .then(|| change_slider_value(widget_id, value))
}

/// 🚚️ The `move-nodes` leaves `records` mean on `host_snapshot`, one per record that moves, each over the record's nodes the
/// graph holds — a record naming no widget, or one whose offset moves nothing, yields no leaf.
pub(crate) fn generation3d_node_drag_leaves(host_snapshot: &FlowHostSnapshot, records: &[NodeDragRecord]) -> Vec<Generation3dMutation> {
    records
        .iter()
        .filter(|record| record.moves())
        .filter_map(|record| {
            let ids: Vec<String> = record.node_ids.iter().filter(|id| host_snapshot.widgets.iter().any(|widget| semio_s_artifact_procedural_3d_model::widget_id(widget) == id.as_str())).cloned().collect();
            (!ids.is_empty()).then(|| move_nodes(ids, record.dx, record.dy))
        })
        .collect()
}

/// 🐢️ What ONE slider tick actually invalidates: the graph that draws the knob, the preview that
/// re-evaluates, and the two panels that read the moved value back. Everything else — the catalogue,
/// the utilities, tools, engagements, measures and labels — is identical before and after, and
/// re-rendering it was a whole-shell refresh charged to every frame of a drag.
pub fn slider_gesture_ui_scope() -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: vec![
            semio_s_artifact_procedural_3d_mode_edit::windows::flow::GENERATION_3D_PLAY_BODY_MAIN.to_string(),
            semio_s_artifact_procedural_3d_mode_edit::windows::preview::GENERATION_3D_PLAY_BODY_PREVIEW.to_string(),
        ],
        panel_bodies: vec![
            semio_s_artifact_procedural_3d_editor_panels::inspection::GENERATION_3D_PLAY_BODY_INSPECTION.to_string(),
            semio_s_artifact_procedural_3d_editor_panels::artifact::GENERATION_3D_PLAY_BODY_ARTIFACT.to_string(),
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
pub fn handle(payload: &NodeGraphEdit, doc: &ArtifactView<'_, Generation3dSnapshot>, _cfg: &ConfigView<'_, Generation3dConfig>, _session: &mut FlowEvalSession) -> Result<Emit<Generation3dMutation, Generation3dConfigMutation>, Fault> {
    apply_rows(doc, &rows(payload)?)
}

