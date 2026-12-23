//! 🔤️ The text and shape tools: drag or keyboard geometry in canvas coordinates, the text layer under a point, the outline
//! preview and the one edit a release asks for, the same rules as `🖌️Paint2dHost/✍️editing/🔤️content/🟦️.ts`.
use super::{Affine, BezPath, Color, LayerNode, PixelKeyInput, PixelKeyOutcome, Point, RasterHost, Scene, Stroke};
use std::collections::HashSet;

const KEY_STEP: f64 = 10.0;
const KAPPA: f64 = 0.552_284_749_830_793_4;
const CROSS_REACH: f64 = 8.0;

/// 📤️ What a finished gesture asks the editor for.
#[derive(Clone, Debug, PartialEq)]
pub enum ContentEdit {
    /// ✏️ Open the on-canvas text field on `new:<x>,<y>` or `layer:<id>`.
    BeginText { id: String },
    /// 🔷️ Add one shape layer spanning `start` to `end`.
    AddShape { shape: &'static str, start: [f64; 2], end: [f64; 2] },
}

#[derive(Default)]
pub(super) struct ContentToolState {
    text_ids: HashSet<String>,
    shape: &'static str,
    sides: u32,
    drag: Option<([f64; 2], [f64; 2])>,
    cursor: Option<[f64; 2]>,
    anchor: Option<[f64; 2]>,
    edit: Option<ContentEdit>,
}

impl ContentToolState {
    /// 🧹️ Releases one retained entry per call; `true` once nothing is owned.
    pub(super) fn close_step(&mut self) -> bool {
        let Some(id) = self.text_ids.iter().next().cloned() else {
            self.edit = None;
            return true;
        };
        self.text_ids.remove(&id);
        false
    }

    pub(super) fn is_empty(&self) -> bool {
        self.text_ids.is_empty() && self.edit.is_none()
    }
}

fn shape_name(kind: &str) -> &'static str {
    match kind {
        "roundedRectangle" => "roundedRectangle",
        "ellipse" => "ellipse",
        "line" => "line",
        "polygon" => "polygon",
        _ => "rectangle",
    }
}

fn collect_text_ids(layers: &serde_json::Value, found: &mut HashSet<String>) {
    for layer in layers.as_array().into_iter().flatten() {
        if let (Some(id), Some("text")) = (layer["id"].as_str(), layer["content"]["kind"].as_str()) {
            found.insert(id.to_owned());
        }
        collect_text_ids(&layer["children"], found);
    }
}

fn text_layer_at(layers: &[LayerNode], text_ids: &HashSet<String>, parent: Affine, point: [f64; 2]) -> Option<String> {
    layers.iter().rev().find_map(|layer| match layer {
        LayerNode::Pixel { id, visible: true, locked: false, transform, width, height, .. } if text_ids.contains(id) => {
            let [a, b, c, d, e, f] = (parent * *transform).as_coeffs();
            let determinant = a * d - b * c;
            if determinant.abs() < 1e-12 {
                return None;
            }
            let (x, y) = (point[0] - e, point[1] - f);
            let local = [(d * x - c * y) / determinant + f64::from(*width) / 2.0, (a * y - b * x) / determinant + f64::from(*height) / 2.0];
            (local[0] >= 0.0 && local[1] >= 0.0 && local[0] <= f64::from(*width) && local[1] <= f64::from(*height)).then(|| id.clone())
        }
        LayerNode::Group { visible: true, locked: false, transform, children, .. } => text_layer_at(children, text_ids, parent * *transform, point),
        _ => None,
    })
}

/// ⬡️ The corners of the regular polygon that fills `[x, y, width, height]`, first corner on top and clockwise.
fn regular_corners(sides: u32, [x, y, width, height]: [f64; 4]) -> Vec<(f64, f64)> {
    let unit: Vec<(f64, f64)> = (0..sides).map(|index| f64::from(index) / f64::from(sides) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2).map(|angle| (angle.cos(), angle.sin())).collect();
    let [left, top, right, bottom] = unit.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], (u, v)| [a.min(*u), b.min(*v), c.max(*u), d.max(*v)]);
    unit.iter().map(|(u, v)| (x + (u - left) / (right - left) * width, y + (v - top) / (bottom - top) * height)).collect()
}

