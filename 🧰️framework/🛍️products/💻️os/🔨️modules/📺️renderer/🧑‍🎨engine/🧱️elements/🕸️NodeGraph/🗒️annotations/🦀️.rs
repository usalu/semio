//! 🗒️ Comments and frames as the native canvas draws them, the twin of `🗒️annotations/🟦️.ts`: the same rows off the
//! scene's capabilities, the same zoom bands, the same placement of a text that never covers a node.

use semio_os_infinite_board::annotation_tidy::{tidy_annotations, TidyAnnotation, TidyNode, TidyRect};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

const INDEX_CELL: f64 = 512.0;
const INSET: f64 = 4.0;
const FAR_PX: f64 = 11.0;
/// 🎨️ The tint of an annotation's area over the canvas.
pub const ANNOTATION_TINT: f32 = 0.14;

/// ▭️ A rectangle by its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnotationRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl AnnotationRect {
    /// ✖️ Whether two rectangles share any area.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.left < other.left + other.width && other.left < self.left + self.width && self.top < other.top + other.height && other.top < self.top + self.height
    }
}

/// 🗒️ One comment or frame of the scene, in world units.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasAnnotation {
    pub id: String,
    pub frame: bool,
    pub rect: AnnotationRect,
    pub text: String,
    pub color: String,
}

/// 🔭️ How much of an annotation the zoom lets show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnotationLevel {
    Far,
    Middle,
    Near,
}

/// 🔍️ How one annotation is drawn: its screen rectangle and where its text goes, or no text where none would be legible.
#[derive(Clone, Debug, PartialEq)]
pub struct AnnotationLook {
    pub rect: AnnotationRect,
    pub level: AnnotationLevel,
    pub px: f64,
    pub lines: usize,
    pub text: Option<(AnnotationRect, String)>,
}

/// 📥️ The annotations `capabilities_json` carries; anything malformed is left out.
pub fn parse_annotations(capabilities_json: Option<&str>) -> Vec<CanvasAnnotation> {
    let capabilities: Value = capabilities_json.filter(|json| json.contains("\"annotations\"")).and_then(|json| serde_json::from_str(json).ok()).unwrap_or(Value::Null);
    let row = |held: &Value| {
        let text = |key: &str| held.get(key).and_then(Value::as_str);
        let number = |key: &str| held.get(key).and_then(Value::as_f64);
        let frame = match text("kind")? {
            "canvasFrame" => true,
            "canvasComment" => false,
            _ => return None,
        };
        let rect = AnnotationRect { left: number("x")?, top: number("y")?, width: number("width")?, height: number("height")? };
        Some(CanvasAnnotation { id: text("id")?.to_string(), frame, rect, text: text("text")?.to_string(), color: text("color").unwrap_or("neutral").to_string() })
    };
    capabilities.get("annotations").and_then(Value::as_array).map(|rows| rows.iter().filter_map(row).collect()).unwrap_or_default()
}

/// 🎨️ The sRGB value of a theme colour name, the values of `ANNOTATION_HUES`.
pub fn annotation_hue(color: &str) -> [u8; 3] {
    match color {
        "red" => [0xd1, 0x34, 0x3b],
        "orange" => [0xb4, 0x5f, 0x06],
        "yellow" => [0x8a, 0x73, 0x00],
        "green" => [0x2e, 0x85, 0x40],
        "blue" => [0x2f, 0x6f, 0xd0],
        "purple" => [0x8a, 0x4f, 0xc4],
        _ => [0x7a, 0x7a, 0x7a],
    }
}

/// 🗺️ A grid over boxes, so a lookup costs what is near the asked rectangle rather than what the document holds.
pub struct AnnotationBoxIndex {
    boxes: Vec<AnnotationRect>,
    cells: HashMap<(i64, i64), Vec<usize>>,
}

impl AnnotationBoxIndex {
    /// 🏗️ Indexes `boxes` once.
    pub fn new(boxes: Vec<AnnotationRect>) -> Self {
        let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        for (at, held) in boxes.iter().enumerate() {
            let [x0, x1, y0, y1] = span(held);
            for x in x0..=x1 {
                for y in y0..=y1 {
                    cells.entry((x, y)).or_default().push(at);
                }
            }
        }
        Self { boxes, cells }
    }

