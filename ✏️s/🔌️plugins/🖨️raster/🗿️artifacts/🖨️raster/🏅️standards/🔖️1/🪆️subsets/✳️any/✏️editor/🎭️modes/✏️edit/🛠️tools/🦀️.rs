//! 🛠️ Options for Raster's shared editing tools.

use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use semio_plugin::WindowMeasure;

/// 🎚️ Projects the app's paint settings into each applicable tool's picker.
pub fn measures(tool: &str, config: &RasterConfig, labels: &RasterPlayLabels) -> Vec<WindowMeasure> {
    match tool {
        "paintBrush" | "paintEraser" => vec![brush::measure(config, labels, tool == "paintEraser"), target::measure(config, labels)],
        "paintBucket" | "selectWand" => vec![fill::measure(config, labels, tool == "paintBucket"), target::measure(config, labels)],
        "selectMarquee" | "selectEllipse" | "selectLasso" | "sampleColor" => vec![target::measure(config, labels)],
        _ => Vec::new(),
    }
}

#[path = "🖌️brush/🦀️.rs"]
mod brush;
#[path = "🪣️bucket/🦀️.rs"]
mod fill;
#[path = "🎭️target/🦀️.rs"]
mod target;
