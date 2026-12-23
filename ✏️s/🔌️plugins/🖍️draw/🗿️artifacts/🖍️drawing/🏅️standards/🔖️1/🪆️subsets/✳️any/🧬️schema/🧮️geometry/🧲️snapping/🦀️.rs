//! 🧲️ Snapping of moving anchors to candidate lines indexed once per gesture, and to a grid.

use std::sync::Arc;

/// 📏️ Snap tolerance in screen pixels.
pub const SNAP_TOLERANCE_PX: f64 = 6.0;

const COINCIDENCE: f64 = 1e-7;
/// 🔭️ How many boxes one side of an equal-spacing search looks at per indexed run.
const SPACING_SCAN: usize = 64;

/// 🧱️ One indexed stretch: per axis the candidate lines `[at, low, high]` sorted by position, and the boxes
/// `[start, end, low, high]` sorted by start and by end.
#[derive(Clone, Debug, Default, PartialEq)]
struct SnapRun {
    lines: [Vec<[f64; 3]>; 2],
    starts: [Vec<[f64; 4]>; 2],
    ends: [Vec<[f64; 4]>; 2],
}

/// 🗂️ Candidates indexed in one or several runs, so a large document can be indexed a bounded chunk at a time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnapIndex {
    runs: Vec<Arc<SnapRun>>,
}

/// 🎯️ The correction of the moving anchors and the guide lines `[x1, y1, x2, y2]` that explain it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snap {
    pub delta: [f64; 2],
    pub guides: Vec<[f64; 4]>,
}

fn sorted(mut lines: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    lines.retain(|line| line.iter().all(|value| value.is_finite()));
    lines.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    lines.dedup_by(|next, kept| {
        let same = next[0] == kept[0];
        if same {
            kept[1] = kept[1].min(next[1]);
            kept[2] = kept[2].max(next[2]);
        }
        same
    });
    lines
}

fn neighbours(lines: &[[f64; 3]], value: f64) -> impl Iterator<Item = &[f64; 3]> {
    let at = lines.partition_point(|line| line[0] < value);
    lines[at.saturating_sub(1)..(at + 1).min(lines.len())].iter()
}

fn overlaps(span: &[f64; 4], low: f64, high: f64) -> bool {
    span[2] < high && span[3] > low
}

impl SnapIndex {
    /// 🏗️ Indexes the edges and centres of `[x, y, width, height]` boxes and the given points.
    pub fn new(boxes: &[[f64; 4]], points: &[[f64; 2]]) -> Self {
        let mut index = Self::default();
        index.extend(boxes, points);
        index
    }

    /// ➕️ Indexes one more chunk as its own run; snapping over runs equals snapping over one index.
    pub fn extend(&mut self, boxes: &[[f64; 4]], points: &[[f64; 2]]) {
        if boxes.is_empty() && points.is_empty() {
            return;
        }
        let mut lines = [Vec::with_capacity(boxes.len() * 3 + points.len()), Vec::with_capacity(boxes.len() * 3 + points.len())];
        let mut spans = [Vec::with_capacity(boxes.len()), Vec::with_capacity(boxes.len())];
        for &[x, y, width, height] in boxes {
            for at in [x, x + width / 2.0, x + width] {
                lines[0].push([at + 0.0, y, y + height]);
            }
            for at in [y, y + height / 2.0, y + height] {
                lines[1].push([at + 0.0, x, x + width]);
            }
            if [x, y, width, height].iter().all(|value| value.is_finite()) {
                spans[0].push([x, x + width, y, y + height]);
                spans[1].push([y, y + height, x, x + width]);
            }
        }
        for &[x, y] in points {
            lines[0].push([x + 0.0, y, y]);
            lines[1].push([y + 0.0, x, x]);
        }
        let mut ends = spans.clone();
        for axis in 0..2 {
            spans[axis].sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
            ends[axis].sort_unstable_by(|a, b| a[1].total_cmp(&b[1]));
        }
        self.runs.push(Arc::new(SnapRun { lines: lines.map(sorted), starts: spans, ends }));
    }

