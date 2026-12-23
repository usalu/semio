//! 🖱️ 🖱️ Layout play app commands command — `canvas-pointer-up`.

use crate::canvas::gesture::PointerSample;
use crate::config::LayoutConfig;
use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use semio_framework_surface_paint_snapping::GuideAxis;
use crate::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-pointer-up")]
pub struct CanvasPointerUp {
    /// 🚫️ `true` when the host closed the gesture without a release (pointer left the canvas,
    /// capture lost, Escape — design §2 D): the gesture ends with zero trace.
    #[value(default)]
    pub cancelled: bool,
    #[value(default)]
    pub x: f64,
    #[value(default)]
    pub y: f64,
    #[value(default)]
    pub width: f64,
    #[value(default)]
    pub height: f64,
    #[value(default)]
    pub world_x: Option<f64>,
    #[value(default)]
    pub world_y: Option<f64>,
    #[value(default)]
    pub shift: bool,
    #[value(default)]
    pub alt: bool,
    #[value(default)]
    pub ctrl: bool,
    #[value(default)]
    pub meta: bool,
    #[value(default)]
    pub ruler: Option<String>,
}

impl CanvasPointerUp {
    /// 🖱️ The gesture sample of the release.
    pub fn sample(&self, config: &LayoutWindowConfig) -> PointerSample {
        PointerSample {
            extend: self.shift,
            duplicate: self.alt,
            free: self.ctrl || self.meta,
            ruler: self.ruler.as_deref().and_then(GuideAxis::from_name),
            ..PointerSample::at(config, [self.x, self.y], [self.width, self.height], [self.world_x, self.world_y])
        }
    }
}

/// ⬆️ Without a window there is no gesture to close.
pub fn handle(_payload: &CanvasPointerUp, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Ok(Emit::default())
}
