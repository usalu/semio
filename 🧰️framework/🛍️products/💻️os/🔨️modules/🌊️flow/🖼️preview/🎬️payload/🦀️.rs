//! 🎬️ What a preview window publishes for its shown shapes: pickable canvas layers for drawings alone, pickable meshes and instances as soon as geometry is among them.

use crate::{build_preview_mesh_table, collect_evaluated_drawings, scene_layers_from_evaluated_drawing, MeshResolution, PreviewBounds, PreviewChannelItem, PreviewMeshBounds, PreviewMeshLookup, PreviewShape};
use semio_framework::MeshData;
use semio_framework_pack_json::{Object, Value};
use std::collections::BTreeMap;

const PREVIEW_CURVE_STEPS: usize = 16;
const PREVIEW_SELECTION_COLOR: [f64; 4] = [1.0, 0.55, 0.0, 1.0];
const PREVIEW_SELECTION_WIDTH: f64 = 2.0;

fn numbers(values: &[f64]) -> Value {
    Value::from(values.iter().copied().map(Value::from).collect::<Vec<_>>())
}

fn point_of(value: Option<&Value>) -> Option<[f64; 2]> {
    let [x, y] = value?.as_array()?.as_slice() else { return None };
    Some([x.as_f64()?, y.as_f64()?])
}

fn bezier(points: &[[f64; 2]], t: f64) -> [f64; 2] {
    let mut rest = points.to_vec();
    while rest.len() > 1 {
        rest = rest.windows(2).map(|pair| [pair[0][0] + (pair[1][0] - pair[0][0]) * t, pair[0][1] + (pair[1][1] - pair[0][1]) * t]).collect();
    }
    rest[0]
}

/// 🪡️ The outline of canvas layers as polylines in the XY plane, under each layer's transform; curves are flattened and an arc counts as its chord.
pub fn drawing_wire_mesh(layers: &[Value]) -> MeshData {
    let mut mesh = MeshData::default();
    for layer in layers {
        let matrix: Vec<f64> = layer.get("transform").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        let [a, b, c, d, e, f]: [f64; 6] = matrix.try_into().unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        let mut line = |from: [f64; 2], to: [f64; 2]| {
            for [x, y] in [from, to] {
                mesh.edge_positions.extend([(a * x + c * y + e) as f32, (b * x + d * y + f) as f32, 0.0]);
            }
        };
        let mut start = [0.0, 0.0];
        let mut at = start;
        for segment in layer.get("segments").and_then(Value::as_array).into_iter().flatten() {
            let kind = segment.get("kind").and_then(Value::as_str).unwrap_or_default();
            if kind == "close" {
                line(at, start);
                at = start;
                continue;
            }
            let Some(to) = point_of(segment.get("to")) else { continue };
            if kind == "move" {
                start = to;
            } else {
                let controls: &[&str] = match kind { "quad" => &["ctrl"], "cubic" => &["ctrl1", "ctrl2"], _ => &[] };
                let mut points = vec![at];
                points.extend(controls.iter().filter_map(|key| point_of(segment.get(key))));
                points.push(to);
                let steps = if points.len() > 2 { PREVIEW_CURVE_STEPS } else { 1 };
                let mut previous = at;
                for step in 1..=steps {
                    let next = bezier(&points, step as f64 / steps as f64);
                    line(previous, next);
                    previous = next;
                }
            }
            at = to;
        }
    }
    mesh
}

fn drawing_layers(eval: &Value, shape: &PreviewShape<'_, '_>, prefix: &str) -> Vec<Value> {
    let mut drawings = Vec::new();
    if let Some(node) = eval.get(shape.widget) {
        collect_evaluated_drawings(node, &mut drawings);
    }
    drawings.into_iter().find(|(handle, _)| *handle == shape.item.handle).map(|(handle, drawing)| scene_layers_from_evaluated_drawing(handle, drawing, prefix)).unwrap_or_default()
}

fn highlight(layer: &Value) -> Value {
    let mut copy = layer.as_object().cloned().unwrap_or_default();
    let id = layer.get("id").and_then(Value::as_str).unwrap_or_default();
    copy.insert("id", Value::from(format!("selected-{id}")));
    copy.insert("overlay", Value::from(true));
    copy.insert("fill", Value::Null);
    let stroke: Object = [
        ("color".into(), numbers(&PREVIEW_SELECTION_COLOR)),
        ("width".into(), Value::from(PREVIEW_SELECTION_WIDTH)),
        ("cap".into(), Value::from("round")),
        ("join".into(), Value::from("round")),
        ("dash".into(), Value::from(Vec::<Value>::new())),
    ].into_iter().collect();
    copy.insert("stroke", Value::Object(stroke));
    Value::Object(copy)
}

