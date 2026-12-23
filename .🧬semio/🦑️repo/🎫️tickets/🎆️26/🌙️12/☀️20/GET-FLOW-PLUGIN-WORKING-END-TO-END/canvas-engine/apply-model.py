"""🗃️ DAG model: one footprint, row layout for every level, level table, placement and the new modules."""
from patch import *

lib = MODEL + "🦀️.rs"
sub(lib, "pub use labels_and_paint_helpers::{\n    handle_cap_fill_path, handle_cap_peak, handle_cap_stroke_path, label_overlay_rows_for_node, node_caption_delegated_to_js_overlay, node_label_text, paint_cluster_affordances, paint_computation_column_divider, paint_computation_node_name,\n    paint_computing_border_arc, paint_eval_status_border, paint_io_widget_channel_borders, paint_io_widget_name, paint_node_name_horizontal, paint_note_caret_bar, paint_slider_name, paint_variadic_plus_controls, should_paint_node_lod_icon,\n};",
    "pub use labels_and_paint_helpers::{handle_cap_fill_path, handle_cap_peak, handle_cap_stroke_path, paint_computing_border_arc, paint_eval_status_border, paint_note_caret_bar};\n\n#[path = \"🧾️node-facts/🦀️.rs\"]\nmod node_facts;\npub use node_facts::{dag_category_color, DagClusterPicture, DagControlFact, DagControlKind, DagErrorFact, DagNodeFacts, DagPortFacts};\n\n#[path = \"🧱️footprint/🦀️.rs\"]\nmod footprint;\npub use footprint::{\n    dag_body_bounds, dag_body_row_count, dag_clamp_node_width, dag_column_world_widths, dag_control_bounds, dag_footprint, dag_height_for_rows, dag_port_row_count, dag_world_text_width, DAG_BODY_ROWS_MAX, DAG_COLUMN_GAP, DAG_FOOTER_HEIGHT, DAG_HEADER_HEIGHT, DAG_ICON_GAP,\n    DAG_ICON_SIZE, DAG_MAX_NODE_WIDTH, DAG_MIN_NODE_WIDTH, DAG_NODE_PADDING,\n};\n\n#[path = \"🏷️node-rows/🦀️.rs\"]\nmod node_rows;\npub use node_rows::{\n    dag_choose_label, dag_cut_typed_text, dag_format_number, dag_level_mix, dag_line_height, dag_node_rows, dag_port_candidates, dag_port_short_label, dag_rows_at_zoom, dag_secondary_px, dag_text_px, dag_text_row_value, DagRowAlign, DagRowInput, DagRowRole, DagRowTone,\n    DagTextRow, DAG_LEVEL_FADE,\n};\n\n#[path = \"🗂️spatial-index/🦀️.rs\"]\nmod spatial_index;\npub use spatial_index::{DagSpatialIndex, DAG_INDEX_CELL};\n\n#[path = \"🧲️free-placement/🦀️.rs\"]\nmod free_placement;\npub use free_placement::{dag_nearest_free_position, dag_spread_columns, DAG_PLACEMENT_GAP};")
sub(lib, "output_port_row_hit_bounds, port_value_types, slider_widget_height, slider_widget_width, ComputationChannelRowSide, DAG_COMPONENT_WIDTH, DAG_DISTRIBUTE_MIN_GAP, DAG_IO_COLUMN_WIDTH, DAG_LABEL_COMPACT_SCREEN_PX, DAG_LABEL_SCREEN_PX,\n    DAG_SLIDER_VALUE_LABEL_RATIO,",
    "output_port_row_hit_bounds, port_value_types, slider_widget_height, slider_widget_width, ComputationChannelRowSide, DAG_DISTRIBUTE_MIN_GAP, DAG_LABEL_COMPACT_SCREEN_PX, DAG_LABEL_SCREEN_PX, DAG_SLIDER_VALUE_LABEL_RATIO,")
sub(lib, "io_port_column_width, ", "")
sub(lib, "use node_sizes_and_port_rows::{channel_row_center_y, computation_port_center_y, io_widget_label_center, port_center_y, DAG_NODE_EDGE_INSET};", "use node_sizes_and_port_rows::{channel_row_center_y, port_center_y, DAG_NODE_EDGE_INSET};")
sub(lib, "use preview_content_layout::{preview_content_node_size, preview_image_node_size, uses_computation_layout};", "use preview_content_layout::{preview_content_node_size, preview_image_node_size};")
sub(lib, "computation_name_world_center, computation_output_column_x_bounds, fit_node_size, io_node_rect_port_angle,", "computation_name_world_center, computation_output_column_x_bounds, fit_node_size, fit_node_size_with, io_node_rect_port_angle,")
sub(lib, "use computation_columns_and_fit::{computation_input_label_x, computation_output_label_x, io_widget_name_column_bounds, port_angle_on_side};", "use computation_columns_and_fit::port_angle_on_side;")
sub(lib, "use cycle_layout_and_extension::{DAG_LODS, DAG_LOD_ZOOM_SHIFT};", "use cycle_layout_and_extension::DAG_LODS;")
sub(lib, "use node_style_colors_and_lod::DAG_LABEL_SCREEN_INSET;\n", "")

