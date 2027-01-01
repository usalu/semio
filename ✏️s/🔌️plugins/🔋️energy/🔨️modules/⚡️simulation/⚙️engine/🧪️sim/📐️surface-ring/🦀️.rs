//! 📐️ A bounded surface check over the simulation's retained model.

use super::*;

use semio_s_plugin_energy_engine_geometry::ContainmentCheck;

/// 📏️ One millimetre, matching the model's existing opening-to-host plane threshold.
const SURFACE_PLANE_TOLERANCE_M: f64 = 0.001;

#[derive(Clone, Debug, Default, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub(super) struct SurfaceRingCheck {
    pub(super) turns: usize,
    sum: [f64; 3],
    normal_length: f64,
    axis: usize,
    first: usize,
    second: usize,
    measured: Option<f64>,
    containment: ContainmentCheck,
}

pub(super) enum SurfaceRingStep { Pending, Refused, Measured(f64) }

impl SurfaceRingCheck {
    /// ➡️ Advances one vertex or projected edge pair on the same retained surface.
    pub(super) fn step(&mut self, ring: &[[f64; 3]]) -> SurfaceRingStep {
        if let Some(area) = self.measured { return SurfaceRingStep::Measured(area); }
        let n = ring.len();
        if n < 3 { return SurfaceRingStep::Refused; }
        let turn = self.turns;
        self.turns = self.turns.saturating_add(1);
        let relative = |index: usize| std::array::from_fn::<_, 3, _>(|axis| ring[index][axis] - ring[0][axis]);
        if turn < n {
            let a = relative(turn);
            let b = relative((turn + 1) % n);
            if a == b || !a.iter().chain(&b).all(|value| value.is_finite()) { return SurfaceRingStep::Refused; }
            self.sum[0] += a[1] * b[2] - a[2] * b[1];
            self.sum[1] += a[2] * b[0] - a[0] * b[2];
            self.sum[2] += a[0] * b[1] - a[1] * b[0];
            if self.turns == n {
                let [x, y, z] = self.sum;
                self.normal_length = x.hypot(y).hypot(z);
                if !self.normal_length.is_finite() || self.normal_length <= 2e-9 { return SurfaceRingStep::Refused; }
                self.axis = (0..3).max_by(|&a, &b| self.sum[a].abs().total_cmp(&self.sum[b].abs())).unwrap();
                self.second = 1;
            }
        } else if turn - n < n {
            let distance = relative(turn - n).into_iter().zip(self.sum).map(|(coordinate, normal)| coordinate * (normal / self.normal_length)).sum::<f64>();
            if !distance.is_finite() || distance.abs() > SURFACE_PLANE_TOLERANCE_M { return SurfaceRingStep::Refused; }
        } else {
            let project = |index| {
                let point = relative(index);
                [point[(self.axis + 1) % 3], point[(self.axis + 2) % 3]]
            };
            let (i, j) = (self.first, self.second);
            let (a, b, c, d) = (project(i), project((i + 1) % n), project(j), project((j + 1) % n));
            let clear = if j == i + 1 { adjacent_edges_clear(a, b, d) }
                else if i == 0 && j == n - 1 { adjacent_edges_clear(c, d, b) }
                else { separate_edges(a, b, c, d) };
            if !clear { return SurfaceRingStep::Refused; }
            self.second += 1;
            if self.second == n {
                self.first += 1;
                self.second = self.first + 1;
            }
            if self.first + 1 == n {
                let area = self.normal_length * 0.5;
                self.measured = Some(area);
                return SurfaceRingStep::Measured(area);
            }
        }
        SurfaceRingStep::Pending
    }

    pub(super) fn contains(&mut self, host: &[[f64; 3]], opening: &[[f64; 3]]) -> Option<bool> {
        self.containment.step(host, opening, self.axis)
    }
}

fn adjacent_edges_clear(a: [f64; 2], shared: [f64; 2], b: [f64; 2]) -> bool {
    if side(a, shared, b).is_some() { return true; }
    let x = (a[0] - shared[0]) * (b[0] - shared[0]);
    let y = (a[1] - shared[1]) * (b[1] - shared[1]);
    let magnitude = x.abs() + y.abs();
    magnitude.is_finite() && magnitude >= f64::MIN_POSITIVE && x + y < -4.0 * f64::EPSILON * magnitude
}

fn separate_edges(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    if (0..2).any(|axis| a[axis].max(b[axis]) < c[axis].min(d[axis]) || c[axis].max(d[axis]) < a[axis].min(b[axis])) {
        return true;
    }
    same_side(side(a, b, c), side(a, b, d)) || same_side(side(c, d, a), side(c, d, b))
}

fn same_side(a: Option<bool>, b: Option<bool>) -> bool { a.is_some() && a == b }

fn side(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<bool> {
    let left = (a[0] - c[0]) * (b[1] - c[1]);
    let right = (a[1] - c[1]) * (b[0] - c[0]);
    let determinant = left - right;
    let magnitude = left.abs() + right.abs();
    (determinant.is_finite() && magnitude.is_finite() && magnitude >= f64::MIN_POSITIVE
        && determinant.abs() > (3.0 + 16.0 * f64::EPSILON) * f64::EPSILON * magnitude).then_some(determinant > 0.0)
}

#[cfg(test)]
#[test]
fn edge_validation_does_not_restart_when_the_progress_count_saturates() {
    let ring = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let mut check = SurfaceRingCheck { turns: usize::MAX, normal_length: 1.0, axis: 2, second: 1, ..SurfaceRingCheck::default() };
    assert!(matches!(check.step(&ring), SurfaceRingStep::Pending));
    assert_eq!((check.turns, check.first, check.second), (usize::MAX, 0, 2));
}
