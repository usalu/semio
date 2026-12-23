//! 🔺️ Six-node quadratic triangle: allocation-free cell evaluation for the mounted route and the consistent equivalent nodal loads of area, edge and point loads.

use super::*;
use std::sync::OnceLock;

/// 🔢️ Nodes of a Tri6, ordered `[n0, n1, n2, n01, n12, n20]`.
pub const TRI6_NODES: usize = 6;

/// 🧭️ Corner, midside and corner node of the three edges of a Tri6: edge 0 runs `n0 → n1` through `n01`, edge 1 `n1 → n2` through `n12`, edge 2 `n2 → n0` through `n20`.
pub const TRI6_EDGES: [[usize; 3]; 3] = [[0, 3, 1], [1, 4, 2], [2, 5, 0]];

const STIFFNESS_RULE: [(f64, f64, f64); 3] = [(1.0 / 6.0, 1.0 / 6.0, 1.0 / 6.0), (2.0 / 3.0, 1.0 / 6.0, 1.0 / 6.0), (1.0 / 6.0, 2.0 / 3.0, 1.0 / 6.0)];

fn degree_five_rule() -> &'static [(f64, f64, f64)] {
    static RULE: OnceLock<Vec<(f64, f64, f64)>> = OnceLock::new();
    RULE.get_or_init(|| gauss_tri(7))
}

struct Tri6Point {
    values: [f64; TRI6_NODES],
    gradients: [[f64; 2]; TRI6_NODES],
    weight: f64,
}

fn tri6_point(positions: &[[f64; 3]], xi: f64, eta: f64, weight: f64) -> Option<Tri6Point> {
    if positions.len() != TRI6_NODES {
        return None;
    }
    let (values, derivatives) = shape_tri6(xi, eta);
    let (mut dx_dxi, mut dx_deta, mut dy_dxi, mut dy_deta) = (0.0, 0.0, 0.0, 0.0);
    for (position, derivative) in positions.iter().zip(derivatives.iter()) {
        dx_dxi += derivative[0] * position[0];
        dx_deta += derivative[1] * position[0];
        dy_dxi += derivative[0] * position[1];
        dy_deta += derivative[1] * position[1];
    }
    let determinant = dx_dxi * dy_deta - dx_deta * dy_dxi;
    if !determinant.is_finite() || determinant.abs() <= f64::EPSILON {
        return None;
    }
    let gradients = derivatives.map(|[dxi, deta]| [(dy_deta * dxi - dy_dxi * deta) / determinant, (-dx_deta * dxi + dx_dxi * deta) / determinant]);
    Some(Tri6Point { values, gradients, weight: weight * determinant })
}

fn strain_column([dx, dy]: [f64; 2], axis: usize) -> [f64; 3] {
    if axis == 0 { [dx, 0.0, dy] } else { [0.0, dy, dx] }
}

impl Tri6Lst {
    fn coefficients(&self) -> (f64, f64, f64) {
        self.kind.coefficients(self.e, self.nu)
    }

    /// 🌡️ The loads `t·∫Bᵀ·[p, p, 0] dA` of the restrained thermal stress `p` over the stiffness rule.
    pub(super) fn thermal_load(&self, positions: &[[f64; 3]], stress: f64) -> Option<VecD> {
        let mut loads = VecD::zeros(12);
        for (xi, eta, weight) in STIFFNESS_RULE {
            let point = tri6_point(positions, xi, eta, weight)?;
            for (node, gradient) in point.gradients.iter().enumerate() {
                for axis in 0..2 {
                    loads.add_at(2 * node + axis, stress * gradient[axis] * point.weight.abs() * self.thickness);
                }
            }
        }
        Some(loads)
    }

    /// 🧮️ One stiffness cell `t·Σ wᵢ·detJᵢ·(Bᵀ D B)[row, column]` over the 3-point rule, exact for a straight-sided triangle; `None` for a degenerate or non-six-node triangle or an index outside the 12 DOFs.
    pub fn stiffness_cell(&self, positions: &[[f64; 3]], row: usize, column: usize) -> Option<f64> {
        if row >= 12 || column >= 12 {
            return None;
        }
        let (normal, coupling, shear) = self.coefficients();
        let mut value = 0.0;
        for (xi, eta, weight) in STIFFNESS_RULE {
            let point = tri6_point(positions, xi, eta, weight)?;
            let left = strain_column(point.gradients[row / 2], row % 2);
            let right = strain_column(point.gradients[column / 2], column % 2);
            let stress = [normal * right[0] + coupling * right[1], coupling * right[0] + normal * right[1], shear * right[2]];
            value += (left[0] * stress[0] + left[1] * stress[1] + left[2] * stress[2]) * point.weight;
        }
        let value = value * self.thickness;
        value.is_finite().then_some(value)
    }

