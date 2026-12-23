//! 📺️ What a node output shows on the native canvas, the twin of `📺️displays/🟦️.ts`: the display its extension declares
//! for the channel or value type, bounded in size and rows. Declarations ride the app catalogue, values the scene's evaluation.

use crate::{AnnotationBoxIndex, AnnotationRect};
use serde_json::{Map, Value};

const DISPLAY_ROWS: usize = 8;
const DISPLAY_COLUMNS: usize = 4;
const DISPLAY_POINTS: usize = 64;
const DISPLAY_CHARS: usize = 40;
const DISPLAY_LIMIT: usize = 24;
const TREE_DEPTH: usize = 3;
const PANEL_MINIMUM: f64 = 140.0;
const PANEL_MAXIMUM: f64 = 240.0;
const PANEL_HEIGHT: f64 = 140.0;
const CHIP_HEIGHT: f64 = 18.0;
const GAP: f64 = 4.0;

/// 🪧️ One declared display: its kind and the operator channel or value type it is declared for.
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayDeclaration {
    pub kind: String,
    operator: Option<String>,
    channel: Option<String>,
    value_type: Option<String>,
}

/// 🧾️ The bounded content of a value in a declared kind.
#[derive(Clone, Debug, PartialEq)]
pub enum DisplayContent {
    Text(String),
    Color(String),
    Image(String),
    Table { keyed: bool, rows: Vec<(String, Vec<String>)>, total: usize },
    Chart { points: Vec<f64>, total: usize, low: f64, high: f64 },
    Tree { lines: Vec<(usize, String)>, total: usize },
}

/// 📚️ The displays the installed extensions of `catalogue_json` declare.
pub fn catalogue_displays(catalogue_json: &str) -> Vec<DisplayDeclaration> {
    let catalogue: Value = serde_json::from_str(catalogue_json).unwrap_or(Value::Null);
    catalogue["extensions"].as_array().into_iter().flatten().flat_map(|extension| extension["displays"].as_array().into_iter().flatten()).filter_map(display_declaration).collect()
}

/// 🪧️ One declaration row; a row without a kind is none.
pub fn display_declaration(row: &Value) -> Option<DisplayDeclaration> {
    let text = |key: &str| row[key].as_str().map(str::to_string);
    Some(DisplayDeclaration { kind: text("kind")?, operator: text("operator"), channel: text("channel"), value_type: text("valueType") })
}

fn value_type(value: &Value) -> &str {
    value["$schema"].as_str().unwrap_or(match value {
        Value::String(_) => "text",
        Value::Number(_) => "number",
        Value::Bool(_) => "boolean",
        _ => "object",
    })
}

/// 🎯️ The declaration for `channel` of `operator`, else for the value's type.
pub fn display_for<'a>(displays: &'a [DisplayDeclaration], operator: &str, channel: &str, value: &Value) -> Option<&'a DisplayDeclaration> {
    let kind = value_type(value);
    displays
        .iter()
        .find(|display| display.operator.as_deref() == Some(operator) && display.channel.as_deref() == Some(channel))
        .or_else(|| displays.iter().find(|display| display.value_type.as_deref() == Some(kind)))
}