    /// 🔎️ The boxes that overlap `rect`, in their first order.
    pub fn near(&self, rect: &AnnotationRect) -> Vec<AnnotationRect> {
        let [x0, x1, y0, y1] = span(rect);
        if (x1 - x0 + 1).saturating_mul(y1 - y0 + 1) > self.boxes.len() as i64 {
            return self.boxes.iter().filter(|held| held.overlaps(rect)).copied().collect();
        }
        let mut found = BTreeSet::new();
        for x in x0..=x1 {
            for y in y0..=y1 {
                found.extend(self.cells.get(&(x, y)).into_iter().flatten().copied().filter(|&at| self.boxes[at].overlaps(rect)));
            }
        }
        found.into_iter().map(|at| self.boxes[at]).collect()
    }
}

fn span(rect: &AnnotationRect) -> [i64; 4] {
    let cell = |value: f64| (value / INDEX_CELL).floor() as i64;
    [cell(rect.left), cell(rect.left + rect.width), cell(rect.top), cell(rect.top + rect.height)]
}

/// 📏️ The zoom band.
pub fn annotation_level(zoom: f64) -> AnnotationLevel {
    if zoom < 0.4 {
        AnnotationLevel::Far
    } else if zoom < 0.8 {
        AnnotationLevel::Middle
    } else {
        AnnotationLevel::Near
    }
}

/// 🔤️ The text size in surface pixels, never unreadably small or large.
pub fn annotation_text_px(zoom: f64) -> f64 {
    if annotation_level(zoom) == AnnotationLevel::Far {
        FAR_PX
    } else {
        (14.0 * zoom).clamp(11.0, 20.0)
    }
}

/// 🔍️ The look of `annotation` on a surface of `size` under `camera` `(x, y, zoom)`, kept off the nodes of `index`.
pub fn annotation_look(annotation: &CanvasAnnotation, camera: (f64, f64, f64), size: (f64, f64), index: &AnnotationBoxIndex) -> AnnotationLook {
    let (cx, cy, zoom) = camera;
    let screen = |rect: &AnnotationRect| AnnotationRect { left: (rect.left - cx) * zoom + size.0 / 2.0, top: (rect.top - cy) * zoom + size.1 / 2.0, width: rect.width * zoom, height: rect.height * zoom };
    let nodes_on = |area: &AnnotationRect| -> Vec<AnnotationRect> {
        let world = AnnotationRect { left: (area.left - size.0 / 2.0) / zoom + cx, top: (area.top - size.1 / 2.0) / zoom + cy, width: area.width / zoom, height: area.height / zoom };
        index.near(&world).iter().map(screen).collect()
    };
    let rect = screen(&annotation.rect);
    let level = annotation_level(zoom);
    let px = annotation_text_px(zoom);
    let line = (px * 1.35).round();
    let none = AnnotationLook { rect, level, px, lines: 0, text: None };
    let width = rect.width - 2.0 * INSET;
    if width < 3.0 * px {
        return none;
    }
    let first = annotation.text.split('\n').next().unwrap_or_default();
    if annotation.frame {
        if first.is_empty() {
            return none;
        }
        let inside = (rect.height >= line + 2.0 * INSET).then_some(rect.top + INSET);
        let free = inside.into_iter().chain(std::iter::once(rect.top - line - INSET)).find(|&top| nodes_on(&AnnotationRect { left: rect.left + INSET, top, width, height: line }).is_empty());
        return match free {
            Some(top) => AnnotationLook { lines: 1, text: Some((AnnotationRect { left: rect.left + INSET, top, width, height: line }, first.to_string())), ..none },
            None => none,
        };
    }
    if level == AnnotationLevel::Far {
        return none;
    }
    let area = AnnotationRect { left: rect.left + INSET, top: rect.top + INSET, width, height: rect.height - 2.0 * INSET };
    let bottom = nodes_on(&area).iter().fold(area.top + area.height, |lowest, held| lowest.min(held.top));
    let room = ((bottom - area.top) / line).floor();
    if room < 1.0 || annotation.text.is_empty() {
        return none;
    }
    let middle = level == AnnotationLevel::Middle;
    let lines = if middle { 1 } else { room as usize };
    let shown = if middle { first.to_string() } else { annotation.text.clone() };
    AnnotationLook { lines, text: Some((AnnotationRect { height: lines as f64 * line, ..area }, shown)), ..none }
}

