//! 🧭️ Rulers, grid, guides and snapping on the raster host: the switches, the document's canvas and guides, the guide
//! drag and the overlay they draw. The math is [`super::Snapper`] and [`super::GuideDrag`]. See [`super`].

use super::*;

/// 📏️ The default grid distance in document pixels.
pub const RASTER_GRID_SPACING: u32 = 32;
const RULER_LABEL_PX: f64 = 10.0;

/// 🎛️ The window's view switches, mirrored from the editing session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RasterViewAids {
    pub rulers: bool,
    pub grid: bool,
    pub grid_spacing: u32,
    pub guides: bool,
    pub snapping: bool,
}

impl Default for RasterViewAids {
    fn default() -> Self {
        Self { rulers: false, grid: false, grid_spacing: RASTER_GRID_SPACING, guides: true, snapping: true }
    }
}

/// 🗂️ The host's view-aid state: switches, the mirrored canvas and guides, and the drag in flight.
#[derive(Default)]
pub(super) struct ViewAidState {
    settings: RasterViewAids,
    canvas: Option<SnapBox>,
    guides: Vec<Guide>,
    drag: Option<GuideDrag>,
    edit: Option<GuideEdit>,
}

impl ViewAidState {
    /// 📄️ Mirrors `canvas` and `guides` of the synced document.
    pub(super) fn sync_document(&mut self, json: &str) {
        let Ok(document) = serde_json::from_str::<serde_json::Value>(json) else { return };
        let number = |value: &serde_json::Value, key: &str| value.get(key).and_then(serde_json::Value::as_f64);
        self.canvas = document.get("canvas").and_then(|canvas| Some(SnapBox { x: number(canvas, "x")?, y: number(canvas, "y")?, width: number(canvas, "width")?, height: number(canvas, "height")? }));
        self.guides = document.get("guides").and_then(serde_json::Value::as_array).into_iter().flatten().filter_map(|guide| Some(Guide { axis: GuideAxis::from_name(guide.get("axis")?.as_str()?)?, position: number(guide, "position")? })).collect();
        self.drag = None;
    }
}

fn layer_boxes(layers: &[LayerNode], parent: Affine, exclude: &[String], out: &mut Vec<SnapBox>) {
    for layer in layers {
        match layer {
            LayerNode::Pixel { id, visible: true, transform, width, height, .. } if !exclude.contains(id) => {
                let world = parent * *transform;
                let (w, h) = (f64::from(*width) / 2.0, f64::from(*height) / 2.0);
                let corners = [(-w, -h), (w, -h), (w, h), (-w, h)].map(|(x, y)| world * Point::new(x, y));
                let (left, right) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), corner| (low.min(corner.x), high.max(corner.x)));
                let (top, bottom) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), corner| (low.min(corner.y), high.max(corner.y)));
                out.push(SnapBox { x: left, y: top, width: right - left, height: bottom - top });
            }
            LayerNode::Group { id, visible: true, transform, children, .. } if !exclude.contains(id) => layer_boxes(children, parent * *transform, exclude, out),
            _ => {}
        }
    }
}

fn segment(path: &mut BezPath, from: (f64, f64), to: (f64, f64)) {
    path.move_to(from);
    path.line_to(to);
}

impl RasterHost {
    /// 🎛️ Takes the window's view switches; `true` when something changed.
    pub fn set_view_aids(&mut self, settings: RasterViewAids) -> bool {
        let changed = self.view_aids.settings != settings;
        if changed {
            self.view_aids.settings = settings;
            self.view_aids.drag = None;
        }
        changed
    }

    pub fn view_aids(&self) -> RasterViewAids {
        self.view_aids.settings
    }

    /// 🖼️ The document canvas, as the last synced document carries it.
    pub(super) fn document_canvas(&self) -> Option<SnapBox> {
        self.view_aids.canvas
    }

