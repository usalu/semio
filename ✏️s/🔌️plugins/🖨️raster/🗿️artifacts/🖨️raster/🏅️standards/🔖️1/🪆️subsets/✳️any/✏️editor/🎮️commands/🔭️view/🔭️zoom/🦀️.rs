//! 🔭️ Relative camera commands: zoom in, zoom out, actual size and fit the canvas.

use crate::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_editor_modes::modes::edit::windows::composite::config::RasterCompositeWindowConfigSet;
use semio_s_artifact_raster_raster_editor_modes::modes::edit::windows::composite::config::RasterCompositeWindowConfig;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🔎️ The zoom range, step factor and fit margin the paint surface's own pointer and keyboard zoom use.
pub const ZOOM_MINIMUM: f64 = 0.05;
pub const ZOOM_MAXIMUM: f64 = 32.0;
pub const ZOOM_STEP: f64 = 1.25;
pub const FIT_MARGIN: f64 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewZoom { In, Out, ActualSize, Fit }

macro_rules! camera_command {
    ($module:ident, $name:ident, $keyword:literal) => {
        pub mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name {}

            /// 🪟️ Publication is performed by the exact-window retained reducer.
            pub fn handle(_: &$name, _doc: &ArtifactView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
                Err(Fault::from("raster-camera-requires-retained-work"))
            }
        }
    };
}

camera_command!(zoom_in, ZoomIn, "zoom-in");
camera_command!(zoom_out, ZoomOut, "zoom-out");
camera_command!(zoom_to_actual_size, ZoomToActualSize, "zoom-to-actual-size");
camera_command!(zoom_to_fit, ZoomToFit, "zoom-to-fit");

/// 📐️ The zoom that shows a whole `width` by `height` canvas inside a viewport with the fit margin.
pub fn fit_zoom(width: f64, height: f64, viewport_width: f64, viewport_height: f64) -> f64 {
    let inner = |extent: f64| (extent.max(1.0) - FIT_MARGIN * 2.0).max(1.0);
    (inner(viewport_width) / width.max(1.0)).min(inner(viewport_height) / height.max(1.0)).clamp(ZOOM_MINIMUM, ZOOM_MAXIMUM)
}

/// 🎥️ The camera fields one relative command publishes from the addressed window's current camera. A window that
/// has not placed its camera yet starts at the canvas centre.
pub fn camera_patch(zoom: ViewZoom, current: &RasterCompositeWindowConfig, document: &RasterSnapshot) -> RasterCompositeWindowConfigSet {
    let canvas = &document.canvas;
    let (width, height) = (f64::from(canvas.width), f64::from(canvas.height));
    let next = match zoom {
        ViewZoom::In => (current.viewport.zoom * ZOOM_STEP).clamp(ZOOM_MINIMUM, ZOOM_MAXIMUM),
        ViewZoom::Out => (current.viewport.zoom / ZOOM_STEP).clamp(ZOOM_MINIMUM, ZOOM_MAXIMUM),
        ViewZoom::ActualSize => 1.0,
        ViewZoom::Fit if current.viewport_width > 0.0 && current.viewport_height > 0.0 => fit_zoom(width, height, current.viewport_width, current.viewport_height),
        ViewZoom::Fit => 1.0,
    };
    let centre = (zoom == ViewZoom::Fit || !current.camera_initialized).then(|| (canvas.x + width / 2.0, canvas.y + height / 2.0));
    RasterCompositeWindowConfigSet { x: centre.map(|centre| centre.0), y: centre.map(|centre| centre.1), zoom: Some(next), camera_initialized: Some(true), ..Default::default() }
}