/// ✏️ The canvas layers of the shown drawings, the highlight layers of the selected nodes and the box that frames them.
pub struct PreviewDrawingPayload {
    pub layers: Vec<Value>,
    pub overlay: Vec<Value>,
    pub bounds: Option<[f64; 4]>,
}

/// 🖌️ Lays out the drawing shapes in item order; every layer names the pick target of its node through `pickId`.
pub fn preview_drawing_payload(eval: &Value, shapes: &[PreviewShape<'_, '_>], prefix: &str, target: &dyn Fn(&str) -> String, selected: &[String]) -> PreviewDrawingPayload {
    let mut layers = Vec::new();
    let mut overlay = Vec::new();
    for shape in shapes.iter().filter(|shape| shape.item.drawing) {
        for mut layer in drawing_layers(eval, shape, prefix) {
            if selected.iter().any(|id| id == shape.widget) {
                overlay.push(highlight(&layer));
            }
            if let Some(object) = layer.as_object_mut() {
                object.insert("pickId", Value::from(target(shape.widget)));
            }
            layers.push(layer);
        }
    }
    let mut outline = drawing_wire_mesh(&layers);
    for layer in &layers {
        if let (Some(x), Some(y)) = (layer.get("x").and_then(Value::as_f64), layer.get("y").and_then(Value::as_f64)) {
            let size = layer.get("text").and_then(|text| text.get("size")).and_then(Value::as_f64).unwrap_or(0.0);
            outline.edge_positions.extend([x as f32, y as f32, 0.0, x as f32, (y + size) as f32, 0.0]);
        }
    }
    let mut bounds = PreviewMeshBounds::default();
    bounds.include(&outline);
    PreviewDrawingPayload { layers, overlay, bounds: bounds.finish().map(|(minimum, maximum)| [minimum[0], minimum[1], maximum[0], maximum[1]]) }
}

/// 🧊️ The meshes and instances of the shown shapes, the instances of the selected nodes and the box that frames them.
pub struct PreviewGeometryPayload {
    pub meshes_json: String,
    pub instances_json: String,
    pub selected: Vec<String>,
    pub bounds: Option<PreviewBounds>,
}

/// 🏗️ Places every shown shape once: kernel geometry from `lookup` (the earlier mesh stays until the new one is resident), inline geometry as markers, drawings as wires.
pub fn preview_geometry_payload(eval: &Value, shapes: &[PreviewShape<'_, '_>], lookup: &PreviewMeshLookup<'_>, target: &dyn Fn(&str) -> String, selected: &[String], show_mode: &str) -> PreviewGeometryPayload {
    let items: Vec<(String, &PreviewChannelItem<'_>)> = shapes.iter().map(|shape| (format!("{}@{}#{}", shape.widget, shape.item.channel, shape.item.index), &shape.item)).collect();
    let wires: BTreeMap<usize, MeshData> = shapes.iter().enumerate().filter(|(_, shape)| shape.item.drawing).map(|(at, shape)| (at, drawing_wire_mesh(&drawing_layers(eval, shape, "preview-wire")))).collect();
    let resolved: Vec<MeshResolution<'_>> = shapes.iter().enumerate().map(|(at, shape)| match wires.get(&at) {
        Some(mesh) => Some((shape.item.handle.clone(), mesh)),
        None => lookup.resolve(shape.widget, &shape.item).map(|(handle, mesh)| (handle.into_owned(), mesh)),
    }).collect();
    let table = build_preview_mesh_table(&items, &resolved, show_mode);
    let mut instances = Vec::new();
    let mut marked = Vec::new();
    for (shape, (id, _)) in shapes.iter().zip(&items) {
        let Some(placement) = table.placements.get(id) else { continue };
        let chosen = selected.iter().any(|widget| widget == shape.widget);
        if chosen {
            marked.push(id.clone());
        }
        let instance: Object = [
            ("id".into(), Value::from(id.clone())),
            ("meshId".into(), Value::from(placement.mesh_id.clone())),
            ("position".into(), numbers(&[0.0, 0.0, 0.0])),
            ("rotation".into(), numbers(&[0.0, 0.0, 0.0, 1.0])),
            ("scale".into(), numbers(&[1.0, 1.0, 1.0])),
            ("label".into(), Value::from(format!("{}@{}", shape.widget, shape.item.channel))),
            ("interactionId".into(), Value::from(target(shape.widget))),
            ("selected".into(), Value::from(chosen)),
        ].into_iter().collect();
        instances.push(Value::Object(instance));
    }
    PreviewGeometryPayload { meshes_json: table.meshes_json, instances_json: semio_framework_pack_json::to_string(&Value::Array(instances)), selected: marked, bounds: table.bounds }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
