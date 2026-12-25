//! 🖌️ Lowpoly play app — the brush utility's size/opacity/hardness sliders. Utility-tagged
//! (`active_utility_id: Some("brush")`) so `partition_window_measures` surfaces this group in the
//! Utility Options rail only while the brush utility is active. Shared verbatim by both windows.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_s_artifact_lowpoly_lowpoly_view::utility_params_value;
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{color_hex, PAINT_DEFAULT_SWATCHES};
use semio_s_artifact_lowpoly_lowpoly_kit::lowpoly_window_action;
use semio_plugin::{MeasureSelectItem, WindowMeasure};
use semio_ui_locale::LabelText;

/// 🎛️ The live chrome measure for this option.
pub fn measure(config: &LowpolyConfig, labels: &LowpolyLabels) -> WindowMeasure {
    with_color_select(semio_s_artifact_lowpoly_lowpoly_kit::paint_utility_params_group("brush", &utility_params_value(config), labels), "brush", config, labels)
}

/// 🎨️ `group` led by the paint colour: the default swatches by name, and the chosen colour by its hex code when it is none of them.
pub fn with_color_select(mut group: WindowMeasure, utility: &str, config: &LowpolyConfig, labels: &LowpolyLabels) -> WindowMeasure {
    if let WindowMeasure::Group { children, .. } = &mut group {
        children.insert(0, color_select(utility, config, labels));
    }
    group
}

fn color_select(utility: &str, config: &LowpolyConfig, labels: &LowpolyLabels) -> WindowMeasure {
    let names: [LabelText; 10] = [labels.color_black, labels.color_white, labels.color_red, labels.color_orange, labels.color_yellow, labels.color_green, labels.color_blue, labels.color_purple, labels.color_brown, labels.color_grey];
    let current = color_hex([config.paint_color_r, config.paint_color_g, config.paint_color_b]);
    let item = |value: String, label: String| MeasureSelectItem { id: format!("lowpoly-measure-{utility}-color-{}", value.trim_start_matches('#')), value: value.clone(), label };
    let mut items: Vec<MeasureSelectItem> = PAINT_DEFAULT_SWATCHES.iter().zip(names).map(|(color, name)| item(color_hex(*color), name.as_str().to_string())).collect();
    if !items.iter().any(|entry| entry.value == current) {
        items.push(item(current.clone(), format!("{} {current}", labels.color_custom.as_str())));
    }
    WindowMeasure::Select { id: format!("lowpoly-measure-{utility}-color"), label: Some(labels.paint_color.as_str().into()), value: current, items, on_change: lowpoly_window_action("paintColor", Some(semio_framework_value::DslValue::object(Vec::<(String, semio_framework_value::DslValue)>::new()))) }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
