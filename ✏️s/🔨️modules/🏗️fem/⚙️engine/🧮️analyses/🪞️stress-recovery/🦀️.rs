//! 🪞️ Element measures and the area-weighted nodal recovery of in-plane stress for triangles.

use super::*;
use semio_s_fem_elements2d::PlaneKind;
use semio_s_fem_formulation::gauss_tri;

// #region 🔖️Measure
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn triangle_area(p: &[[f64; 3]]) -> f64 {
    let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
}

fn tetrahedron_volume(p: [[f64; 3]; 4]) -> f64 {
    let c = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    let d = sub(p[3], p[0]);
    (c[0] * d[0] + c[1] * d[1] + c[2] * d[2]).abs() / 6.0
}

/// 📏️ The area of a planar or shell element, the volume of a solid, from its corner `positions` in the element's own node order; `None` for elements without a measure.
pub(super) fn element_measure(element: &Elements, positions: &[[f64; 3]]) -> Option<f64> {
    match element {
        Elements::Tri3Cst(_) | Elements::Tri6Lst(_) | Elements::ShellFacet3(_) | Elements::PlateDkt(_) => Some(triangle_area(positions)),
        Elements::Quad4(_) | Elements::Quad8(_) => Some(triangle_area(&[positions[0], positions[1], positions[2]]) + triangle_area(&[positions[0], positions[2], positions[3]])),
        Elements::Tet4(_) => Some(tetrahedron_volume([positions[0], positions[1], positions[2], positions[3]])),
        Elements::Hex8(_) => Some([[0, 1, 2, 6], [0, 2, 3, 6], [0, 3, 7, 6], [0, 7, 4, 6], [0, 4, 5, 6], [0, 5, 1, 6]].iter().map(|t| tetrahedron_volume([positions[t[0]], positions[t[1]], positions[t[2]], positions[t[3]]])).sum()),
        _ => None,
    }
}
// #endregion 🔖️Measure

// #region 🔖️Triangles
/// 🔺️ The material, thickness and interpolation order of a triangular plane-continuum element.
#[derive(Clone, Copy, Debug)]
pub(super) struct TriangleView {
    pub kind: PlaneKind,
    pub e: f64,
    pub nu: f64,
    pub thickness: f64,
    pub order: usize,
}

pub(super) fn triangle_view(element: &Elements) -> Option<TriangleView> {
    match element {
        Elements::Tri3Cst(t) => Some(TriangleView { kind: t.kind, e: t.e, nu: t.nu, thickness: t.thickness, order: 1 }),
        Elements::Tri6Lst(t) => Some(TriangleView { kind: t.kind, e: t.e, nu: t.nu, thickness: t.thickness, order: 2 }),
        _ => None,
    }
}

/// 🧱️ The element's Gauss rule barycentric rows `[L1, L2, L3]` and weights, the rule `recover` evaluated its stresses at.
pub(super) fn triangle_rule(order: usize) -> Vec<([f64; 3], f64)> {
    let rule = gauss_tri(if order == 1 { 1 } else { 3 });
    rule.into_iter().map(|(xi, eta, w)| ([1.0 - xi - eta, xi, eta], w)).collect()
}

fn invert3(a: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0]) + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if det.abs() < 1e-14 {
        return None;
    }
    let c = |r0: usize, c0: usize, r1: usize, c1: usize| a[r0][c0] * a[r1][c1] - a[r0][c1] * a[r1][c0];
    Some([
        [c(1, 1, 2, 2) / det, -c(0, 1, 2, 2) / det, c(0, 1, 1, 2) / det],
        [-c(1, 0, 2, 2) / det, c(0, 0, 2, 2) / det, -c(0, 0, 1, 2) / det],
        [c(1, 0, 2, 1) / det, -c(0, 0, 2, 1) / det, c(0, 0, 1, 1) / det],
    ])
}

/// 📐️ The in-plane stress `[σxx, σyy, σxy]` at the three corners of a triangle: the constant of a Tri3, and for a Tri6 the linear field its three Gauss stresses determine, extrapolated to the corners.
pub(super) fn triangle_corner_stress(gauss: &[PlaneStress], order: usize) -> [[f64; 3]; 3] {
    let stress = |g: &PlaneStress| [g.sxx, g.syy, g.sxy];
    if order == 1 || gauss.len() != 3 {
        let mean = gauss.iter().fold([0.0; 3], |acc, g| { let s = stress(g); [acc[0] + s[0], acc[1] + s[1], acc[2] + s[2]] });
        let n = gauss.len().max(1) as f64;
        return [[mean[0] / n, mean[1] / n, mean[2] / n]; 3];
    }
    let rule = triangle_rule(order);
    let at = invert3([rule[0].0, rule[1].0, rule[2].0]);
    let Some(inverse) = at else {
        return [[0.0; 3]; 3];
    };
    let mut corners = [[0.0; 3]; 3];
    for corner in 0..3 {
        for component in 0..3 {
            corners[corner][component] = (0..3).map(|k| inverse[corner][k] * stress(&gauss[k])[component]).sum();
        }
    }
    corners
}

/// 🧲️ Area-weighted nodal recovery of the in-plane stress `[σxx, σyy, σxy]` of the triangular continuum elements: every element contributes its corner stresses (a Tri3 its constant, a Tri6 its linear field extrapolated to the corners) to its three corner nodes weighted by its area, so the recovered field is continuous and a Tri6 mesh keeps the second-order accuracy of its stress; midside nodes are not recovered.
pub fn recover_triangle_nodal_stress(model: &AnalysisModel, result: &StaticResult) -> HashMap<String, [f64; 3]> {
    let node_slot = node_index_of(&model.nodes);
    let element_slot: HashMap<&str, usize> = model.elements.iter().enumerate().map(|(slot, element)| (element.id(), slot)).collect();
    let mut sums: HashMap<String, ([f64; 3], f64)> = HashMap::new();
    for (element_id, element_result) in &result.elements {
        let ElementResult::Plane { gauss } = element_result else { continue };
        let Some(&slot) = element_slot.get(element_id.as_str()) else { continue };
        let element = &model.elements[slot];
        let Some(view) = triangle_view(element) else { continue };
        let node_ids = element.node_ids();
        let area = triangle_area(&positions_of(&node_slot, &model.nodes, &node_ids[..3]));
        let corners = triangle_corner_stress(gauss, view.order);
        for (node_id, stress) in node_ids.iter().take(3).zip(corners) {
            let entry = sums.entry(node_id.clone()).or_insert(([0.0; 3], 0.0));
            for component in 0..3 {
                entry.0[component] += area * stress[component];
            }
            entry.1 += area;
        }
    }
    sums.into_iter().map(|(node_id, (sum, weight))| (node_id, [sum[0] / weight, sum[1] / weight, sum[2] / weight])).collect()
}
// #endregion 🔖️Triangles
