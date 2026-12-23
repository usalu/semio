//! 🖱️ 🖱️ Layout play app commands command — `canvas-pointer-move`.
//!
//! 🎯️ Batched (design L4 / §2 D): the host folds every DOM `pointermove` of one turn into ONE
//! command whose `samples` carry every canvas-pixel position oldest-first; `x`/`y` stay the LAST
//! sample. A hover and a drag both read only the last sample: intermediate positions are moot once a newer one exists.

use crate::canvas::gesture::PointerSample;
use crate::canvas::page_or_first;
use crate::modes::edit::windows::blueprint::config::{current, LayoutWindowConfig};
use crate::config::LayoutConfig;
use crate::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_engine::scene::display_list_and_hit_testing::hit_test_page_frames;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Shared
/// 🖱️ A surface id names its blueprint/preview surface directly (`"layout.play.blueprint"` /
/// `"layout.play.preview"`); an absent id defaults to blueprint (the interactive authoring surface).
fn surface_is_blueprint(surface_id: Option<&str>) -> bool {
    surface_id.is_none_or(|surface| surface.contains("blueprint"))
}

fn screen_to_world_for_surface(config: &LayoutWindowConfig, sx: f64, sy: f64, width: f64, height: f64) -> (f64, f64) {
    let camera_runtime = &config.camera;
    let camera = semio_framework_canvas::camera::Camera { x: camera_runtime.x, y: camera_runtime.y, zoom: camera_runtime.zoom.max(0.0001) };
    let viewport = semio_framework_canvas::camera::Viewport { width: width.max(1.0) as u32, height: height.max(1.0) as u32, dpr: 1.0 };
    let world = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(sx, sy));
    (world.x, world.y)
}

#[allow(clippy::too_many_arguments)]
fn hit_test_at(doc: &LayoutSnapshot, config: &LayoutWindowConfig, sx: f64, sy: f64, width: f64, height: f64) -> Option<String> {
    let page = page_or_first(doc, &config.active_page_id)?;
    let (wx, wy) = screen_to_world_for_surface(config, sx, sy, width, height);
    hit_test_page_frames(doc, page, wx as f32, wy as f32)
}
//#endregion 🔖️Shared

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
pub struct CanvasPointerMove {
    pub surface_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 🧵️ Every pointer sample of this batch as canvas pixels, oldest first. Empty on a legacy
    /// (unbatched) wire — [`CanvasPointerMove::last_sample`] then yields `[x, y]`.
    #[value(default)]
    pub samples: Vec<[f64; 2]>,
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

    /// 🧵️ The newest sample of the batch (`[x, y]` on a legacy wire).
    pub fn last_sample(&self) -> [f64; 2] {
        self.samples.last().copied().unwrap_or([self.x, self.y])
    }

    /// 🖱️ The gesture sample of the newest position on the Blueprint surface; `None` for any other surface.
    pub fn sample(&self, config: &LayoutWindowConfig) -> Option<PointerSample> {
        surface_is_blueprint(self.surface_id.as_deref()).then(|| PointerSample {
            extend: self.shift,
            duplicate: self.alt,
            free: self.ctrl || self.meta,
            ..PointerSample::at(config, self.last_sample(), [self.width, self.height], [self.world_x, self.world_y])
        })
    }
}

pub fn handle(payload: &CanvasPointerMove, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let blueprint = surface_is_blueprint(payload.surface_id.as_deref());
    if !blueprint {
        return Ok(Emit::default());
    }
    let [x, y] = payload.last_sample();
    let hit = hit_test_at(doc.snapshot, &current(cfg), x, y, payload.width, payload.height);
    Ok(Emit::effect(crate::layout_hover_effect(hit.as_deref())))
}
