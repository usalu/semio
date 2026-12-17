//! 🔟️ The ten-node quadratic tetrahedron `Tet10`: isoparametric stiffness, consistent mass, geometric stiffness, thermal loads and stress recovery, allocation-free cells for the mounted route and the consistent equivalent loads of face and point loads. <https://en.wikipedia.org/wiki/Types_of_finite_elements>

use super::*;
use semio_s_fem_formulation::gauss_tet;
use semio_s_fem_formulation::shape_tet10;
use semio_s_fem_formulation::shape_tri6;
use std::sync::OnceLock;

/// 🔢️ Nodes of a Tet10, ordered `[n0, n1, n2, n3, n01, n12, n20, n03, n13, n23]`.
pub const TET10_NODES: usize = 10;

/// 🧭️ The corner pair of each midside node `4 + i`: edge `i` of `[0-1, 1-2, 2-0, 0-3, 1-3, 2-3]`.
pub const TET10_EDGES: [[usize; 2]; 6] = [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]];

/// 📐️ Element degrees of freedom: three translations at each of the ten nodes.
const DOFS: usize = 30;

fn stiffness_rule() -> &'static [(f64, f64, f64, f64)] {
    static RULE: OnceLock<Vec<(f64, f64, f64, f64)>> = OnceLock::new();
    RULE.get_or_init(|| gauss_tet(4))
}

fn degree_five_rule() -> &'static [(f64, f64, f64, f64)] {
    static RULE: OnceLock<Vec<(f64, f64, f64, f64)>> = OnceLock::new();
    RULE.get_or_init(|| gauss_tet(14))
}

struct Tet10Point {
    values: [f64; TET10_NODES],
    gradients: [[f64; 3]; TET10_NODES],
    weight: f64,
}

fn invert3(m: [[f64; 3]; 3]) -> Option<([[f64; 3]; 3], f64)> {
    let adjugate = [
        [m[1][1] * m[2][2] - m[1][2] * m[2][1], m[0][2] * m[2][1] - m[0][1] * m[2][2], m[0][1] * m[1][2] - m[0][2] * m[1][1]],
        [m[1][2] * m[2][0] - m[1][0] * m[2][2], m[0][0] * m[2][2] - m[0][2] * m[2][0], m[0][2] * m[1][0] - m[0][0] * m[1][2]],
        [m[1][0] * m[2][1] - m[1][1] * m[2][0], m[0][1] * m[2][0] - m[0][0] * m[2][1], m[0][0] * m[1][1] - m[0][1] * m[1][0]],
    ];
    let determinant = m[0][0] * adjugate[0][0] + m[0][1] * adjugate[1][0] + m[0][2] * adjugate[2][0];
    (determinant.is_finite() && determinant.abs() > f64::EPSILON).then(|| (adjugate.map(|row| row.map(|value| value / determinant)), determinant))
}

fn jacobian(positions: &[[f64; 3]], derivatives: &[[f64; 3]; TET10_NODES]) -> [[f64; 3]; 3] {
    let mut j = [[0.0; 3]; 3];
    for (position, derivative) in positions.iter().zip(derivatives) {
        for a in 0..3 {
            for b in 0..3 {
                j[a][b] += derivative[a] * position[b];
            }
        }
    }
    j
}

fn tet10_point(positions: &[[f64; 3]], (xi, eta, zeta, weight): (f64, f64, f64, f64)) -> Option<Tet10Point> {
    if positions.len() != TET10_NODES {
        return None;
    }
    let (values, derivatives) = shape_tet10(xi, eta, zeta);
    let (inverse, determinant) = invert3(jacobian(positions, &derivatives))?;
    let gradients = derivatives.map(|d| std::array::from_fn(|axis| inverse[axis][0] * d[0] + inverse[axis][1] * d[1] + inverse[axis][2] * d[2]));
    Some(Tet10Point { values, gradients, weight: weight * determinant.abs() })
}

fn stress_gradient_product(left: [f64; 3], stress: [f64; 6], right: [f64; 3]) -> f64 {
    let [sxx, syy, szz, sxy, syz, sxz] = stress;
    left[0] * (sxx * right[0] + sxy * right[1] + sxz * right[2]) + left[1] * (sxy * right[0] + syy * right[1] + syz * right[2]) + left[2] * (sxz * right[0] + syz * right[1] + szz * right[2])
}

