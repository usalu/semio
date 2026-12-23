//! 🖼️ Artboard frames `[x, y, width, height]`: presets, gestures, membership, placement, naming and export selection.

/// 📏️ The smallest artboard edge a gesture may author.
pub const ARTBOARD_EDGE_MINIMUM: f64 = 1.0;
/// ↔️ The space left between an artboard and its duplicate.
pub const ARTBOARD_DUPLICATE_GAP: f64 = 100.0;

/// 🗂️ One named page or screen size in document units; paper sizes are points, as the PDF writer maps one unit to one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtboardPreset {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub width: f64,
    pub height: f64,
}

const fn preset(id: &'static str, en: &'static str, de: &'static str, width: f64, height: f64) -> ArtboardPreset {
    ArtboardPreset { id, en, de, width, height }
}

/// 📇️ The offered presets in menu order.
pub const ARTBOARD_PRESETS: [ArtboardPreset; 9] = [
    preset("square", "Square", "Quadrat", 1024.0, 1024.0),
    preset("a4", "A4", "A4", 595.0, 842.0),
    preset("a3", "A3", "A3", 842.0, 1191.0),
    preset("letter", "Letter", "US-Letter", 612.0, 792.0),
    preset("fullHd", "Full HD screen", "Full-HD-Bildschirm", 1920.0, 1080.0),
    preset("laptop", "Laptop screen", "Laptop-Bildschirm", 1440.0, 900.0),
    preset("hd", "HD screen", "HD-Bildschirm", 1280.0, 720.0),
    preset("tablet", "Tablet screen", "Tablet-Bildschirm", 768.0, 1024.0),
    preset("phone", "Phone screen", "Telefon-Bildschirm", 390.0, 844.0),
];

/// ✏️ The frame of a create drag, `None` while either edge is below the minimum.
pub fn artboard_drag_frame(start: [f64; 2], end: [f64; 2], square: bool, centred: bool) -> Option<[f64; 4]> {
    let mut delta = [end[0] - start[0], end[1] - start[1]];
    if square {
        let side = delta[0].abs().max(delta[1].abs());
        delta = delta.map(|value| if value < 0.0 { -side } else { side });
    }
    let axis = |at: usize| if centred { (start[at] - delta[at].abs(), 2.0 * delta[at].abs()) } else { (start[at].min(start[at] + delta[at]), delta[at].abs()) };
    let ((x, width), (y, height)) = (axis(0), axis(1));
    ([x, y, width, height].iter().all(|value| value.is_finite()) && width >= ARTBOARD_EDGE_MINIMUM && height >= ARTBOARD_EDGE_MINIMUM).then_some([x, y, width, height])
}

/// 🎛️ The frame after an axis-aligned handle matrix, mirrored drags normalised and edges kept at the minimum.
pub fn artboard_transformed_frame([x, y, width, height]: [f64; 4], [a, _, _, d, e, f]: [f64; 6]) -> Option<[f64; 4]> {
    let span = |low: f64, high: f64| (low.min(high), (high - low).abs().max(ARTBOARD_EDGE_MINIMUM));
    let (left, across) = span(a * x + e, a * (x + width) + e);
    let (top, down) = span(d * y + f, d * (y + height) + f);
    [left, top, across, down].iter().all(|value| value.is_finite()).then_some([left, top, across, down])
}

/// 🎯️ The topmost artboard under a world point.
pub fn artboard_at(frames: &[[f64; 4]], [px, py]: [f64; 2]) -> Option<usize> {
    frames.iter().rposition(|&[x, y, width, height]| px >= x && px <= x + width && py >= y && py <= y + height)
}

/// 🏠️ The artboard a layer belongs to: the topmost one holding the centre of its bounds.
pub fn artboard_of(frames: &[[f64; 4]], [x, y, width, height]: [f64; 4]) -> Option<usize> {
    artboard_at(frames, [x + width / 2.0, y + height / 2.0])
}

/// 📦️ Whether bounds lie fully inside a frame, which makes a layer move and duplicate with it.
pub fn artboard_contains([x, y, width, height]: [f64; 4], [left, top, across, down]: [f64; 4]) -> bool {
    left >= x && top >= y && left + across <= x + width && top + down <= y + height
}

/// 🌐️ The frame around every artboard, `None` without any.
pub fn artboard_union(frames: &[[f64; 4]]) -> Option<[f64; 4]> {
    let [x0, y0, x1, y1] = frames.iter().map(|&[x, y, width, height]| [x, y, x + width, y + height]).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    Some([x0, y0, x1 - x0, y1 - y0])
}

/// 📋️ Where the duplicate of `frames[index]` goes: right of every artboard, at the same height.
pub fn artboard_duplicate_origin(frames: &[[f64; 4]], index: usize) -> Option<[f64; 2]> {
    let y = frames.get(index)?[1];
    let right = frames.iter().map(|frame| frame[0] + frame[2]).fold(f64::NEG_INFINITY, f64::max);
    Some([right + ARTBOARD_DUPLICATE_GAP, y])
}

/// 🔢️ The first unused `stem n` name, counting from one.
pub fn artboard_next_name(names: &[&str], stem: &str) -> String {
    let used = names.iter().copied().collect::<std::collections::BTreeSet<_>>();
    (1..=names.len() + 1).map(|number| format!("{stem} {number}")).find(|name| !used.contains(name.as_str())).unwrap_or_else(|| stem.into())
}

/// 📤️ The document-order indices of the requested artboards; empty requests none and an unknown id refuses.
pub fn artboard_export_selection(ids: &[&str], requested: &[&str]) -> Option<Vec<usize>> {
    let mut indices = std::collections::BTreeSet::new();
    let known = ids.iter().enumerate().map(|(index, id)| (*id, index)).collect::<std::collections::BTreeMap<_, _>>();
    for id in requested {
        indices.insert(*known.get(id)?);
    }
    Some(indices.into_iter().collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