/// ✂️ `text` as at most `lines` rows no wider than `width`, broken at spaces, the last one ending in `…` when text is left.
pub fn annotation_rows(text: &str, width: f64, lines: usize, mut measure: impl FnMut(&str) -> f64) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for paragraph in text.split('\n') {
        let mut row = String::new();
        for word in paragraph.split(' ') {
            let joined = if row.is_empty() { word.to_string() } else { format!("{row} {word}") };
            if row.is_empty() || measure(&joined) <= width {
                row = joined;
            } else {
                rows.push(std::mem::replace(&mut row, word.to_string()));
            }
            if rows.len() > lines {
                break;
            }
        }
        rows.push(row);
        if rows.len() > lines {
            break;
        }
    }
    let cut = rows.len() > lines;
    rows.truncate(lines);
    let count = rows.len();
    for (at, row) in rows.iter_mut().enumerate() {
        let ellipsis = cut && at + 1 == count;
        if ellipsis || measure(row) > width {
            while !row.is_empty() && measure(&format!("{row}…")) > width {
                row.pop();
            }
            row.push('…');
        }
    }
    rows
}

const MINIMUM_SIZE: f64 = 40.0;
const MAXIMUM_SIZE: f64 = 20000.0;
const HEADING_PX: f64 = 24.0;
const BORDER_PX: f64 = 6.0;
const HANDLE_PX: f64 = 12.0;

/// ✋️ What a press on an annotation starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnnotationPart {
    Move,
    Resize,
}

/// 🎯️ The topmost annotation a surface point takes, comments before frames: its bottom right corner resizes it, a
/// comment's whole area and a frame's heading and border move it, so the inside of a frame stays the canvas.
pub fn annotation_press(annotations: &[CanvasAnnotation], camera: (f64, f64, f64), size: (f64, f64), at: (f64, f64)) -> Option<(usize, AnnotationPart)> {
    let (cx, cy, zoom) = camera;
    let part = |held: &CanvasAnnotation| {
        let left = (held.rect.left - cx) * zoom + size.0 / 2.0;
        let top = (held.rect.top - cy) * zoom + size.1 / 2.0;
        let (x, y, width, height) = (at.0 - left, at.1 - top, held.rect.width * zoom, held.rect.height * zoom);
        if x < 0.0 || y < 0.0 || x > width || y > height {
            None
        } else if x >= width - HANDLE_PX && y >= height - HANDLE_PX {
            Some(AnnotationPart::Resize)
        } else {
            (!held.frame || y <= HEADING_PX || x <= BORDER_PX || x >= width - BORDER_PX || y >= height - BORDER_PX).then_some(AnnotationPart::Move)
        }
    };
    [false, true].into_iter().find_map(|frame| annotations.iter().enumerate().rev().filter(|(_, held)| held.frame == frame).find_map(|(index, held)| part(held).map(|part| (index, part))))
}

/// 🧲️ What a drag of `target` carries, the twin of `annotationMembers`.
pub fn annotation_members(target: &CanvasAnnotation, nodes: &[(String, AnnotationRect)], annotations: &[CanvasAnnotation]) -> Vec<String> {
    let mut members = vec![target.id.clone()];
    if !target.frame {
        return members;
    }
    let frame = target.rect;
    let holds = |x: f64, y: f64| x >= frame.left && x <= frame.left + frame.width && y >= frame.top && y <= frame.top + frame.height;
    let centred = |rect: &AnnotationRect| holds(rect.left + rect.width / 2.0, rect.top + rect.height / 2.0);
    members.extend(nodes.iter().filter(|(_, rect)| centred(rect)).map(|(id, _)| id.clone()));
    let inside = |other: &&CanvasAnnotation| {
        let rect = &other.rect;
        other.id != target.id && if other.frame { holds(rect.left, rect.top) && holds(rect.left + rect.width, rect.top + rect.height) && rect.width * rect.height < frame.width * frame.height } else { centred(rect) }
    };
    members.extend(annotations.iter().filter(inside).map(|other| other.id.clone()));
    members
}

/// 🧲️ What copy, cut and duplicate on an annotation take, the twin of `annotationScope`: all its members, or only the
/// annotation and the members selected beside it when some are, or when Alt is held.
pub fn annotation_scope(target: &str, members: &[String], selected: &[String], alt: bool) -> Vec<String> {
    let picked: Vec<String> = members.iter().filter(|id| *id != target && selected.contains(id)).cloned().collect();
    if alt || !picked.is_empty() {
        std::iter::once(target.to_string()).chain(picked).collect()
    } else {
        members.to_vec()
    }
}

