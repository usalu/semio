//! 📍️ Caret and selection geometry over the engine's published line stops, in UTF-16 offsets and field-local units. Stops with
//! a frame lie on a curve: the caret stands along the normal, a selection is one piece per cluster and a point reads by arc length.
use super::{TextOverlayLine, TextOverlayStop};

/// 📍️ Where the caret of one offset stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextOverlayCaret {
    pub line: usize,
    pub x: f64,
    pub top: f64,
    pub height: f64,
}

fn first(line: &TextOverlayLine) -> u32 {
    line.stops.first().map_or(0, |stop| stop.offset)
}

fn last(line: &TextOverlayLine) -> u32 {
    line.stops.last().map_or(0, |stop| stop.offset)
}

/// 🧵️ The line an offset is shown on: the last one starting at or before it.
pub fn text_overlay_line(lines: &[TextOverlayLine], offset: u32) -> usize {
    lines.iter().rposition(|line| first(line) <= offset).unwrap_or(0)
}

fn x_at(line: &TextOverlayLine, offset: u32) -> f64 {
    line.stops.iter().rev().find(|stop| stop.offset <= offset).or(line.stops.first()).map_or(0.0, |stop| stop.x)
}

pub fn text_overlay_caret(lines: &[TextOverlayLine], offset: u32) -> Option<TextOverlayCaret> {
    let index = text_overlay_line(lines, offset);
    let line = lines.get(index)?;
    Some(TextOverlayCaret { line: index, x: x_at(line, offset), top: line.top, height: line.height })
}

/// ↔️ The first and last offset the caret can take on one line; a wrapped line's end belongs to the next line.
pub fn text_overlay_line_bounds(lines: &[TextOverlayLine], index: usize) -> (u32, u32) {
    let Some(line) = lines.get(index) else { return (0, 0) };
    let wrapped = lines.get(index + 1).is_some_and(|next| first(next) == last(line));
    let end = if wrapped { line.stops.iter().rev().nth(1).map_or(first(line), |stop| stop.offset) } else { last(line) };
    (first(line), end)
}

fn curved(lines: &[TextOverlayLine]) -> bool {
    lines.iter().any(|line| line.stops.iter().any(|stop| stop.frame.is_some()))
}

/// 📐️ The caret of one stop from its top end to its bottom end.
fn upright(line: &TextOverlayLine, stop: &TextOverlayStop) -> [[f64; 2]; 2] {
    match stop.frame {
        Some([x, y, tx, ty]) => [[x, y], [x - ty * line.height, y + tx * line.height]],
        None => [[stop.x, line.top], [stop.x, line.top + line.height]],
    }
}

fn middle(line: &TextOverlayLine, stop: &TextOverlayStop) -> [f64; 2] {
    let [top, bottom] = upright(line, stop);
    [(top[0] + bottom[0]) / 2.0, (top[1] + bottom[1]) / 2.0]
}