fn midside(a: usize, b: usize) -> Option<usize> {
    TET10_EDGES.iter().position(|edge| (edge[0] == a && edge[1] == b) || (edge[0] == b && edge[1] == a)).map(|slot| 4 + slot)
}

/// 🔟️ Ten-node quadratic tetrahedron, DOFs `[Tx,Ty,Tz]` per node: node order `[n0, n1, n2, n3, n01, n12, n20, n03, n13, n23]` (the VTK quadratic tetrahedron). Stiffness and thermal loads use the exact 4-point rule of a straight-sided element, mass and geometric stiffness the positive 14-point degree-5 rule.
pub struct Tet10 {
    pub id: String,
    pub nodes: [String; TET10_NODES],
    pub e: f64,
    pub nu: f64,
    pub density: f64,
}

impl Tet10 {
    fn stress_at(&self, point: &Tet10Point, displacement: &[f64]) -> [f64; 6] {
        let mut strain = [0.0; 6];
        for (gradient, dofs) in point.gradients.iter().zip(displacement.chunks_exact(3)) {
            strain[0] += gradient[0] * dofs[0];
            strain[1] += gradient[1] * dofs[1];
            strain[2] += gradient[2] * dofs[2];
            strain[3] += gradient[1] * dofs[0] + gradient[0] * dofs[1];
            strain[4] += gradient[2] * dofs[1] + gradient[1] * dofs[2];
            strain[5] += gradient[2] * dofs[0] + gradient[0] * dofs[2];
        }
        let scale = self.e / ((1.0 + self.nu) * (1.0 - 2.0 * self.nu));
        let (normal, coupling, shear) = (scale * (1.0 - self.nu), scale * self.nu, scale * (1.0 - 2.0 * self.nu) / 2.0);
        [
            normal * strain[0] + coupling * (strain[1] + strain[2]),
            normal * strain[1] + coupling * (strain[0] + strain[2]),
            normal * strain[2] + coupling * (strain[0] + strain[1]),
            shear * strain[3],
            shear * strain[4],
            shear * strain[5],
        ]
    }

    fn solid_stress(stress: [f64; 6]) -> SolidStress {
        let [sxx, syy, szz, sxy, syz, sxz] = stress;
        SolidStress { sxx, syy, szz, sxy, syz, sxz, von_mises: von_mises_solid(sxx, syy, szz, sxy, syz, sxz) }
    }

    /// 🧮️ One stiffness cell `Σ wᵢ·detJᵢ·(Bᵀ D B)[row, column]` over the 4-point rule, exact for a straight-sided tetrahedron; `None` for a degenerate or non-ten-node tetrahedron or an index outside the 30 DOFs.
    pub fn stiffness_cell(&self, positions: &[[f64; 3]], row: usize, column: usize) -> Option<f64> {
        if row >= DOFS || column >= DOFS {
            return None;
        }
        let mut value = 0.0;
        for &point in stiffness_rule() {
            let point = tet10_point(positions, point)?;
            let left = solid_b_column(point.gradients[row / 3], row % 3);
            let right = solid_b_column(point.gradients[column / 3], column % 3);
            value += solid_constitutive_bilinear(self.e, self.nu, left, right) * point.weight;
        }
        value.is_finite().then_some(value)
    }

    /// 🏋️ One consistent mass cell `ρ·∫Nᵢ·Nⱼ dV` over the degree-5 rule (the integrand is degree 4); couples only equal directions.
    pub fn mass_cell(&self, positions: &[[f64; 3]], row: usize, column: usize) -> Option<f64> {
        if row >= DOFS || column >= DOFS {
            return None;
        }
        let mut value = 0.0;
        for &point in degree_five_rule() {
            let point = tet10_point(positions, point)?;
            if row % 3 == column % 3 {
                value += point.values[row / 3] * point.values[column / 3] * point.weight;
            }
        }
        let value = value * self.density;
        value.is_finite().then_some(value)
    }

