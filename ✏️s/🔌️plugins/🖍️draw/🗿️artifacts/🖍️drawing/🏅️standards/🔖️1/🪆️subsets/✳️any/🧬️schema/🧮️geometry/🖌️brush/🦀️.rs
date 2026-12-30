//! 🖌️ Variable-width brush strokes: samples with a radius each, outlined as one closed ring with round joins and caps.

use semio_s_artifact_draw_drawing_model::PathSegment;

/// 🧱️ Stored samples after which the minimum sample spacing doubles; no sample is ever refused.
pub const BRUSH_NODE_CAPACITY: usize = 2048;
const CAP_STEPS: usize = 8;
const JOIN_ANGLE: f64 = std::f64::consts::PI / 8.0;

/// 🎚️ The local parameters of a brush stroke: diameter in world units, smoothing and speed thinning in `0..=1`.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::RetireOwned)]
pub struct BrushOptions {
    pub size: f64,
    pub smoothing: f64,
    pub thinning: f64,
}

/// ✍️ One stroke as `[x, y, radius]` nodes; one sample costs constant work.
#[derive(Clone, Debug, PartialEq)]
pub struct BrushStroke {
    options: BrushOptions,
    pixel: f64,
    nodes: Vec<[f64; 3]>,
    raw: [f64; 2],
    pending_radius: Option<f64>,
}

impl BrushStroke {
    /// 🚀️ An empty stroke; `pixel` is one screen pixel in world units.
    pub fn new(options: BrushOptions, pixel: f64) -> Self {
        Self { options, pixel: if pixel.is_finite() && pixel > 0.0 { pixel } else { 0.0 }, nodes: Vec::new(), raw: [0.0, 0.0], pending_radius: None }
    }

    /// 📍️ The stored nodes.
    pub fn nodes(&self) -> &[[f64; 3]] { &self.nodes }

    /// ➕️ Records one sample: pen `pressure` sets the width, without it the pointer speed thins the stroke.
    pub fn push(&mut self, point: [f64; 2], pressure: Option<f64>) {
        if !point.iter().all(|value| value.is_finite()) { return; }
        let half = self.options.size / 2.0;
        let step = if self.nodes.is_empty() || self.pixel == 0.0 { 0.0 } else { (point[0] - self.raw[0]).hypot(point[1] - self.raw[1]) / (self.pixel * 24.0) };
        let target = match pressure {
            Some(pressure) if pressure.is_finite() => half * (0.15 + 0.85 * pressure.clamp(0.0, 1.0)),
            _ => half * (1.0 - self.options.thinning * step.min(1.0)).max(0.15),
        };
        self.raw = point;
        let Some(&[x, y, radius]) = self.nodes.last() else {
            self.nodes.push([point[0], point[1], target]);
            return;
        };
        if point == [x, y] && pressure.is_some_and(f64::is_finite) {
            self.nodes.last_mut().unwrap()[2] = radius.max(target);
            self.pending_radius = None;
            return;
        }
        let follow = 1.0 - 0.8 * self.options.smoothing.clamp(0.0, 1.0);
        let next = [x + (point[0] - x) * follow, y + (point[1] - y) * follow, radius + (target - radius) * follow];
        let spacing = self.pixel * f64::from(1_u32 << (self.nodes.len() / BRUSH_NODE_CAPACITY).min(30));
        let moved = (next[0] - x).hypot(next[1] - y);
        if moved > 0.0 && moved >= spacing {
            self.nodes.push(next);
            self.pending_radius = None;
        } else {
            self.pending_radius = pressure.filter(|value| value.is_finite()).map(|_| next[2]);
        }
    }

    /// 🏁️ Ends the stroke exactly at the release point with the width it had there.
    pub fn end(&mut self, point: [f64; 2]) {
        let Some(&[x, y, radius]) = self.nodes.last() else { return };
        if point.iter().all(|value| value.is_finite()) && (point[0] - x).hypot(point[1] - y) > 0.0 { self.nodes.push([point[0], point[1], self.pending_radius.take().unwrap_or(radius)]); }
    }

    /// ⭕️ The closed outline: left side, end cap, right side backwards, start cap. Fill it with the nonzero rule.
    pub fn outline(&self) -> Vec<[f64; 2]> {
        let at = |node: [f64; 3], angle: f64| [node[0] + node[2] * angle.cos(), node[1] + node[2] * angle.sin()];
        let arc = |ring: &mut Vec<[f64; 2]>, node: [f64; 3], from: f64, sweep: f64, steps: usize| ring.extend((0..=steps).map(|step| at(node, from + sweep * step as f64 / steps as f64)));
        let count = self.nodes.len();
        if count == 0 { return Vec::new(); }
        if count == 1 {
            let mut ring = Vec::new();
            arc(&mut ring, self.nodes[0], 0.0, std::f64::consts::TAU * (1.0 - 1.0 / (CAP_STEPS * 2) as f64), CAP_STEPS * 2 - 1);
            return ring;
        }
        let heading = |index: usize| (self.nodes[index + 1][1] - self.nodes[index][1]).atan2(self.nodes[index + 1][0] - self.nodes[index][0]);
        let turn = |from: f64, to: f64| (to - from + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        let quarter = std::f64::consts::FRAC_PI_2;
        let (mut left, mut right) = (Vec::with_capacity(count), Vec::with_capacity(count));
        for index in 0..count {
            let node = self.nodes[index];
            let incoming = heading(index.saturating_sub(1));
            let outgoing = heading(index.min(count - 2));
            let bend = turn(incoming, outgoing);
            for (side, ring) in [(quarter, &mut left), (-quarter, &mut right)] {
                if bend.abs() <= JOIN_ANGLE {
                    ring.push(at(node, incoming + bend / 2.0 + side));
                } else if bend * side < 0.0 {
                    arc(ring, node, incoming + side, bend, (bend.abs() / JOIN_ANGLE).ceil() as usize);
                } else {
                    ring.push(at(node, incoming + side));
                    ring.push(at(node, outgoing + side));
                }
            }
        }
        let mut ring = left;
        let end = heading(count - 2);
        ring.extend((1..CAP_STEPS).map(|step| at(self.nodes[count - 1], end + quarter - std::f64::consts::PI * step as f64 / CAP_STEPS as f64)));
        ring.extend(right.into_iter().rev());
        let start = heading(0);
        ring.extend((1..CAP_STEPS).map(|step| at(self.nodes[0], start - quarter - std::f64::consts::PI * step as f64 / CAP_STEPS as f64)));
        ring
    }

    /// 〰️ The outline fitted within `tolerance` to an ordinary closed path.
    pub fn segments(&self, tolerance: f64) -> Vec<PathSegment> {
        crate::fitting::fit_rings(&[self.outline()], tolerance)
    }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
