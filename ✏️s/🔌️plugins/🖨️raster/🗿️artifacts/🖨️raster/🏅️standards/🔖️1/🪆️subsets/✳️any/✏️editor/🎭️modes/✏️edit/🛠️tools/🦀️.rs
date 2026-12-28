//! 🛠️ Options for Raster's shared editing tools.

use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use semio_plugin::WindowMeasure;

/// 🎚️ Projects the app's paint settings into each applicable tool's picker.
pub fn measures(tool: &str, config: &RasterConfig, labels: &RasterPlayLabels) -> Vec<WindowMeasure> {
    match tool {
        "paintBrush" | "paintEraser" => vec![brush::measure(config, labels, tool == "paintEraser"), paint_tools::presets(config, labels), target::measure(config, labels)],
        "paintBucket" => vec![fill::measure(config, labels, true, false), target::measure(config, labels)],
        "paintMagicEraser" => vec![fill::measure(config, labels, false, false), paint_tools::magic_eraser(config, labels), target::measure(config, labels)],
        "selectWand" => vec![fill::measure(config, labels, false, true), selection::measure(config, labels), target::measure(config, labels)],
        "selectMarquee" | "selectEllipse" | "selectLasso" => vec![selection::measure(config, labels), target::measure(config, labels)],
        "sampleColor" => vec![paint_tools::eyedropper(config, labels), target::measure(config, labels)],
        "paintPencil" => vec![paint_tools::pencil(config, labels), paint_tools::presets(config, labels), target::measure(config, labels)],
        "paintGradient" => vec![paint_tools::gradient(config, labels), target::measure(config, labels)],
        "retouchClone" | "retouchHeal" | "retouchSmudge" | "retouchDodge" | "retouchBurn" => vec![paint_tools::retouch(tool, config, labels), target::measure(config, labels)],
        "addShape" => vec![shape::measure(config, labels)],
        _ => Vec::new(),
    }
}

#[path = "🌈️paint-tools/🦀️.rs"]
mod paint_tools;
#[path = "🖌️brush/🦀️.rs"]
mod brush;
#[path = "🪣️bucket/🦀️.rs"]
mod fill;
#[path = "🎭️target/🦀️.rs"]
mod target;
#[path = "🎯️selection/🦀️.rs"]
mod selection;
#[path = "🔷️shape/🦀️.rs"]
mod shape;
