//! ⌨️ Keyboard operation of the pixel tools on the raster host: the cursor state, key handling and the overlay rectangle. The
//! vocabulary and pure functions are the `semio-framework-surface-paint-pixel-keys` crate.
use super::{cursor_announcement, gradient_announcement, keyboard_camera_step, keyboard_marquee, keyboard_stamp_path, source_announcement, step_keyboard_cursor};
use super::{gesture, Affine, Point, PaintTarget, PixelCursor, PixelExtent, PixelKeyInput, PixelKeyOutcome, PixelKeyTool, PixelMarquee, RasterHost};
use super::gesture::{EditParams,PaintEditCommand};

const REPEAT_STRIDE: u32 = 8;
const CAMERA_SCREEN_STRIDE: f64 = 40.0;

/// 🖌️ The stroke tool a pixel-key tool paints with, `None` for one that paints no stroke.
fn stroke_name(tool: PixelKeyTool) -> Option<&'static str> {
    match tool {
        PixelKeyTool::Brush => Some("brush"),
        PixelKeyTool::Pencil => Some("pencil"),
        PixelKeyTool::Eraser => Some("eraser"),
        PixelKeyTool::Sampled(name) | PixelKeyTool::Retouch(name) => Some(name),
        _ => None,
    }
}

#[derive(Clone, Debug, Default)]
pub struct PixelKeyboard {
    pub cursor: Option<PixelCursor>,
    pub anchor: Option<PixelCursor>,
    pub announcement: String,
    context: Option<(String, PixelExtent, &'static str, String)>,
}

impl PixelKeyboard {
    fn bind(&mut self, context: Option<(String, PixelExtent, &'static str, String)>) {
        if self.context != context {
            *self = Self { context, ..Self::default() };
        }
    }
}

impl RasterHost {
    fn keyboard_binding(&self) -> Option<(String, PixelExtent, &'static str, String)> {
        let id = self.selected_ids.first()?;
        let (_, (width, height)) = gesture::target(self, &self.document.layers, id, Affine::IDENTITY, true)?;
        Some((id.clone(), PixelExtent { width, height }, if self.paint_target == PaintTarget::Pixels { "pixels" } else { "mask" }, self.active_utility.clone()))
    }

    /// 🧭️ Drops the cursor, anchor and announcement once the layer, its extent, the target or the utility they belong to changed.
    pub fn sync_keyboard(&mut self) {
        let binding = self.keyboard_binding();
        self.keyboard.bind(binding);
    }

    pub fn keyboard(&self) -> &PixelKeyboard {
        &self.keyboard
    }

