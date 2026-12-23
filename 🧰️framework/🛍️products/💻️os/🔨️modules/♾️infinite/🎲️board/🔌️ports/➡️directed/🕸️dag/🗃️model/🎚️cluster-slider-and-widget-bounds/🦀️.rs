//! 🎚️ Cluster, slider and widget bounds of the DAG model: the cluster explode hit, slider tracks, select, note, preview and action control bounds and the I/O node handle angles. See [`super`].

use super::*;

pub const DAG_CLUSTER_EXPLODE_HIT_SIZE: f64 = 14.0;

/// 💥️ World-space hit rect for the cluster explode affordance.
pub fn cluster_explode_hit_rect(node: &DagNodeSpec) -> Option<(f64, f64, f64, f64)> {
    if !matches!(node.kind, DagNodeKind::Cluster { .. }) {
        return None;
    }
    let size = DAG_CLUSTER_EXPLODE_HIT_SIZE;
    let x1 = node.x + node.width * 0.5 - DAG_NODE_PADDING;
    let y0 = node.y - node.height * 0.5 + (DAG_HEADER_HEIGHT - size) * 0.5;
    Some((x1 - size, y0, x1, y0 + size))
}

/// 💥️ Whether a world point hits the cluster explode affordance.
pub fn cluster_explode_hit(node: &DagNodeSpec, world_x: f64, world_y: f64) -> bool {
    cluster_explode_hit_rect(node).is_some_and(|(x0, y0, x1, y1)| point_in_rect(world_x, world_y, x0, y0, x1, y1))
}

pub fn point_in_rect(px: f64, py: f64, x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
    px >= x0.min(x1) && px <= x0.max(x1) && py >= y0.min(y1) && py <= y0.max(y1)
}

/// 📍️ World-space center of the draggable slider track.
pub fn slider_track_center(node: &DagNodeSpec) -> Option<(f64, f64)> {
    match &node.kind {
        DagNodeKind::Slider { .. } => {
            let (x0, y0, x1, y1) = slider_track_bounds(node);
            Some(((x0 + x1) * 0.5, (y0 + y1) * 0.5))
        }
        _ => None,
    }
}

fn control_or_empty(node: &DagNodeSpec) -> (f64, f64, f64, f64) {
    dag_control_bounds(node).unwrap_or((node.x, node.y, node.x, node.y))
}

pub fn slider_track_bounds(node: &DagNodeSpec) -> (f64, f64, f64, f64) {
    let (x0, y0, x1, y1) = control_or_empty(node);
    let readout = match &node.kind {
        DagNodeKind::Slider { min, max, step, .. } => dag_world_text_width(&dag_format_number(*min, *step)).max(dag_world_text_width(&dag_format_number(*max, *step))) + DAG_ICON_GAP,
        _ => 0.0,
    };
    (x0, y0, (x1 - readout).max(x0 + 24.0).min(x1), y1)
}

pub fn select_control_bounds(node: &DagNodeSpec) -> (f64, f64, f64, f64) {
    control_or_empty(node)
}

/// 📐️ Note node size from its text.
pub fn note_widget_size(text: &str) -> (f64, f64) {
    (dag_clamp_node_width(dag_world_text_width(text.lines().next().unwrap_or_default()) + DAG_NODE_PADDING * 2.0), dag_height_for_rows(2))
}

pub fn preview_content_bounds(node: &DagNodeSpec) -> (f64, f64, f64, f64) {
    dag_body_bounds(node, None)
}

pub fn action_control_bounds(node: &DagNodeSpec) -> (f64, f64, f64, f64) {
    control_or_empty(node)
}

pub fn set_slider_value_from_x(node: &mut DagNodeSpec, world_x: f64) -> Option<f64> {
    let (left, _, right, _) = slider_track_bounds(node);
    let DagNodeKind::Slider { min, max, step, value, .. } = &mut node.kind else {
        return None;
    };
    let span = (right - left).max(1e-6);
    let t = ((world_x - left) / span).clamp(0.0, 1.0);
    let raw = *min + t * (*max - *min);
    let stepped = if *step > 0.0 { (raw / *step).round() * *step } else { raw };
    *value = stepped.clamp(*min, *max);
    Some(*value)
}

/// 📐️ Places input handles on the left and output handles on the right of a rectangle node.
pub fn io_node_handle_angles(input_index: usize, input_count: usize, output_index: usize, output_count: usize) -> (f64, f64) {
    let input_angle = port_angle_on_side(input_index, input_count.max(1), true);
    let output_angle = port_angle_on_side(output_index, output_count.max(1), false);
    (input_angle, output_angle)
}
