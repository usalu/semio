//! 🎬️ What a preview window publishes for its shown shapes: pickable canvas layers for drawings alone, pickable meshes and instances as soon as geometry is among them.

use crate::{build_preview_mesh_table, collect_evaluated_drawings, scene_layers_from_evaluated_drawing, MeshResolution, PreviewBounds, PreviewChannelItem, PreviewMeshBounds, PreviewMeshLookup, PreviewShape};
use semio_framework::MeshData;
use semio_framework_pack_json::{Object, Value};
use std::collections::{BTreeMap, HashSet};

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
    let mut rest = [[0.0; 2]; 4];
    rest[..points.len()].copy_from_slice(points);
    let mut len = points.len();
    while len > 1 {
        for i in 0..len - 1 {
            rest[i] = [rest[i][0] + (rest[i + 1][0] - rest[i][0]) * t, rest[i][1] + (rest[i + 1][1] - rest[i][1]) * t];
        }
        len -= 1;
    }
    rest[0]
}

fn arc_points(from: [f64; 2], to: [f64; 2], segment: &Value) -> Vec<[f64; 2]> {
    let number = |key| segment.get(key).and_then(Value::as_f64).filter(|n| n.is_finite());
    let (Some(mut rx), Some(mut ry), Some(rotation)) = (number("rx"), number("ry"), number("rotation")) else { return vec![to] };
    let (Some(large), Some(sweep)) = (segment.get("largeArc").and_then(Value::as_bool), segment.get("sweep").and_then(Value::as_bool)) else { return vec![to] };
    if from == to { return Vec::new(); }
    rx = rx.abs();
    ry = ry.abs();
    if rx == 0.0 || ry == 0.0 { return vec![to]; }
    let (sin, cos) = (rotation % 360.0).to_radians().sin_cos();
    let (dx, dy) = ((from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0);
    let (x, y) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let mut norm = (x / rx).hypot(y / ry);
    if norm == 0.0 || !norm.is_finite() { return vec![to]; }
    if norm > 1.0 { rx *= norm; ry *= norm; norm = 1.0; }
    if !rx.is_finite() || !ry.is_finite() { return vec![to]; }
    let root = if large == sweep { -1.0 } else { 1.0 } * (1.0 - norm * norm).max(0.0).sqrt();
    let (cx, cy) = (rx * (y / ry / norm) * root, -ry * (x / rx / norm) * root);
    let center = [cos * cx - sin * cy + (from[0] + to[0]) / 2.0, sin * cx + cos * cy + (from[1] + to[1]) / 2.0];
    let (u, v) = ([(x - cx) / rx, (y - cy) / ry], [(-x - cx) / rx, (-y - cy) / ry]);
    let start = u[1].atan2(u[0]);
    let mut delta = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
    if !sweep && delta > 0.0 { delta -= std::f64::consts::TAU; }
    else if sweep && delta < 0.0 { delta += std::f64::consts::TAU; }
    let steps = (((delta.abs() / std::f64::consts::TAU * 64.0).ceil() as usize).max(2) + 1) & !1;
    (1..=steps).map(|step| {
        if step == steps { return to; }
        let (s, c) = (start + delta * step as f64 / steps as f64).sin_cos();
        [center[0] + rx * cos * c - ry * sin * s, center[1] + rx * sin * c + ry * cos * s]
    }).collect()
}

/// 🪡️ The outline of canvas layers as polylines in the XY plane, under each layer's transform; curves and elliptical arcs are flattened.
fn drawing_wire_points(layers: &[Value], mut emit: impl FnMut([f32; 3])) {
    for layer in layers {
        let matrix: Vec<f64> = layer.get("transform").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
        let [a, b, c, d, e, f]: [f64; 6] = matrix.try_into().unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        let mut line = |from: [f64; 2], to: [f64; 2]| {
            for [x, y] in [from, to] {
                emit([(a * x + c * y + e) as f32, (b * x + d * y + f) as f32, 0.0]);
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
            } else if kind == "arc" {
                let mut previous = at;
                for next in arc_points(at, to, segment) {
                    line(previous, next);
                    previous = next;
                }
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
}

/// 🪡️ Builds the wire mesh used by the World3d preview.
pub fn drawing_wire_mesh(layers: &[Value]) -> MeshData {
    let mut mesh = MeshData::default();
    drawing_wire_points(layers, |point| mesh.edge_positions.extend(point));
    mesh
}

fn drawing_bounds(layers: &[Value]) -> Option<[f64; 4]> {
    let mut bounds = PreviewMeshBounds::default();
    drawing_wire_points(layers, |point| bounds.include_point(point));
    for layer in layers {
        if let (Some(x), Some(y)) = (layer.get("x").and_then(Value::as_f64), layer.get("y").and_then(Value::as_f64)) {
            let matrix: Vec<f64> = layer.get("transform").and_then(Value::as_array).map(|values| values.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
            let [a, b, c, d, e, f]: [f64; 6] = matrix.try_into().unwrap_or([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
            bounds.include_point([(a * x + c * y + e) as f32, (b * x + d * y + f) as f32, 0.0]);
        }
    }
    bounds.finish().map(|(minimum, maximum)| [minimum[0], minimum[1], maximum[0], maximum[1]])
}

fn drawing_layers(eval: &Value, shape: &PreviewShape<'_, '_>, prefix: &str) -> Vec<Value> {
    let mut drawings = Vec::new();
    if let Some(node) = eval.get(shape.widget) {
        collect_evaluated_drawings(node, &mut drawings);
    }
    drawings.into_iter().find(|(handle, _)| *handle == shape.item.handle).map(|(handle, drawing)| scene_layers_from_evaluated_drawing(handle, drawing, prefix)).unwrap_or_default()
}

fn drawing_plane(id: &str, interaction_id: &str, layers: Vec<Value>) -> Option<Value> {
    let layers: Vec<Value> = layers.into_iter().filter(|layer| matches!(layer.get("text"), Some(Value::Object(_)))).collect();
    (!layers.is_empty()).then(|| Value::Object([
        ("id".into(), Value::from(id)),
        ("interactionId".into(), Value::from(interaction_id)),
        ("origin".into(), numbers(&[0.0, 0.0, 0.0])),
        ("axisX".into(), numbers(&[1.0, 0.0, 0.0])),
        ("axisY".into(), numbers(&[0.0, 1.0, 0.0])),
        ("layers".into(), Value::from(layers)),
    ].into_iter().collect()))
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
    let selected: HashSet<_> = selected.iter().map(String::as_str).collect();
    for shape in shapes.iter().filter(|shape| shape.item.drawing) {
        let chosen = selected.contains(shape.widget);
        for mut layer in drawing_layers(eval, shape, prefix) {
            if chosen {
                overlay.push(highlight(&layer));
            }
            if let Some(object) = layer.as_object_mut() {
                object.insert("pickId", Value::from(target(shape.widget)));
            }
            layers.push(layer);
        }
    }
    let bounds = drawing_bounds(&layers);
    PreviewDrawingPayload { layers, overlay, bounds }
}

/// 🧊️ The meshes and instances of the shown shapes, the instances of the selected nodes and the box that frames them.
pub struct PreviewGeometryPayload {
    pub meshes_json: String,
    pub instances_json: String,
    pub drawing_planes_json: Option<String>,
    pub interaction_targets: Vec<String>,
    pub selected: Vec<String>,
    pub bounds: Option<PreviewBounds>,
}

/// 🏗️ Places every shown shape once: kernel geometry from `lookup` (the earlier mesh stays until the new one is resident), inline geometry as markers, drawings as wires.
pub fn preview_geometry_payload(eval: &Value, shapes: &[PreviewShape<'_, '_>], lookup: &PreviewMeshLookup<'_>, target: &dyn Fn(&str) -> String, selected: &[String], show_mode: &str) -> PreviewGeometryPayload {
    let items: Vec<(String, &PreviewChannelItem<'_>)> = shapes.iter().map(|shape| (format!("{}@{}#{}", shape.widget, shape.item.channel, shape.item.index), &shape.item)).collect();
    let mut wires = BTreeMap::new();
    let mut planes = Vec::new();
    for (at, (shape, (id, _))) in shapes.iter().zip(&items).enumerate().filter(|(_, (shape, _))| shape.item.drawing) {
        let layers = drawing_layers(eval, shape, "preview-plane");
        wires.insert(at, drawing_wire_mesh(&layers));
        planes.extend(drawing_plane(id, &target(shape.widget), layers));
    }
    let resolved: Vec<MeshResolution<'_>> = shapes.iter().enumerate().map(|(at, shape)| match wires.get(&at) {
        Some(mesh) => Some((shape.item.handle.clone(), mesh)),
        None => lookup.resolve(shape.widget, &shape.item).map(|(handle, mesh)| (handle.into_owned(), mesh)),
    }).collect();
    let table = build_preview_mesh_table(&items, &resolved, show_mode);
    let mut instances = Vec::new();
    let mut marked = Vec::new();
    let selected: HashSet<_> = selected.iter().map(String::as_str).collect();
    for (shape, (id, _)) in shapes.iter().zip(&items) {
        let Some(placement) = table.placements.get(id) else { continue };
        let chosen = selected.contains(shape.widget);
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
    let interaction_targets = instances.iter().chain(&planes)
        .filter_map(|record| record.get("interactionId").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    PreviewGeometryPayload { meshes_json: table.meshes_json, instances_json: semio_framework_pack_json::to_string(&Value::Array(instances)), drawing_planes_json: (!planes.is_empty()).then(|| semio_framework_pack_json::to_string(&Value::Array(planes))), interaction_targets, selected: marked, bounds: table.bounds }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