    /// ⌨️ One key press of the pixel keyboard, the port of `keyboardPaint` in `🖌️Paint2dHost/✍️editing/🟦️.tsx`; `ready` is whether no selection or edit work is in flight, `locale` the announcement language and `merge` the selection merge the `selectPixels` of a marquee carries.
    pub fn pixel_key_down(&mut self, input: &PixelKeyInput<'_>, locale: &str, ready: bool) -> PixelKeyOutcome {
        if let Some(outcome) = self.zoom_key(input, locale) {
            return outcome;
        }
        if let Some(outcome) = self.auto_pick_key(input, locale) {
            return outcome;
        }
        if let Some(outcome) = self.transform_key(input, locale) {
            return outcome;
        }
        if let Some(outcome) = self.content_key(input) {
            return outcome;
        }
        let sourcing = input.alt && input.key == "Enter" && matches!(PixelKeyTool::from_utility(&self.active_utility), PixelKeyTool::Sampled(_));
        let line = input.line && matches!(PixelKeyTool::from_utility(&self.active_utility), PixelKeyTool::Brush | PixelKeyTool::Pencil | PixelKeyTool::Eraser | PixelKeyTool::Sampled(_) | PixelKeyTool::Retouch(_));
        if !line && (input.ctrl || input.meta || (input.alt && !sourcing)) {
            return PixelKeyOutcome::Ignored;
        }
        self.sync_keyboard();
        let tool = PixelKeyTool::from_utility(&self.active_utility);
        let view = [self.camera.x, self.camera.y, self.camera.zoom];
        let zooming = matches!(input.key, "+" | "=" | "-" | "0");
        if zooming || tool == PixelKeyTool::Layers {
            return match keyboard_camera_step(view, input.key, CAMERA_SCREEN_STRIDE) {
                Some(next) => {
                    self.set_camera(next[0], next[1], next[2]);
                    PixelKeyOutcome::Camera(next)
                }
                None => PixelKeyOutcome::Ignored,
            };
        }
        let Some(extent) = self.keyboard.context.as_ref().map(|context| context.1) else { return PixelKeyOutcome::Ignored };
        let origin = self.keyboard.cursor.unwrap_or(PixelCursor { x: extent.width / 2, y: extent.height / 2 });
        if let Some(moved) = step_keyboard_cursor(origin, input.key, extent, if input.repeat { REPEAT_STRIDE } else { 1 }).filter(|_| !line) {
            if tool != PixelKeyTool::Gradient {
                self.keyboard.anchor = input.shift.then_some(self.keyboard.anchor.unwrap_or(origin));
            }
            self.keyboard.cursor = Some(moved);
            self.keyboard.announcement = cursor_announcement(locale, moved, extent);
            return PixelKeyOutcome::Consumed;
        }
        let brush = matches!(tool, PixelKeyTool::Brush | PixelKeyTool::Pencil | PixelKeyTool::Eraser);
        if !line && input.key != "Enter" && !(input.space && brush) {
            return PixelKeyOutcome::Ignored;
        }
        if input.repeat || !ready {
            return PixelKeyOutcome::Consumed;
        }
        let at = self.keyboard.cursor.unwrap_or(origin);
        if self.keyboard.cursor.is_none() {
            self.keyboard.cursor = Some(at);
            self.keyboard.announcement = cursor_announcement(locale, at, extent);
        }
        let center = [f64::from(at.x) + 0.5, f64::from(at.y) + 0.5];
        if line {
            if let Some(from) = stroke_name(tool).and_then(|name| self.stroke_end(name)).filter(|from| *from != center) {
                return self.keyboard_line(tool, from, at, locale);
            }
        }
        match tool {
            PixelKeyTool::Brush | PixelKeyTool::Pencil | PixelKeyTool::Eraser => {
                let name = match tool { PixelKeyTool::Brush => "brush", PixelKeyTool::Pencil => "pencil", _ => "eraser" };
                if let Some(edit) = gesture::PaintGesture::keyboard_edit(self, name, keyboard_stamp_path(at).to_vec()) {
                    self.remember_stroke_end(&edit.layer_id, name, center);
                    self.paint_edit = Some(edit);
                    return PixelKeyOutcome::Edit;
                }
                PixelKeyOutcome::Consumed
            }
            PixelKeyTool::Bucket | PixelKeyTool::MagicEraser => match gesture::PaintGesture::keyboard_edit(self, if tool == PixelKeyTool::Bucket { "bucket" } else { "magicEraser" }, vec![center]) {
                Some(edit) if edit.points.first().is_some_and(|point| point[0] < f64::from(extent.width) && point[1] < f64::from(extent.height)) => {
                    self.paint_edit = Some(edit);
                    PixelKeyOutcome::Edit
                }
                _ => PixelKeyOutcome::Consumed,
            },
            PixelKeyTool::SampleColor if self.paint_target == PaintTarget::Mask => self.sample_mask_local(center[0], center[1]).map_or(PixelKeyOutcome::Consumed, PixelKeyOutcome::SampleMask),
            PixelKeyTool::SampleColor => self.sample_color_local(center[0], center[1]).map_or(PixelKeyOutcome::Consumed, PixelKeyOutcome::Sample),
            PixelKeyTool::Wand => PixelKeyOutcome::Select { method: "wand", path: vec![center] },
            PixelKeyTool::Rectangle | PixelKeyTool::Ellipse | PixelKeyTool::Lasso => {
                let marquee = keyboard_marquee(self.keyboard.anchor.unwrap_or(at), at);
                self.keyboard.anchor = None;
                let (x, y) = (f64::from(marquee.x), f64::from(marquee.y));
                PixelKeyOutcome::Select { method: if tool == PixelKeyTool::Ellipse { "ellipse" } else { "rectangle" }, path: vec![[x, y], [x + f64::from(marquee.width), y + f64::from(marquee.height)]] }
            }
            PixelKeyTool::Gradient => {
                let Some(start) = self.keyboard.anchor else {
                    self.keyboard.anchor = Some(at);
                    self.keyboard.announcement = gradient_announcement(locale, at);
                    return PixelKeyOutcome::Consumed;
                };
                if start == at {
                    return PixelKeyOutcome::Consumed;
                }
                self.keyboard.anchor = None;
                let ends = [start, at].map(|cursor| [f64::from(cursor.x), f64::from(cursor.y)]);
                self.queue_keyboard_edit(gesture::PaintGesture::keyboard_edit(self, "gradient", ends.to_vec()))
            }
            PixelKeyTool::Sampled(_) if input.alt => {
                if let Some(id) = self.selected_ids.first().cloned() {
                    self.set_retouch_source(id, center);
                    self.keyboard.announcement = source_announcement(locale, Some(at));
                }
                PixelKeyOutcome::Consumed
            }
            PixelKeyTool::Sampled(name) | PixelKeyTool::Retouch(name) => {
                let start = self.keyboard.anchor.take().unwrap_or(at);
                let from = [f64::from(start.x) + 0.5, f64::from(start.y) + 0.5];
                let points = if start == at { vec![center] } else { vec![from, center] };
                let mut edit = gesture::PaintGesture::keyboard_edit(self, name, points);
                if let (Some(pending), true) = (edit.as_mut(), matches!(tool, PixelKeyTool::Sampled(_))) {
                    let Some(offset) = self.retouch_offset(&pending.layer_id, from) else {
                        self.keyboard.announcement = source_announcement(locale, None);
                        return PixelKeyOutcome::Consumed;
                    };
                    if let EditParams::Retouch { offset: target, .. } = &mut pending.params {
                        *target = offset;
                    }
                }
                if let Some(layer) = edit.as_ref().map(|edit| edit.layer_id.clone()) {
                    self.remember_stroke_end(&layer, name, center);
                }
                self.queue_keyboard_edit(edit)
            }
            PixelKeyTool::Layers => PixelKeyOutcome::Ignored,
        }
    }