labels = MODEL + "🖍️labels-and-paint-helpers/🦀️.rs"
sub(labels, "handle caps, port and node label rows, the variadic plus controls, the node name paint, the channel borders, the cluster affordances, the computing border and the note caret.", "handle caps, the computing and status borders and the note caret.")
text = read(labels)
start = text.index("\n/// 🏷️ `above_body`") if "\n/// 🏷️ `above_body`" in text else text.index("pub fn label_overlay_rows_for_node")
head_end = text.rfind("\n}\n", 0, start) + len("\n}\n")
tail = text.index("#[allow(clippy::too_many_arguments, reason = \"internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention\")]\npub fn paint_computing_border_arc")
files[labels] = text[:head_end] + "\n" + text[tail:]
cut(labels, "#[allow(clippy::too_many_arguments, reason = \"internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention\")]\npub fn paint_note_caret_bar", None, """/// ✍️ The caret of a note being edited, inside its centred control text.
#[allow(clippy::too_many_arguments, reason = "internal rendering helper takes scene/camera/viewport/geometry/color context flatly, matching this crate's paint_* convention")]
pub fn paint_note_caret_bar(scene: &mut canvas::Scene, aff: &canvas::Affine, node: &DagNodeSpec, caret_byte: usize, text: &str, font_px: f64, fill: canvas::Color, zoom: f64) {
    use canvas::FillRule;
    use canvas::Rect;
    let Some((_, y0, _, y1)) = dag_control_bounds(node) else {
        return;
    };
    let mut boundary = caret_byte.min(text.len());
    while !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    let caret_x = note_text_origin_x(node, text, font_px) + canvas::text::label_table_width(&text[..boundary], font_px);
    let caret_y = (y0 + y1) * 0.5;
    let bar_w = 1.5 / zoom.max(0.05);
    let rect = Rect::new(caret_x.min(node.x + node.width * 0.5 - DAG_NODE_PADDING), caret_y - font_px * 0.55, caret_x.min(node.x + node.width * 0.5 - DAG_NODE_PADDING) + bar_w, caret_y + font_px * 0.55);
    scene.fill(FillRule::NonZero, *aff, fill, None, &rect);
}
""")

preview = MODEL + "🖼️preview-content-layout/🦀️.rs"
sub(preview, "pub const DAG_PREVIEW_ROW_HEIGHT: f64 = 14.0;", "pub const DAG_PREVIEW_ROW_HEIGHT: f64 = ui_styling::metrics::dag::PREVIEW_ROW_HEIGHT;")
sub(preview, """pub fn note_text_origin_x(node: &DagNodeSpec) -> f64 {
    let (x0, _, _, _) = preview_content_bounds(node);
    x0 + DAG_PREVIEW_PAD
}""", """/// 📍️ World x where the centred text of a note control starts, at `font_px` world units.
pub fn note_text_origin_x(node: &DagNodeSpec, text: &str, font_px: f64) -> f64 {
    let inner = node.width - 2.0 * DAG_NODE_PADDING;
    node.x - canvas::text::label_table_width(text.lines().next().unwrap_or_default(), font_px).min(inner) * 0.5
}""")
cut(preview, "pub(super) fn preview_content_node_size", "/// 📐️ Image input node size from media source.", """pub(super) fn preview_content_node_size(content: &DagPreviewContent, expanded: &DagExpandedPaths) -> (f64, f64) {
    let rows = match content {
        DagPreviewContent::Empty | DagPreviewContent::Scalar { .. } => 1,
        DagPreviewContent::Image { .. } => 4,
        DagPreviewContent::Tree { json } => preview_tree_rows(json, expanded, "", 0).len().clamp(1, DAG_BODY_ROWS_MAX),
    };
    (dag_clamp_node_width(measure_preview_content(content, expanded).0 + DAG_NODE_PADDING * 2.0), dag_height_for_rows(1 + rows))
}

pub(super) fn preview_image_node_size(_src: &str) -> (f64, f64) {
    (dag_clamp_node_width(120.0), dag_height_for_rows(5))
}

""")
sub(preview, "    let (x0, y0, x1, _y1) = preview_content_bounds(node);\n    preview_tree_rows(json, expanded, \"\", 0)\n        .into_iter()\n        .enumerate()", "    let (x0, y0, x1, _y1) = preview_content_bounds(node);\n    preview_tree_rows(json, expanded, \"\", 0)\n        .into_iter()\n        .take(DAG_BODY_ROWS_MAX)\n        .enumerate()")
cut(preview, "pub(super) fn uses_computation_layout", None, "")

