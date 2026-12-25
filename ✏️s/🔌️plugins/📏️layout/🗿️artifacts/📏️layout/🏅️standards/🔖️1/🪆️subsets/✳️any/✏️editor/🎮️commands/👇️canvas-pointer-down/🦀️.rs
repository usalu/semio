//! 🖱️ 🖱️ Layout play app commands command — `canvas-pointer-down`.

use crate::canvas::gesture::{PointerDevice, PointerSample};
use crate::canvas::page_or_first;
use semio_framework_surface_paint_snapping::GuideAxis;
use crate::modes::edit::windows::blueprint::config::{current, LayoutWindowConfig};
use crate::config::LayoutConfig;
use crate::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_engine::scene::display_list_and_hit_testing::hit_test_page_frames;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `dispatch_action` intercepts the six
// framework interaction verbs BEFORE routing to `ArtifactApp::handle`, so `LayoutCommand::dispatch`
// can no longer emit a selection mutation of its own; the hit test below is unchanged, only its
// result now travels as a `crate::layout_select_effect`/`crate::layout_clear_selection_effect`
// redispatch instead of a `LayoutConfigMutation::SetSelection`.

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
#[dsl(keyword = "canvas-pointer-down")]
pub struct CanvasPointerDown {
    pub surface_id: Option<String>,
    pub button: i64,
    pub extend: bool,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[value(default)]
    pub world_x: Option<f64>,
    #[value(default)]
    pub world_y: Option<f64>,
    #[value(default)]
    pub alt: bool,
    #[value(default)]
    pub ctrl: bool,
    #[value(default)]
    pub meta: bool,
    /// 📏️ The axis of the guide a press on a ruler pulls out (`horizontal` from the top ruler, `vertical` from the left).
    #[value(default)]
    pub ruler: Option<String>,
    /// 🖊️ `pen` or `touch` for a pointer that is not a mouse.
    #[value(default)]
    pub pointer_type: Option<String>,
}

impl CanvasPointerDown {
    /// 🖱️ The gesture sample of a primary press on the Blueprint surface; `None` for any other surface or button.
    pub fn sample(&self, config: &LayoutWindowConfig) -> Option<PointerSample> {
        (surface_is_blueprint(self.surface_id.as_deref()) && self.button == 0).then(|| PointerSample {
            extend: self.extend,
            duplicate: self.alt,
            free: self.ctrl || self.meta,
            ruler: self.ruler.as_deref().and_then(GuideAxis::from_name),
            device: PointerDevice::from_name(self.pointer_type.as_deref()),
            ..PointerSample::at(config, [self.x, self.y], [self.width, self.height], [self.world_x, self.world_y])
        })
    }
}

pub fn handle(payload: &CanvasPointerDown, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let blueprint = surface_is_blueprint(payload.surface_id.as_deref());
    if !blueprint || payload.button != 0 {
        return Ok(Emit::default());
    }
    let hit = hit_test_at(doc.snapshot, &current(cfg), payload.x, payload.y, payload.width, payload.height);
    let effect = match hit {
        Some(id) => {
            let unit = doc.snapshot.pages.iter().find(|page| page.frames.iter().any(|frame| frame.id() == id)).map_or_else(|| vec![id.clone()], |page| crate::selection_scope::unit_of(page, &id, None));
            crate::layout_select_effect(&unit, if payload.extend { "invertive" } else { "replace" })
        }
        None => crate::layout_clear_selection_effect(),
    };
    Ok(Emit::effect(effect))
}

