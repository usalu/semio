//! 🖱️ 🖱️ Drawing play app commands command — `canvas-pointer-up`.

use crate::{canvas_point_to_world, freehand_world_pair, DrawingPointer, DrawingSession};
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-pointer-up")]
pub struct CanvasPointerUp {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub shift: bool,
    #[value(default)]
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub world_x: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub world_y: Option<f64>,
    /// 🚫️ `true` when the host closed the gesture without a release (pointer left the canvas,
    /// capture lost): a live marquee/shape drag is dropped and NOTHING is selected, picked or committed.
    #[value(default)]
    pub cancelled: bool,
}

/// ⬆️ A cancelled release aborts the live gesture with zero trace; a real release goes to the canvas tool, which commits a
/// drag or a shape as one transaction (a selection release only arms the bounded pick, published by the retained owner).
pub fn handle(payload: &CanvasPointerUp, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    if payload.cancelled {
        return Ok(session.cancel());
    }
    let fallback = canvas_point_to_world(&session.window_config.viewport, payload.x, payload.y, payload.width, payload.height);
    let (world_x, world_y) = if matches!(session.active_utility_id.as_str(), "pencil" | "brush" | "eraser") { freehand_world_pair(payload.world_x, payload.world_y, fallback)? } else { fallback };
    let pointer = DrawingPointer { utility: session.active_utility_id.clone(), world: [world_x, world_y], shift: payload.shift, alt: payload.alt, ctrl: payload.ctrl, meta: payload.meta };
    let base = session.tool_base(doc);
    Ok(session.release("canvasPointerUp", pointer, base)?.unwrap_or_default())
}
