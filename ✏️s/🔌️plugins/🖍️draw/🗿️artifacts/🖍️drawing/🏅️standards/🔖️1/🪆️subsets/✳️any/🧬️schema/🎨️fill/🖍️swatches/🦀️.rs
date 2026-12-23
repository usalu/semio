//! 🖍️ The colours a document already uses, derived from its layers and never stored.
use crate::{DrawingLayerNode, FillStyle};
use semio_framework_value_persistent::list::PagedList;

pub const DOCUMENT_SWATCH_CAPACITY: usize = 16;

fn hex([r, g, b, _]: [f64; 4]) -> String {
    let byte = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

/// 🎨️ The distinct fill, gradient stop and stroke colours in document order, opacity aside, at most [`DOCUMENT_SWATCH_CAPACITY`].
pub fn document_swatches(layers: &PagedList<DrawingLayerNode, {usize::MAX}>) -> Vec<String> {
    let mut swatches = Vec::with_capacity(DOCUMENT_SWATCH_CAPACITY);
    for layer in crate::flatten_drawing_layers(layers) {
        let attributes = &crate::layer_base(layer).attributes;
        let solid = match &attributes.fill { Some(FillStyle::Solid { color }) => Some(*color), _ => None };
        let stops = attributes.fill.as_ref().into_iter().flat_map(|fill| super::stops(fill).iter().map(|stop| stop.color));
        for color in solid.into_iter().chain(stops).chain(attributes.stroke.as_ref().map(|stroke| stroke.color)) {
            let color = hex(color);
            if !swatches.contains(&color) { swatches.push(color); }
            if swatches.len() == DOCUMENT_SWATCH_CAPACITY { return swatches; }
        }
    }
    swatches
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
