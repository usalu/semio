//! ✏️ Domain-neutral 2D projection of evaluated drawings into canvas layers: paths, rectangles and text, in one stable handle order.

use semio_os_flow::{drawing_scene_read, DrawingSceneRead};

/// 🔎️ Every `draw.drawing` value under `value`, with its handle.
pub fn collect_evaluated_drawings<'a>(value: &'a semio_framework_pack_json::Value, drawings: &mut Vec<(&'a str, &'a semio_framework_pack_json::Value)>) {
    match value {
        semio_framework_pack_json::Value::Object(map) => {
            if map.get("$schema").and_then(|entry| entry.as_str()) == Some("draw.drawing") {
                if let Some(handle) = map.get("handle").and_then(|entry| entry.as_str()) {
                    drawings.push((handle, value));
                }
            }
            let mut entries: Vec<_> = map.iter().collect();
            if map.get("$schema").and_then(|entry| entry.as_str()) == Some("list") {
                entries.sort_by_key(|(key, _)| key.parse::<usize>().ok());
            }
            for (_, entry) in entries {
                collect_evaluated_drawings(entry, drawings);
            }
        }
        semio_framework_pack_json::Value::Array(items) => {
            for item in items {
                collect_evaluated_drawings(item, drawings);
            }
        }
        _ => {}
    }
}

/// 🩹️ One fault of an evaluation: the widget where it began, empty for a fault of the whole program, and its message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluationFault {
    pub node: String,
    pub message: String,
}

/// 🚑️ The faults of an evaluation where they began; widgets that only inherit a fault (`errorSource`) repeat none.
pub fn evaluated_faults(outputs: &semio_framework_pack_json::Value) -> Vec<EvaluationFault> {
    if let Some(message) = outputs.get("error").and_then(|entry| entry.as_str()) {
        return vec![EvaluationFault { node: String::new(), message: message.to_owned() }];
    }
    let Some(widgets) = outputs.as_object() else { return Vec::new(); };
    widgets
        .iter()
        .filter(|(_, entry)| entry.get("out").and_then(|out| out.get("errorSource")).is_none())
        .filter_map(|(node, entry)| Some(EvaluationFault { node: node.to_string(), message: entry.get("error")?.as_str()?.to_owned() }))
        .collect()
}

