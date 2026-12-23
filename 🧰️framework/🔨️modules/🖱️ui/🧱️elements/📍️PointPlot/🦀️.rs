//! 📍️ The geometry, hit testing and editing law of a plot with draggable points, shared with `📐️geometry/🟦️.ts`.
//!
//! Points are `[x, y]` with strictly increasing `x`; `y` grows upwards. The `monotone` curve is the
//! [monotone cubic Hermite](https://en.wikipedia.org/wiki/Monotone_cubic_interpolation) with harmonic-mean inner slopes and
//! secant end slopes, flat outside the outer points.

/// 📍️ The extension id a host registers the plot under.
pub const POINT_PLOT_EXTENSION_ID: &str = "semio.ui.point-plot@1";
/// 🎯️ The pointer radius of one point, in pixels: a 24 px target.
pub const HIT_RADIUS: f64 = 12.0;
/// ⏫️ How many steps an arrow key moves with Shift.
pub const SHIFT_STEPS: f64 = 10.0;

pub type Point = [f64; 2];
pub type Segment = [Point; 4];

/// 🪡️ How the points are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Linear,
    Monotone,
}

/// 📦️ A pixel rectangle, `y` growing downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// 📐️ The domain and limits of one plot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotSpec {
    pub x: Point,
    pub y: Point,
    pub step: f64,
    pub interpolation: Interpolation,
    pub minimum_points: usize,
    pub maximum_points: usize,
}

/// ✏️ Points after an edit and the point selected afterwards.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotEdit {
    pub points: Vec<Point>,
    pub selected: usize,
}

fn snap(value: f64, origin: f64, step: f64) -> f64 {
    origin + ((value - origin) / step + 0.5).floor() * step
}

fn secant(from: Point, to: Point) -> f64 {
    (to[1] - from[1]) / (to[0] - from[0])
}

/// 📈️ The slope of the curve at every point.
pub fn slopes(points: &[Point]) -> Vec<f64> {
    (0..points.len())
        .map(|index| {
            let before = index.checked_sub(1).map(|previous| secant(points[previous], points[index]));
            let after = points.get(index + 1).map(|next| secant(points[index], *next));
            match (before, after) {
                (Some(before), Some(after)) if (before > 0.0 && after > 0.0) || (before < 0.0 && after < 0.0) => 2.0 * before * after / (before + after),
                (Some(_), Some(_)) => 0.0,
                (only, other) => only.or(other).unwrap_or(0.0),
            }
        })
        .collect()
}

/// 🪡️ The curve as one cubic Bézier per gap between neighbouring points, in domain coordinates.
pub fn segments(points: &[Point], interpolation: Interpolation) -> Vec<Segment> {
    let slopes = slopes(points);
    points
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let (start, end) = (pair[0], pair[1]);
            let third = (end[0] - start[0]) / 3.0;
            let (out, into) = match interpolation {
                Interpolation::Linear => (secant(start, end), secant(start, end)),
                Interpolation::Monotone => (slopes[index], slopes[index + 1]),
            };
            [start, [start[0] + third, start[1] + out * third], [end[0] - third, end[1] - into * third], end]
        })
        .collect()
}

/// 🔎️ The curve's value at `x`, not clamped to the domain; `0` for no points.
pub fn sample(points: &[Point], interpolation: Interpolation, x: f64) -> f64 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else { return 0.0 };
    if x <= first[0] {
        return first[1];
    }
    if x >= last[0] {
        return last[1];
    }
    let Some([start, out, into, end]) = segments(points, interpolation).into_iter().find(|segment| x <= segment[3][0]) else { return last[1] };
    let t = (x - start[0]) / (end[0] - start[0]);
    let u = 1.0 - t;
    u * u * u * start[1] + 3.0 * u * u * t * out[1] + 3.0 * u * t * t * into[1] + t * t * t * end[1]
}

impl PlotSpec {
    /// 🗺️ Domain coordinates to pixels inside `rect`.
    pub fn project(&self, rect: PlotRect, [x, y]: Point) -> Point {
        [rect.x + (x - self.x[0]) / (self.x[1] - self.x[0]) * rect.width, rect.y + rect.height - (y - self.y[0]) / (self.y[1] - self.y[0]) * rect.height]
    }

