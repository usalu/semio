//! 🖌️ Pencil, gradient and retouch tools of surface paint: the session settings they read, the host-local clone and heal
//! source point with its source cursor, and the gradient drag preview. The source point never leaves the host: only the
//! offset from a stroke to it enters the edit. See [`super`].

use super::gesture::{live_stroke::{LiveInk, LiveStroke}, local_point, PaintGesture};
use super::*;

/// 🧰️ The stroke name a paint utility records, `None` for a utility that paints no pointer gesture.
pub(super) fn stroke_tool(utility: &str) -> Option<&'static str> {
    Some(match utility {
        "paintBrush" => "brush",
        "paintPencil" => "pencil",
        "paintEraser" => "eraser",
        "paintGradient" => "gradient",
        "retouchClone" => "clone",
        "retouchHeal" => "heal",
        "retouchSmudge" => "smudge",
        "retouchDodge" => "dodge",
        "retouchBurn" => "burn",
        _ => return None,
    })
}

/// 🎯️ Whether a stroke of `tool` reads from a source point.
pub(super) fn samples_source(tool: &str) -> bool {
    matches!(tool, "clone" | "heal")
}

/// 🌗️ The tonal range a dodge or burn stroke names; anything unknown is the midtones.
fn tonal_range_name(range: &str) -> &'static str {
    match range {
        "shadows" => "shadows",
        "highlights" => "highlights",
        "all" => "all",
        _ => "midtones",
    }
}

struct RetouchSource {
    layer_id: String,
    point: [f64; 2],
    offset: Option<[i32; 2]>,
}

/// 🎛️ The session settings and the clone and heal source of the pixel tools; local to this surface, never persisted.
#[derive(Default)]
pub(super) struct PixelToolState {
    source: Option<RetouchSource>,
    radial: bool,
    dither: bool,
    pub(super) stops: Vec<(u32, [u8; 4])>,
    tonal_range: &'static str,
}

impl RasterHost {
    /// 🎛️ The gradient shape, dithering and colour stops (`at` in 0..=65536) the next gradient paints and the tonal range
    /// dodge and burn strokes act on; `true` when anything changed.
    pub fn set_paint_tool_options(&mut self, radial: bool, dither: bool, stops: &[(u32, [u8; 4])], tonal_range: &str) -> bool {
        let range = tonal_range_name(tonal_range);
        let tools = &mut self.pixel_tools;
        if tools.radial == radial && tools.dither == dither && tools.stops == stops && tools.tonal_range == range {
            return false;
        }
        (tools.radial, tools.dither, tools.stops, tools.tonal_range) = (radial, dither, stops.to_vec(), range);
        true
    }

    /// 📍️ The clone and heal source point in its layer's image pixels.
    pub fn retouch_source(&self) -> Option<(&str, [f64; 2])> {
        self.pixel_tools.source.as_ref().map(|source| (source.layer_id.as_str(), source.point))
    }

    /// 📍️ Takes `point` of the layer's image as the new clone and heal source; the next stroke fixes the offset to it.
    pub(super) fn set_retouch_source(&mut self, layer_id: String, point: [f64; 2]) {
        self.pixel_tools.source = Some(RetouchSource { layer_id, point, offset: None });
    }

    /// 🧷️ The offset a clone or heal stroke starting at `start` samples at: the one fixed by the first stroke since the source
    /// was set, so later strokes stay aligned; `None` without a source on that layer.
    pub(super) fn retouch_offset(&mut self, layer_id: &str, start: [f64; 2]) -> Option<[i32; 2]> {
        let source = self.pixel_tools.source.as_mut().filter(|source| source.layer_id == layer_id)?;
        let offset = [(source.point[0] - start[0]).round() as i32, (source.point[1] - start[1]).round() as i32];
        Some(*source.offset.get_or_insert(offset))
    }

    /// ✉️ What a stroke of `tool` carries besides its points.
    pub(super) fn edit_params(&self, tool: &str) -> EditParams {
        match tool {
            "gradient" => EditParams::Gradient { radial: self.pixel_tools.radial, dither: self.pixel_tools.dither },
            "clone" | "heal" | "smudge" | "dodge" | "burn" => EditParams::Retouch { offset: [0, 0], range: tonal_range_name(self.pixel_tools.tonal_range) },
            _ => EditParams::None,
        }
    }