    /// 🌀️ One initial-stress geometric stiffness cell `Σ w·detJ·(∇Nᵢ·σ·∇Nⱼ)` with `σ = D·ε(u)` at every point of the degree-5 rule (the linear stress times two linear gradients is cubic); `None` for a displacement that is not 30 finite values.
    pub fn geometric_cell(&self, positions: &[[f64; 3]], displacement: &[f64], row: usize, column: usize) -> Option<f64> {
        if row >= DOFS || column >= DOFS || displacement.len() != DOFS || displacement.iter().any(|value| !value.is_finite()) {
            return None;
        }
        if row % 3 != column % 3 {
            return (positions.len() == TET10_NODES).then_some(0.0);
        }
        let mut value = 0.0;
        for &point in degree_five_rule() {
            let point = tet10_point(positions, point)?;
            let stress = self.stress_at(&point, displacement);
            value += stress_gradient_product(point.gradients[row / 3], stress, point.gradients[column / 3]) * point.weight;
        }
        value.is_finite().then_some(value)
    }

    /// 🌡️ One allocation-free row of the thermal load `∫Bᵀ·D·ε₀ dV` of the free isotropic strain `strain = α·ΔT` over the 4-point rule of the stiffness.
    pub fn mounted_thermal_load_row(&self, positions: &[[f64; 3]], row: usize, strain: f64) -> Option<f64> {
        if row >= DOFS {
            return None;
        }
        let stress = thermal_normal_stress_solid(self.e, self.nu, strain);
        let mut value = 0.0;
        for &point in stiffness_rule() {
            let point = tet10_point(positions, point)?;
            value += point.gradients[row / 3][row % 3] * stress * point.weight;
        }
        value.is_finite().then_some(value)
    }

    /// 🌧️ One row of the consistent body load `ρ·g·∫Nᵢ dV`: the corners carry `-V/20` and each midside node `V/5` of a straight-sided element.
    pub fn mounted_load_row(&self, positions: &[[f64; 3]], row: usize, gravity: [f64; 3]) -> Option<f64> {
        if row >= DOFS {
            return None;
        }
        let mut integral = 0.0;
        for &point in degree_five_rule() {
            let point = tet10_point(positions, point)?;
            integral += point.values[row / 3] * point.weight;
        }
        let value = self.density * gravity[row % 3] * integral;
        value.is_finite().then_some(value)
    }

    /// 🪨️ The stress `[σxx, σyy, σzz, σxy, σyz, σxz]` at the four points of the 4-point rule (the points [`Tet10::recover`] reports), allocation-free; `None` for a degenerate tetrahedron.
    pub fn mounted_recover_stress(&self, positions: &[[f64; 3]], displacement: &[f64; DOFS]) -> Option<[SolidStress; 4]> {
        let points: Vec<Tet10Point> = stiffness_rule().iter().map(|&point| tet10_point(positions, point)).collect::<Option<_>>()?;
        Some(std::array::from_fn(|index| Self::solid_stress(self.stress_at(&points[index], displacement))))
    }

    /// 🌡️ [`Tet10::mounted_recover_stress`] with the free thermal strain `strain` removed from the total strain at each of the four points.
    pub fn mounted_recover_stress_thermal(&self, positions: &[[f64; 3]], displacement: &[f64; DOFS], strain: f64) -> Option<[SolidStress; 4]> {
        let thermal = thermal_normal_stress_solid(self.e, self.nu, strain);
        Some(self.mounted_recover_stress(positions, displacement)?.map(|stress| solid_stress_minus_thermal(stress, thermal)))
    }

    /// 🧭️ The volume `∫dV` of the (possibly curved) tetrahedron; `None` for a degenerate one.
    pub fn volume(positions: &[[f64; 3]]) -> Option<f64> {
        stiffness_rule().iter().map(|&point| tet10_point(positions, point).map(|point| point.weight)).sum()
    }