    /// 🔗️ Takes over the runs of `other` without copying or sorting them again.
    pub fn append(&mut self, other: &Self) {
        self.runs.extend_from_slice(&other.runs);
    }

    /// ➖️ Indexes authored candidate lines `[at, low, high]` per axis as their own run.
    pub fn extend_lines(&mut self, lines: [Vec<[f64; 3]>; 2]) {
        self.runs.push(Arc::new(SnapRun { lines: lines.map(sorted), ..SnapRun::default() }));
    }

    fn object(&self, axis: usize, anchors: &[f64], tolerance: f64) -> Option<f64> {
        let mut best: Option<(f64, f64, f64)> = None;
        for &value in anchors {
            for line in self.runs.iter().flat_map(|run| neighbours(&run.lines[axis], value)) {
                let delta = line[0] - value;
                let cost = (delta.abs(), line[0], delta);
                if cost.0 <= tolerance && best.is_none_or(|best| (cost.0, cost.1) < (best.0, best.1)) {
                    best = Some(cost);
                }
            }
        }
        best.map(|best| best.2)
    }

    /// ⬅️ The box ending last at or before `limit` that overlaps `low..high` on the other axis.
    fn before(&self, axis: usize, limit: f64, low: f64, high: f64) -> Option<[f64; 4]> {
        let found = self.runs.iter().filter_map(|run| {
            let spans = &run.ends[axis];
            let at = spans.partition_point(|span| span[1] <= limit);
            spans[at.saturating_sub(SPACING_SCAN)..at].iter().rev().find(|span| overlaps(span, low, high)).copied()
        });
        found.reduce(|best, next| if (next[1], next[0]) > (best[1], best[0]) { next } else { best })
    }

    /// ➡️ The box starting first at or after `limit` that overlaps `low..high` on the other axis.
    fn after(&self, axis: usize, limit: f64, low: f64, high: f64) -> Option<[f64; 4]> {
        let found = self.runs.iter().filter_map(|run| {
            let spans = &run.starts[axis];
            let at = spans.partition_point(|span| span[0] < limit);
            spans[at..(at + SPACING_SCAN).min(spans.len())].iter().find(|span| overlaps(span, low, high)).copied()
        });
        found.reduce(|best, next| if (next[0], next[1]) < (best[0], best[1]) { next } else { best })
    }

    /// ↔️ Equal spacing along `axis` for the moving box `[x, y, width, height]`: centred between its neighbours, or
    /// continuing the gap of the two boxes before or after it. Returns the delta and the two equal gaps to show.
    fn spacing(&self, axis: usize, moving: [f64; 4], tolerance: f64) -> Option<(f64, [[f64; 4]; 2])> {
        let (start, size) = (moving[axis], moving[2 + axis]);
        let (low, high) = (moving[1 - axis], moving[1 - axis] + moving[3 - axis]);
        let before = self.before(axis, start + tolerance, low, high);
        let after = self.after(axis, start + size - tolerance, low, high);
        let mut best: Option<(f64, f64, [[f64; 4]; 2], [[f64; 2]; 2])> = None;
        let mut offer = |target: f64, first: ([f64; 4], f64, f64), second: ([f64; 4], f64, f64)| {
            let delta = target - start;
            if delta.abs() <= tolerance && best.is_none_or(|best| (delta.abs(), target) < (best.0.abs(), best.1)) {
                best = Some((delta, target, [first.0, second.0], [[first.1, first.2], [second.1, second.2]]));
            }
        };
        if let (Some(left), Some(right)) = (before, after) {
            if right[0] - left[1] >= size {
                let target = (left[1] + right[0] - size) / 2.0;
                offer(target, (left, left[1], target), (right, target + size, right[0]));
            }
        }
        if let Some(left) = before {
            if let Some(outer) = self.before(axis, left[0], low, high) {
                let gap = left[0] - outer[1];
                if gap > 0.0 {
                    offer(left[1] + gap, (outer, outer[1], left[0]), (left, left[1], left[1] + gap));
                }
            }
        }
        if let Some(right) = after {
            if let Some(outer) = self.after(axis, right[1], low, high) {
                let gap = outer[0] - right[1];
                if gap > 0.0 {
                    let target = right[0] - gap - size;
                    offer(target, (right, target + size, right[0]), (outer, right[1], outer[0]));
                }
            }
        }
        best.map(|(delta, _, boxes, gaps)| {
            let guides = [0, 1].map(|at| {
                let (from, to) = (low.max(boxes[at][2]), high.min(boxes[at][3]));
                let cross = if from < to { (from + to) / 2.0 } else { (low + high) / 2.0 };
                let [a, b] = gaps[at];
                if axis == 0 { [a, cross, b, cross] } else { [cross, a, cross, b] }
            });
            (delta, guides)
        })
    }

