//! 🕹️ The host side of the zoom tool and of the move tool's auto-select: pointer and keyboard handling, the pending
//! selection until the framework acknowledges it and the zoom rectangle. The logic is `🔍️zoom` and `👆️auto-pick`.

use super::*;
use semio_framework_surface_paint_auto_pick::{auto_select_armed, pick_layer, picked_selection, resolve_selection, PendingSelection, PickHit, PickImage};
use semio_framework_surface_paint_zoom::{ZoomKey, ZoomTool};
use std::collections::HashSet;

const ZOOM: &str = "zoomCanvas";
const MOVE: &str = "transformMove";

pub(super) struct NavigationTool {
    zoom: ZoomTool,
    auto_select: bool,
    pending: Option<PendingSelection>,
    selection_edit: Option<Vec<String>>,
}

impl Default for NavigationTool {
    fn default() -> Self {
        Self { zoom: ZoomTool::default(), auto_select: true, pending: None, selection_edit: None }
    }
}

fn locked_ids(layers: &[LayerNode], ids: &mut HashSet<String>) {
    for layer in layers {
        match layer {
            LayerNode::Pixel { id, locked: true, .. } => {
                ids.insert(id.clone());
            }
            LayerNode::Group { id, locked, children, .. } => {
                if *locked {
                    ids.insert(id.clone());
                }
                locked_ids(children, ids);
            }
            _ => {}
        }
    }
}

impl RasterHost {
    /// 👆️ The view option of the move tool; `true` when it changed.
    pub fn set_auto_select(&mut self, enabled: bool) -> bool {
        std::mem::replace(&mut self.navigation.auto_select, enabled) != enabled
    }

    /// 📤️ The selection a pick asks the framework for, dispatched as `interactionSelect` and then taken.
    pub fn selection_edit(&self) -> Option<&[String]> {
        self.navigation.selection_edit.as_deref()
    }

    pub fn take_selection_edit(&mut self) -> Option<Vec<String>> {
        self.navigation.selection_edit.take()
    }

    /// 🎯️ The topmost visible, unlocked layer with pixels under a screen point.
    pub fn pick_layer_at_screen(&self, sx: f64, sy: f64) -> Option<PickHit> {
        let world = self.screen_to_world(sx, sy);
        let mut locked = HashSet::new();
        locked_ids(&self.document.layers, &mut locked);
        let image = |key: &str| self.buffers.paint.get(key).map(|image| PickImage { width: image.width, height: image.height, pixels: &image.pixels });
        pick_layer(&self.document.stack, [world.x, world.y], &image, &|id| locked.contains(id))
    }

    /// 🔁️ The selection to work with while a pick waits for the framework.
    pub(super) fn resolved_selection(&mut self, incoming: &[String]) -> Vec<String> {
        resolve_selection(&mut self.navigation.pending, incoming)
    }

    fn auto_pick(&mut self, sx: f64, sy: f64, extend: bool) -> Option<bool> {
        self.transform_show();
        let hit = self.pick_layer_at_screen(sx, sy);
        let found = hit.is_some();
        if let Some(ids) = picked_selection(&self.selected_ids, hit.as_ref(), extend) {
            let previous = self.navigation.pending.as_ref().map_or_else(|| self.selected_ids.clone(), |pending| pending.previous.clone());
            self.navigation.pending = Some(PendingSelection { previous, ids: ids.clone() });
            self.navigation.selection_edit = Some(ids.clone());
            self.selected_ids = ids;
            self.invalidate_paint_gesture();
        }
        Some(found)
    }

    /// 🖱️ A press of the move tool picks first when auto-select is armed; a selection of pixels keeps its layer.
    pub(super) fn auto_pick_pointer_down(&mut self, sx: f64, sy: f64) {
        let modifiers = self.transform.modifiers();
        if auto_select_armed(self.navigation.auto_select, modifiers.ctrl) && !self.transform_selects_pixels() {
            self.auto_pick(sx, sy, modifiers.shift);
        }
    }