sizes = MODEL + "📏️node-sizes-and-port-rows/🦀️.rs"
cut(sizes, "pub const DAG_IO_COLUMN_WIDTH", "pub const DAG_DISTRIBUTE_MIN_GAP", "")
sub(sizes, "const DAG_IO_WIDGET_HEIGHT: f64 = ui_styling::metrics::dag::IO_WIDGET_HEIGHT;\n\n", "")
cut(sizes, "/// 📐️ Computation node height from channel row count.", "/// 🔤️ Splits a port's", """/// 📐️ Computation node height from its port rows.
pub fn computation_node_height(input_count: usize, output_count: usize, variadic_inputs: bool, variadic_outputs: bool) -> f64 {
    dag_height_for_rows(computation_io_row_count(input_count, output_count, variadic_inputs, variadic_outputs))
}

""")
cut(sizes, "pub fn io_port_column_width", "pub(super) fn channel_row_center_y", """fn computation_probe(name: &str, inputs: &[IoPortSpec], outputs: &[IoPortSpec]) -> DagNodeSpec {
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

""")
cut(sizes, "pub(super) fn channel_row_center_y", "pub fn channel_row_bounds", """pub(super) fn channel_row_center_y(node_y: f64, node_height: f64, row_index: usize) -> f64 {
    node_y - node_height * 0.5 + DAG_HEADER_HEIGHT + (row_index as f64 + 0.5) * DAG_CHANNEL_ROW_HEIGHT
}

""")
cut(sizes, "pub fn input_port_row_hit_bounds", "/// 🔌️ Share of a port ROW", """pub fn input_port_row_hit_bounds(node: &DagNodeSpec, port_index: usize) -> Option<(f64, f64, f64, f64)> {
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

""")
cut(sizes, "pub(super) fn computation_port_center_y", None, """pub(super) fn port_center_y(node: &DagNodeSpec, port_index: usize) -> f64 {
    channel_row_center_y(node.y, node.height, port_index)
}
""")

columns = MODEL + "🧮️computation-columns-and-fit/🦀️.rs"
cut(columns, "pub(super) fn computation_input_label_x", "pub fn computation_io_side_row_counts", """fn column_divider_offset(node: &DagNodeSpec) -> f64 {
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

""")
sub(columns, "    let hh = node_height * 0.5;\n    node_y - hh + after_row_index as f64 * DAG_CHANNEL_ROW_HEIGHT", "    node_y - node_height * 0.5 + DAG_HEADER_HEIGHT + after_row_index as f64 * DAG_CHANNEL_ROW_HEIGHT")
cut(columns, "pub fn computation_name_world_center", "pub fn computation_channel_row_count", """/// 📍️ World anchor of a node's title: the centre of its header.
pub fn computation_name_world_center(node: &DagNodeSpec, _label: &str, _paint_px: f64, _zoom: f64) -> (f64, f64) {
    (node.x, node.y - node.height * 0.5 + DAG_HEADER_HEIGHT * 0.5)
}

""")
cut(columns, "pub fn fit_node_size(node: &mut DagNodeSpec) {", "pub fn variadic_input_insert_positions", """/// 📐️ Gives a node the size its content asks for.
pub fn fit_node_size(node: &mut DagNodeSpec) {
    fit_node_size_with(node, None)
}

/// 📐️ [`fit_node_size`] for a node the host knows more about.
pub fn fit_node_size_with(node: &mut DagNodeSpec, facts: Option<&DagNodeFacts>) {
    let (width, height) = dag_footprint(node, facts);
    node.width = width;
    node.height = height;
}

""")
cut(columns, "pub fn variadic_input_insert_positions", "pub(super) fn port_angle_on_side", """pub fn variadic_input_insert_positions(node: &DagNodeSpec) -> Vec<(usize, f64, f64)> {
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

""")
cut(columns, "/// 📐️ Rectangle-layout port angle (north-zero CCW)", None, """/// 📐️ Rectangle-layout port angle (north-zero CCW) aligned with the port rows.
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
""")

