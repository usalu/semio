//! 🧲️ GIS 2D map window — the vertex snapping switch.

use crate::editor::gis2d::constants_and_io::gis2d_window_action;
use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::editor::gis2d::terminology::Gis2dPlayLabels;
use semio_plugin::WindowMeasure;

//#region 🔖️Option
pub const GIS2D_SNAPPING_MEASURE_ID: &str = "gis2d-play-window.snapping";

pub fn measure(cfg: &MapWindowConfig, labels: &Gis2dPlayLabels) -> WindowMeasure {
    WindowMeasure::Toggle { id: GIS2D_SNAPPING_MEASURE_ID.into(), icon_id: "magnet".into(), label: Some(labels.snapping.into()), pressed: !cfg.free_placement, text: None, on_change: gis2d_window_action("toggleSnapping", None) }
}
//#endregion 🔖️Option