    /// ⌨️ Enter on the move tool picks at the view centre, Shift+Enter toggles that layer in the selection.
    pub(super) fn auto_pick_key(&mut self, input: &PixelKeyInput<'_>, locale: &str) -> Option<PixelKeyOutcome> {
        if self.active_utility != MOVE || input.key != "Enter" || input.ctrl || input.meta || input.alt {
            return None;
        }
        if input.repeat {
            return Some(PixelKeyOutcome::Consumed);
        }
        let (width, height) = (f64::from(self.viewport.width), f64::from(self.viewport.height));
        let found = self.auto_pick(width / 2.0, height / 2.0, input.shift)?;
        let german = locale == "de";
        self.sync_keyboard();
        self.keyboard.announcement = match (found, german) {
            (true, false) => "Layer at the view centre selected",
            (true, true) => "Ebene in der Ansichtsmitte ausgewählt",
            (false, false) => "No layer at the view centre",
            (false, true) => "Keine Ebene in der Ansichtsmitte",
        }
        .into();
        Some(if self.navigation.selection_edit.is_some() { PixelKeyOutcome::Edit } else { PixelKeyOutcome::Consumed })
    }

    pub(super) fn zoom_pointer_down(&mut self, sx: f64, sy: f64) {
        let alt = self.pointer_alt();
        self.navigation.zoom.press([sx, sy], alt);
    }

    pub(super) fn zoom_pointer_move(&mut self, sx: f64, sy: f64) {
        self.navigation.zoom.drag_to([sx, sy]);
    }

    pub(super) fn zoom_pointer_up(&mut self, sx: f64, sy: f64) {
        let camera = [self.camera.x, self.camera.y, self.camera.zoom];
        let viewport = [f64::from(self.viewport.width), f64::from(self.viewport.height)];
        if let Some([x, y, zoom]) = self.navigation.zoom.release(camera, viewport, [sx, sy]) {
            self.set_camera(x, y, zoom);
        }
    }

    pub(super) fn zoom_cancel(&mut self) {
        self.navigation.zoom.cancel();
    }

    /// ⌨️ The zoom tool's keys; `None` leaves the key to the camera keys.
    pub(super) fn zoom_key(&mut self, input: &PixelKeyInput<'_>, locale: &str) -> Option<PixelKeyOutcome> {
        if self.active_utility != ZOOM || input.ctrl || input.meta {
            return None;
        }
        if input.repeat && input.key == "Enter" {
            return Some(PixelKeyOutcome::Consumed);
        }
        let camera = [self.camera.x, self.camera.y, self.camera.zoom];
        let viewport = [f64::from(self.viewport.width), f64::from(self.viewport.height)];
        self.sync_keyboard();
        match self.navigation.zoom.key(camera, viewport, input.key, input.shift, input.alt, locale) {
            ZoomKey::Ignored => None,
            ZoomKey::Consumed(text) => {
                self.keyboard.announcement = text;
                Some(PixelKeyOutcome::Consumed)
            }
            ZoomKey::Camera([x, y, zoom], text) => {
                self.set_camera(x, y, zoom);
                self.keyboard.announcement = text;
                Some(PixelKeyOutcome::Camera([x, y, zoom]))
            }
        }
    }

    /// 🟨️ Outlines the zoom rectangle, in screen pixels.
    pub(super) fn zoom_overlay(&self, scene: &mut Scene) {
        if let Some([x, y, width, height]) = self.navigation.zoom.marquee() {
            let rect = Rect::new(x, y, x + width, y + height);
            scene.stroke(&Stroke::new(3.0), Affine::IDENTITY, Color::from_rgba8(0, 0, 0, 180), None, &rect);
            scene.stroke(&Stroke::new(1.0), Affine::IDENTITY, Color::from_rgba8(255, 204, 0, 255), None, &rect);
        }
    }
}
