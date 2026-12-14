//! 🎯️ Zienkiewicz-Zhu recovered-stress error indicator and the global relative energy-norm error of triangular continuum meshes.

use super::*;
use semio_s_fem_elements2d::PlaneKind;
use semio_s_fem_formulation::d_matrix_plane_strain;
use semio_s_fem_formulation::d_matrix_plane_stress;

// #region 🔖️ZzError
/// 🎯️ One element's share of the Zienkiewicz-Zhu error: `eta` is the energy norm `sqrt(∫ (σ* − σh)ᵀ D⁻¹ (σ* − σh) t dA)` of the difference between the recovered and the computed stress, `energy` the element's `∫ σhᵀ D⁻¹ σh t dA`.
#[derive(Clone, Debug, PartialEq)]
pub struct ZzElementError {
    pub element_id: String,
    pub eta: f64,
    pub energy: f64,
}

/// 📈️ The error indicator of a whole result: per-element `ZzElementError`s, the summed `energy` (`U`), the summed squared `error_squared` (`Ση²`) and `relative_percent = 100 · sqrt(Ση² / (U + Ση²))`, the relative energy-norm error in percent. Energies are twice the strain energy; the ratio does not depend on that factor.
#[derive(Clone, Debug, PartialEq)]
pub struct ZzError {
    pub elements: Vec<ZzElementError>,
    pub energy: f64,
    pub error_squared: f64,
    pub relative_percent: f64,
}

fn compliance(view: &TriangleView) -> [f64; 3] {
    let d = match view.kind {
        PlaneKind::Stress => d_matrix_plane_stress(view.e, view.nu),
        PlaneKind::Strain => d_matrix_plane_strain(view.e, view.nu),
    };
    let (a, b, g) = (d.get(0, 0), d.get(0, 1), d.get(2, 2));
    let determinant = a * a - b * b;
    [a / determinant, -b / determinant, 1.0 / g]
}

fn energy_density(c: [f64; 3], s: [f64; 3]) -> f64 {
    c[0] * (s[0] * s[0] + s[1] * s[1]) + 2.0 * c[1] * s[0] * s[1] + c[2] * s[2] * s[2]
}

/// 🎯️ The Zienkiewicz-Zhu error of the triangular continuum elements (Tri3, Tri6) of `result`: the stress `σ*` recovered by `recover_triangle_nodal_stress` is interpolated linearly over each element and compared with the computed stress with the 3-point rule, exact for the quadratic integrand of both a Tri3 and a Tri6. Other elements contribute neither energy nor error.
pub fn zz_error(model: &AnalysisModel, result: &StaticResult) -> ZzError {
    let recovered = recover_triangle_nodal_stress(model, result);
    let node_slot = node_index_of(&model.nodes);
    let element_slot: HashMap<&str, usize> = model.elements.iter().enumerate().map(|(slot, element)| (element.id(), slot)).collect();
    let rule = triangle_rule(2);
    let mut elements = Vec::new();
    let (mut energy, mut error_squared) = (0.0, 0.0);
    for (element_id, element_result) in &result.elements {
        let ElementResult::Plane { gauss } = element_result else { continue };
        let Some(&slot) = element_slot.get(element_id.as_str()) else { continue };
        let element = &model.elements[slot];
        let Some(view) = triangle_view(element) else { continue };
        let node_ids = element.node_ids();
        let corner_stress: Vec<[f64; 3]> = node_ids.iter().take(3).filter_map(|id| recovered.get(id).copied()).collect();
        if corner_stress.len() != 3 || gauss.is_empty() {
            continue;
        }
        let positions = positions_of(&node_slot, &model.nodes, &node_ids[..3]);
        let double_area = 2.0 * triangle_area(&positions);
        let c = compliance(&view);
        let (mut element_energy, mut element_error) = (0.0, 0.0);
        for (k, (bary, weight)) in rule.iter().enumerate() {
            let g = &gauss[if view.order == 1 { 0 } else { k.min(gauss.len() - 1) }];
            let computed = [g.sxx, g.syy, g.sxy];
            let mut delta = [0.0; 3];
            for component in 0..3 {
                let star: f64 = (0..3).map(|corner| bary[corner] * corner_stress[corner][component]).sum();
                delta[component] = star - computed[component];
            }
            let scale = weight * double_area * view.thickness;
            element_energy += scale * energy_density(c, computed);
            element_error += scale * energy_density(c, delta);
        }
        energy += element_energy;
        error_squared += element_error;
        elements.push(ZzElementError { element_id: element_id.clone(), eta: element_error.max(0.0).sqrt(), energy: element_energy });
    }
    let total = energy + error_squared;
    let relative_percent = if total > 0.0 { 100.0 * (error_squared / total).sqrt() } else { 0.0 };
    ZzError { elements, energy, error_squared, relative_percent }
}
// #endregion 🔖️ZzError