    /// 📏️ One ordinary stroke from the last stroke end `from` to `to`, through the pointer stroke's gesture: its press, preview,
    /// locked-layer edit and settling.
    fn keyboard_line(&mut self, tool: PixelKeyTool, from: [f64; 2], to: PixelCursor, locale: &str) -> PixelKeyOutcome {
        let Some(name) = stroke_name(tool) else { return PixelKeyOutcome::Consumed };
        let Some((world, _)) = self.selected_ids.first().and_then(|id| gesture::target(self, &self.document.layers, id, Affine::IDENTITY, true)) else { return PixelKeyOutcome::Consumed };
        let start = world * Point::new(from[0], from[1]);
        let mut target = [f64::from(to.x) + 0.5, f64::from(to.y) + 0.5];
        if matches!(tool, PixelKeyTool::Sampled(_) | PixelKeyTool::Retouch(_)) {
            target = gesture::straight_retouch_end(from, target, f64::from(self.brush_size));
        }
        let end = world * Point::new(target[0], target[1]);
        if self.paint_gesture.is_some() {
            return PixelKeyOutcome::Consumed;
        }
        self.set_pointer_pressure(None);
        let Some(mut stroke) = gesture::PaintGesture::begin(self, start, name) else {
            self.paint_edit = gesture::PaintGesture::locked_edit(self, start, name);
            return if self.paint_edit.is_some() { PixelKeyOutcome::Edit } else { PixelKeyOutcome::Consumed };
        };
        if matches!(tool, PixelKeyTool::Sampled(_)) {
            let Some(offset) = stroke.points.first().copied().and_then(|point| self.retouch_offset(&stroke.command.layer_id, point)) else {
                self.keyboard.announcement = source_announcement(locale, None);
                return PixelKeyOutcome::Consumed;
            };
            if let EditParams::Retouch { offset: target, .. } = &mut stroke.command.params {
                *target = offset;
            }
        }
        stroke.preview_retouch(self, name);
        stroke.push(end, self.pointer_pressure);
        self.paint_gesture = Some(stroke);
        self.release_paint_gesture();
        PixelKeyOutcome::Edit
    }

    fn queue_keyboard_edit(&mut self, edit: Option<PaintEditCommand>) -> PixelKeyOutcome {
        let Some(edit) = edit else { return PixelKeyOutcome::Consumed };
        self.paint_edit = Some(edit);
        PixelKeyOutcome::Edit
    }

    /// ⎋️ Escape drops the keyboard marquee or gradient anchor and a gradient or retouch drag in flight; `true` while one was.
    pub fn cancel_keyboard_marquee(&mut self) -> bool {
        let dragged = self.paint_gesture.as_ref().is_some_and(|gesture| gesture.command.params != EditParams::None);
        if dragged {
            if let Some(gesture) = self.paint_gesture.take() {
                self.restore_retouch_preview(gesture.retouch.as_ref());
            }
        }
        let content = self.content_cancel();
        self.keyboard.anchor.take().is_some() || dragged || content
    }

    /// 🟨️ The pixel cursor and the marquee as image-pixel rectangles with the layer's pixel-to-world placement, for the overlay a paint pass draws.
    pub(super) fn keyboard_overlay(&self) -> Option<(Affine, Option<PixelMarquee>, PixelCursor)> {
        let cursor = self.keyboard.cursor?;
        let id = self.selected_ids.first()?;
        let (world, _) = gesture::target(self, &self.document.layers, id, Affine::IDENTITY, true)?;
        Some((world, self.keyboard.anchor.map(|anchor| keyboard_marquee(anchor, cursor)), cursor))
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/📏️keyboard-lines/🦀️.rs"]
mod tests;