    /// 📍️ Natural coordinates `(ξ, η, ζ)` of the physical point `at` by Newton iteration on the isoparametric map; `None` when the point lies outside the tetrahedron (beyond `1e-9`) or the map is degenerate.
    pub fn natural_coordinates(positions: &[[f64; 3]], at: [f64; 3]) -> Option<[f64; 3]> {
        if positions.len() != TET10_NODES {
            return None;
        }
        let mut natural = [0.25; 3];
        for _ in 0..50 {
            let (values, derivatives) = shape_tet10(natural[0], natural[1], natural[2]);
            let mut residual = [-at[0], -at[1], -at[2]];
            for (value, position) in values.iter().zip(positions) {
                for axis in 0..3 {
                    residual[axis] += value * position[axis];
                }
            }
            let (inverse, _) = invert3(jacobian(positions, &derivatives))?;
            let step: [f64; 3] = std::array::from_fn(|a| (0..3).map(|b| inverse[b][a] * residual[b]).sum());
            natural = std::array::from_fn(|axis| natural[axis] - step[axis]);
            if step.iter().fold(0.0f64, |m, s| m.max(s.abs())) < 1e-14 {
                break;
            }
        }
        let tolerance = 1e-9;
        (natural.iter().all(|c| *c >= -tolerance) && natural.iter().sum::<f64>() <= 1.0 + tolerance).then_some(natural)
    }

    /// 🎯️ Consistent nodal loads `Nᵢ(at)·F` of a point force `F` applied inside the tetrahedron at the physical point `at`; 30 values in element DOF order, `None` when `at` is outside.
    pub fn point_load(positions: &[[f64; 3]], at: [f64; 3], force: [f64; 3]) -> Option<VecD> {
        let [xi, eta, zeta] = Self::natural_coordinates(positions, at)?;
        let (values, _) = shape_tet10(xi, eta, zeta);
        let mut loads = VecD::zeros(DOFS);
        for node in 0..TET10_NODES {
            for axis in 0..3 {
                loads.add_at(3 * node + axis, values[node] * force[axis]);
            }
        }
        Some(loads)
    }

    /// 📏️ Consistent nodal loads `∫Nᵢ·t dA` of a uniform traction `t` (force per area, global components) over the face spanned by the corner nodes `face`, a six-node triangle through the corners and the element's own midside nodes: for a flat face the corners carry nothing and each midside node a third of `|A|·t`; 30 values in element DOF order, `None` for a degenerate face, an index outside 0..4 or repeated corners.
    pub fn face_load(positions: &[[f64; 3]], face: [usize; 3], traction: [f64; 3]) -> Option<VecD> {
        let [a, b, c] = face;
        if positions.len() != TET10_NODES || face.iter().any(|node| *node >= 4) || a == b || b == c || a == c {
            return None;
        }
        let nodes = [a, b, c, midside(a, b)?, midside(b, c)?, midside(c, a)?];
        let mut loads = VecD::zeros(DOFS);
        for (xi, eta, weight) in gauss_tri(7) {
            let (values, derivatives) = shape_tri6(xi, eta);
            let mut tangents = [[0.0; 3]; 2];
            for (slot, derivative) in derivatives.iter().enumerate() {
                for axis in 0..3 {
                    tangents[0][axis] += derivative[0] * positions[nodes[slot]][axis];
                    tangents[1][axis] += derivative[1] * positions[nodes[slot]][axis];
                }
            }
            let area = vec3d_length(vec3d_cross(tangents[0], tangents[1]));
            if !area.is_finite() || area <= f64::EPSILON {
                return None;
            }
            for (slot, node) in nodes.into_iter().enumerate() {
                for axis in 0..3 {
                    loads.add_at(3 * node + axis, values[slot] * traction[axis] * area * weight);
                }
            }
        }
        Some(loads)
    }
}

impl Element for Tet10 {
    fn close_mounted_string_step(&mut self) -> Option<usize> {
        semio_s_fem_model::close_mounted_strings(std::iter::once(&mut self.id).chain(self.nodes.iter_mut()))
    }

    fn mounted_next_string_bytes(&self) -> Option<usize> {
        semio_s_fem_model::mounted_string_bytes(std::iter::once(&self.id).chain(self.nodes.iter()))
    }