bounds = MODEL + "🎚️cluster-slider-and-widget-bounds/🦀️.rs"
sub(bounds, "    let hw = node.width * 0.5;\n    let hh = node.height * 0.5;\n    let size = DAG_CLUSTER_EXPLODE_HIT_SIZE;\n    let x1 = node.x + hw - DAG_NODE_EDGE_INSET;\n    let y0 = node.y - hh + DAG_NODE_EDGE_INSET;", "    let size = DAG_CLUSTER_EXPLODE_HIT_SIZE;\n    let x1 = node.x + node.width * 0.5 - DAG_NODE_PADDING;\n    let y0 = node.y - node.height * 0.5 + (DAG_HEADER_HEIGHT - size) * 0.5;")
cut(bounds, "/// 📐️ Horizontal span of the side that carries ports.", "pub fn set_slider_value_from_x", """fn control_or_empty(node: &DagNodeSpec) -> (f64, f64, f64, f64) {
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

""")

style = MODEL + "🎨️node-style-colors-and-lod/🦀️.rs"
cut(style, "/// 🏷️ Share of a caption's own slot", "const DAG_NODE_STROKE_SCREEN_PX", "")
cut(style, "pub fn dag_label_paint_px(", "fn dag_node_body_fill", """/// 🔠️ Text size in px at `zoom`, the same at every level.
pub fn dag_label_paint_px(zoom: f64) -> f64 {
    dag_text_px(zoom)
}

""")
cut(style, "/// 🎨️ Node body fill when painted;", "/// 📶️ Resolves the DAG draw LOD", """/// 🎨️ Node body fill: always opaque, so wires run behind nodes and never cross their text.
pub fn dag_node_paint_fill(lod: DagDrawLod, theme: &CanvasPalette, dimmed: bool, selected: bool, highlighted: bool, hovered: bool) -> Option<canvas::Color> {
    if lod == DagDrawLod::Minimap && (selected || highlighted || hovered) {
        return Some(dag_node_body_stroke(theme, dimmed, selected, highlighted, hovered));
    }
    Some(dag_node_body_fill(theme, dimmed, selected, highlighted, hovered))
}

""")
sub(style, "            let max_zoom = if lod.max_zoom.is_finite() { lod.max_zoom + DAG_LOD_ZOOM_SHIFT } else { lod.max_zoom };\n", "            let max_zoom = lod.max_zoom;\n")
sub(style, "the stroke and label sizes", "the stroke and text sizes")

cycle = MODEL + "🔁️cycle-layout-and-extension/🦀️.rs"
sub(cycle, "for node in &mut snapshot.nodes{if let Some(&(x,y))=positions.get(&node.id){node.x=x;node.y=y;}}Ok(())\n}", """for node in &mut snapshot.nodes{if let Some(&(x,y))=positions.get(&node.id){node.x=x;node.y=y;}}
 let across=matches!(opts.orientation,DagLayoutOrientation::LeftRight);
 let mut boxes:Vec<(f64,f64,f64,f64)>=snapshot.nodes.iter().map(|n|if across{(n.x,n.y,n.width,n.height)}else{(n.y,n.x,n.height,n.width)}).collect();
 dag_spread_columns(&mut boxes,opts.layer_spacing-DAG_MIN_NODE_WIDTH);
 for(node,found)in snapshot.nodes.iter_mut().zip(boxes){(node.x,node.y)=if across{(found.0,found.1)}else{(found.1,found.0)};}Ok(())
}""")
cut(cycle, "pub(super) const DAG_LODS", None, """pub(super) const DAG_LODS: &[Lod; 6] = &[
    Lod { id: "minimap", name: "Minimap", description: "Blocks in category colour.", max_zoom: 0.40 },
    Lod { id: "overview", name: "Overview", description: "Icons and status.", max_zoom: 0.60 },
    Lod { id: "compact", name: "Compact", description: "Icon and name, plain ports.", max_zoom: 0.80 },
    Lod { id: "normal", name: "Normal", description: "Port abbreviations and controls.", max_zoom: 1.50 },
    Lod { id: "detail", name: "Detail", description: "Port names, current values and errors.", max_zoom: 2.75 },
    Lod { id: "micro", name: "Micro", description: "Full names, types, defaults and summaries.", max_zoom: f64::INFINITY },
];

const DAG_LOD_BAND_FLOOR_ZOOM: &[f64] = ui_styling::metrics::dag::LOD_BAND_FLOOR_ZOOM;

/// 📶️ Level of a zoom factor; a boundary belongs to the level above it.
pub fn dag_lod_index(zoom: f64) -> usize {
    DAG_LOD_BAND_FLOOR_ZOOM.iter().skip(1).filter(|boundary| zoom >= **boundary - 1e-9).count()
}

pub fn dag_lod_band_floor_zoom(lod_index: usize) -> f64 {
    canvas::lod::band_floor_zoom(DAG_LOD_BAND_FLOOR_ZOOM, lod_index, 0.05)
}
""")
sub(lib, "DagLayoutOptions, field,", "DagLayoutOptions, DagLayoutOrientation, field,")
commit()
