//! 🔑️ Scene and editor identities for physical copies.

/// 📦️ The selection id of a placed or waiting planar copy.
pub fn copy_id(part: &str, copy: u32) -> String {
    format!("copy:{part}#{copy}")
}

/// 📏️ The selection id of a physical linear copy.
pub fn linear_id(part: &str, copy: u32) -> String {
    format!("linear:copy:{part}#{copy}")
}

/// 🖱️ Parses a planar copy selection without interpreting a stock or part id.
pub fn parse_copy(id: &str) -> Option<(&str, u32)> {
    parse_pair(id.strip_prefix("copy:")?)
}

/// 🪢️ Parses a linear copy selection without interpreting a curve control.
pub fn parse_linear(id: &str) -> Option<(&str, u32)> {
    parse_pair(id.strip_prefix("linear:copy:")?)
}

fn parse_pair(id: &str) -> Option<(&str, u32)> {
    let (part, suffix) = id.rsplit_once('#')?;
    let copy: u32 = suffix.parse().ok()?;
    if part.is_empty() || suffix.is_empty() || (suffix.len() > 1 && suffix.starts_with('0')) || !suffix.bytes().all(|value| value.is_ascii_digit()) { return None; }
    Some((part, copy))
}

/// 📐️ Measures a point from the segment and along it without squaring its length.
pub fn segment_projection(a: [f64; 2], b: [f64; 2], point: [f64; 2]) -> Option<(f64, f64, f64)> {
    let delta = [b[0] - a[0], b[1] - a[1]];
    let from = [point[0] - a[0], point[1] - a[1]];
    let length = delta[0].hypot(delta[1]);
    if !length.is_finite() { return None; }
    if length == 0.0 { return Some((from[0].hypot(from[1]), 0.0, length)); }
    let unit = [delta[0] / length, delta[1] / length];
    let along = (from[0] * unit[0] + from[1] * unit[1]).clamp(0.0, length);
    let error = (from[0] - along * unit[0]).hypot(from[1] - along * unit[1]);
    Some((error, along, length))
}

/// 🧲️ Finds the nearest authored Curve run and its cumulative distance.
pub fn linear_nearest(curve: &[[f64; 2]], point: [f64; 2]) -> Option<(f64, f64)> {
    let mut best = None;
    let mut offset = 0.0;
    for run in curve.windows(2) {
        let (error, along, length) = segment_projection(run[0], run[1], point)?;
        if error.is_finite() && best.is_none_or(|(nearest, _)| error < nearest) { best = Some((error, offset + along)); }
        offset += length;
    }
    best
}