/// 👁️ The outline of the shape a gesture from `start` to `end` would add, in canvas coordinates.
fn outline(shape: &str, sides: u32, start: [f64; 2], end: [f64; 2]) -> BezPath {
    let mut path = BezPath::new();
    if shape == "line" {
        path.move_to((start[0], start[1]));
        path.line_to((end[0], end[1]));
        return path;
    }
    let (left, top) = (start[0].min(end[0]), start[1].min(end[1]));
    let (right, bottom) = (start[0].max(end[0]), start[1].max(end[1]));
    match shape {
        "polygon" => {
            for (index, corner) in regular_corners(sides.clamp(3, 64), [left, top, right - left, bottom - top]).into_iter().enumerate() {
                if index == 0 {
                    path.move_to(corner);
                } else {
                    path.line_to(corner);
                }
            }
        }
        "ellipse" => {
            let (x, y) = ((left + right) / 2.0, (top + bottom) / 2.0);
            let (rx, ry) = ((right - left) / 2.0, (bottom - top) / 2.0);
            path.move_to((right, y));
            path.curve_to(Point::new(right, y + ry * KAPPA), Point::new(x + rx * KAPPA, bottom), Point::new(x, bottom));
            path.curve_to(Point::new(x - rx * KAPPA, bottom), Point::new(left, y + ry * KAPPA), Point::new(left, y));
            path.curve_to(Point::new(left, y - ry * KAPPA), Point::new(x - rx * KAPPA, top), Point::new(x, top));
            path.curve_to(Point::new(x + rx * KAPPA, top), Point::new(right, y - ry * KAPPA), Point::new(right, y));
        }
        _ => {
            let radius = if shape == "roundedRectangle" { (right - left).min(bottom - top) / 8.0 } else { 0.0 };
            path.move_to((left + radius, top));
            path.line_to((right - radius, top));
            path.quad_to(Point::new(right, top), Point::new(right, top + radius));
            path.line_to((right, bottom - radius));
            path.quad_to(Point::new(right, bottom), Point::new(right - radius, bottom));
            path.line_to((left + radius, bottom));
            path.quad_to(Point::new(left, bottom), Point::new(left, bottom - radius));
            path.line_to((left, top + radius));
            path.quad_to(Point::new(left, top), Point::new(left + radius, top));
        }
    }
    path.close_path();
    path
}

impl RasterHost {
    fn content_tool(&self) -> bool {
        matches!(self.active_utility.as_str(), "addText" | "addShape")
    }

    pub fn content_edit(&self) -> Option<&ContentEdit> {
        self.content.edit.as_ref()
    }

    pub fn take_content_edit(&mut self) -> Option<ContentEdit> {
        self.content.edit.take()
    }

    /// 🔷️ Adopts the session's shape kind; `true` when it changed.
    pub fn set_shape_kind(&mut self, kind: &str) -> bool {
        let shape = shape_name(kind);
        std::mem::replace(&mut self.content.shape, shape) != shape
    }

    /// ⬡️ Adopts the session's polygon side count; `true` when it changed.
    pub fn set_shape_sides(&mut self, sides: u32) -> bool {
        std::mem::replace(&mut self.content.sides, sides) != sides
    }

    pub(super) fn content_sync_document(&mut self, json: &str) {
        self.content.text_ids.clear();
        if let Ok(document) = serde_json::from_str::<serde_json::Value>(json) {
            collect_text_ids(&document["layers"], &mut self.content.text_ids);
        }
    }

    pub(super) fn content_reset(&mut self) {
        (self.content.drag, self.content.cursor, self.content.anchor) = (None, None, None);
    }

    /// ⎋️ Drops the drag or keyboard anchor in flight; `true` while one was.
    pub(super) fn content_cancel(&mut self) -> bool {
        let dragged = self.content.drag.take().is_some();
        self.content.anchor.take().is_some() || dragged
    }

    fn content_point(&self, sx: f64, sy: f64) -> [f64; 2] {
        let world = self.screen_to_world(sx, sy);
        [world.x, world.y]
    }

    pub(super) fn content_pointer_down(&mut self, sx: f64, sy: f64) {
        let point = self.content_point(sx, sy);
        self.content_reset();
        self.content.drag = Some((point, point));
    }