fn clipped(text: &str) -> String {
    match text.char_indices().nth(DISPLAY_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

fn names(record: &Map<String, Value>) -> Vec<&String> {
    let mut keys: Vec<&String> = record.keys().filter(|key| *key != "$schema").collect();
    keys.sort_by_key(|key| key.parse::<u64>().map_or((true, 0), |index| (false, index)));
    keys
}

fn plain(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Bool(held) => Some(held.to_string()),
        Value::Number(number) => Some(number.as_i64().map_or_else(|| number.as_f64().unwrap_or_default().to_string(), |whole| whole.to_string())),
        _ => None,
    }
}

fn scalar(value: &Value) -> String {
    if let Some(text) = plain(value) {
        return clipped(&text);
    }
    let Some(record) = value.as_object() else { return String::new() };
    if let Some(held) = record.get("value").and_then(plain) {
        return clipped(&match record.get("unit").and_then(Value::as_str) {
            Some(unit) => format!("{held} {unit}"),
            None => held,
        });
    }
    match record.get("$schema").and_then(Value::as_str) {
        Some(schema) => format!("{schema} ({})", names(record).len()),
        None => format!("({})", names(record).len()),
    }
}

fn tree_lines(record: &Map<String, Value>, depth: usize, lines: &mut Vec<(usize, String)>) {
    for key in names(record) {
        if lines.len() >= DISPLAY_ROWS {
            break;
        }
        let child = record[key].as_object().filter(|child| !child.contains_key("value") && depth + 1 < TREE_DEPTH);
        match child {
            Some(child) => {
                lines.push((depth, clipped(key)));
                tree_lines(child, depth + 1, lines);
            }
            None => lines.push((depth, clipped(&format!("{key}: {}", scalar(&record[key]))))),
        }
    }
}

/// 🧾️ The content of `value` in the declared `kind`; a value the kind cannot show is written as text.
pub fn display_content(kind: &str, value: &Value) -> DisplayContent {
    let text = || DisplayContent::Text(scalar(value));
    let held = |key: &str| value.as_str().or_else(|| value[key].as_str()).or_else(|| value["value"].as_str()).unwrap_or_default();
    if kind == "image" {
        let source = held("src");
        let svg = source.trim_start().starts_with("<svg") || source.trim_start().starts_with("<?xml");
        return if svg || source.starts_with("data:image/") { DisplayContent::Image(source.to_string()) } else { text() };
    }
    if kind == "color" {
        let color = held("value");
        let hex = color.strip_prefix('#').is_some_and(|digits| (3..=8).contains(&digits.len()) && digits.bytes().all(|digit| digit.is_ascii_hexdigit()));
        return if hex { DisplayContent::Color(color.to_string()) } else { text() };
    }
    let Some(record) = value.as_object() else { return text() };
    let keys = names(record);
    match kind {
        "table" => {
            let rows = keys
                .iter()
                .take(DISPLAY_ROWS)
                .map(|key| {
                    let row = record[*key].as_object().filter(|row| row.get("$schema").and_then(Value::as_str) == Some("list"));
                    let cells = match row {
                        Some(row) => names(row).iter().take(DISPLAY_COLUMNS).map(|column| scalar(&row[*column])).collect(),
                        None => vec![scalar(&record[*key])],
                    };
                    ((*key).clone(), cells)
                })
                .collect();
            DisplayContent::Table { keyed: record.get("$schema").and_then(Value::as_str) != Some("list"), rows, total: keys.len() }
        }
        "chart" => {
            let step = keys.len().div_ceil(DISPLAY_POINTS).max(1);
            let mut points = Vec::new();
            for key in keys.iter().step_by(step) {
                let held = &record[*key];
                match held.get("value").unwrap_or(held).as_f64() {
                    Some(point) => points.push(point),
                    None => return display_content("table", value),
                }
            }
            if points.is_empty() {
                return text();
            }
            let low = points.iter().copied().fold(f64::INFINITY, f64::min);
            let high = points.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            DisplayContent::Chart { points, total: keys.len(), low, high }
        }
        "tree" => {
            let mut lines = Vec::new();
            tree_lines(record, 0, &mut lines);
            DisplayContent::Tree { lines, total: keys.len() }
        }
        _ => text(),
    }
}

/// 📮️ Each node's first output that has a declared display: the node id and the content. `operators` names every node
/// with its operator kind.
pub fn display_values(displays: &[DisplayDeclaration], operators: &[(String, String)], eval_json: &str) -> Vec<(String, DisplayContent)> {
    if displays.is_empty() {
        return Vec::new();
    }
    let evaluated: Value = serde_json::from_str(eval_json).unwrap_or(Value::Null);
    let channels = if evaluated.get("version").is_some() { &evaluated["channels"] } else { &evaluated };
    operators
        .iter()
        .filter_map(|(id, operator)| channels[id.as_str()]["out"].as_object()?.iter().find_map(|(port, value)| display_for(displays, operator, port, value).map(|display| (id.clone(), display_content(&display.kind, value)))))
        .collect()
}

/// 📍️ Where one display sits on the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayPlace {
    pub index: usize,
    pub panel: bool,
    pub rect: AnnotationRect,
}

