//! 🖱️ Fem2d play app command — `canvas-pointer-up`: viewport pointer release.

use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture;
use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::selection_merge_mode;
use crate::editor::fem2d::modes::edit::fem2d_addressed_body_key;
use crate::editor::fem2d::modes::edit::fem2d_addressed_camera;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️CanvasPointerUp
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-pointer-up")]
pub struct CanvasPointerUp {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub shift: bool,
    pub ctrl: bool,
    pub meta: bool,
    pub alt: bool,
    /// 🚫️ `true` when the host closed the gesture without a release (pointer left the canvas,
    /// capture lost): the in-flight marquee/lasso is dropped and NOTHING is selected or picked.
    #[value(default)]
    pub cancelled: bool,
    /// 📦️ The whole marquee/lasso path (canvas pixels, press first) of a drag the shell kept to itself; empty when the guest tracked the gesture from press and moves.
    #[value(default)]
    pub path: Vec<[f64; 2]>,
}

pub fn handle(_payload: &CanvasPointerUp, _doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("fem2d.canvas-pointer-up.window-context-required"))
}

/// 🖱️ Completes a marquee/lasso drag or falls back to a direct pick when the drag never crossed the threshold;
/// a `cancelled` release only clears the gesture and refreshes the window.
pub fn handle_window(payload: &CanvasPointerUp, doc: &ArtifactView<'_, Fem2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: &semio_plugin::ViewModel) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let camera = fem2d_addressed_camera(cfg, view, "fem2d.canvas-pointer-up")?;
    let merge = selection_merge_mode(payload.shift, payload.ctrl, payload.meta);
    if !payload.path.is_empty() && !payload.cancelled {
        let path = payload.path.iter().map(|[x, y]| (*x, *y)).collect::<Vec<_>>();
        return canvas_gesture::pointer_release(doc.snapshot, &camera, view, &path, payload.x, payload.y, payload.width, payload.height, merge);
    }
    canvas_gesture::pointer_up(doc.snapshot, &camera, view, fem2d_addressed_body_key(view, "fem2d.canvas-pointer-up")?, payload.x, payload.y, payload.width, payload.height, merge, payload.cancelled)
}
//#endregion 🔖️CanvasPointerUp