/// ⌨️ What a key on the focused annotation asks for.
#[derive(Clone, Debug, PartialEq)]
pub enum AnnotationIntent {
    Edit,
    Copy(Vec<String>),
    Cut(Vec<String>),
    Rows(Vec<Value>),
}

const KEY_STEP: f64 = 10.0;

fn whole(value: f64) -> Value {
    if value.fract() == 0.0 {
        Value::from(value as i64)
    } else {
        Value::from(value)
    }
}

/// 🚚️ The row that moves `target` by hand: a frame takes its members, a comment goes alone.
pub fn annotation_move_row(target: &CanvasAnnotation, dx: f64, dy: f64, gesture_id: &str) -> Value {
    if target.frame {
        serde_json::json!({ "operation": "moveFrame", "gestureId": gesture_id, "nodeId": target.id, "dx": whole(dx), "dy": whole(dy) })
    } else {
        serde_json::json!({ "operation": "move", "gestureId": gesture_id, "nodeIds": [target.id], "dx": whole(dx), "dy": whole(dy) })
    }
}

/// ⌨️ The twin of `annotationKeyIntent`: `key` as the DOM spells it, `command` for Control or Meta.
pub fn annotation_key_intent(key: &str, shift: bool, command: bool, alt: bool, target: &CanvasAnnotation, members: &[String], selected: &[String], gesture_id: &str) -> Option<AnnotationIntent> {
    let letter = key.to_lowercase();
    if command && matches!(letter.as_str(), "c" | "x" | "d") {
        let ids = annotation_scope(&target.id, members, selected, alt);
        return Some(match letter.as_str() {
            "c" => AnnotationIntent::Copy(ids),
            "x" => AnnotationIntent::Cut(ids),
            _ => AnnotationIntent::Rows(vec![serde_json::json!({ "operation": "duplicate", "nodeIds": ids })]),
        });
    }
    if command || alt {
        return None;
    }
    let (dx, dy) = match key {
        "Enter" | "F2" => return Some(AnnotationIntent::Edit),
        "Delete" | "Backspace" => return Some(AnnotationIntent::Rows(vec![serde_json::json!({ "operation": "delete", "nodeIds": [target.id], "synapseIds": [] })])),
        "ArrowLeft" => (-KEY_STEP, 0.0),
        "ArrowRight" => (KEY_STEP, 0.0),
        "ArrowUp" => (0.0, -KEY_STEP),
        "ArrowDown" => (0.0, KEY_STEP),
        _ => return None,
    };
    let row = if !shift {
        annotation_move_row(target, dx, dy, gesture_id)
    } else {
        let (side, value) = if dx != 0.0 { ("width", target.rect.width + dx) } else { ("height", target.rect.height + dy) };
        serde_json::json!({ "operation": "setNodeParam", "nodeId": target.id, "key": side, "value": whole(clamp_annotation_size(value)) })
    };
    Some(AnnotationIntent::Rows(vec![row]))
}

const FRAME_PADDING: f64 = 24.0;
const FRAME_HEADING: f64 = 40.0;

/// ➕️ The paste row that creates a comment at `at`, or a frame at `at` or around the boxes in `chosen`, the twin of
/// `newAnnotation` and `createOperation`.
pub fn annotation_create_row(frame: bool, at: (f64, f64), chosen: &[AnnotationRect], text: &str) -> Value {
    let (x, y, width, height) = match (frame, chosen.is_empty()) {
        (false, _) => (at.0.round(), at.1.round(), 240.0, 80.0),
        (true, true) => (at.0.round(), at.1.round(), 320.0, 200.0),
        (true, false) => {
            let left = chosen.iter().map(|held| held.left).fold(f64::INFINITY, f64::min) - FRAME_PADDING;
            let top = chosen.iter().map(|held| held.top).fold(f64::INFINITY, f64::min) - FRAME_HEADING;
            let right = chosen.iter().map(|held| held.left + held.width).fold(f64::NEG_INFINITY, f64::max) + FRAME_PADDING;
            let bottom = chosen.iter().map(|held| held.top + held.height).fold(f64::NEG_INFINITY, f64::max) + FRAME_PADDING;
            (left.round(), top.round(), clamp_annotation_size(right - left), clamp_annotation_size(bottom - top))
        }
    };
    let (kind, color) = if frame { ("canvasFrame", "blue") } else { ("canvasComment", "yellow") };
    let params = serde_json::json!([{ "key": "width", "value": width.to_string() }, { "key": "height", "value": height.to_string() }, { "key": "color", "value": color }]);
    let fragment = serde_json::json!({ "schema": "s.flow.clipboard", "nodes": [{ "id": "annotation", "kind": kind, "label": text, "params": params, "position": { "x": whole(x), "y": whole(y) } }], "edges": [] });
    serde_json::json!({ "operation": "paste", "text": fragment.to_string(), "x": whole(x), "y": whole(y) })
}

