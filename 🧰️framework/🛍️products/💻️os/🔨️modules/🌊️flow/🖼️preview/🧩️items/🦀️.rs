//! 🧩️ Item-by-item walk of an evaluated widget's channels: every spatial leaf and, when asked, every drawing, in one stable order.

/// 🔑️ Whether `handle` names an object the geometry kernel owns.
pub fn is_brep_geometry_handle(handle: &str) -> bool {
    if handle.is_empty() {
        return false;
    }
    if handle.starts_with("solid-")
        || handle.starts_with("shell-")
        || handle.starts_with("face-")
        || handle.starts_with("wire-")
        || handle.starts_with("edge-")
        || handle.starts_with("vertex-")
        || handle.starts_with("compound-")
        || handle.starts_with("curve-")
        || handle.starts_with("surface-")
    {
        return true;
    }
    handle.len() == 64 && handle.as_bytes().iter().all(u8::is_ascii_hexdigit)
}

/// 🔌️ Point/vector geometry synthesized without a kernel round-trip, for a math-style output
/// channel that carries `x`/`y`/`z` coordinates instead of a brep handle.
#[derive(Clone, Debug, PartialEq)]
pub enum PreviewInlineGeometry<'eval> {
    Point { x: f64, y: f64, z: f64 },
    Vector { x: f64, y: f64, z: f64 },
    Plane { origin: [f64; 3], normal: [f64; 3] },
    Mesh { preview: &'eval str, data: &'eval str },
}

/// 🏆️ One spatial or drawing leaf at an evaluated channel's direction and structural position.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewChannelItem<'eval> {
    pub channel: String,
    pub index: usize,
    pub handle: String,
    pub inline: Option<PreviewInlineGeometry<'eval>>,
    pub drawing: bool,
    channel_side: &'static str,
    value_path: Vec<PreviewValueStep>,
}

impl PreviewChannelItem<'_> {
    /// ⬅️ Whether this geometry is an evaluated input to its widget.
    pub fn is_input(&self) -> bool {
        self.channel_side == "in"
    }

    /// 📪️ Whether the spatial leaf is the channel value itself.
    pub fn is_channel_value(&self) -> bool {
        self.value_path.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PreviewValueStep {
    Index(usize),
    Field(String),
}

/// 🔎️ A `$schema: "list"` dictionary's entries in index order (`"0"`, `"1"`, …) — the wire form
/// flow dictionary lists actually take (an object with numeric-string keys, not a JSON array), so
/// ordering has to be recovered by parsing the keys rather than trusting map iteration.
fn preview_channel_list_entries(map: &semio_framework_pack_json::Object) -> Vec<(usize, &semio_framework_pack_json::Value)> {
    let mut entries: Vec<_> = map.iter()
        .filter(|(key, _)| key.as_bytes().iter().all(u8::is_ascii_digit) && (key.len() == 1 || !key.starts_with('0')))
        .filter_map(|(key, value)| key.parse::<usize>().ok().map(|index| (index, value)))
        .collect();
    entries.sort_by_key(|(index, _)| *index);
    entries
}

fn preview_schema(value: &semio_framework_pack_json::Value) -> Option<&str> {
    value.get("$schema").and_then(semio_framework_pack_json::Value::as_str)
}

/// 🧮️ Reads finite coordinates for an admitted point, vector or plane member.
fn preview_xyz(value: &semio_framework_pack_json::Value) -> Option<[f64; 3]> {
    let axis = |key| value.get(key).and_then(semio_framework_pack_json::Value::as_f64).filter(|value| value.is_finite());
    Some([axis("x")?, axis("y")?, axis("z")?])
}

enum PreviewSpatialLeaf<'eval> {
    Native(&'eval str),
    Inline(PreviewInlineGeometry<'eval>),
    Drawing(&'eval str),
    Invalid,
}

/// 📐️ Identifies typed geometric leaves before a walk enters their fields.
fn preview_spatial_leaf(value: &semio_framework_pack_json::Value) -> Option<PreviewSpatialLeaf<'_>> {
    use semio_framework_pack_json::Value;

    let schema = preview_schema(value)?;
    let inline = match schema {
        "geometry" | "vertex" | "edge" | "face" | "shell" => {
            let handle = value.get("handle").and_then(Value::as_str).filter(|handle| is_brep_geometry_handle(handle))?;
            return Some(PreviewSpatialLeaf::Native(handle));
        }
        "point" | "vector" => {
            let [x, y, z] = preview_xyz(value)?;
            if schema == "point" { PreviewInlineGeometry::Point { x, y, z } } else { PreviewInlineGeometry::Vector { x, y, z } }
        }
        "plane" => {
            let origin = value.get("origin").and_then(preview_xyz);
            let normal = value.get("normal").and_then(preview_xyz);
            let (Some(origin), Some(normal)) = (origin, normal) else { return Some(PreviewSpatialLeaf::Invalid); };
            PreviewInlineGeometry::Plane { origin, normal }
        }
        "mesh" => {
            let preview = value.get("preview").and_then(Value::as_str);
            let data = value.get("data").and_then(Value::as_str);
            let (Some(preview), Some(data)) = (preview, data) else { return Some(PreviewSpatialLeaf::Invalid); };
            PreviewInlineGeometry::Mesh { preview, data }
        }
        "draw.drawing" => return value.get("handle").and_then(Value::as_str).map(PreviewSpatialLeaf::Drawing),
        _ => return None,
    };
    Some(PreviewSpatialLeaf::Inline(inline))
}

/// 🕳️ Emits one preview item per typed spatial leaf while descending through structured values.
fn collect_preview_channel_items<'eval>(source: (&str, &'static str, bool), value: &'eval semio_framework_pack_json::Value, path: &mut Vec<PreviewValueStep>, index: &mut usize, items: &mut Vec<PreviewChannelItem<'eval>>) {
    let (channel, channel_side, drawings) = source;
    match value {
        semio_framework_pack_json::Value::Object(map) => {
            if let Some(leaf) = preview_spatial_leaf(value) {
                let (handle, inline, drawing) = match leaf {
                    PreviewSpatialLeaf::Native(handle) => (handle.into(), None, false),
                    PreviewSpatialLeaf::Inline(inline) => (String::new(), Some(inline), false),
                    PreviewSpatialLeaf::Drawing(handle) if drawings => (handle.into(), None, true),
                    PreviewSpatialLeaf::Drawing(_) | PreviewSpatialLeaf::Invalid => return,
                };
                items.push(PreviewChannelItem { channel: channel.into(), index: *index, handle, inline, drawing, channel_side, value_path: path.clone() });
                *index += 1;
                return;
            }
            if preview_schema(value) == Some("list") {
                for (slot, entry) in preview_channel_list_entries(map) {
                    path.push(PreviewValueStep::Index(slot));
                    collect_preview_channel_items(source, entry, path, index, items);
                    path.pop();
                }
                return;
            }
            let mut fields: Vec<_> = map.iter().filter(|(_, field)| field.as_array().is_some() || field.as_object().is_some()).collect();
            fields.sort_by(|(left, _), (right, _)| left.cmp(right));
            for (name, field) in fields {
                path.push(PreviewValueStep::Field(name.to_owned()));
                collect_preview_channel_items(source, field, path, index, items);
                path.pop();
            }
        }
        semio_framework_pack_json::Value::Array(list) => {
            for (slot, entry) in list.iter().enumerate() {
                path.push(PreviewValueStep::Index(slot));
                collect_preview_channel_items(source, entry, path, index, items);
                path.pop();
            }
        }
        _ => {}
    }
}