/// 🚨️ The canvas text layers that show each fault of an evaluation in a preview, one line per fault.
fn fault_layers(outputs: &semio_framework_pack_json::Value, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    let numbers = |values: &[f64]| Value::from(values.iter().copied().map(Value::from).collect::<Vec<_>>());
    evaluated_faults(outputs)
        .into_iter()
        .enumerate()
        .filter_map(|(line, fault)| {
            let content = if fault.node.is_empty() { fault.message } else { format!("{}: {}", fault.node, fault.message) };
            let mut layer = canvas_text_fields("Share Tech Mono", &content, 8.0, 16.0 * (line + 1) as f64, 12.0)?;
            let fill: Object = [("kind".into(), "solid".into()), ("color".into(), numbers(&[0.8, 0.0, 0.0, 1.0]))].into_iter().collect();
            layer.insert("id", format!("{prefix}-fault-{}", fault.node).into());
            layer.insert("transform", numbers(&[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
            layer.insert("opacity", Value::from(1.0));
            layer.insert("fill", Value::Object(fill));
            layer.insert("stroke", Value::Null);
            layer.insert("segments", Value::from(Vec::<Value>::new()));
            layer.insert("blendMode", "normal".into());
            layer.insert("visible", true.into());
            layer.insert("needsKernel", false.into());
            Some(Value::Object(layer))
        })
        .collect()
}

fn affine_transform_array(value: &semio_framework_pack_json::Value) -> [f64; 6] {
    if let Some(matrix) = value.as_array() {
        let mut out = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        for (index, entry) in matrix.iter().take(6).enumerate() {
            out[index] = entry.as_f64().unwrap_or(if index == 0 || index == 3 { 1.0 } else { 0.0 });
        }
        return out;
    }
    if let Some(matrix) = value.get("0").and_then(|entry| entry.as_array()) {
        let wrapped = semio_framework_pack_json::Value::Array(matrix.clone());
        return affine_transform_array(&wrapped);
    }
    [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
}

/// 📐️ The canvas path segments of one authored drawing node.
pub fn path_segments_from_node(node: &semio_framework_pack_json::Value) -> Vec<semio_framework_pack_json::Value> {
    if let Some(segments) = node.get("segments").and_then(|entry| entry.as_array()) {
        return segments.clone();
    }
    for key in ["path", "shape", "line", "polyline", "rect", "ellipse", "circle", "polygon"] {
        if let Some(inner) = node.get(key) {
            if let Some(segments) = inner.get("segments").and_then(|entry| entry.as_array()) {
                return segments.clone();
            }
        }
    }
    let json = semio_os_flow::drawing_node_segments_json(&semio_framework_pack_json::to_string(node));
    semio_framework_pack_json::parse(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().and_then(|value| value.as_array().cloned()).unwrap_or_default()
}

fn canvas_text_fields(family: &str, content: &str, x: f64, baseline: f64, size: f64) -> Option<semio_framework_pack_json::Object> {
    use semio_framework_pack_json::{Object, Value};
    semio_os_flow::DrawingFontFamily::parse(family)?;
    let y = baseline - size;
    if !x.is_finite() || !y.is_finite() || !size.is_finite() || size <= 0.0 { return None; }
    let text: Object = [("content".into(), content.into()), ("fontFamily".into(), family.into()), ("size".into(), size.into())].into_iter().collect();
    Some([("x".into(), x.into()), ("y".into(), y.into()), ("text".into(), Value::Object(text))].into_iter().collect())
}

/// 🔤 Projects baseline text onto the canvas text-layer coordinate convention.
pub fn preview_text_layer(node: &semio_framework_pack_json::Value) -> Option<semio_framework_pack_json::Value> {
    canvas_text_fields(node.get("family")?.as_str()?, node.get("content")?.as_str()?, node.get("x")?.as_f64()?, node.get("y")?.as_f64()?, node.get("size")?.as_f64()?).map(semio_framework_pack_json::Value::Object)
}

/// 🔠 Projects the accepted Draw text body into one canvas layer without a second JSON decode.
pub fn received_text_layer(handle: &str, prefix: &str, body: &semio_framework_value::DslValue) -> Option<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    use semio_framework_value::DslValue;
    let field = |key| body.get(key);
    let finite = |value: &DslValue| value.as_f64().filter(|number| number.is_finite());
    let unit = |value: &DslValue| finite(value).filter(|number| (0.0..=1.0).contains(number));
    let rgba = |value: &DslValue| {
        let [red, green, blue, alpha] = value.as_array()? else { return None; };
        Some([unit(red)?, unit(green)?, unit(blue)?, unit(alpha)?])
    };
    let values = |numbers: &[f64]| Value::from(numbers.iter().copied().map(Value::from).collect::<Vec<_>>());
    let [a, b, c, d, tx, ty] = field("transform")?.as_array()? else { return None; };
    let transform = values(&[finite(a)?, finite(b)?, finite(c)?, finite(d)?, finite(tx)?, finite(ty)?]);
    let fill = match field("fill")? {
        DslValue::Null => Value::Null,
        color => Value::Object([("kind".into(), "solid".into()), ("color".into(), values(&rgba(color)?))].into_iter().collect()),
    };
    let stroke = match field("stroke")? {
        DslValue::Null => Value::Null,
        stroke => {
            let cap = stroke.get("cap")?.as_str().filter(|cap| matches!(*cap, "butt" | "round" | "square"))?;
            let join = stroke.get("join")?.as_str().filter(|join| matches!(*join, "miter" | "round" | "bevel"))?;
            let width = finite(stroke.get("width")?).filter(|width| *width >= 0.0)?;
            let dash = match stroke.get("dash") {
                Some(lengths) => lengths.as_array()?.iter().map(|length| finite(length).filter(|length| *length >= 0.0)).collect::<Option<Vec<_>>>()?,
                None => Vec::new(),
            };
            Value::Object([("cap".into(), cap.into()), ("join".into(), join.into()), ("color".into(), values(&rgba(stroke.get("color")?)?)), ("width".into(), width.into()), ("dash".into(), values(&dash)), ("miterLimit".into(), Value::from(4.0))].into_iter().collect())
        }
    };
    let opacity = unit(field("opacity")?)?;
    let mut layer = canvas_text_fields(
        field("family")?.as_str()?, field("content")?.as_str()?, finite(field("x")?)?, finite(field("y")?)?, finite(field("size")?)?,
    )?;
    layer.insert("id", format!("{prefix}-{handle}-0").into());
    layer.insert("transform", transform);
    layer.insert("opacity", opacity.into());
    layer.insert("fill", fill);
    layer.insert("stroke", stroke);
    layer.insert("segments", Value::from(Vec::<Value>::new()));
    layer.insert("blendMode", "normal".into());
    layer.insert("visible", true.into());
    layer.insert("needsKernel", false.into());
    Some(Value::Object(layer))
}

/// 🗨️ One line of canvas text about a drawing the preview cannot show whole, red for a refusal.
fn drawing_note_layer(handle: &str, prefix: &str, message: &str, color: [f64; 4]) -> Option<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    let numbers = |values: &[f64]| Value::from(values.iter().copied().map(Value::from).collect::<Vec<_>>());
    let mut layer = canvas_text_fields("Share Tech Mono", message, 8.0, 16.0, 12.0)?;
    let fill: Object = [("kind".into(), "solid".into()), ("color".into(), numbers(&color))].into_iter().collect();
    layer.insert("id", format!("{prefix}-{handle}-note").into());
    layer.insert("transform", numbers(&[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
    layer.insert("opacity", Value::from(1.0));
    layer.insert("fill", Value::Object(fill));
    layer.insert("stroke", Value::Null);
    layer.insert("segments", Value::from(Vec::<Value>::new()));
    layer.insert("blendMode", "normal".into());
    layer.insert("visible", true.into());
    layer.insert("needsKernel", false.into());
    Some(Value::Object(layer))
}

/// 🧿️ The layers of one drawing as far as its owner's pages have arrived, with a note while pages are missing,
/// when shapes were omitted and when the owner refused. A drawing nobody asked for yet shows nothing.
pub fn scene_layers_from_drawing_handle(handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    drawing_scene_read(handle).map_or_else(Vec::new, |read| scene_layers_from_read(&read, handle, prefix))
}

fn scene_layers_from_read(read: &DrawingSceneRead, handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    let nodes: Vec<semio_framework_pack_json::Value> = read.nodes().filter_map(|node| semio_framework_pack_json::parse(node, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).collect();
    let mut layers = scene_layers_from_nodes(&nodes, handle, prefix);
    let note = if let Some(error) = &read.error {
        Some((format!("Drawing could not be read, run the preview again to retry / Zeichnung konnte nicht gelesen werden, zum erneuten Versuch die Vorschau erneut ausführen: {error}"), [0.8, 0.0, 0.0, 1.0]))
    } else if !read.complete() {
        let percent = read.total.map_or(0, |total| read.text.len() * 100 / total.max(1));
        Some((format!("Reading drawing {percent} % / Zeichnung wird gelesen {percent} %"), [0.4, 0.4, 0.4, 1.0]))
    } else {
        (read.omitted > 0).then(|| (format!("{0} shapes not shown: drawing too large / {0} Formen nicht gezeigt: Zeichnung zu groß", read.omitted), [0.8, 0.4, 0.0, 1.0]))
    };
    layers.extend(note.and_then(|(message, color)| drawing_note_layer(handle, prefix, &message, color)));
    layers
}

/// ✂️ A clip in canvas coordinates: the painters clip before the node transform, while the kernel stores the clip in node
/// coordinates. Kernel clips are unions or intersections and carry no arcs; an arc has no placement here, so nothing is answered.
fn placed_clip(segments: &[semio_framework_pack_json::Value], [a, b, c, d, e, f]: [f64; 6]) -> Option<Vec<semio_framework_pack_json::Value>> {
    use semio_framework_pack_json::Value;
    segments
        .iter()
        .map(|segment| {
            if segment.get("kind").and_then(Value::as_str) == Some("arc") {
                return None;
            }
            let mut placed = segment.as_object()?.clone();
            for key in ["to", "ctrl", "ctrl1", "ctrl2"] {
                let Some(point) = segment.get(key).and_then(Value::as_array) else { continue; };
                let (x, y) = (point.first()?.as_f64()?, point.get(1)?.as_f64()?);
                placed.insert(key, Value::from(vec![Value::from(a * x + c * y + e), Value::from(b * x + d * y + f)]));
            }
            Some(Value::Object(placed))
        })
        .collect()
}

/// 📐️ The stroke of a scene node with its miter limit: SVG's 4 unless stated, never the canvas default of 10.
fn preview_stroke(node: &semio_framework_pack_json::Value) -> semio_framework_pack_json::Value {
    use semio_framework_pack_json::Value;
    let Some(mut stroke) = node.get("stroke").and_then(Value::as_object).cloned() else { return Value::Null };
    stroke.insert("miterLimit", node.get("miterLimit").cloned().unwrap_or_else(|| Value::from(4.0)));
    Value::Object(stroke)
}

/// 🧱️ One canvas layer per flattened kernel scene node, painted by the node's fill rule and miter limit inside its clip; a
/// node whose clip cannot be placed stays hidden.
fn scene_layers_from_nodes(nodes: &[semio_framework_pack_json::Value], handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    nodes
        .iter()
        .enumerate()
        .filter_map(|(index, node)| {
            let node_body = node.get("node").unwrap_or(node);
            let matrix = affine_transform_array(node.get("transform").unwrap_or(&semio_framework_pack_json::Value::Null));
            let transform: Vec<semio_framework_pack_json::Value> = matrix.into_iter().map(semio_framework_pack_json::Value::from).collect();
            let mut object = semio_framework_pack_json::Object::new();
            object.insert("id", semio_framework_pack_json::Value::from(format!("{prefix}-{handle}-{index}")));
            object.insert("transform", semio_framework_pack_json::Value::from(transform));
            object.insert("segments", semio_framework_pack_json::Value::from(path_segments_from_node(node_body)));
            object.insert("fill", node.get("fill").cloned().unwrap_or(semio_framework_pack_json::Value::Null));
            object.insert("stroke", preview_stroke(node));
            object.insert("opacity", semio_framework_pack_json::Value::from(node.get("opacity").and_then(|entry| entry.as_f64()).unwrap_or(1.0)));
            object.insert("blendMode", semio_framework_pack_json::Value::from("normal"));
            object.insert("visible", semio_framework_pack_json::Value::from(true));
            object.insert("needsKernel", semio_framework_pack_json::Value::from(false));
            object.insert("fillRule", semio_framework_pack_json::Value::from(node.get("fillRule").and_then(|rule| rule.as_str()).unwrap_or("nonzero")));
            if let Some(clip) = node.get("clip").and_then(|clip| clip.as_array()) {
                let mut path = semio_framework_pack_json::Object::new();
                path.insert("segments", semio_framework_pack_json::Value::from(placed_clip(clip, matrix)?));
                path.insert("fillRule", "nonzero".into());
                object.insert("clipPaths", semio_framework_pack_json::Value::from(vec![semio_framework_pack_json::Value::Object(path)]));
            }
            if node_body.get("kind").and_then(|kind| kind.as_str()) == Some("text") {
                if let Some(text_layer) = preview_text_layer(node_body) {
                    for key in ["x", "y", "text"] { object.insert(key, text_layer.get(key).unwrap().clone()); }
                }
            }
            Some(semio_framework_pack_json::Value::Object(object))
        })
        .collect()
}

/// 🖌️ The layers of one evaluated drawing value: the owner's scene once it has arrived, until then the rectangle its
/// value already carries, else whatever pages have arrived.
pub fn scene_layers_from_evaluated_drawing(handle: &str, drawing: &semio_framework_pack_json::Value, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    let read = drawing_scene_read(handle);
    if let Some(read) = read.as_ref().filter(|read| read.complete()) {
        return scene_layers_from_read(read, handle, prefix);
    }
    let Some(rectangle) = drawing.get("projection").and_then(Value::as_str).and_then(|projection| semio_os_flow::decode_rectangle_projection(projection).ok()) else {
        return scene_layers_from_drawing_handle(handle, prefix);
    };
    let node: Object = [
        ("kind".into(), Value::from("rect")),
        ("x".into(), Value::from(rectangle.x)),
        ("y".into(), Value::from(rectangle.y)),
        ("width".into(), Value::from(rectangle.width)),
        ("height".into(), Value::from(rectangle.height)),
    ].into_iter().collect();
    let mut scene = Object::new();
    scene.insert("node", Value::Object(node));
    scene.insert("transform", Value::from([1.0, 0.0, 0.0, 1.0, 0.0, 0.0].into_iter().map(Value::from).collect::<Vec<_>>()));
    scene.insert("opacity", Value::from(1.0));
    if let Some(fill) = rectangle.fill {
        let style: Object = [
            ("kind".into(), Value::from("solid")),
            ("color".into(), Value::from(fill.into_iter().map(Value::from).collect::<Vec<_>>())),
        ].into_iter().collect();
        scene.insert("fill", Value::Object(style));
    }
    if let Some(stroke) = rectangle.stroke {
        use semio_os_flow::{LineCap, LineJoin};
        let style: Object = [
            ("color".into(), Value::from(stroke.color.into_iter().map(Value::from).collect::<Vec<_>>())),
            ("width".into(), Value::from(stroke.width)),
            ("cap".into(), Value::from(match stroke.cap { LineCap::Butt => "butt", LineCap::Round => "round", LineCap::Square => "square" })),
            ("join".into(), Value::from(match stroke.join { LineJoin::Miter => "miter", LineJoin::Round => "round", LineJoin::Bevel => "bevel" })),
            ("dash".into(), Value::from(stroke.dash.lengths().iter().copied().map(Value::from).collect::<Vec<_>>())),
        ].into_iter().collect();
        scene.insert("stroke", Value::Object(style));
    }
    scene_layers_from_nodes(&[Value::Object(scene)], handle, prefix)
}

/// 🧿️ Renders evaluated drawing values in the stable handle order shared by both preview windows.
pub fn evaluated_drawing_layers(eval_json: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    evaluated_drawing_layers_with_text(eval_json, prefix, |_| None)
}

/// 📮 Uses the accepted Text reply only for the corresponding drawing in the current evaluation.
pub fn evaluated_drawing_layers_with_text<'a>(
    eval_json: &str, prefix: &str, mut text_reply: impl FnMut(&str) -> Option<&'a semio_framework_value::DslValue>,
) -> Vec<semio_framework_pack_json::Value> {
    let Ok(outputs) = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Vec::new(); };
    let mut drawings = Vec::new();
    collect_evaluated_drawings(&outputs, &mut drawings);
    drawings.sort_by(|left, right| left.0.cmp(right.0));
    drawings.dedup_by(|left, right| left.0 == right.0);
    drawings.into_iter().flat_map(|(handle, drawing)| {
        if drawing.get("kind").and_then(semio_framework_pack_json::Value::as_str) == Some("text") && !drawing_scene_read(handle).is_some_and(|read| read.complete()) {
            if let Some(reply) = text_reply(handle) { return received_text_layer(handle, prefix, reply).into_iter().collect(); }
        }
        scene_layers_from_evaluated_drawing(handle, drawing, prefix)
    }).chain(fault_layers(&outputs, prefix)).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