    /// 🏋️ One consistent mass cell `ρ·t·∫Nᵢ·Nⱼ dA` over the degree-5 rule; couples only equal directions.
    pub fn mass_cell(&self, positions: &[[f64; 3]], row: usize, column: usize) -> Option<f64> {
        if row >= 12 || column >= 12 {
            return None;
        }
        let mut value = 0.0;
        for &(xi, eta, weight) in degree_five_rule() {
            let point = tri6_point(positions, xi, eta, weight)?;
            if row % 2 == column % 2 {
                value += point.values[row / 2] * point.values[column / 2] * point.weight;
            }
        }
        let value = value * self.density * self.thickness;
        value.is_finite().then_some(value)
    }

    /// 🌀️ One initial-stress geometric stiffness cell `t·Σ w·detJ·(∇Nᵢ·σ·∇Nⱼ)` with `σ = D·ε(u)` at every point of the degree-5 rule (the linear stress times two linear gradients is cubic); `None` for a displacement that is not 12 finite values.
    pub fn geometric_cell(&self, positions: &[[f64; 3]], displacement: &[f64], row: usize, column: usize) -> Option<f64> {
        if row >= 12 || column >= 12 || displacement.len() != 12 || displacement.iter().any(|value| !value.is_finite()) {
            return None;
        }
        if row % 2 != column % 2 {
            return (positions.len() == TRI6_NODES).then_some(0.0);
        }
        let (normal, coupling, shear) = self.coefficients();
        let mut value = 0.0;
        for &(xi, eta, weight) in degree_five_rule() {
            let point = tri6_point(positions, xi, eta, weight)?;
            let mut strain = [0.0; 3];
            for (gradient, dofs) in point.gradients.iter().zip(displacement.chunks_exact(2)) {
                strain[0] += gradient[0] * dofs[0];
                strain[1] += gradient[1] * dofs[1];
                strain[2] += gradient[1] * dofs[0] + gradient[0] * dofs[1];
            }
            let stress = [normal * strain[0] + coupling * strain[1], coupling * strain[0] + normal * strain[1], shear * strain[2]];
            value += stress_gradient_product(point.gradients[row / 2], stress, point.gradients[column / 2]) * point.weight;
        }
        let value = value * self.thickness;
        value.is_finite().then_some(value)
    }

    /// 🌧️ One row of the consistent body load: `(ρ·t·g − pressure)·∫Nᵢ dA`, the pressure acting on the `y` rows only. For a straight-sided triangle the corners carry nothing and each midside node a third of the area.
    pub fn mounted_load_row(&self, positions: &[[f64; 3]], row: usize, pressure: f64, gravity: [f64; 2]) -> Option<f64> {
        if row >= 12 {
            return None;
        }
        let mut integral = 0.0;
        for &(xi, eta, weight) in degree_five_rule() {
            let point = tri6_point(positions, xi, eta, weight)?;
            integral += point.values[row / 2] * point.weight.abs();
        }
        let value = (self.density * self.thickness * gravity[row % 2] - if row % 2 == 1 { pressure } else { 0.0 }) * integral;
        value.is_finite().then_some(value)
    }

    /// 🌬️ Consistent nodal loads `∫Nᵢ·q dA` of a uniform area traction `q = [qx, qy]` (force per area), 12 values in element DOF order.
    pub fn area_load(positions: &[[f64; 3]], traction: [f64; 2]) -> Option<VecD> {
        let mut loads = VecD::zeros(12);
        for &(xi, eta, weight) in degree_five_rule() {
            let point = tri6_point(positions, xi, eta, weight)?;
            for node in 0..TRI6_NODES {
                for axis in 0..2 {
                    loads.add_at(2 * node + axis, point.values[node] * traction[axis] * point.weight.abs());
                }
            }
        }
        Some(loads)
    }