/// 🪜️ Reads the evaluated output, or the input selection of a preview sink.
fn preview_channels<'a>(eval: &'a semio_framework_pack_json::Value, widget: &str) -> Option<(&'static str, &'a semio_framework_pack_json::Object)> {
    let widget = eval.get(widget)?;
    let channels = |key| widget.get(key).and_then(semio_framework_pack_json::Value::as_object);
    channels("out").filter(|ports| ports.iter().next().is_some()).map(|ports| ("out", ports))
        .or_else(|| channels("in").map(|ports| ("in", ports)))
}

/// 🗺️ Follows the exact evaluated location of one geometry leaf across previews.
fn preview_leaf_at<'a>(mut value: &'a semio_framework_pack_json::Value, path: &[PreviewValueStep]) -> Option<&'a semio_framework_pack_json::Value> {
    for step in path {
        if preview_spatial_leaf(value).is_some() { return None; }
        let keyed_list = preview_schema(value) == Some("list");
        value = match step {
            PreviewValueStep::Index(index) if keyed_list => value.get(&index.to_string()),
            PreviewValueStep::Index(index) => value.as_array().and_then(|values| values.get(*index)),
            PreviewValueStep::Field(name) if !keyed_list => value.get(name),
            PreviewValueStep::Field(_) => None,
        }?;
    }
    Some(value)
}

/// 🗺️ Finds the handle at the same channel position in an earlier evaluation.
pub fn preview_history_handle<'a>(eval: &'a semio_framework_pack_json::Value, widget: &str, item: &PreviewChannelItem<'_>) -> Option<&'a str> {
    let value = eval.get(widget)?.get(item.channel_side)?.get(&item.channel)?;
    match preview_spatial_leaf(preview_leaf_at(value, &item.value_path)?)? {
        PreviewSpatialLeaf::Native(handle) => Some(handle),
        _ => None,
    }
}

/// 📺️ Channel-by-channel enumeration of one widget's preview-bearing values: sorted `"out"` channel
/// keys (falling back to `"in"` for a sink with no output channels), each walked depth-first
/// into its geometry-bearing leaves.
pub fn preview_channel_items_for_widget<'eval>(eval: &'eval semio_framework_pack_json::Value, widget_id: &str) -> Vec<PreviewChannelItem<'eval>> {
    let Some((side, map)) = preview_channels(eval, widget_id) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    collect_preview_channel_side(side, false, map, &mut items);
    items
}

/// 🖌️ [`preview_channel_items_for_widget`] with drawings as items of their own, for a surface that paints both.
pub fn preview_shape_items_for_widget<'eval>(eval: &'eval semio_framework_pack_json::Value, widget_id: &str) -> Vec<PreviewChannelItem<'eval>> {
    let Some((side, map)) = preview_channels(eval, widget_id) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    collect_preview_channel_side(side, true, map, &mut items);
    items
}

fn collect_preview_channel_side<'a>(side: &'static str, drawings: bool, map: &'a semio_framework_pack_json::Object, items: &mut Vec<PreviewChannelItem<'a>>) {
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|(left, _), (right, _)| left.cmp(right));
    let mut path = Vec::new();
    for (channel, value) in entries {
        let mut index = 0;
        collect_preview_channel_items((channel, side, drawings), value, &mut path, &mut index, items);
    }
}

/// 🖼️ Borrows every spatial channel carried by a preview-enabled widget, in output then input order.
pub fn preview_viewport_items_for_widget<'a>(eval: &'a semio_framework_pack_json::Value, widget: &str) -> Vec<PreviewChannelItem<'a>> {
    let mut items = Vec::new();
    if let Some(value) = eval.get(widget) {
        for side in ["out", "in"] {
            if let Some(map) = value.get(side).and_then(semio_framework_pack_json::Value::as_object) {
                collect_preview_channel_side(side, false, map, &mut items);
            }
        }
    }
    items
}
