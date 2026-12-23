//! ✏️ Domain-neutral 2D projection of evaluated drawings into canvas layers: paths, rectangles and text, in one stable handle order.

use semio_os_flow::render_scene_json;

/// 🔎️ Every `draw.drawing` value under `value`, with its handle.
pub fn collect_evaluated_drawings<'a>(value: &'a semio_framework_pack_json::Value, drawings: &mut Vec<(&'a str, &'a semio_framework_pack_json::Value)>) {
    match value {
        semio_framework_pack_json::Value::Object(map) => {
            if map.get("$schema").and_then(|entry| entry.as_str()) == Some("draw.drawing") {
                if let Some(handle) = map.get("handle").and_then(|entry| entry.as_str()) {
                    drawings.push((handle, value));
                }
            }
            for (_, entry) in map.iter() {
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
    let color = match field("fill")? { DslValue::Null => [0.0, 0.0, 0.0, 1.0], other => rgba(other)? };
    let fill: Object = [("kind".into(), "solid".into()), ("color".into(), values(&color))].into_iter().collect();
    let stroke = match field("stroke")? {
        DslValue::Null => Value::Null,
        stroke => {
            if stroke.get("cap")?.as_str()? != "butt" || stroke.get("join")?.as_str()? != "miter" { return None; }
            let width = finite(stroke.get("width")?).filter(|width| *width >= 0.0)?;
            Value::Object([("cap".into(), "butt".into()), ("join".into(), "miter".into()), ("color".into(), values(&rgba(stroke.get("color")?)?)), ("width".into(), width.into()), ("dash".into(), Value::from(Vec::<Value>::new()))].into_iter().collect())
        }
    };
    let opacity = unit(field("opacity")?)?;
    let mut layer = canvas_text_fields(
        field("family")?.as_str()?, field("content")?.as_str()?, finite(field("x")?)?, finite(field("y")?)?, finite(field("size")?)?,
    )?;
    layer.insert("id", format!("{prefix}-{handle}-0").into());
    layer.insert("transform", transform);
    layer.insert("opacity", opacity.into());
    layer.insert("fill", Value::Object(fill));
    layer.insert("stroke", stroke);
    layer.insert("segments", Value::from(Vec::<Value>::new()));
    layer.insert("blendMode", "normal".into());
    layer.insert("visible", true.into());
    layer.insert("needsKernel", false.into());
    Some(Value::Object(layer))
}

/// 🧿️ The layers the drawing kernel renders for one handle.
pub fn scene_layers_from_drawing_handle(handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    let scene_json = render_scene_json(handle);
    let Ok(scene) = semio_framework_pack_json::parse(&scene_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else {
        return Vec::new();
    };
    if scene.get("error").is_some() {
        return Vec::new();
    }
    let Some(nodes) = scene.get("nodes").and_then(|entry| entry.as_array()) else {
        return Vec::new();
    };
    scene_layers_from_nodes(nodes, handle, prefix)
}

fn scene_layers_from_nodes(nodes: &[semio_framework_pack_json::Value], handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let node_body = node.get("node").unwrap_or(node);
            let transform: Vec<semio_framework_pack_json::Value> = affine_transform_array(node.get("transform").unwrap_or(&semio_framework_pack_json::Value::Null)).into_iter().map(semio_framework_pack_json::Value::from).collect();
            let mut object = semio_framework_pack_json::Object::new();
            object.insert("id", semio_framework_pack_json::Value::from(format!("{prefix}-{handle}-{index}")));
            object.insert("transform", semio_framework_pack_json::Value::from(transform));
            object.insert("segments", semio_framework_pack_json::Value::from(path_segments_from_node(node_body)));
            object.insert("fill", node.get("fill").cloned().unwrap_or(semio_framework_pack_json::Value::Null));
            object.insert("stroke", node.get("stroke").cloned().unwrap_or(semio_framework_pack_json::Value::Null));
            object.insert("opacity", semio_framework_pack_json::Value::from(node.get("opacity").and_then(|entry| entry.as_f64()).unwrap_or(1.0)));
            object.insert("blendMode", semio_framework_pack_json::Value::from("normal"));
            object.insert("visible", semio_framework_pack_json::Value::from(true));
            object.insert("needsKernel", semio_framework_pack_json::Value::from(false));
            if node_body.get("kind").and_then(|kind| kind.as_str()) == Some("text") {
                if let Some(text_layer) = preview_text_layer(node_body) {
                    for key in ["x", "y", "text"] { object.insert(key, text_layer.get(key).unwrap().clone()); }
                    if node.get("fill").is_none_or(|fill| fill.is_null()) {
                        let mut fill = semio_framework_pack_json::Object::new();
                        fill.insert("kind", "solid".into());
                        fill.insert("color", semio_framework_pack_json::Value::from(vec![semio_framework_pack_json::Value::from(0.0), semio_framework_pack_json::Value::from(0.0), semio_framework_pack_json::Value::from(0.0), semio_framework_pack_json::Value::from(1.0)]));
                        object.insert("fill", semio_framework_pack_json::Value::Object(fill));
                    }
                }
            }
            semio_framework_pack_json::Value::Object(object)
        })
        .collect()
}

/// 🖌️ The layers of one evaluated drawing value, from its projection or the drawing kernel's scene.
pub fn scene_layers_from_evaluated_drawing(handle: &str, drawing: &semio_framework_pack_json::Value, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    let Some(projection) = drawing.get("projection").and_then(Value::as_str).filter(|projection| *projection != "unsupported") else {
        return scene_layers_from_drawing_handle(handle, prefix);
    };
    let Ok(rectangle) = semio_os_flow::decode_rectangle_projection(projection) else { return Vec::new(); };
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
        let style: Object = [
            ("color".into(), Value::from(stroke.color.into_iter().map(Value::from).collect::<Vec<_>>())),
            ("width".into(), Value::from(stroke.width)),
            ("cap".into(), Value::from("butt")),
            ("join".into(), Value::from("miter")),
            ("dash".into(), Value::from(Vec::<Value>::new())),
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
        if drawing.get("kind").and_then(semio_framework_pack_json::Value::as_str) == Some("text") {
            if let Some(reply) = text_reply(handle) { return received_text_layer(handle, prefix, reply).into_iter().collect(); }
        }
        scene_layers_from_evaluated_drawing(handle, drawing, prefix)
    }).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
