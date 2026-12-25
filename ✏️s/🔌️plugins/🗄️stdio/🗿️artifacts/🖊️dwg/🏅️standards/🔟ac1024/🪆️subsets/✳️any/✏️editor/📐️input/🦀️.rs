//! 📐️ Typed coordinate entry and direction constraints of the DWG tools, in world coordinates (y up).
//! [Coordinate entry conventions](https://en.wikipedia.org/wiki/Cartesian_coordinate_system)

/// 🔢️ Parses `x,y`, `@dx,dy`, `d<angle`, `@d<angle` or a bare distance along `toward`; angles are degrees counterclockwise from +x.
pub fn parse_point(text: &str, last: Option<[f64; 2]>, toward: Option<[f64; 2]>) -> Option<[f64; 2]> {
    let text = text.trim();
    let (relative, body) = match text.strip_prefix('@') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let number = |part: &str| part.trim().parse::<f64>().ok().filter(|value| value.is_finite());
    let base = if relative { last? } else { [0.0, 0.0] };
    if let Some((distance, angle)) = body.split_once('<') {
        let (distance, angle) = (number(distance)?, number(angle)?.to_radians());
        return Some([base[0] + distance * angle.cos(), base[1] + distance * angle.sin()]);
    }
    if let Some((x, y)) = body.split_once(',') {
        return Some([base[0] + number(x)?, base[1] + number(y)?]);
    }
    let (distance, from, toward) = (number(body)?, last?, toward?);
    let length = (toward[0] - from[0]).hypot(toward[1] - from[1]);
    (length > 0.0).then(|| [from[0] + distance * (toward[0] - from[0]) / length, from[1] + distance * (toward[1] - from[1]) / length])
}

/// 📏️ Keeps only the larger of the two axis offsets from `from`.
pub fn ortho(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    if (to[0] - from[0]).abs() >= (to[1] - from[1]).abs() { [to[0], from[1]] } else { [from[0], to[1]] }
}

/// 🧲️ Pulls `to` onto the nearest multiple of `step_degrees` around `from` when within `tolerance` world units of that ray.
pub fn polar(from: [f64; 2], to: [f64; 2], step_degrees: f64, tolerance: f64) -> Option<[f64; 2]> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy);
    if length == 0.0 || step_degrees <= 0.0 { return None; }
    let step = step_degrees.to_radians();
    let angle = (dy.atan2(dx) / step).round() * step;
    let along = dx * angle.cos() + dy * angle.sin();
    let snapped = [from[0] + along * angle.cos(), from[1] + along * angle.sin()];
    ((to[0] - snapped[0]).hypot(to[1] - snapped[1]) <= tolerance).then_some(snapped)
}

/// 📐️ Length of the path through `points`.
pub fn path_length(points: &[[f64; 2]]) -> f64 {
    points.windows(2).map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1])).sum()
}

/// ⬛️ Unsigned area of the closed polygon through `points` (shoelace).
pub fn polygon_area(points: &[[f64; 2]]) -> f64 {
    let count = points.len();
    if count < 3 { return 0.0; }
    (0..count).map(|index| { let (a, b) = (points[index], points[(index + 1) % count]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>().abs() / 2.0
}

/// 🧭️ The angle in degrees `[0, 360)` swept counterclockwise at `vertex` from the ray to `first` to the ray to `second`.
pub fn angle_between(vertex: [f64; 2], first: [f64; 2], second: [f64; 2]) -> f64 {
    let angle = |point: [f64; 2]| (point[1] - vertex[1]).atan2(point[0] - vertex[0]);
    (angle(second) - angle(first)).to_degrees().rem_euclid(360.0)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
