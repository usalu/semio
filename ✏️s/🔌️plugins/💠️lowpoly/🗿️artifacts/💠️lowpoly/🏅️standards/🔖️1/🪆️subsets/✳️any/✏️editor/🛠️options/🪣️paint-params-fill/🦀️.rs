//! 🪣️ Lowpoly play app — the fill utility's area and tolerance. Utility-tagged
//! (`active_utility_id: Some("fill")`) so `partition_window_measures` surfaces this group in the
//! Utility Options rail only while the fill utility is active. Shared verbatim by both windows.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::utility_params_value;
use semio_plugin::WindowMeasure;

/// 🎛️ The live chrome measure for this option.
pub fn measure(config: &LowpolyConfig, labels: &LowpolyLabels) -> WindowMeasure {
    crate::paint_params_brush::with_color_select(semio_s_artifact_lowpoly_lowpoly_kit::fill_utility_params_group(&utility_params_value(config), labels), "fill", config, labels)
}
