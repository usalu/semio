//! 🛠️ Options for Raster's shared editing tools.

use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use semio_plugin::WindowMeasure;

/// 🎚️ Projects the app's paint settings into each applicable tool's picker.
pub fn measures(tool: &str, config: &RasterConfig, labels: &RasterPlayLabels) -> Vec<WindowMeasure> {
    match tool {
        "paintBrush" | "paintEraser" => vec![brush::measure(config, labels, tool == "paintEraser"), target::measure(config, labels)],
        "paintBucket" => vec![fill::measure(config, labels, true), target::measure(config, labels)],
        "selectWand" => vec![fill::measure(config, labels, false), selection::measure(config, labels), target::measure(config, labels)],
        "selectMarquee" | "selectEllipse" | "selectLasso" => vec![selection::measure(config, labels), target::measure(config, labels)],
        "sampleColor" => vec![target::measure(config, labels)],
        _ => Vec::new(),
    }
}

#[path = "🖌️brush/🦀️.rs"]
mod brush;
#[path = "🪣️bucket/🦀️.rs"]
mod fill;
#[path = "🎭️target/🦀️.rs"]
mod target;
#[path = "🎯️selection/🦀️.rs"]
mod selection;
