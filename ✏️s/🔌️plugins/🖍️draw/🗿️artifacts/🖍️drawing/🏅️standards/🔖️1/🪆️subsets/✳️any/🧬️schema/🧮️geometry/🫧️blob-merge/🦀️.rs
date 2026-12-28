//! 🫧️ Which layers a blob stroke unites with; the union itself is a region resolve. Twin of `🟦️.ts`.
use crate::similarity::SIMILARITY_TOLERANCE;

/// 🎨️ What the blob brush needs to know of one layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub id: String,
    pub locked: bool,
    pub visible: bool,
    pub fill: Option<[f64; 4]>,
    pub stroked: bool,
    pub plain: bool,
    pub bounds: [f64; 4],
}

fn touches(a: [f64; 4], b: [f64; 4]) -> bool {
    a.iter().chain(&b).all(|value| value.is_finite()) && a[2] >= 0.0 && a[3] >= 0.0 && b[2] >= 0.0 && b[3] >= 0.0 && a[0] <= b[0] + b[2] && b[0] <= a[0] + a[2] && a[1] <= b[1] + b[3] && b[1] <= a[1] + a[3]
}

/// 🫂️ The ids to unite with a stroke of the solid `fill` covering `bounds` as `[x, y, width, height]`, in the order given.
///
/// A candidate takes part when it is unlocked, visible, unstroked, `plain` (opacity, blend, effects and mask leave it as painted), filled with the same solid colour and its bounds touch.
pub fn targets(candidates: &[Candidate], fill: [f64; 4], bounds: [f64; 4]) -> Vec<String> {
    candidates.iter().filter(|candidate| !candidate.locked && candidate.visible && !candidate.stroked && candidate.plain && candidate.fill.is_some_and(|own| own.iter().zip(&fill).all(|(a, b)| (a - b).abs() <= SIMILARITY_TOLERANCE)) && touches(candidate.bounds, bounds)).map(|candidate| candidate.id.clone()).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