/// 🧭️ The distance from a point to one line's mid curve and the arc length of its nearest point.
fn nearest_arc(line: &TextOverlayLine, point: [f64; 2]) -> Option<(f64, f64)> {
    let lone = line.stops.first().filter(|_| line.stops.len() == 1).map(|stop| {
        let at = middle(line, stop);
        ((point[0] - at[0]).hypot(point[1] - at[1]), stop.x)
    });
    lone.into_iter()
        .chain(line.stops.windows(2).map(|pair| {
            let (from, to) = (middle(line, &pair[0]), middle(line, &pair[1]));
            let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
            let length = dx * dx + dy * dy;
            let along = if length > 0.0 { (((point[0] - from[0]) * dx + (point[1] - from[1]) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
            ((point[0] - from[0] - dx * along).hypot(point[1] - from[1] - dy * along), pair[0].x + (pair[1].x - pair[0].x) * along)
        }))
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// 📏️ How far a point is from curved text, `None` for straight lines.
pub fn text_overlay_distance(lines: &[TextOverlayLine], point: [f64; 2]) -> Option<f64> {
    if !curved(lines) {
        return None;
    }
    lines.iter().filter_map(|line| nearest_arc(line, point).map(|found| found.0)).min_by(f64::total_cmp)
}

/// 🧲️ The stop of line `index` whose arc length is nearest to `x`.
fn stop_at(lines: &[TextOverlayLine], index: usize, x: f64) -> u32 {
    let (_, end) = text_overlay_line_bounds(lines, index);
    lines[index].stops.iter().filter(|stop| stop.offset <= end).min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).map_or(0, |stop| stop.offset)
}

/// 🎯️ The offset nearest to a point.
pub fn text_overlay_offset_at(lines: &[TextOverlayLine], point: [f64; 2]) -> u32 {
    if curved(lines) {
        let nearest = lines.iter().enumerate().filter_map(|(index, line)| nearest_arc(line, point).map(|(distance, arc)| (distance, arc, index))).min_by(|a, b| a.0.total_cmp(&b.0));
        return nearest.map_or(0, |(_, arc, index)| stop_at(lines, index, arc));
    }
    let Some(index) = lines.iter().position(|line| point[1] < line.top + line.height).or(lines.len().checked_sub(1)) else { return 0 };
    stop_at(lines, index, point[0])
}

/// ↕️ The offset one or more lines up or down, keeping the column `goal`; past the first or last line, the text's start or end.
pub fn text_overlay_vertical(lines: &[TextOverlayLine], offset: u32, delta: isize, goal: f64) -> u32 {
    let target = text_overlay_line(lines, offset) as isize + delta;
    if target < 0 {
        return lines.first().map_or(0, first);
    }
    if (target as usize) < lines.len() { stop_at(lines, target as usize, goal) } else { lines.last().map_or(0, last) }
}

/// 🟦️ One `[x, y, width, height]` per line the range covers; a selected line break shows as a quarter line height.
pub fn text_overlay_selection(lines: &[TextOverlayLine], from: u32, to: u32) -> Vec<[f64; 4]> {
    let (from, to) = (from.min(to), from.max(to));
    let mut rectangles = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let (start, end) = (from.max(first(line)), to.min(last(line)));
        let broken = from <= last(line) && lines.get(index + 1).is_some_and(|next| first(next) > last(line) && to >= first(next));
        if start >= end && !broken {
            continue;
        }
        let (a, b) = (x_at(line, start), x_at(line, end));
        rectangles.push([a.min(b), line.top, (b - a).abs() + if broken { line.height / 4.0 } else { 0.0 }, line.height]);
    }
    rectangles
}

/// 📍️ The caret as a segment from its top end to its bottom end.
pub fn text_overlay_caret_segment(lines: &[TextOverlayLine], offset: u32) -> Option<[[f64; 2]; 2]> {
    let line = lines.get(text_overlay_line(lines, offset))?;
    let stop = line.stops.iter().rev().find(|stop| stop.offset <= offset).or(line.stops.first())?;
    Some(upright(line, stop))
}

/// 🧩️ The selection as quads `[top start, top end, bottom end, bottom start]`: one per line, or one per cluster along a curve.
pub fn text_overlay_selection_pieces(lines: &[TextOverlayLine], from: u32, to: u32) -> Vec<[[f64; 2]; 4]> {
    if !curved(lines) {
        return text_overlay_selection(lines, from, to).into_iter().map(|[x, y, width, height]| [[x, y], [x + width, y], [x + width, y + height], [x, y + height]]).collect();
    }
    let (from, to) = (from.min(to), from.max(to));
    lines
        .iter()
        .flat_map(|line| line.stops.windows(2).filter(|pair| pair[0].offset >= from && pair[1].offset <= to).map(|pair| {
            let ([top, bottom], [next_top, next_bottom]) = (upright(line, &pair[0]), upright(line, &pair[1]));
            [top, next_top, next_bottom, bottom]
        }))
        .collect()
}
