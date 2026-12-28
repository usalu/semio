//! ✊️ The width tool's press against the document: the one selected stroke, flattened one subpath per turn, then what
//! the pointer holds. Needs `StrokeStyle.width_profile`. Rust only: it is bound to the drawing session and document; the
//! TypeScript twin is the tool itself.
use super::{width_hold, WidthPreparation};
use crate::{drawing_layer_is_locked, layer_chain, layer_world_matrix, DrawingGrab};
use semio_s_artifact_draw_drawing_geometry::{inverse, layer_to_path_segments};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, StrokeStyle};

/// 🧺️ A press on the way to its grab.
pub struct WidthGrabPreparation {
    layer_id: String,
    stroke: StrokeStyle,
    into: [f64; 6],
    scale: f64,
    preparation: WidthPreparation,
}

impl WidthGrabPreparation {
    /// 🚀️ `None` unless exactly one selected, shown and unlocked path or shape with a stroke is there; `tolerance` is the
    /// pick tolerance in document units.
    pub fn new(document: &DrawingSnapshot, ids: &[String], tolerance: f64) -> Option<Self> {
        let [layer_id] = ids else { return None };
        let layer = find_drawing_layer(document, layer_id)?;
        let shown = layer_chain(document, layer_id).iter().all(|link| find_drawing_layer(document, link).is_some_and(|node| layer_base(node).visible));
        if !shown || drawing_layer_is_locked(document, layer_id) { return None; }
        let stroke = layer_base(layer).attributes.stroke.clone()?;
        let matrix = layer_world_matrix(document, layer_id);
        let into = inverse(matrix)?;
        let scale = (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt();
        let segments = layer_to_path_segments(layer);
        if segments.is_empty() { return None; }
        let preparation = WidthPreparation::new(&segments, 0.05 * tolerance / scale);
        Some(Self { layer_id: layer_id.clone(), stroke, into, scale, preparation })
    }

    /// ▶️ Flattens one subpath; `true` once ready to hold.
    pub fn advance(&mut self) -> bool { self.preparation.advance() }

    /// 🤲️ What the press at the document point `pressed` holds.
    pub fn grab(self, pressed: [f64; 2], tolerance: f64) -> Option<DrawingGrab> {
        let into = self.into;
        let local = [into[0] * pressed[0] + into[2] * pressed[1] + into[4], into[1] * pressed[0] + into[3] * pressed[1] + into[5]];
        let contours = self.preparation.finish();
        let authored: Vec<_> = self.stroke.width_profile.as_ref().map(|list| list.iter().copied().collect()).unwrap_or_default();
        let hold = width_hold(&contours, self.stroke.width, &authored, local, tolerance / self.scale)?;
        Some(DrawingGrab::Width { layer_id: self.layer_id, stroke: self.stroke, contours, hold, into })
    }
}
