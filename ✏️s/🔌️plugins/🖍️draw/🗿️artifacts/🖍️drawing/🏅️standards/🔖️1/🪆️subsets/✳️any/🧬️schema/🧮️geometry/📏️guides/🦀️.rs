//! 📏️ Manual guides: axis `0` is a vertical line at `x`, axis `1` a horizontal line at `y`.
use crate::snapping::SnapIndex;

/// 🖱️ How close in screen pixels a press must be to grab a guide.
pub const GUIDE_GRAB_PX: f64 = 4.0;
/// 🌐️ The largest distance from the origin a guide may have.
pub const GUIDE_POSITION_MAXIMUM: f64 = 10_000_000.0;

/// 📏️ One guide as gestures and snapping see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideLine {
    pub axis: usize,
    pub position: f64,
    pub locked: bool,
}

/// 📍️ The position a drag gives a guide, on whole units while `whole`.
pub fn guide_position(axis: usize, world: [f64; 2], whole: bool) -> Option<f64> {
    let value = *world.get(axis)?;
    let value = if whole { (value + 0.5).floor() } else { value };
    value.is_finite().then(|| value.clamp(-GUIDE_POSITION_MAXIMUM, GUIDE_POSITION_MAXIMUM))
}

/// 🎯️ The unlocked guide nearest a press, the later one on a tie.
pub fn guide_hit(guides: &[GuideLine], point: [f64; 2], zoom: f64) -> Option<usize> {
    let tolerance = GUIDE_GRAB_PX / zoom.max(1e-6);
    guides
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, guide)| !guide.locked)
        .filter_map(|(index, guide)| point.get(guide.axis).map(|value| (index, (value - guide.position).abs())))
        .filter(|(_, distance)| *distance <= tolerance)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// 🧲️ Indexes the guides as candidate lines spanning the region `[x0, y0, x1, y1]`.
pub fn guide_snap_index(guides: &[GuideLine], [x0, y0, x1, y1]: [f64; 4]) -> SnapIndex {
    let lines = |axis: usize, low: f64, high: f64| guides.iter().filter(|guide| guide.axis == axis).map(|guide| [guide.position, low, high]).collect::<Vec<_>>();
    let mut index = SnapIndex::default();
    index.extend_lines([lines(0, y0, y1), lines(1, x0, x1)]);
    index
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
