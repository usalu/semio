//! ✋️ The mark of a value that rests on a held control, the twin of `✋️provisional/🟦️.tsx`: a dashed frame around the value
//! where values are written, a dashed rule under the title where only titles are, a dot where nothing is written.

use serde_json::Value;

const DOT: f64 = 8.0;
const PAD: f64 = 2.0;

/// 🔷️ Which of the three shapes a mark takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProvisionalShape {
    Frame,
    Rule,
    Dot,
}

/// 📍️ One mark in surface pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct ProvisionalMark {
    pub key: String,
    pub shape: ProvisionalShape,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// 🫳️ The nodes the scene names as resting on a held value.
pub fn provisional_nodes(capabilities_json: Option<&str>) -> Vec<String> {
    let capabilities: Value = capabilities_json.and_then(|json| serde_json::from_str(json).ok()).unwrap_or(Value::Null);
    capabilities.pointer("/evaluation/provisional").and_then(Value::as_array).map(|ids| ids.iter().filter_map(|id| id.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// 📍️ Where each node's mark sits on a surface of `size` under `camera` `(x, y, zoom)`; `labels` are the engine's label rows
/// and `position` the world centre of a node, asked only for a node with no written row.
pub fn provisional_marks(ids: &[String], labels: &[Value], camera: (f64, f64, f64), size: (f64, f64), position: impl Fn(&str) -> Option<(f64, f64)>) -> Vec<ProvisionalMark> {
    let screen = |x: f64, y: f64| ((x - camera.0) * camera.2 + size.0 / 2.0, (y - camera.1) * camera.2 + size.1 / 2.0);
    let boxes = |id: &str, role: &str| -> Vec<(String, f64, f64, f64, f64)> {
        labels
            .iter()
            .filter(|row| {
                let text = |key: &str| row.get(key).and_then(Value::as_str);
                text("id") == Some(id) && text("role") == Some(role) && row.get("ghost").and_then(Value::as_bool) != Some(true) && row.get("opacity").and_then(Value::as_f64).is_some_and(|opacity| opacity >= 0.5)
            })
            .map(|row| {
                let number = |key: &str| row.get(key).and_then(Value::as_f64).unwrap_or(0.0);
                let (x, y) = screen(number("x"), number("y"));
                let (width, height) = (number("w"), number("h"));
                let left = match row.get("align").and_then(Value::as_str) {
                    Some("left") => x,
                    Some("center") => x - width / 2.0,
                    _ => x - width,
                };
                (row.get("key").and_then(Value::as_str).unwrap_or(id).to_string(), left, y - height / 2.0, width, height)
            })
            .collect()
    };
    ids.iter()
        .flat_map(|id| {
            let values = boxes(id, "value");
            if !values.is_empty() {
                return values.into_iter().map(|(key, left, top, width, height)| ProvisionalMark { key, shape: ProvisionalShape::Frame, left: left - PAD, top: top - PAD, width: width + 2.0 * PAD, height: height + 2.0 * PAD }).collect();
            }
            if let Some((key, left, top, width, height)) = boxes(id, "title").into_iter().next() {
                return vec![ProvisionalMark { key, shape: ProvisionalShape::Rule, left, top: top + height, width, height: 0.0 }];
            }
            position(id)
                .map(|(x, y)| screen(x, y))
                .map(|(x, y)| ProvisionalMark { key: id.clone(), shape: ProvisionalShape::Dot, left: x - DOT / 2.0, top: y - DOT / 2.0, width: DOT, height: DOT })
                .into_iter()
                .collect()
        })
        .collect()
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/✋️provisional/🦀️.rs"]
mod tests;