    /// 📏️ Consistent nodal loads `∫Nᵢ·q ds` of a traction varying linearly from `start` to `end` (force per length, global components) along `edge` (see [`TRI6_EDGES`]): a uniform traction gives `L/6` at the corners and `2L/3` at the midside node; the curved midside position is honoured by the line Jacobian.
    pub fn edge_load(positions: &[[f64; 3]], edge: usize, start: [f64; 2], end: [f64; 2]) -> Option<VecD> {
        if positions.len() != TRI6_NODES || edge >= 3 {
            return None;
        }
        let [a, m, b] = TRI6_EDGES[edge];
        let (pa, pm, pb) = (positions[a], positions[m], positions[b]);
        let gauss = 3.0f64.sqrt() / 5.0f64.sqrt() * 0.5;
        let samples = [(0.5 - gauss, 5.0 / 18.0), (0.5, 8.0 / 18.0), (0.5 + gauss, 5.0 / 18.0)];
        let mut loads = VecD::zeros(12);
        for (t, weight) in samples {
            let values = [(1.0 - t) * (1.0 - 2.0 * t), 4.0 * t * (1.0 - t), t * (2.0 * t - 1.0)];
            let slopes = [-3.0 + 4.0 * t, 4.0 - 8.0 * t, -1.0 + 4.0 * t];
            let tangent = [0, 1].map(|axis| slopes[0] * pa[axis] + slopes[1] * pm[axis] + slopes[2] * pb[axis]);
            let line = tangent[0].hypot(tangent[1]);
            if !line.is_finite() || line <= f64::EPSILON {
                return None;
            }
            let traction = [0, 1].map(|axis| (1.0 - t) * start[axis] + t * end[axis]);
            for (slot, node) in [a, m, b].into_iter().enumerate() {
                for axis in 0..2 {
                    loads.add_at(2 * node + axis, values[slot] * traction[axis] * line * weight);
                }
            }
        }
        Some(loads)
    }

    /// 📍️ Natural coordinates `(ξ, η)` of the physical point `at` by Newton iteration on the isoparametric map; `None` when the point lies outside the triangle (beyond `1e-9`) or the map is degenerate.
    pub fn natural_coordinates(positions: &[[f64; 3]], at: [f64; 2]) -> Option<[f64; 2]> {
        let mut natural = [1.0 / 3.0, 1.0 / 3.0];
        for _ in 0..50 {
            let (values, derivatives) = shape_tri6(natural[0], natural[1]);
            let mut residual = [-at[0], -at[1]];
            let (mut a, mut b, mut c, mut d) = (0.0, 0.0, 0.0, 0.0);
            for ((position, value), derivative) in positions.iter().zip(values).zip(derivatives) {
                residual[0] += value * position[0];
                residual[1] += value * position[1];
                a += derivative[0] * position[0];
                b += derivative[1] * position[0];
                c += derivative[0] * position[1];
                d += derivative[1] * position[1];
            }
            let determinant = a * d - b * c;
            if !determinant.is_finite() || determinant.abs() <= f64::EPSILON {
                return None;
            }
            let step = [(d * residual[0] - b * residual[1]) / determinant, (-c * residual[0] + a * residual[1]) / determinant];
            natural = [natural[0] - step[0], natural[1] - step[1]];
            if step[0].abs().max(step[1].abs()) < 1e-14 {
                break;
            }
        }
        let tolerance = 1e-9;
        (natural[0] >= -tolerance && natural[1] >= -tolerance && natural[0] + natural[1] <= 1.0 + tolerance).then_some(natural)
    }

    /// 🎯️ Consistent nodal loads `Nᵢ(at)·F` of a point force `F` applied inside the triangle at the physical point `at`; `None` when `at` is outside.
    pub fn point_load(positions: &[[f64; 3]], at: [f64; 2], force: [f64; 2]) -> Option<VecD> {
        if positions.len() != TRI6_NODES {
            return None;
        }
        let [xi, eta] = Self::natural_coordinates(positions, at)?;
        let (values, _) = shape_tri6(xi, eta);
        let mut loads = VecD::zeros(12);
        for node in 0..TRI6_NODES {
            for axis in 0..2 {
                loads.add_at(2 * node + axis, values[node] * force[axis]);
            }
        }
        Some(loads)
    }
}
