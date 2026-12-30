//! 🖱️ 🖱️ Drawing play app commands command — `canvas-pointer-move`.
//!
//! 🎯️ Pointer batches retain every sample. Lasso routes consume one sample per retained turn;
//! a freehand stroke consumes every sample of its batch at once;
//! hover, shape and draft cursor projections consume the newest position.

use crate::{canvas_point_to_world, freehand_world_pair, DrawingSession};
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-pointer-move")]
pub struct CanvasPointerMove {
    #[value(default)]
    pub shift: bool,
    #[value(default)]
    pub alt: bool,
    /// 🧲️ `ctrl` or `meta` held: the platform modifier that suspends snapping.
    #[value(default)]
    pub ctrl: bool,
    #[value(default)]
    pub meta: bool,
    /// ✋️ Space held during the drag: a shape moves instead of resizing.
    #[value(default)]
    pub space: bool,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 🧵️ Every pointer sample of this batch, oldest first; an empty batch uses the current x/y.
    #[value(default)]
    pub samples: Vec<[f64; 2]>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub world_x: Option<f64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub world_y: Option<f64>,
    #[value(default)]
    pub world_samples: Vec<[f64; 2]>,
    /// 🖊️ Pen pressure of the newest sample; absent for every other pointer.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pressure: Option<f64>,
    /// 🖊️ Pen pressure per sample, oldest first.
    #[value(default)]
    pub pressures: Vec<f64>,
}

impl CanvasPointerMove {
    /// 🧵️ The batch as canvas samples, oldest first — never empty: an absent/empty `samples`
    /// degrades to the single `[x, y]`.
    pub fn samples_or_last(&self) -> Vec<[f64; 2]> {
        if self.samples.is_empty() {
            vec![[self.x, self.y]]
        } else {
            self.samples.clone()
        }
    }

    /// 🌍️ Resolves a complete captured freehand batch in sample order.
    pub fn freehand_samples(&self, viewport: &store::Viewport2d) -> Result<Vec<[f64; 2]>, Fault> {
        let count = self.samples.len().max(1);
        let fallback = canvas_point_to_world(viewport, self.x, self.y, self.width, self.height);
        let last = freehand_world_pair(self.world_x, self.world_y, fallback)?;
        if self.world_samples.is_empty() && self.world_x.is_none() && self.world_y.is_none() {
            return Ok(self.samples_or_last().into_iter().map(|[x, y]| canvas_point_to_world(viewport, x, y, self.width, self.height).into()).collect());
        }
        if self.samples.is_empty() && self.world_samples.is_empty() && self.world_x.is_some() && self.world_y.is_some() {
            return Ok(vec![[last.0, last.1]]);
        }
        if self.world_x.is_none() || self.world_y.is_none() || self.world_samples.len() != count || self.world_samples.last() != Some(&[last.0, last.1]) || self.world_samples.iter().flatten().any(|value| !value.is_finite()) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.gesture.invalid-world"), "freehand world samples must match the captured samples"));
        }
        Ok(self.world_samples.clone())
    }

    /// 🧵️ The newest sample of the batch, or the current x/y.
    pub fn last_sample(&self) -> [f64; 2] {
        self.samples.last().copied().unwrap_or([self.x, self.y])
    }
}

/// ↔️ One pointer batch drives the canvas tool to its newest sample with the live transform modifiers.
pub fn handle(payload: &CanvasPointerMove, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let [x, y] = payload.last_sample();
    let (world_x, world_y) = canvas_point_to_world(&session.window_config.viewport, x, y, payload.width, payload.height);
    if session.tool.at_rest() {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.gesture.retained-route"), "idle hover requires the retained Drawing tree-query owner"));
    }
    session.snapping.suspended = payload.ctrl || payload.meta;
    session.snapping.view = Some([payload.width, payload.height]);
    session.translating = payload.space;
    if session.tool.matches("sketching") {
        let samples = payload.freehand_samples(&session.window_config.viewport)?;
        return session.sketch(samples);
    }
    if session.tool.matches("painting") {
        let samples = payload.freehand_samples(&session.window_config.viewport)?.into_iter().enumerate().map(|(index, world)| {
            (world, payload.pressures.get(index).copied().or(payload.pressure))
        }).collect();
        return session.paint(samples);
    }
    session.sample([world_x, world_y], payload.shift, payload.alt)
}
