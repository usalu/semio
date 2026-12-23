//! 📏️ Node sizes and port rows of the DAG model: the layout constants, the channel row side, the computation and widget sizes, the row and connector bounds and the port centres. See [`super`].

use super::*;

pub(super) const DAG_NODE_EDGE_INSET: f64 = ui_styling::metrics::dag::NODE_EDGE_INSET;

pub const DAG_DISTRIBUTE_MIN_GAP: f64 = ui_styling::metrics::board::LAYOUT_SIBLING_GAP;

pub const DAG_LABEL_SCREEN_PX: f64 = ui_styling::metrics::label::DAG_DEFAULT_PX;

pub const DAG_LABEL_COMPACT_SCREEN_PX: f64 = ui_styling::metrics::label::DAG_COMPACT_PX;

/// 🔢 How large a slider's value readout is against the board's own label size — the ratio the GPU
/// readout carried before it moved onto the HTML overlay beside the knob it belongs to.
pub const DAG_SLIDER_VALUE_LABEL_RATIO: f64 = 0.9;

pub enum ComputationChannelRowSide {
    Input,
    Output,
}

/// 🔢️ Row count for a computation node body from its IO and variadic flags.
pub fn computation_io_row_count(input_count: usize, output_count: usize, variadic_inputs: bool, variadic_outputs: bool) -> usize {
    let input_rows = input_count + usize::from(variadic_inputs);
    let output_rows = output_count + usize::from(variadic_outputs);
    input_rows.max(output_rows).max(1)
}

/// 📐️ Computation node height from its port rows.
pub fn computation_node_height(input_count: usize, output_count: usize, variadic_inputs: bool, variadic_outputs: bool) -> f64 {
    dag_height_for_rows(computation_io_row_count(input_count, output_count, variadic_inputs, variadic_outputs))
}

/// 🔤️ Splits a port's declared, comma-joined value schemas into the list the board intersects.
pub fn port_value_types(port: &IoPortSpec) -> Vec<String> {
    port.value_type.as_deref().map(|declared| declared.split(',').filter(|entry| !entry.is_empty()).map(str::to_string).collect()).unwrap_or_default()
}

fn computation_probe(name: &str, inputs: &[IoPortSpec], outputs: &[IoPortSpec]) -> DagNodeSpec {
    DagNodeSpec { name: name.to_string(), kind: DagNodeKind::Computation { inputs: inputs.to_vec(), outputs: outputs.to_vec(), variadic_inputs: false, variadic_outputs: false }, ..Default::default() }
}

/// 📐️ Width of a computation node from its name and port labels.
pub fn computation_node_width(name: &str, inputs: &[IoPortSpec], outputs: &[IoPortSpec]) -> f64 {
    dag_footprint(&computation_probe(name, inputs, outputs), None).0
}

/// 📐️ Width of a widget node known only by its name.
pub fn io_widget_width(name: &str) -> f64 {
    computation_node_width(name, &[], &[])
}

/// 📐️ Height of a widget node with one port row and one control row.
pub fn io_widget_height(_name: &str) -> f64 {
    dag_height_for_rows(2)
}

/// 📐️ Width of a slider node from its name and output.
pub fn slider_widget_width(name: &str, output: &IoPortSpec) -> f64 {
    computation_node_width(name, &[], std::slice::from_ref(output))
}

/// 📐️ Height of a slider node: its output row and its track row.
pub fn slider_widget_height() -> f64 {
    dag_height_for_rows(2)
}

pub(super) fn channel_row_center_y(node_y: f64, node_height: f64, row_index: usize) -> f64 {
    node_y - node_height * 0.5 + DAG_HEADER_HEIGHT + (row_index as f64 + 0.5) * DAG_CHANNEL_ROW_HEIGHT
}

pub fn channel_row_bounds(node: &DagNodeSpec, row_index: usize) -> (f64, f64, f64, f64) {
    let hw = node.width * 0.5;
    let y_center = channel_row_center_y(node.y, node.height, row_index);
    let half = DAG_CHANNEL_ROW_HEIGHT * 0.5;
    (node.x - hw, y_center - half, node.x + hw, y_center + half)
}

pub fn input_port_row_hit_bounds(node: &DagNodeSpec, port_index: usize) -> Option<(f64, f64, f64, f64)> {
    if port_index >= node.inputs().len() {
        return None;
    }
    let (x0, x1) = computation_channel_row_divider_x_span(node, ComputationChannelRowSide::Input);
    let y_center = port_center_y(node, port_index);
    Some((x0, y_center - DAG_CHANNEL_ROW_HEIGHT * 0.5, x1, y_center + DAG_CHANNEL_ROW_HEIGHT * 0.5))
}

pub fn output_port_row_hit_bounds(node: &DagNodeSpec, port_index: usize) -> Option<(f64, f64, f64, f64)> {
    if port_index >= node.outputs().len() {
        return None;
    }
    let (x0, x1) = computation_channel_row_divider_x_span(node, ComputationChannelRowSide::Output);
    let y_center = port_center_y(node, port_index);
    Some((x0, y_center - DAG_CHANNEL_ROW_HEIGHT * 0.5, x1, y_center + DAG_CHANNEL_ROW_HEIGHT * 0.5))
}

/// 🔌️ Share of a port ROW, from the node edge inward, that is the port's CONNECTOR: the zone a press
/// grabs a wire in, and the rect [`DagHost::entity_screen_json`] publishes as where that port is. One
/// geometry for both — publishing the whole row while grabbing a 6.5-world-unit disc at its edge made
/// the published centre unpressable at every zoom (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️generate-mode-interactions-2026-09-13.md` §4). The remainder of the row stays node body: a
/// computation node has NO header row ([`DAG_COMPUTATION_HEADER_ROWS`] is 0, its name is painted above
/// the rectangle), so without that remainder it would have nowhere left to be dragged by.
const DAG_PORT_CONNECTOR_ROW_SHARE: f64 = 0.4;

/// 🔌️ An input port's connector rect: the outer [`DAG_PORT_CONNECTOR_ROW_SHARE`] of its row, grown
/// outward past the node edge by the radius of the handle cap the engine paints there — so the zone
/// covers exactly what a user sees of the port, inside chrome and outside cap alike.
pub fn input_port_connector_bounds(node: &DagNodeSpec, port_index: usize) -> Option<(f64, f64, f64, f64)> {
    let (x0, y0, x1, y1) = input_port_row_hit_bounds(node, port_index)?;
    Some((x0 - DAG_HANDLE_WORLD_RADIUS, y0, (x0 + (x1 - x0) * DAG_PORT_CONNECTOR_ROW_SHARE).min(x1), y1))
}

/// 🔌️ An output port's connector rect — the same share measured inward from the node's right edge.
pub fn output_port_connector_bounds(node: &DagNodeSpec, port_index: usize) -> Option<(f64, f64, f64, f64)> {
    let (x0, y0, x1, y1) = output_port_row_hit_bounds(node, port_index)?;
    Some(((x1 - (x1 - x0) * DAG_PORT_CONNECTOR_ROW_SHARE).max(x0), y0, x1 + DAG_HANDLE_WORLD_RADIUS, y1))
}

pub(super) fn port_center_y(node: &DagNodeSpec, port_index: usize) -> f64 {
    channel_row_center_y(node.y, node.height, port_index)
}