    /// 🖱️ One primary press of a paint utility at `world`: with Alt, clone and heal take the source point there instead of
    /// painting; without a source they paint nothing.
    pub(super) fn paint_tool_down(&mut self, world: Point, alt: bool) {
        let Some(tool) = stroke_tool(&self.active_utility) else { return };
        if samples_source(tool) && alt {
            if let Some((layer_id, point)) = local_point(self, world) {
                self.set_retouch_source(layer_id, point);
            }
            return;
        }
        let Some(mut gesture) = PaintGesture::begin(self, world, tool) else {
            self.paint_edit = PaintGesture::locked_edit(self, world, tool);
            return;
        };
        if samples_source(tool) {
            let Some(start) = gesture.points.first().copied() else { return };
            let offset = self.retouch_offset(&gesture.command.layer_id, start).unwrap_or([0, 0]);
            if let EditParams::Retouch { offset: target, .. } = &mut gesture.command.params {
                *target = offset;
            }
        }
        gesture.preview_retouch(self, tool);
        self.paint_gesture = Some(gesture);
    }

    /// 🎨️ The colour of the in-flight stroke overlay, `None` for a gesture that draws its own preview. The eraser shows the
    /// 🖌️ The live preview of a stroke of `tool` over `extent` layer pixels; `None` for tools without one.
    pub(super) fn live_stroke(&self, tool: &str, id: &str, extent: (u32, u32)) -> Option<LiveStroke> {
        if !matches!(tool, "brush" | "pencil" | "eraser") {
            return None;
        }
        let mask = self.paint_target == PaintTarget::Mask;
        let ink = match tool {
            "eraser" if mask => LiveInk::Color([0; 3]),
            "eraser" => LiveInk::Checker,
            _ if mask => LiveInk::Color([self.mask_value; 3]),
            _ => LiveInk::Color([self.brush_color[0], self.brush_color[1], self.brush_color[2]]),
        };
        let alpha = if mask { 1.0 } else { f64::from(self.brush_color[3]) / 255.0 };
        let hardness = if tool == "pencil" { 1.0 } else { f64::from(self.brush_hardness) };
        Some(LiveStroke::new(extent, f64::from(self.brush_size), hardness, f64::from(self.brush_opacity) * alpha, ink, self.selection_coverage(id, if mask { "mask" } else { "pixels" }, extent.0, extent.1)))
    }

    /// canvas behind the layers, the retouch tools a translucent trail.
    pub(super) fn stroke_preview_color(&self, tool: &str) -> Option<Color> {
        let alpha = (self.brush_opacity * f32::from(self.brush_color[3])).round() as u8;
        let grey = |value: u8, alpha: u8| Color::from_rgba8(value, value, value, alpha);
        Some(match tool {
            "gradient" => return None,
            "clone" | "heal" | "dodge" => grey(255, 96),
            "burn" => grey(0, 96),
            "smudge" => grey(128, 96),
            _ if self.paint_target == PaintTarget::Mask => grey(if tool == "eraser" { 0 } else { self.mask_value }, alpha),
            "eraser" => self.theme_clear.multiply_alpha(self.brush_opacity),
            _ => Color::from_rgba8(self.brush_color[0], self.brush_color[1], self.brush_color[2], alpha),
        })
    }

    /// 🖼️ The gradient from `start` to `end` over a layer of `extent` pixels, sampled at most 256 pixels a side.
    pub(super) fn gradient_preview(&self, extent: (u32, u32), start: [f64; 2], end: [f64; 2]) -> Option<(Arc<canvas::RasterImage>, Affine)> {
        let step = (f64::from(extent.0.max(extent.1)) / 256.0).max(1.0);
        let (width, height) = ((f64::from(extent.0) / step).ceil() as u32, (f64::from(extent.1) / step).ceil() as u32);
        let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
        let length = dx * dx + dy * dy;
        if width == 0 || height == 0 || !(length > 0.0) {
            return None;
        }
        let fallback = [(0, self.brush_color), (65536, [255; 4])];
        let stops: &[(u32, [u8; 4])] = if self.pixel_tools.stops.len() < 2 { &fallback } else { &self.pixel_tools.stops };
        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height {
            for x in 0..width {
                let (px, py) = ((f64::from(x) + 0.5) * step - start[0], (f64::from(y) + 0.5) * step - start[1]);
                let position = if self.pixel_tools.radial { ((px * px + py * py) / length).sqrt() } else { (px * dx + py * dy) / length };
                let mut color = gradient_color(stops, position);
                color[3] = (f32::from(color[3]) * self.brush_opacity).round() as u8;
                pixels.extend_from_slice(&color);
            }
        }
        let scale = Affine::new([f64::from(extent.0) / f64::from(width), 0.0, 0.0, f64::from(extent.1) / f64::from(height), 0.0, 0.0]);
        Some((Arc::new(canvas::RasterImage::rgba8(width, height, Arc::new(pixels))), scale))
    }

