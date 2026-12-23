//! 🧮️ Computation columns and fit of the DAG model: the variadic plus threshold, label and divider columns, row divider spans and indices, name centres, row counts, node fitting, insert positions and I/O port angles. See [`super`].

use super::*;

pub const DAG_VARIADIC_PLUS_ZOOM_THRESHOLD: f64 = 1.5;

fn column_divider_offset(node: &DagNodeSpec) -> f64 {
    let (left, right) = dag_column_world_widths(node);
    let inner = node.width - 2.0 * DAG_NODE_PADDING;
    DAG_NODE_PADDING + inner * left / (left + right).max(1.0)
}

pub fn computation_column_divider_x(node: &DagNodeSpec) -> Option<f64> {
    match (node.inputs().is_empty(), node.outputs().is_empty()) {
        (true, true) => None,
        (false, false) => Some(node.x - node.width * 0.5 + column_divider_offset(node)),
        _ => Some(node.x),
    }
}

pub fn computation_input_column_x_bounds(node: &DagNodeSpec) -> Option<(f64, f64)> {
    if node.inputs().is_empty() && !node.variadic_inputs() {
        return None;
    }
    let left = node.x - node.width * 0.5;
    Some((left, computation_column_divider_x(node).unwrap_or(node.x)))
}

pub fn computation_output_column_x_bounds(node: &DagNodeSpec) -> Option<(f64, f64)> {
    if node.outputs().is_empty() && !node.variadic_outputs() {
        return None;
    }
    let right = node.x + node.width * 0.5;
    Some((computation_column_divider_x(node).unwrap_or(node.x), right))
}

pub fn computation_io_side_row_counts(node: &DagNodeSpec) -> (usize, usize) {
    match &node.kind {
        DagNodeKind::Computation { inputs, outputs, variadic_inputs, variadic_outputs } => {
            let input_rows = inputs.len() + usize::from(*variadic_inputs);
            let output_rows = outputs.len() + usize::from(*variadic_outputs);
            (input_rows, output_rows)
        }
        DagNodeKind::Cluster { inputs, outputs } => (inputs.len(), outputs.len()),
        DagNodeKind::AppInstance { inputs, outputs, .. } => (inputs.len(), outputs.len()),
        _ => (0, 0),
    }
}

pub fn channel_row_divider_y(node_y: f64, node_height: f64, after_row_index: usize) -> f64 {
    node_y - node_height * 0.5 + DAG_HEADER_HEIGHT + after_row_index as f64 * DAG_CHANNEL_ROW_HEIGHT
}

pub fn computation_channel_row_divider_x_span(node: &DagNodeSpec, side: ComputationChannelRowSide) -> (f64, f64) {
    let hw = node.width * 0.5;
    let left_edge = node.x - hw;
    let right_edge = node.x + hw;
    match (computation_column_divider_x(node), side) {
        (Some(divider_x), ComputationChannelRowSide::Input) => (left_edge, divider_x),
        (Some(divider_x), ComputationChannelRowSide::Output) => (divider_x, right_edge),
        (None, ComputationChannelRowSide::Input) | (None, ComputationChannelRowSide::Output) => (left_edge, right_edge),
    }
}

pub fn computation_io_side_row_divider_indices(side_rows: usize, grid_rows: usize) -> std::ops::Range<usize> {
    if side_rows == 0 || grid_rows <= 1 {
        return 0..0;
    }
    1..side_rows + usize::from(side_rows < grid_rows)
}

/// 📍️ World anchor of a node's title: the centre of its header.
pub fn computation_name_world_center(node: &DagNodeSpec, _label: &str, _paint_px: f64, _zoom: f64) -> (f64, f64) {
    (node.x, node.y - node.height * 0.5 + DAG_HEADER_HEIGHT * 0.5)
}

pub fn computation_channel_row_count(node: &DagNodeSpec) -> usize {
    match &node.kind {
        DagNodeKind::Computation { inputs, outputs, variadic_inputs, variadic_outputs } => computation_io_row_count(inputs.len(), outputs.len(), *variadic_inputs, *variadic_outputs) + DAG_COMPUTATION_HEADER_ROWS,
        DagNodeKind::Cluster { inputs, outputs } => computation_io_row_count(inputs.len(), outputs.len(), false, false) + DAG_COMPUTATION_HEADER_ROWS,
        _ => 0,
    }
}

/// 📐️ Gives a node the size its content asks for.
pub fn fit_node_size(node: &mut DagNodeSpec) {
    fit_node_size_with(node, None)
}

/// 📐️ [`fit_node_size`] for a node the host knows more about.
pub fn fit_node_size_with(node: &mut DagNodeSpec, facts: Option<&DagNodeFacts>) {
    let (width, height) = dag_footprint(node, facts);
    node.width = width;
    node.height = height;
}

pub fn variadic_input_insert_positions(node: &DagNodeSpec) -> Vec<(usize, f64, f64)> {
    if !node.variadic_inputs() {
        return vec![];
    }
    let row = node.inputs().len();
    vec![(row, node.x - node.width * 0.5 + DAG_NODE_PADDING, port_center_y(node, row))]
}

pub fn variadic_output_insert_positions(node: &DagNodeSpec) -> Vec<(usize, f64, f64)> {
    if !node.variadic_outputs() {
        return vec![];
    }
    let row = node.outputs().len();
    vec![(row, node.x + node.width * 0.5 - DAG_NODE_PADDING, port_center_y(node, row))]
}

pub(super) fn port_angle_on_side(index: usize, count: usize, left: bool) -> f64 {
    let t = (index as f64 + 0.5) / count as f64;
    let y = (t - 0.5) * 0.8;
    if left {
        std::f64::consts::PI + y * std::f64::consts::FRAC_PI_2 * 0.9
    } else {
        y * std::f64::consts::FRAC_PI_2 * 0.9
    }
}

/// 📐️ Rectangle-layout port angle (north-zero CCW) aligned with the port rows.
pub fn io_node_rect_port_angle(x: f64, y: f64, width: f64, height: f64, index: usize, _count: usize, left: bool) -> f64 {
    use canvas::Point;
    use semio_framework_graph_drawing::routing::rectangle_handle_angle_toward;
    let port_y = channel_row_center_y(y, height, index).min(y + height * 0.5);
    let port_x = if left { x - width * 0.5 } else { x + width * 0.5 };
    rectangle_handle_angle_toward(Point::new(x, y), width, height, Point::new(port_x, port_y))
}

pub fn io_node_rect_port_angle_for_node(node: &DagNodeSpec, port_index: usize, left: bool) -> f64 {
    io_node_rect_port_angle(node.x, node.y, node.width, node.height, port_index, 0, left)
}