    /// 🔲️ Dims what lies outside the document canvas and draws its boundary, in screen pixels.
    pub(super) fn append_canvas_frame(&self, scene: &mut Scene) {
        let Some(canvas) = self.document_canvas() else { return };
        let (left, top) = self.world_to_screen_point(canvas.x, canvas.y);
        let (right, bottom) = self.world_to_screen_point(canvas.x + canvas.width, canvas.y + canvas.height);
        for [x0, y0, x1, y1] in transform_gesture::surround([left, top, right, bottom], [f64::from(self.viewport.width), f64::from(self.viewport.height)]) {
            scene.fill(FillRule::NonZero, Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 120), None, &Rect::new(x0, y0, x1, y1));
        }
        scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, Color::from_rgba8(128, 128, 128, 255), None, &Rect::new(left, top, right, bottom));
    }

    /// 📐️ The document's guides as the host shows them.
    pub fn guides(&self) -> &[Guide] {
        &self.view_aids.guides
    }

    /// 🧲️ The snapper of this view for a gesture: `let snapper = host.snapper(&moving_ids); |p| snapper.snap(p)`.
    /// Points are document coordinates; `exclude` names the layers being dragged, whose own edges must not catch them.
    /// While Ctrl or Cmd is held nothing snaps.
    pub fn snapper(&self, exclude: &[String]) -> Snapper {
        let aids = &self.view_aids;
        if !aids.settings.snapping || self.transform.modifiers.ctrl {
            return Snapper::off();
        }
        let mut layers = Vec::new();
        layer_boxes(&self.document.layers, Affine::IDENTITY, exclude, &mut layers);
        let guides: &[Guide] = if aids.settings.guides { &aids.guides } else { &[] };
        Snapper::new(&SnapScene { canvas: aids.canvas, guides, layers: &layers, grid: aids.settings.grid.then(|| f64::from(aids.settings.grid_spacing)) }, self.camera.zoom)
    }

    /// 🖱️ A primary press: pulls a guide out of a ruler, or, with the layer tool, takes hold of one. `true` claims the press.
    pub fn guide_pointer_down(&mut self, sx: f64, sy: f64) -> bool {
        let settings = self.view_aids.settings;
        let world = self.screen_to_world(sx, sy);
        let ruler = (settings.rulers && (sx < RULER_SIZE || sy < RULER_SIZE)).then(|| ruler_axis_at([sx, sy]));
        self.view_aids.drag = match ruler {
            Some(Some(axis)) if settings.guides => Some(GuideDrag { index: None, axis, position: [world.x, world.y][axis.coordinate()].round() }),
            Some(_) => return true,
            None if settings.guides && self.active_utility == "selectLayers" => guide_at(&self.view_aids.guides, [world.x, world.y], self.camera.zoom).map(|index| {
                let guide = self.view_aids.guides[index];
                GuideDrag { index: Some(index), axis: guide.axis, position: guide.position }
            }),
            None => None,
        };
        self.view_aids.drag.is_some()
    }

    /// 🏃️ Follows a guide drag; `true` while one is in flight.
    pub fn guide_pointer_move(&mut self, sx: f64, sy: f64) -> bool {
        let Some(mut drag) = self.view_aids.drag else { return false };
        let world = self.screen_to_world(sx, sy);
        let mut snapper = self.snapper(&[]);
        if let Some(index) = drag.index {
            let guides: Vec<Guide> = self.view_aids.guides.iter().enumerate().filter(|(at, _)| *at != index).map(|(_, guide)| *guide).collect();
            if self.view_aids.settings.snapping && !self.transform.modifiers.ctrl {
                let mut layers = Vec::new();
                layer_boxes(&self.document.layers, Affine::IDENTITY, &[], &mut layers);
                snapper = Snapper::new(&SnapScene { canvas: self.view_aids.canvas, guides: &guides, layers: &layers, grid: self.view_aids.settings.grid.then(|| f64::from(self.view_aids.settings.grid_spacing)) }, self.camera.zoom);
            }
        }
        drag.follow([world.x, world.y], &snapper);
        self.view_aids.drag = Some(drag);
        true
    }

    /// 🏁️ Releases a guide drag, queueing its [`GuideEdit`]; `true` when a drag was in flight.
    pub fn guide_pointer_up(&mut self, sx: f64, sy: f64) -> bool {
        if !self.guide_pointer_move(sx, sy) {
            return false;
        }
        let rulers = self.view_aids.settings.rulers;
        self.view_aids.edit = self.view_aids.drag.take().and_then(|drag| drag.release([sx, sy], rulers));
        true
    }

    pub fn guide_pointer_cancel(&mut self) {
        self.view_aids.drag = None;
    }

    /// 📤️ The queued guide change, once.
    pub fn take_guide_edit(&mut self) -> Option<GuideEdit> {
        self.view_aids.edit.take()
    }

    /// 🖍️ Draws grid, guides and rulers over the composite, in screen pixels.
    pub(super) fn append_view_aids(&self, scene: &mut Scene) {
        let aids = &self.view_aids;
        let settings = aids.settings;
        let (width, height) = (f64::from(self.viewport.width), f64::from(self.viewport.height));
        let (low, high) = (self.screen_to_world(0.0, 0.0), self.screen_to_world(width, height));
        let screen = |x: f64, y: f64| self.world_to_screen_point(x, y);
        let zoom = self.camera.zoom.max(f64::EPSILON);
        if settings.grid {
            let area = aids.canvas.unwrap_or(SnapBox { x: low.x, y: low.y, width: high.x - low.x, height: high.y - low.y });
            let step = grid_step(f64::from(settings.grid_spacing), zoom);
            let (left, top) = (area.x.max(low.x), area.y.max(low.y));
            let (right, bottom) = ((area.x + area.width).min(high.x), (area.y + area.height).min(high.y));
            let mut path = BezPath::new();
            if top < bottom {
                for x in line_positions(left, right, step) {
                    segment(&mut path, screen(x, top), screen(x, bottom));
                }
            }
            if left < right {
                for y in line_positions(top, bottom, step) {
                    segment(&mut path, screen(left, y), screen(right, y));
                }
            }
            scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, Color::from_rgba8(128, 128, 128, 140), None, &path);
        }
        if settings.guides {
            let dragged = aids.drag.and_then(|drag| drag.index);
            let guides = aids.guides.iter().enumerate().filter(|(index, _)| Some(*index) != dragged).map(|(_, guide)| *guide).chain(aids.drag.map(|drag| Guide { axis: drag.axis, position: drag.position }));
            let mut path = BezPath::new();
            for guide in guides {
                match guide.axis {
                    GuideAxis::Horizontal => {
                        let (_, y) = screen(0.0, guide.position);
                        segment(&mut path, (0.0, y), (width, y));
                    }
                    GuideAxis::Vertical => {
                        let (x, _) = screen(guide.position, 0.0);
                        segment(&mut path, (x, 0.0), (x, height));
                    }
                }
            }
            if !path.elements().is_empty() {
                scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, Color::from_rgba8(0, 200, 255, 255), None, &path);
            }
        }
        if settings.rulers {
            self.append_rulers(scene, [low.x, low.y], [high.x, high.y]);
        }
    }

    fn append_rulers(&self, scene: &mut Scene, low: [f64; 2], high: [f64; 2]) {
        let (width, height) = (f64::from(self.viewport.width), f64::from(self.viewport.height));
        let (bar, ink) = (Color::from_rgba8(38, 38, 42, 235), Color::from_rgba8(225, 225, 230, 255));
        scene.fill(FillRule::NonZero, Affine::IDENTITY, bar, None, &Rect::new(0.0, 0.0, width, RULER_SIZE));
        scene.fill(FillRule::NonZero, Affine::IDENTITY, bar, None, &Rect::new(0.0, RULER_SIZE, RULER_SIZE, height));
        let step = ruler_step(self.camera.zoom);
        let minor = step / f64::from(ruler_minor_count(step));
        let mut ticks = BezPath::new();
        for (coordinate, extent) in [(0, width), (1, height)] {
            for position in line_positions(low[coordinate], high[coordinate], minor) {
                let major = (position / step - (position / step).round()).abs() < 1e-6;
                let at = if coordinate == 0 { self.world_to_screen_point(position, 0.0).0 } else { self.world_to_screen_point(0.0, position).1 };
                if at < RULER_SIZE || at > extent {
                    continue;
                }
                let start = if major { 0.0 } else { RULER_SIZE * 0.7 };
                if coordinate == 0 {
                    segment(&mut ticks, (at, start), (at, RULER_SIZE));
                } else {
                    segment(&mut ticks, (start, at), (RULER_SIZE, at));
                }
                if major {
                    let origin = if coordinate == 0 { Point::new(at + 3.0, RULER_LABEL_PX) } else { Point::new(1.0, at - 2.0) };
                    canvas::text::append_label(scene, &format!("{}", position.round() as i64), origin, RULER_LABEL_PX, ink, bar);
                }
            }
        }
        scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, ink, None, &ticks);
    }
}
