//! 🎨️ Swatches from the selection: its distinct colours, fills before strokes, without those already kept; twin of `🟦️.ts`.

/// 🖌️ `fills` holds the solid fill or every gradient stop of a layer.
#[derive(Clone, Debug)]
pub struct Painted {
    pub fills: Vec<[f64; 4]>,
    pub stroke: Option<[f64; 4]>,
}

/// 🔢️ The colour as the eight bits per channel it shows.
pub fn color_key(color: &[f64; 4]) -> [u8; 4] {
    color.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// 🎨️ Invisible colours and colours in `kept` are skipped; at most `capacity` are returned.
pub fn extract_swatches(layers: &[Painted], kept: &[[f64; 4]], capacity: usize) -> Vec<[f64; 4]> {
    let mut seen: std::collections::BTreeSet<[u8; 4]> = kept.iter().map(color_key).collect();
    layers
        .iter()
        .flat_map(|layer| layer.fills.iter().chain(layer.stroke.iter()))
        .filter(|color| color[3] > 0.0 && seen.insert(color_key(color)))
        .take(capacity)
        .copied()
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
