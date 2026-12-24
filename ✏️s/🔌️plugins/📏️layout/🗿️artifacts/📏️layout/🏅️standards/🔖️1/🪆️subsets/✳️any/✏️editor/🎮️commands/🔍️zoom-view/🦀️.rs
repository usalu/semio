//! 🔍️ `zoomIn`, `zoomOut` and `zoomActual` — change the window camera's zoom and keep the world point at the viewport centre.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::WINDOW_REQUIRED;
use semio_framework_canvas::camera::clamp_zoom;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ActionDefinition, ActionKind, ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::LayoutCamera;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_ui_locale::LocalizedLabel;

/// 🔍️ The factor of one zoom step.
pub const ZOOM_STEP: f64 = 1.25;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "zoom-in")]
pub struct ZoomIn {}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "zoom-out")]
pub struct ZoomOut {}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "zoom-actual")]
pub struct ZoomActual {}

/// 📷️ The camera the action `id` leaves: the same centre at the stepped or full-size zoom.
pub fn zoomed(camera: &LayoutCamera, id: &str) -> LayoutCamera {
    let zoom = match id {
        "zoomIn" => camera.zoom * ZOOM_STEP,
        "zoomOut" => camera.zoom / ZOOM_STEP,
        _ => 1.0,
    };
    LayoutCamera { zoom: clamp_zoom(zoom), ..camera.clone() }
}

/// 🪟️ A zoom without a window has no camera to change.
pub fn handle<T>(_payload: &T, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(WINDOW_REQUIRED.fault())
}

/// 🧱️ Stitched into the layout app manifest. The second zoom-in chord is for keyboards, such as Swiss German, that type `=` with Shift.
pub fn definitions() -> [ActionDefinition; 3] {
    [("zoomIn", "Zoom In", "Vergrössern", "zoom-in", "mod+=,mod+shift+="), ("zoomOut", "Zoom Out", "Verkleinern", "zoom-out", "mod+-"), ("zoomActual", "Zoom to 100%", "Auf 100 % zoomen", "scan", "mod+0")]
        .map(|(id, en, de, icon, keys)| ActionDefinition { keys: Some(keys.into()), ..ActionDefinition::new(id, LocalizedLabel::native(en, de), ActionKind::View, icon) })
}