/// ✉️ The rows that carry a tidy's `move` rows over to comments and frames and push apart what would overlap, for the
/// same edit and so the same undo step: the twin of `tidyFollowRows`. `nodes` are the boxes from before the tidy.
pub fn annotation_follow_rows(nodes: &[(String, AnnotationRect)], annotations: &[CanvasAnnotation], rows: &[Value], gesture_id: &str) -> Vec<Value> {
    let boxes: Vec<TidyNode> = nodes.iter().map(|(id, rect)| TidyNode { id: id.clone(), x: rect.left + rect.width / 2.0, y: rect.top + rect.height / 2.0, width: rect.width, height: rect.height }).collect();
    let by_id: HashMap<&str, &TidyNode> = boxes.iter().map(|node| (node.id.as_str(), node)).collect();
    let mut moves: HashMap<String, (f64, f64)> = HashMap::new();
    for row in rows.iter().filter(|row| row["operation"] == "move") {
        let (dx, dy) = (row["dx"].as_f64().unwrap_or_default(), row["dy"].as_f64().unwrap_or_default());
        for id in row["nodeIds"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if let Some(node) = by_id.get(id) {
                moves.insert(id.to_string(), (node.x + dx, node.y + dy));
            }
        }
    }
    let held: Vec<TidyAnnotation> = annotations.iter().map(|annotation| TidyAnnotation { id: annotation.id.clone(), frame: annotation.frame, rect: TidyRect { left: annotation.rect.left, top: annotation.rect.top, width: annotation.rect.width, height: annotation.rect.height } }).collect();
    let Some((at, placed)) = tidy_annotations(&boxes, &held, &moves) else { return Vec::new() };
    let mut out = Vec::new();
    let shift = |out: &mut Vec<Value>, id: &str, dx: f64, dy: f64| {
        if dx != 0.0 || dy != 0.0 {
            out.push(serde_json::json!({ "operation": "move", "gestureId": gesture_id, "nodeIds": [id], "dx": whole(dx), "dy": whole(dy) }));
        }
    };
    for (node, (x, y)) in boxes.iter().zip(at) {
        let sent = moves.get(&node.id).copied().unwrap_or((node.x, node.y));
        shift(&mut out, &node.id, x - sent.0, y - sent.1);
    }
    let after: HashMap<&str, &TidyRect> = placed.iter().map(|(id, rect)| (id.as_str(), rect)).collect();
    for annotation in annotations {
        let Some(to) = after.get(annotation.id.as_str()) else { continue };
        shift(&mut out, &annotation.id, to.left - annotation.rect.left, to.top - annotation.rect.top);
        for (key, old, new) in [("width", annotation.rect.width, to.width), ("height", annotation.rect.height, to.height)] {
            if new != old {
                out.push(serde_json::json!({ "operation": "setNodeParam", "nodeId": annotation.id, "key": key, "value": whole(new.round()) }));
            }
        }
    }
    out
}