/// 🔭️ Where the displays of the visible nodes sit: under the node, a chip between zoom 0.6 and 0.8, a panel from there,
/// and never over another node or another display. `wanted` holds the world box of every node with a display.
pub fn display_places(wanted: &[AnnotationRect], nodes: &AnnotationBoxIndex, camera: (f64, f64, f64), size: (f64, f64)) -> Vec<DisplayPlace> {
    let (cx, cy, zoom) = camera;
    if zoom < 0.6 {
        return Vec::new();
    }
    let screen = |rect: &AnnotationRect| AnnotationRect { left: (rect.left - cx) * zoom + size.0 / 2.0, top: (rect.top - cy) * zoom + size.1 / 2.0, width: rect.width * zoom, height: rect.height * zoom };
    let view = AnnotationRect { left: 0.0, top: 0.0, width: size.0, height: size.1 };
    let mut placed: Vec<DisplayPlace> = Vec::new();
    for (index, held) in wanted.iter().enumerate() {
        if placed.len() >= DISPLAY_LIMIT {
            break;
        }
        let node = screen(held);
        if !node.overlaps(&view) {
            continue;
        }
        let width = node.width.clamp(PANEL_MINIMUM, PANEL_MAXIMUM);
        let at = |height: f64| AnnotationRect { left: node.left + node.width / 2.0 - width / 2.0, top: node.top + node.height + GAP, width, height };
        let clear = |rect: &AnnotationRect| {
            let world = AnnotationRect { left: (rect.left - size.0 / 2.0) / zoom + cx, top: (rect.top - size.1 / 2.0) / zoom + cy, width: rect.width / zoom, height: rect.height / zoom };
            nodes.near(&world).iter().all(|other| other == held || !screen(other).overlaps(rect)) && placed.iter().all(|other| !other.rect.overlaps(rect))
        };
        let panel = zoom >= 0.8 && clear(&at(PANEL_HEIGHT));
        let rect = at(if panel { PANEL_HEIGHT } else { CHIP_HEIGHT });
        if panel || clear(&rect) {
            placed.push(DisplayPlace { index, panel, rect });
        }
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_follow_the_shared_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        let displays: Vec<DisplayDeclaration> = fixture["displays"].as_array().unwrap().iter().filter_map(display_declaration).collect();
        for row in fixture["matches"].as_array().unwrap() {
            let found = display_for(&displays, row["operator"].as_str().unwrap(), row["channel"].as_str().unwrap(), &row["value"]);
            assert_eq!(found.map(|display| display.kind.as_str()), row["expected"].as_str(), "{row}");
        }
        for row in fixture["contents"].as_array().unwrap() {
            let produced = match display_content(row["kind"].as_str().unwrap(), &row["value"]) {
                DisplayContent::Text(text) => serde_json::json!({ "kind": "text", "text": text }),
                DisplayContent::Color(color) => serde_json::json!({ "kind": "color", "color": color }),
                DisplayContent::Image(src) => serde_json::json!({ "kind": "image", "src": src }),
                DisplayContent::Table { keyed, rows, total } => serde_json::json!({ "kind": "table", "keyed": keyed, "rows": rows, "total": total }),
                DisplayContent::Chart { points, total, low, high } => serde_json::json!({ "kind": "chart", "points": points, "total": total, "low": low, "high": high }),
                DisplayContent::Tree { lines, total } => serde_json::json!({ "kind": "tree", "lines": lines.into_iter().map(|(depth, text)| serde_json::json!({ "depth": depth, "text": text })).collect::<Vec<_>>(), "total": total }),
            };
            let same = |a: &Value, b: &Value| serde_json::to_string(a).unwrap().replace(".0", "") == serde_json::to_string(b).unwrap().replace(".0", "");
            assert!(same(&produced, &row["expected"]), "{row}: {produced}");
        }
    }
}