    /// 🟨️ The gradient preview of the drag or keyboard anchor in flight and the clone and heal source cursor.
    pub(super) fn append_tool_overlay(&self, scene: &mut Scene, camera: Affine) {
        let Some(tool) = stroke_tool(&self.active_utility) else { return };
        let Some(id) = self.selected_ids.first() else { return };
        let Some((placement, extent)) = gesture::target(self, &self.document.layers, id, Affine::IDENTITY, true) else { return };
        let world = camera * placement;
        let zoom = self.camera.zoom.max(f64::EPSILON);
        if tool == "gradient" {
            let dragged = self.paint_gesture.as_ref().and_then(|gesture| Some((*gesture.points.first()?, *gesture.points.get(1)?)));
            let keyed = self.keyboard.anchor.zip(self.keyboard.cursor).map(|(a, b)| ([f64::from(a.x) + 0.5, f64::from(a.y) + 0.5], [f64::from(b.x) + 0.5, f64::from(b.y) + 0.5]));
            let Some((start, end)) = dragged.or(keyed) else { return };
            if let Some((image, scale)) = self.gradient_preview(extent, start, end) {
                raster::draw_image_arc(scene, &image, world * scale);
            }
            let mut path = BezPath::new();
            path.move_to((start[0], start[1]));
            path.line_to((end[0], end[1]));
            scene.stroke(&Stroke::new(3.0 / zoom), world, Color::from_rgba8(0, 0, 0, 200), None, &path);
            scene.stroke(&Stroke::new(1.0 / zoom), world, Color::from_rgba8(255, 255, 255, 255), None, &path);
            for point in [start, end] {
                scene.stroke(&Stroke::new(2.0 / zoom), world, Color::from_rgba8(255, 204, 0, 255), None, &Circle::new(Point::new(point[0], point[1]), 5.0 / zoom));
            }
            return;
        }
        let Some(source) = self.pixel_tools.source.as_ref().filter(|source| samples_source(tool) && &source.layer_id == id) else { return };
        let pointer = self.paint_gesture.as_ref().and_then(|gesture| gesture.points.last().copied());
        let point = match (pointer, source.offset) {
            (Some(at), Some(offset)) => [at[0] + f64::from(offset[0]), at[1] + f64::from(offset[1])],
            _ => source.point,
        };
        let radius = f64::from(self.brush_size) * 0.5;
        let arm = radius.max(8.0 / zoom);
        let mut cross = BezPath::new();
        cross.move_to((point[0] - arm, point[1]));
        cross.line_to((point[0] + arm, point[1]));
        cross.move_to((point[0], point[1] - arm));
        cross.line_to((point[0], point[1] + arm));
        for (width, color) in [(3.0, Color::from_rgba8(0, 0, 0, 200)), (1.0, Color::from_rgba8(255, 255, 255, 255))] {
            scene.stroke(&Stroke::new(width / zoom), world, color, None, &cross);
            scene.stroke(&Stroke::new(width / zoom), world, color, None, &Circle::new(Point::new(point[0], point[1]), radius));
        }
    }
}

/// 🎨️ The straight RGBA colour of `stops` at `position` (0..=1, clamped).
pub(super) fn gradient_color(stops: &[(u32, [u8; 4])], position: f64) -> [u8; 4] {
    let at = (position.clamp(0.0, 1.0) * 65536.0).round() as u32;
    let next = stops.iter().position(|stop| stop.0 >= at).unwrap_or(stops.len().saturating_sub(1));
    let Some(&(high, to)) = stops.get(next) else { return [0; 4] };
    let Some(&(low, from)) = next.checked_sub(1).and_then(|previous| stops.get(previous)) else { return to };
    if high <= low || at >= high {
        return to;
    }
    let share = f64::from(at.saturating_sub(low)) / f64::from(high - low);
    std::array::from_fn(|channel| (f64::from(from[channel]) + (f64::from(to[channel]) - f64::from(from[channel])) * share).round() as u8)
}