    fn mounted_strings_terminal_is_empty(&self) -> bool {
        self.mounted_next_string_bytes().is_none()
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn node_ids(&self) -> Vec<String> {
        self.nodes.to_vec()
    }

    fn mounted_node_id(&self, index: usize) -> Option<&str> {
        self.nodes.get(index).map(String::as_str)
    }

    fn mounted_node_id_count(&self) -> Option<usize> {
        Some(TET10_NODES)
    }

    fn dofs_per_node(&self) -> &[Dof] {
        const DOFS: [Dof; 3] = [Dof::Tx, Dof::Ty, Dof::Tz];
        &DOFS
    }

    fn stiffness_global(&self, ctx: &ElementContext) -> MatD {
        let d = d_matrix_solid(self.e, self.nu);
        let mut stiffness = MatD::zeros(DOFS, DOFS);
        for &point in stiffness_rule() {
            let point = tet10_point(&ctx.positions, point).expect("non-degenerate tet10");
            stiffness.add_triple_product(&solid_b_matrix(&point.gradients), &d, point.weight);
        }
        stiffness
    }

    fn mounted_stiffness_cell(&self, ctx: &ElementContext, row: usize, column: usize) -> Option<f64> {
        self.stiffness_cell(&ctx.positions, row, column)
    }

    fn mounted_mass_cell(&self, positions: &[[f64; 3]], row: usize, column: usize) -> Option<f64> {
        self.mass_cell(positions, row, column)
    }

    fn mounted_geometric_stiffness_cell(&self, ctx: &ElementContext, displacement: &[f64], row: usize, column: usize) -> Option<f64> {
        self.geometric_cell(&ctx.positions, displacement, row, column)
    }

    fn recover(&self, ctx: &ElementContext, u_elem: &VecD, _udl: Option<&MemberUdl>) -> ElementResult {
        let displacement: Vec<f64> = (0..DOFS).map(|index| u_elem.get(index)).collect();
        let gauss = stiffness_rule().iter().map(|&point| Self::solid_stress(self.stress_at(&tet10_point(&ctx.positions, point).expect("non-degenerate tet10"), &displacement))).collect();
        ElementResult::Solid { gauss }
    }

    fn thermal_nodal_loads(&self, ctx: &ElementContext, strain: f64) -> Option<VecD> {
        let mut loads = VecD::zeros(DOFS);
        for row in 0..DOFS {
            loads.add_at(row, self.mounted_thermal_load_row(&ctx.positions, row, strain)?);
        }
        Some(loads)
    }

    fn recover_thermal(&self, ctx: &ElementContext, u_elem: &VecD, udl: Option<&MemberUdl>, strain: f64) -> ElementResult {
        match self.recover(ctx, u_elem, udl) {
            ElementResult::Solid { gauss } => ElementResult::Solid { gauss: gauss.into_iter().map(|stress| solid_stress_minus_thermal(stress, thermal_normal_stress_solid(self.e, self.nu, strain))).collect() },
            other => other,
        }
    }

    fn mass(&self, ctx: &ElementContext) -> Option<MatD> {
        let mut mass = MatD::zeros(DOFS, DOFS);
        for &point in degree_five_rule() {
            let point = tet10_point(&ctx.positions, point)?;
            for i in 0..TET10_NODES {
                for j in 0..TET10_NODES {
                    let scalar = self.density * point.values[i] * point.values[j] * point.weight;
                    for axis in 0..3 {
                        mass.add_at(3 * i + axis, 3 * j + axis, scalar);
                    }
                }
            }
        }
        Some(mass)
    }

    fn geometric_stiffness(&self, ctx: &ElementContext, u_elem: &VecD) -> Option<MatD> {
        let displacement: Vec<f64> = (0..DOFS).map(|index| u_elem.get(index)).collect();
        let mut kg = MatD::zeros(DOFS, DOFS);
        for &point in degree_five_rule() {
            let point = tet10_point(&ctx.positions, point)?;
            let stress = self.stress_at(&point, &displacement);
            for i in 0..TET10_NODES {
                for j in 0..TET10_NODES {
                    let value = stress_gradient_product(point.gradients[i], stress, point.gradients[j]) * point.weight;
                    for axis in 0..3 {
                        kg.add_at(3 * i + axis, 3 * j + axis, value);
                    }
                }
            }
        }
        Some(kg)
    }
}
