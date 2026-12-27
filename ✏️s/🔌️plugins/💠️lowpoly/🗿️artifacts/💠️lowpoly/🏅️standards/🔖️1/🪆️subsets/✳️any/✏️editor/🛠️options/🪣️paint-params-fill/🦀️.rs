//! 🎨️ Live options for an app-wide paint tool.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::utility_params_value;
use semio_plugin::WindowMeasure;

/// 🎛️ The live chrome measure for this option.
pub fn measure(config: &LowpolyConfig, labels: &LowpolyLabels) -> WindowMeasure {
    crate::paint_params_brush::with_color_select(semio_s_artifact_lowpoly_lowpoly_kit::fill_utility_params_group(&utility_params_value(config), labels), "fill", config, labels)
}
