//! 📏️ Ruler ticks, grid spacing, guide picking and the guide drag, in screen and document space; the twin of `🟦️.ts`.

use semio_framework_surface_paint_snapping::{Guide, GuideAxis, Snapper};

/// 📐️ Thickness of the top and left rulers in screen pixels.
pub const RULER_SIZE: f64 = 20.0;
/// 🔢️ The least screen distance between two labelled ruler ticks.
pub const RULER_LABEL_SPACING: f64 = 64.0;
/// 🤏️ How near, in screen pixels, the pointer has to be to take hold of a guide.
pub const GUIDE_GRAB_DISTANCE: f64 = 4.0;
/// 🕸️ The least screen distance between two drawn grid lines.
pub const GRID_MINIMUM_SPACING: f64 = 4.0;
/// 🧮️ The most ticks or grid lines one axis draws.
pub const LINE_LIMIT: usize = 2048;

/// 🔢️ The labelled tick distance in document pixels: the smallest of 1, 2 or 5 times a power of ten that keeps [`RULER_LABEL_SPACING`].
pub fn ruler_step(zoom: f64) -> f64 {
    let least = RULER_LABEL_SPACING / zoom.max(f64::EPSILON);
    let decade = 10f64.powf(least.max(1.0).log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|factor| factor * decade).find(|step| *step >= least).unwrap_or(10.0 * decade)
}

/// ✂️ How many minor intervals one labelled interval splits into.
pub fn ruler_minor_count(step: f64) -> u32 {
    let lead = step / 10f64.powf(step.log10().floor());
    if (lead - 2.0).abs() < 1e-9 { 4 } else { 5 }
}

/// 🕸️ The grid distance actually drawn: the spacing doubled until lines are [`GRID_MINIMUM_SPACING`] apart on screen.
pub fn grid_step(spacing: f64, zoom: f64) -> f64 {
    let mut step = spacing.max(1.0);
    while step * zoom.max(f64::EPSILON) < GRID_MINIMUM_SPACING {
        step *= 2.0;
    }
    step
}

/// 📍️ The multiples of `step` inside `[low, high]`, at most [`LINE_LIMIT`].
pub fn line_positions(low: f64, high: f64, step: f64) -> Vec<f64> {
    if !(step > 0.0 && low.is_finite() && high.is_finite()) {
        return Vec::new();
    }
    let first = (low / step).ceil();
    (0..LINE_LIMIT).map(|index| (first + index as f64) * step).take_while(|position| *position <= high).map(|position| position + 0.0).collect()
}

/// 📏️ The guide axis a ruler strip creates: the top ruler makes horizontal guides, the left one vertical ones.
pub fn ruler_axis_at(screen: [f64; 2]) -> Option<GuideAxis> {
    match (screen[0] < RULER_SIZE, screen[1] < RULER_SIZE) {
        (false, true) => Some(GuideAxis::Horizontal),
        (true, false) => Some(GuideAxis::Vertical),
        _ => None,
    }
}

/// 🎯️ The guide nearest to a document point within [`GUIDE_GRAB_DISTANCE`], the later one winning a tie.
pub fn guide_at(guides: &[Guide], point: [f64; 2], zoom: f64) -> Option<usize> {
    let reach = GUIDE_GRAB_DISTANCE / zoom.max(f64::EPSILON);
    let mut best: Option<(f64, usize)> = None;
    for (index, guide) in guides.iter().enumerate() {
        let distance = (point[guide.axis.coordinate()] - guide.position).abs();
        if distance <= reach && best.is_none_or(|(nearest, _)| distance <= nearest) {
            best = Some((distance, index));
        }
    }
    best.map(|(_, index)| index)
}

/// ✋️ A guide being dragged: `index` names an existing guide, `None` one pulled out of a ruler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideDrag {
    pub index: Option<usize>,
    pub axis: GuideAxis,
    pub position: f64,
}

/// ✍️ The document change a released guide drag asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuideEdit {
    Add { axis: GuideAxis, position: f64 },
    Move { index: usize, position: f64 },
    Remove { index: usize },
}

impl GuideDrag {
    /// 🧲️ Follows the pointer: the document point snaps, and lands on a whole pixel where nothing catches it.
    pub fn follow(&mut self, point: [f64; 2], snapper: &Snapper) {
        let coordinate = self.axis.coordinate();
        self.position = snapper.resolve(point).lines[coordinate].unwrap_or_else(|| point[coordinate].round() + 0.0);
    }

    /// 🏁️ Ends the drag at a screen point: back on its ruler removes (or never adds) the guide, elsewhere it is added or moved.
    pub fn release(self, screen: [f64; 2], rulers: bool) -> Option<GuideEdit> {
        let home = rulers && screen[self.axis.coordinate()] < RULER_SIZE;
        match (self.index, home) {
            (Some(index), true) => Some(GuideEdit::Remove { index }),
            (Some(index), false) => Some(GuideEdit::Move { index, position: self.position }),
            (None, false) => Some(GuideEdit::Add { axis: self.axis, position: self.position }),
            (None, true) => None,
        }
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🧲️view-aids/🦀️.rs"]
mod tests;