    /// 🧭️ Pixels to the nearest step of the domain.
    pub fn unproject(&self, rect: PlotRect, [px, py]: Point) -> Point {
        let x = self.x[0] + (px - rect.x) / rect.width.max(1.0) * (self.x[1] - self.x[0]);
        let y = self.y[0] + (rect.y + rect.height - py) / rect.height.max(1.0) * (self.y[1] - self.y[0]);
        [snap(x, self.x[0], self.step).max(self.x[0]).min(self.x[1]), snap(y, self.y[0], self.step).max(self.y[0]).min(self.y[1])]
    }

    /// 🎯️ The point under the pointer: the nearest within `radius`, the later of equals.
    pub fn hit(&self, rect: PlotRect, points: &[Point], pointer: Point, radius: f64) -> Option<usize> {
        let mut found = None;
        let mut nearest = radius * radius;
        for (index, point) in points.iter().enumerate() {
            let [px, py] = self.project(rect, *point);
            let distance = (px - pointer[0]).powi(2) + (py - pointer[1]).powi(2);
            if distance <= nearest {
                nearest = distance;
                found = Some(index);
            }
        }
        found
    }

    /// ✋️ Moves one point to `to`: `x` stays one step inside its neighbours, both stay inside the domain.
    pub fn moved(&self, points: &[Point], index: usize, to: Point) -> Vec<Point> {
        let mut next = points.to_vec();
        if index >= points.len() {
            return next;
        }
        let low = index.checked_sub(1).map_or(self.x[0], |previous| points[previous][0] + self.step);
        let high = points.get(index + 1).map_or(self.x[1], |following| following[0] - self.step);
        next[index] = [snap(to[0], self.x[0], self.step).max(low).min(high.max(low)), snap(to[1], self.y[0], self.step).max(self.y[0]).min(self.y[1])];
        next
    }

    /// ➕️ A new point at `at`, `None` when the plot is full or a point already holds that `x`.
    pub fn inserted(&self, points: &[Point], at: Point) -> Option<PlotEdit> {
        if points.len() >= self.maximum_points || points.iter().any(|point| (point[0] - at[0]).abs() < self.step) {
            return None;
        }
        let selected = points.iter().position(|point| point[0] > at[0]).unwrap_or(points.len());
        let mut next = points.to_vec();
        next.insert(selected, at);
        Some(PlotEdit { points: next, selected })
    }

    /// ➗️ A new point on the curve halfway to the right of `selected`, else halfway into the widest gap (the first of equals).
    pub fn added(&self, points: &[Point], selected: Option<usize>) -> Option<PlotEdit> {
        let width = |index: usize| points.get(index + 1).map(|next| next[0] - points[index][0]);
        let roomy = |index: usize| width(index).is_some_and(|width| width >= 2.0 * self.step);
        let mut gap = selected.filter(|index| roomy(*index));
        if gap.is_none() {
            for index in (0..points.len()).filter(|index| roomy(*index)) {
                if gap.is_none_or(|best| width(index) > width(best)) {
                    gap = Some(index);
                }
            }
        }
        let gap = gap?;
        let x = snap((points[gap][0] + points[gap + 1][0]) / 2.0, self.x[0], self.step);
        let y = snap(sample(points, self.interpolation, x), self.y[0], self.step).max(self.y[0]).min(self.y[1]);
        self.inserted(points, [x, y])
    }

    /// ➖️ The plot without one point.
    pub fn removed(&self, points: &[Point], index: usize) -> Option<PlotEdit> {
        if points.len() <= self.minimum_points || index >= points.len() {
            return None;
        }
        let mut next = points.to_vec();
        next.remove(index);
        let selected = index.min(next.len().saturating_sub(1));
        Some(PlotEdit { points: next, selected })
    }

