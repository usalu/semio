//! 🧱️ Node footprint of the DAG model: the one world-unit layout of a node — header, port rows, body rows and footer — whose size follows its content and never the zoom. See [`super`].

use super::*;

pub const DAG_HEADER_HEIGHT: f64 = ui_styling::metrics::dag::HEADER_HEIGHT;
pub const DAG_FOOTER_HEIGHT: f64 = ui_styling::metrics::dag::FOOTER_HEIGHT;
pub const DAG_NODE_PADDING: f64 = ui_styling::metrics::dag::NODE_PADDING;
pub const DAG_COLUMN_GAP: f64 = ui_styling::metrics::dag::NODE_COLUMN_GAP;
pub const DAG_ICON_SIZE: f64 = ui_styling::metrics::dag::ICON_SIZE;
pub const DAG_ICON_GAP: f64 = ui_styling::metrics::dag::ICON_GAP;
pub const DAG_MIN_NODE_WIDTH: f64 = ui_styling::metrics::dag::NODE_MIN_WIDTH;
pub const DAG_MAX_NODE_WIDTH: f64 = ui_styling::metrics::dag::NODE_MAX_WIDTH;
pub const DAG_BODY_ROWS_MAX: usize = 8;

const BADGE_SLOT: f64 = 10.0;
const VALUE_SLOT: f64 = 40.0;
const IMAGE_ROWS: usize = 4;
const CLUSTER_ROWS: usize = 3;
const IMAGE_WIDTH: f64 = 120.0;

/// 📏️ World width of `text` at the world text size every footprint is measured with.
pub fn dag_world_text_width(text: &str) -> f64 {
    canvas::text::label_table_width(text.trim(), ui_styling::metrics::label::DAG_TEXT_WORLD_PX)
}

/// 🔢️ Port rows of a node: the longer of its two sides, variadic insert rows included.
pub fn dag_port_row_count(node: &DagNodeSpec) -> usize {
    let inputs = node.inputs().len() + usize::from(node.variadic_inputs());
    let outputs = node.outputs().len() + usize::from(node.variadic_outputs());
    inputs.max(outputs)
}

fn has_control(node: &DagNodeSpec, facts: Option<&DagNodeFacts>) -> bool {
    matches!(node.kind, DagNodeKind::Slider { .. } | DagNodeKind::Select { .. } | DagNodeKind::Note { .. } | DagNodeKind::Action { .. } | DagNodeKind::Export { .. }) || facts.is_some_and(|facts| facts.control.is_some())
}

fn preview_row_count(content: &DagPreviewContent, expanded: &DagExpandedPaths) -> usize {
    match content {
        DagPreviewContent::Empty | DagPreviewContent::Scalar { .. } => 1,
        DagPreviewContent::Image { .. } => IMAGE_ROWS,
        DagPreviewContent::Tree { json } => preview_tree_rows(json, expanded, "", 0).len().clamp(1, DAG_BODY_ROWS_MAX),
    }
}

/// 🔢️ Body rows below the port rows: the control, the picture or the preview.
pub fn dag_body_row_count(node: &DagNodeSpec, facts: Option<&DagNodeFacts>) -> usize {
    let content = match &node.kind {
        DagNodeKind::Preview { content, expanded, .. } => preview_row_count(content, expanded),
        DagNodeKind::Image { .. } | DagNodeKind::Screen { .. } => IMAGE_ROWS,
        DagNodeKind::Cluster { .. } => CLUSTER_ROWS,
        DagNodeKind::AppInstance { .. } => 1,
        _ => 0,
    };
    content + usize::from(has_control(node, facts))
}

/// 📐️ Height of a node with `rows` rows between header and footer.
pub fn dag_height_for_rows(rows: usize) -> f64 {
    DAG_HEADER_HEIGHT + rows.max(1) as f64 * DAG_CHANNEL_ROW_HEIGHT + DAG_FOOTER_HEIGHT
}

fn widest_port(ports: &[IoPortSpec]) -> f64 {
    ports.iter().filter(|port| port.visible).map(|port| dag_world_text_width(dag_port_short_label(port))).fold(0.0, f64::max)
}

fn carries_value_slot(node: &DagNodeSpec) -> bool {
    matches!(node.kind, DagNodeKind::Computation { .. } | DagNodeKind::Cluster { .. } | DagNodeKind::AppInstance { .. }) && !node.outputs().is_empty()
}

/// ↔️ World widths the two port columns ask for.
pub fn dag_column_world_widths(node: &DagNodeSpec) -> (f64, f64) {
    let slot = if carries_value_slot(node) { VALUE_SLOT } else { 0.0 };
    (widest_port(node.inputs()), widest_port(node.outputs()) + slot)
}