/// 📐️ A width or height within the bounds of an annotation.
pub fn clamp_annotation_size(value: f64) -> f64 {
    value.round().clamp(MINIMUM_SIZE, MAXIMUM_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_follow_the_shared_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        let annotations = parse_annotations(Some(&serde_json::json!({ "annotations": fixture["annotations"] }).to_string()));
        let number = |value: &Value| value.as_f64().unwrap();
        let index = AnnotationBoxIndex::new(
            fixture["nodes"].as_array().unwrap().iter().map(|node| AnnotationRect { left: number(&node["x"]) - number(&node["width"]) / 2.0, top: number(&node["y"]) - number(&node["height"]) / 2.0, width: number(&node["width"]), height: number(&node["height"]) }).collect(),
        );
        let size = (number(&fixture["size"]["w"]), number(&fixture["size"]["h"]));
        for row in fixture["looks"].as_array().unwrap() {
            let annotation = annotations.iter().find(|annotation| annotation.id == row["annotation"].as_str().unwrap()).unwrap();
            let look = annotation_look(annotation, (0.0, 0.0, number(&row["zoom"])), size, &index);
            let level = match look.level {
                AnnotationLevel::Far => "far",
                AnnotationLevel::Middle => "middle",
                AnnotationLevel::Near => "near",
            };
            assert_eq!(level, row["level"].as_str().unwrap(), "{row}");
            assert_eq!(look.px, number(&row["px"]), "{row}");
            assert_eq!(look.lines as f64, number(&row["lines"]), "{row}");
            assert_eq!(look.text.as_ref().map(|text| text.1.as_str()), row["shown"].as_str(), "{row}");
        }
    }

    #[test]
    fn members_and_presses_follow_the_shared_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        let annotations = parse_annotations(Some(&serde_json::json!({ "annotations": fixture["annotations"] }).to_string()));
        let number = |value: &Value| value.as_f64().unwrap();
        let nodes: Vec<(String, AnnotationRect)> = fixture["nodes"].as_array().unwrap().iter().map(|node| (node["id"].as_str().unwrap().to_string(), AnnotationRect { left: number(&node["x"]) - number(&node["width"]) / 2.0, top: number(&node["y"]) - number(&node["height"]) / 2.0, width: number(&node["width"]), height: number(&node["height"]) })).collect();
        for (id, expected) in fixture["members"].as_object().unwrap() {
            let target = annotations.iter().find(|annotation| &annotation.id == id).unwrap();
            let expected: Vec<&str> = expected.as_array().unwrap().iter().map(|member| member.as_str().unwrap()).collect();
            assert_eq!(annotation_members(target, &nodes, &annotations), expected, "{id}");
        }
        let size = (number(&fixture["size"]["w"]), number(&fixture["size"]["h"]));
        for row in fixture["presses"].as_array().unwrap() {
            let at = (number(&row["x"]) + size.0 / 2.0, number(&row["y"]) + size.1 / 2.0);
            let pressed = annotation_press(&annotations, (0.0, 0.0, 1.0), size, at).map(|(index, part)| (annotations[index].id.as_str(), part == AnnotationPart::Resize));
            assert_eq!(pressed, row["annotation"].as_str().map(|id| (id, row["resize"].as_bool().unwrap_or(false))), "{row}");
        }
    }

    #[test]
    fn keys_and_scopes_follow_the_shared_fixture() {
        let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        let annotations = parse_annotations(Some(&serde_json::json!({ "annotations": fixture["annotations"] }).to_string()));
        let strings = |value: &Value| -> Vec<String> { value.as_array().unwrap().iter().map(|held| held.as_str().unwrap().to_string()).collect() };
        let members = strings(&fixture["members"]["frame-a"]);
        for row in fixture["scopes"].as_array().unwrap() {
            assert_eq!(annotation_scope("frame-a", &members, &strings(&row["selected"]), row["alt"].as_bool().unwrap()), strings(&row["expected"]), "{row}");
        }
        let target = annotations.iter().find(|annotation| annotation.id == "frame-b").unwrap();
        let alone = vec![target.id.clone()];
        for row in fixture["keys"].as_array().unwrap() {
            let held = |key: &str| row[key].as_bool().unwrap_or(false);
            let intent = annotation_key_intent(row["key"].as_str().unwrap(), held("shiftKey"), held("ctrlKey") || held("metaKey"), held("altKey"), target, &alone, &[], "g");
            let produced = match intent {
                None => Value::Null,
                Some(AnnotationIntent::Edit) => Value::from("edit"),
                Some(AnnotationIntent::Copy(_)) => Value::from("copy"),
                Some(AnnotationIntent::Cut(_)) => Value::from("cut"),
                Some(AnnotationIntent::Rows(rows)) => Value::from(rows),
            };
            assert_eq!(produced, row["expected"], "{row}");
        }
    }

    #[test]
    fn rows_wrap_and_end_in_an_ellipsis() {
        let measure = |text: &str| text.chars().count() as f64;
        assert_eq!(annotation_rows("one two three", 7.0, 3, measure), ["one two", "three"]);
        assert_eq!(annotation_rows("one two three", 7.0, 1, measure), ["one tw…"]);
    }
}
