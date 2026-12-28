//! 🏷️ The measure lines with their lengths, upright labels under any view and the sentence a screen reader hears; twin of
//! `🟦️.ts`.

use crate::measure::box_distances;

/// 📏️ One line in document units, its label, the side of the selection it measures and the transform that places the
/// label upright on screen at its middle.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasureLine {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub label: String,
    /// 🧭️ `left`, `right`, `top` or `bottom` inside another box, else `horizontal` or `vertical`.
    pub side: &'static str,
    pub transform: [f64; 6],
}

/// 🗣️ The localized templates: `distance` with `{name}` and `{distances}`, `none` with `{name}`, and one template with
/// `{length}` per side in the order left, right, top, bottom, horizontal, vertical.
#[derive(Clone, Copy, Debug)]
pub struct MeasureWords<'a> {
    pub distance: &'a str,
    pub none: &'a str,
    pub sides: [&'a str; 6],
}

const SIDES: [&str; 6] = ["left", "right", "top", "bottom", "horizontal", "vertical"];

fn holds(outer: [f64; 4], inner: [f64; 4]) -> bool {
    outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3]
}

/// 📏️ The lines between two boxes `[left, top, right, bottom]`, lengths in `unit` of `unit_factor` document units each,
/// under the document-to-screen matrix `view`; empty for a view that cannot be inverted or a unit factor that is not a
/// positive number.
pub fn measure_lines(selection: [f64; 4], target: [f64; 4], view: [f64; 6], unit_factor: f64, unit: &str) -> Vec<MeasureLine> {
    if !(unit_factor > 0.0 && unit_factor.is_finite()) {
        return Vec::new();
    }
    let Some(back) = crate::inverse(view) else { return Vec::new() };
    let zoom = view[0].hypot(view[1]);
    let upright = [back[0] * zoom, back[1] * zoom, back[2] * zoom, back[3] * zoom];
    if !upright.iter().all(|value| value.is_finite()) {
        return Vec::new();
    }
    let [a, b, c, d] = upright;
    let inner = if holds(target, selection) { Some(selection) } else { holds(selection, target).then_some(target) };
    box_distances(selection, target)
        .into_iter()
        .map(|line| {
            let length = (line.length / unit_factor * 100.0).round() / 100.0;
            let middle = [(line.from[0] + line.to[0]) / 2.0, (line.from[1] + line.to[1]) / 2.0];
            let axis = usize::from(line.from[1] != line.to[1]);
            let side = match inner {
                Some(inner) => SIDES[2 * axis + usize::from(middle[axis] > (inner[axis] + inner[axis + 2]) / 2.0)],
                None => SIDES[4 + axis],
            };
            MeasureLine { from: line.from, to: line.to, label: format!("{length} {unit}"), side, transform: [a, b, c, d, middle[0], middle[1]] }
        })
        .collect()
}

/// ♿️ What a screen reader hears about the lines to the layer `name`.
pub fn measure_sentence(lines: &[MeasureLine], name: &str, words: &MeasureWords<'_>) -> String {
    if lines.is_empty() {
        return words.none.replace("{name}", name);
    }
    let distances = lines.iter().map(|line| words.sides[SIDES.iter().position(|side| *side == line.side).unwrap_or(0)].replace("{length}", &line.label)).collect::<Vec<_>>().join(", ");
    words.distance.replace("{distances}", &distances).replace("{name}", name)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