fn header_width(name: &str) -> f64 {
    DAG_NODE_PADDING * 2.0 + DAG_ICON_SIZE + DAG_ICON_GAP + dag_world_text_width(name) + BADGE_SLOT
}

fn ports_width((left, right): (f64, f64)) -> f64 {
    let gap = if left > 0.0 && right > 0.0 { DAG_COLUMN_GAP } else { 0.0 };
    DAG_NODE_PADDING * 2.0 + left + gap + right
}

fn text_width_in_node(text: &str) -> f64 {
    DAG_NODE_PADDING * 2.0 + dag_world_text_width(text.lines().next().unwrap_or_default())
}

fn content_width(node: &DagNodeSpec) -> f64 {
    match &node.kind {
        DagNodeKind::Note { text, .. } => text_width_in_node(text),
        DagNodeKind::Image { .. } | DagNodeKind::Screen { .. } => IMAGE_WIDTH,
        DagNodeKind::Select { options, .. } => options.iter().map(|option| text_width_in_node(option) + DAG_ICON_SIZE).fold(0.0, f64::max),
        DagNodeKind::Action { label, .. } => text_width_in_node(label) + DAG_ICON_SIZE,
        DagNodeKind::Preview { content, expanded, .. } => match content {
            DagPreviewContent::Empty => 0.0,
            DagPreviewContent::Scalar { text } => text_width_in_node(text),
            DagPreviewContent::Image { .. } => IMAGE_WIDTH,
            DagPreviewContent::Tree { json } => preview_tree_rows(json, expanded, "", 0)
                .iter()
                .take(DAG_BODY_ROWS_MAX)
                .map(|row| {
                    let toggle = if row.has_children { DAG_PREVIEW_TOGGLE_WIDTH + 2.0 } else { 0.0 };
                    let line = if row.has_children && row.expanded { row.label.clone() } else { format!("{}: {}", row.label, row.summary) };
                    text_width_in_node(&line) + row.depth as f64 * DAG_PREVIEW_TREE_INDENT + toggle
                })
                .fold(0.0, f64::max),
        },
        _ => 0.0,
    }
}

/// ↔️ A width held between the narrowest and the widest node, in whole world units.
pub fn dag_clamp_node_width(width: f64) -> f64 {
    width.ceil().clamp(DAG_MIN_NODE_WIDTH, DAG_MAX_NODE_WIDTH)
}

/// 📐️ Width and height of a node in world units.
pub fn dag_footprint(node: &DagNodeSpec, facts: Option<&DagNodeFacts>) -> (f64, f64) {
    let explode = if matches!(node.kind, DagNodeKind::Cluster { .. }) { DAG_CLUSTER_EXPLODE_HIT_SIZE + DAG_ICON_GAP } else { 0.0 };
    let persistent = facts.and_then(|facts| facts.error.as_ref()).filter(|error| error.persistent).map_or(0.0, |error| text_width_in_node(&error.short));
    let width = (header_width(&node.name) + explode).max(ports_width(dag_column_world_widths(node))).max(content_width(node)).max(persistent);
    (dag_clamp_node_width(width), dag_height_for_rows(dag_port_row_count(node) + dag_body_row_count(node, facts)))
}

fn port_rows_bottom(node: &DagNodeSpec) -> f64 {
    node.y - node.height * 0.5 + DAG_HEADER_HEIGHT + dag_port_row_count(node) as f64 * DAG_CHANNEL_ROW_HEIGHT
}

/// 🎛️ World rect of the control row, the first body row.
pub fn dag_control_bounds(node: &DagNodeSpec) -> Option<(f64, f64, f64, f64)> {
    let top = port_rows_bottom(node);
    let bottom = top + DAG_CHANNEL_ROW_HEIGHT;
    let half = node.width * 0.5 - DAG_NODE_PADDING;
    (half > 0.0 && bottom <= node.y + node.height * 0.5 + 1e-6).then(|| (node.x - half, top + 0.5, node.x + half, bottom - 0.5))
}

/// 🖼️ World rect of the body below the control row and above the footer.
pub fn dag_body_bounds(node: &DagNodeSpec, facts: Option<&DagNodeFacts>) -> (f64, f64, f64, f64) {
    let control = if has_control(node, facts) { DAG_CHANNEL_ROW_HEIGHT } else { 0.0 };
    let half = node.width * 0.5 - DAG_NODE_PADDING;
    (node.x - half, port_rows_bottom(node) + control, node.x + half, node.y + node.height * 0.5 - DAG_FOOTER_HEIGHT)
}