    /// ⌨️ One key on the selected point, `None` for a key the plot does not take. `Tab` past either end is not taken, so focus
    /// leaves the plot. A key that changes nothing is still taken and returns the same points.
    pub fn key(&self, points: &[Point], selected: usize, key: &str, shift: bool) -> Option<PlotEdit> {
        if points.is_empty() {
            return None;
        }
        let current = selected.min(points.len() - 1);
        let stay = || PlotEdit { points: points.to_vec(), selected: current };
        if key == "Tab" {
            let next = if shift { current.checked_sub(1) } else { Some(current + 1).filter(|next| *next < points.len()) };
            return next.map(|selected| PlotEdit { points: points.to_vec(), selected });
        }
        let distance = self.step * if shift { SHIFT_STEPS } else { 1.0 };
        let offset = match key {
            "ArrowLeft" => Some([-distance, 0.0]),
            "ArrowRight" => Some([distance, 0.0]),
            "ArrowUp" => Some([0.0, distance]),
            "ArrowDown" => Some([0.0, -distance]),
            _ => None,
        };
        if let Some([dx, dy]) = offset {
            let [x, y] = points[current];
            let next = self.moved(points, current, [x + dx, y + dy]);
            return Some(if next[current] == [x, y] { stay() } else { PlotEdit { points: next, selected: current } });
        }
        match key {
            "Delete" | "Backspace" => Some(self.removed(points, current).unwrap_or_else(stay)),
            "+" | "=" | "Insert" => Some(self.added(points, Some(current)).unwrap_or_else(stay)),
            _ => None,
        }
    }
}

/// 🫧️ What a retained plot keeps between frames: the selected point, an open drag and the points it previews until the
/// producer publishes new ones.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlotState {
    pub selected: usize,
    draft: Vec<Point>,
    seen: Vec<Point>,
    drag: Option<(usize, bool)>,
}

impl PlotState {
    /// 👁️ The points to show: the draft while a drag is open or the publication it came from still stands.
    pub fn points<'a>(&'a self, published: &'a [Point]) -> &'a [Point] {
        if !self.draft.is_empty() && (self.drag.is_some() || self.seen == published) {
            &self.draft
        } else {
            published
        }
    }

    /// ✊️ Whether a drag is open.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// 👇️ A press: grabs the point under the pointer, else adds one there. `Some(points)` when the press added a point.
    pub fn press(&mut self, spec: &PlotSpec, rect: PlotRect, published: &[Point], pointer: Point) -> Option<Vec<Point>> {
        let mut points = self.points(published).to_vec();
        let (index, added) = match spec.hit(rect, &points, pointer, HIT_RADIUS) {
            Some(index) => (index, false),
            None => {
                let inside = pointer[0] >= rect.x && pointer[0] <= rect.x + rect.width && pointer[1] >= rect.y && pointer[1] <= rect.y + rect.height;
                let edit = inside.then(|| spec.inserted(&points, spec.unproject(rect, pointer))).flatten()?;
                points = edit.points;
                (edit.selected, true)
            }
        };
        self.selected = index;
        self.drag = Some((index, added));
        self.seen = published.to_vec();
        self.draft = points;
        added.then(|| self.draft.clone())
    }

    /// 🫳️ Moves the grabbed point; `Some(points)` when they changed.
    pub fn drag_to(&mut self, spec: &PlotSpec, rect: PlotRect, pointer: Point) -> Option<Vec<Point>> {
        let (index, _) = self.drag?;
        let next = spec.moved(&self.draft, index, spec.unproject(rect, pointer));
        if next == self.draft {
            return None;
        }
        self.draft = next;
        self.drag = Some((index, true));
        Some(self.draft.clone())
    }

    /// 👆️ Ends the drag; `Some(points)` when it changed them.
    pub fn release(&mut self) -> Option<Vec<Point>> {
        let (_, changed) = self.drag.take()?;
        if !changed {
            self.draft.clear();
        }
        changed.then(|| self.draft.clone())
    }

    /// 🧯️ Drops the drag and its preview.
    pub fn cancel(&mut self) {
        self.drag = None;
        self.draft.clear();
    }

    /// ⌨️ One key outside a drag: `None` when the plot does not take it, `Some(None)` when it changed no point.
    pub fn key(&mut self, spec: &PlotSpec, published: &[Point], key: &str, shift: bool) -> Option<Option<Vec<Point>>> {
        if self.drag.is_some() {
            return None;
        }
        let current = self.points(published).to_vec();
        let edit = spec.key(&current, self.selected, key, shift)?;
        self.selected = edit.selected;
        if edit.points == current {
            return Some(None);
        }
        self.seen = published.to_vec();
        self.draft = edit.points;
        Some(Some(self.draft.clone()))
    }
}

/// 🏷️ The name of one point from the producer's template.
pub fn point_label(template: &str, points: &[Point], index: usize) -> String {
    let [x, y] = points.get(index).copied().unwrap_or_default();
    template.replacen("{number}", &(index + 1).to_string(), 1).replacen("{count}", &points.len().to_string(), 1).replacen("{x}", &x.to_string(), 1).replacen("{y}", &y.to_string(), 1)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
