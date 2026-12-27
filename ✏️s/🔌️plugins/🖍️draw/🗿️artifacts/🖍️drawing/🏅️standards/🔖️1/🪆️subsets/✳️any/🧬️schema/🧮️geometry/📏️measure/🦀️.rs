//! 📏️ The distances shown while Alt is held: between the selection's box and the box under the pointer, and from a point to an outline; twin of `🟦️.ts`.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Distance {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub length: f64,
}

fn distance(from: [f64; 2], to: [f64; 2]) -> Distance {
    Distance { from, to, length: (to[0] - from[0]).hypot(to[1] - from[1]) }
}

fn holds(outer: [f64; 4], inner: [f64; 4]) -> bool {
    outer[0] <= inner[0] && outer[1] <= inner[1] && outer[2] >= inner[2] && outer[3] >= inner[3]
}

fn middle(a: [f64; 2], b: [f64; 2]) -> f64 {
    let (low, high) = (a[0].max(b[0]), a[1].min(b[1]));
    if low <= high { (low + high) / 2.0 } else { (a[0] + a[1]) / 2.0 }
}

/// 📏️ Boxes are `[left, top, right, bottom]`. Four insets when one box holds the other, else the horizontal and vertical
/// gaps; lines of no length are left out.
pub fn box_distances(selection: [f64; 4], target: [f64; 4]) -> Vec<Distance> {
    let nested = if holds(target, selection) { Some((target, selection)) } else { holds(selection, target).then_some((selection, target)) };
    if let Some((outer, inner)) = nested {
        let (x, y) = ((inner[0] + inner[2]) / 2.0, (inner[1] + inner[3]) / 2.0);
        let insets = [distance([outer[0], y], [inner[0], y]), distance([inner[2], y], [outer[2], y]), distance([x, outer[1]], [x, inner[1]]), distance([x, inner[3]], [x, outer[3]])];
        return insets.into_iter().filter(|line| line.length > 0.0).collect();
    }
    let y = middle([selection[1], selection[3]], [target[1], target[3]]);
    let x = middle([selection[0], selection[2]], [target[0], target[2]]);
    let mut lines = Vec::new();
    if selection[2] < target[0] {
        lines.push(distance([selection[2], y], [target[0], y]));
    } else if target[2] < selection[0] {
        lines.push(distance([target[2], y], [selection[0], y]));
    }
    if selection[3] < target[1] {
        lines.push(distance([x, selection[3]], [x, target[1]]));
    } else if target[3] < selection[1] {
        lines.push(distance([x, target[3]], [x, selection[1]]));
    }
    lines
}

/// 🧿️ The shortest line from `point` to a flattened outline, `None` for an outline without points.
pub fn outline_distance(point: [f64; 2], outline: &[[f64; 2]]) -> Option<Distance> {
    (0..outline.len())
        .map(|at| {
            let (a, b) = (outline[at], outline[(at + 1).min(outline.len() - 1)]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let squared = dx * dx + dy * dy;
            let t = if squared == 0.0 { 0.0 } else { (((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / squared).clamp(0.0, 1.0) };
            distance(point, [a[0] + t * dx, a[1] + t * dy])
        })
        .min_by(|a, b| a.length.total_cmp(&b.length))
}

/// 📐️ The line between two points: its length, its angle in degrees counter-clockwise on screen from the positive x axis in
/// `(-180, 180]`, and the width and height it spans.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub length: f64,
    pub angle: f64,
    pub width: f64,
    pub height: f64,
}

/// 📐️ Measures from `from` to `to` in document units, whose y axis points down.
pub fn span(from: [f64; 2], to: [f64; 2]) -> Span {
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let angle = if dx == 0.0 && dy == 0.0 { 0.0 } else { (0.0 - dy).atan2(dx).to_degrees() };
    Span { length: dx.hypot(dy), angle, width: dx.abs(), height: dy.abs() }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