    /// 🧲️ Snaps `anchors` (the moving x positions, then the moving y positions): per axis the nearest candidate line
    /// within `tolerance_px` screen pixels at `zoom`, else the nearest grid line. Ties take the smaller line, then the
    /// earlier anchor.
    pub fn snap(&self, anchors: [&[f64]; 2], grid: Option<f64>, tolerance_px: f64, zoom: f64) -> Snap {
        self.snap_moving(anchors, None, grid, tolerance_px, zoom)
    }

    /// 🧲️ [`Self::snap`] for a moved box `[x, y, width, height]`: an axis without a candidate line takes equal
    /// spacing to its neighbours before the grid.
    pub fn snap_moving(&self, anchors: [&[f64]; 2], moving: Option<[f64; 4]>, grid: Option<f64>, tolerance_px: f64, zoom: f64) -> Snap {
        let tolerance = tolerance_px / zoom.max(1e-6);
        let mut result = Snap::default();
        if !tolerance.is_finite() || tolerance < 0.0 {
            return result;
        }
        let mut aligned = [false; 2];
        let mut spaced = Vec::new();
        for axis in 0..2 {
            if let Some(delta) = self.object(axis, anchors[axis], tolerance) {
                result.delta[axis] = delta;
                aligned[axis] = true;
            } else if let Some((delta, guides)) = moving.and_then(|moving| self.spacing(axis, moving, tolerance)) {
                result.delta[axis] = delta;
                spaced.extend(guides);
            } else if let Some(spacing) = grid.filter(|spacing| spacing.is_finite() && *spacing > 0.0) {
                result.delta[axis] = grid_delta(anchors[axis], spacing, tolerance).unwrap_or(0.0);
            }
        }
        for axis in 0..2 {
            if aligned[axis] {
                self.guides(axis, anchors, result.delta, &mut result.guides);
            }
        }
        result.guides.extend(spaced);
        result
    }

    fn guides(&self, axis: usize, anchors: [&[f64]; 2], delta: [f64; 2], guides: &mut Vec<[f64; 4]>) {
        let other = 1 - axis;
        let moved = anchors[other].iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], value| {
            [low.min(value + delta[other]), high.max(value + delta[other])]
        });
        let first = guides.len();
        for &value in anchors[axis] {
            let target = value + delta[axis];
            let lines = self.runs.iter().flat_map(|run| neighbours(&run.lines[axis], target)).filter(|line| (line[0] - target).abs() <= COINCIDENCE);
            let Some(line) = lines.copied().reduce(|kept, next| [kept[0], kept[1].min(next[1]), kept[2].max(next[2])]) else { continue };
            if guides[first..].iter().any(|guide| guide[axis] == line[0]) {
                continue;
            }
            let (low, high) = (line[1].min(moved[0]), line[2].max(moved[1]));
            guides.push(if axis == 0 { [line[0], low, line[0], high] } else { [low, line[0], high, line[0]] });
        }
    }
}

fn grid_delta(anchors: &[f64], spacing: f64, tolerance: f64) -> Option<f64> {
    let mut best: Option<(f64, f64, f64)> = None;
    for &value in anchors {
        let line = (value / spacing + 0.5).floor() * spacing;
        let delta = line - value;
        let cost = (delta.abs(), line, delta);
        if cost.0 <= tolerance && best.is_none_or(|best| (cost.0, cost.1) < (best.0, best.1)) {
            best = Some(cost);
        }
    }
    best.map(|best| best.2)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