    pub(super) fn content_pointer_move(&mut self, sx: f64, sy: f64) {
        let point = self.content_point(sx, sy);
        if let Some((_, end)) = self.content.drag.as_mut() {
            *end = point;
        }
    }

    pub(super) fn content_pointer_up(&mut self, sx: f64, sy: f64) {
        let point = self.content_point(sx, sy);
        if let Some((start, _)) = self.content.drag.take() {
            self.content_commit(start, point);
        }
    }

    fn content_commit(&mut self, start: [f64; 2], end: [f64; 2]) {
        self.content.edit = Some(if self.active_utility == "addText" {
            let id = match text_layer_at(&self.document.layers, &self.content.text_ids, Affine::IDENTITY, end) {
                Some(layer) => format!("layer:{layer}"),
                None => format!("new:{},{}", (end[0] + 0.5).floor() as i64, (end[1] + 0.5).floor() as i64),
            };
            ContentEdit::BeginText { id }
        } else {
            let grid = |point: [f64; 2]| point.map(|value| (value * 16.0 + 0.5).floor() / 16.0);
            ContentEdit::AddShape { shape: shape_name(self.content.shape), start: grid(start), end: grid(end) }
        });
    }

    /// ⌨️ Arrows move a canvas cursor (Alt for one pixel, Shift marks a corner), Enter or Space acts there, Escape drops the corner.
    pub(super) fn content_key(&mut self, input: &PixelKeyInput<'_>) -> Option<PixelKeyOutcome> {
        if !self.content_tool() || input.ctrl || input.meta {
            return None;
        }
        let at = self.content.cursor.unwrap_or([self.camera.x, self.camera.y]);
        let arrow = match input.key {
            "ArrowLeft" => Some([-1.0, 0.0]),
            "ArrowRight" => Some([1.0, 0.0]),
            "ArrowUp" => Some([0.0, -1.0]),
            "ArrowDown" => Some([0.0, 1.0]),
            _ => None,
        };
        if let Some([dx, dy]) = arrow {
            let step = if input.alt { 1.0 } else { KEY_STEP };
            if input.shift {
                self.content.anchor.get_or_insert(at);
            }
            let cursor = [at[0] + dx * step, at[1] + dy * step];
            self.content.cursor = Some(cursor);
            self.keyboard.announcement = format!("Cursor {}, {}", cursor[0].round(), cursor[1].round());
            return Some(PixelKeyOutcome::Consumed);
        }
        if !input.alt && (input.key == "Enter" || input.space) {
            if input.repeat {
                return Some(PixelKeyOutcome::Consumed);
            }
            let start = self.content.anchor.take().unwrap_or(at);
            self.content_commit(start, at);
            return Some(PixelKeyOutcome::Edit);
        }
        (input.key == "Escape" && self.content_cancel()).then_some(PixelKeyOutcome::Consumed)
    }

    /// 👁️ The shape outline of the gesture in flight and the keyboard cursor, `camera` mapping canvas to screen.
    pub(super) fn append_content_preview(&self, scene: &mut Scene, camera: Affine) {
        if !self.content_tool() {
            return;
        }
        let zoom = self.camera.zoom.max(f64::EPSILON);
        let mut paths = Vec::new();
        if self.active_utility == "addShape" {
            if let Some((start, end)) = self.content.drag.or_else(|| self.content.anchor.zip(self.content.cursor)) {
                paths.push(outline(shape_name(self.content.shape), self.content.sides, start, end));
            }
        }
        if let Some([x, y]) = self.content.cursor {
            let reach = CROSS_REACH / zoom;
            let mut cross = BezPath::new();
            cross.move_to((x - reach, y));
            cross.line_to((x + reach, y));
            cross.move_to((x, y - reach));
            cross.line_to((x, y + reach));
            paths.push(cross);
        }
        for path in &paths {
            scene.stroke(&Stroke::new(3.0 / zoom), camera, Color::from_rgba8(255, 255, 255, 220), None, path);
            scene.stroke(&Stroke::new(1.5 / zoom), camera, Color::from_rgba8(80, 160, 255, 255), None, path);
        }
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🔤️content-tool/🦀️.rs"]
mod tests;
