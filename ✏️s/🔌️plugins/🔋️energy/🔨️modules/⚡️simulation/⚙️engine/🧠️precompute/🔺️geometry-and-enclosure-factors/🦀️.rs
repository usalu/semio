//! 🔺️ Fenestration placement, polygon helpers and the gray-body enclosure radiation factors.

use super::*;

// #region 🔖️Geometry
/// 🧭️ Rotates a model-coordinate point about the vertical axis into world coordinates for a
/// building whose north axis is turned `north_axis_deg` clockwise from true north.
pub fn rotate(point: [f64; 3], north_axis_deg: f64) -> [f64; 3] {
    let angle = north_axis_deg.to_radians();
    let (sine, cosine) = (angle.sin(), angle.cos());
    [point[0] * cosine + point[1] * sine, -point[0] * sine + point[1] * cosine, point[2]]
}

/// 🪟️ Rectangle of a window on its host polygon: `count` windows share the host's horizontal
/// extent in equal bays, this one (`position`) centred in its bay, `sill_m` above the host's lowest
/// point, `area_m2 / height_m` wide. Vertices wind counter-clockwise seen from outside.
pub fn place_window(host: &[[f64; 3]], normal: [f64; 3], count: usize, position: usize, area_m2: f64, height_m: f64, sill_m: f64) -> Vec<[f64; 3]> {
    let Some(&origin) = host.first() else { return Vec::new() };
    let mut frame = geometry::ApertureBayFrame::new(origin, normal);
    for vertex in host { frame.include(*vertex); }
    frame.rectangle(count, position, area_m2, height_m, sill_m).to_vec()
}

/// 🔶️ THE aperture polygon — the single source of truth every placement of a window goes through
/// (the engine's [`Precompute::step_window`] and the epJSON exporter's `aperture_rectangle` both
/// call it, so the two can never drift again).
///
/// `own_vertices` is [`crate::model::Fenestration::vertices_m`] expressed in the SAME frame as
/// `host`: non-empty and the polygon IS the aperture, returned verbatim; empty and the rectangle is
/// derived from `area_m2`/`height_m`/`sill_m` in bay `index` of `count` exactly as before.
/// Callers that own scalar fallbacks (the exporter's `APERTURE_ASPECT`/`APERTURE_SILL_M`) resolve
/// them before calling, so this function never invents a dimension.
pub fn place_aperture(host: &[[f64; 3]], own_vertices: &[[f64; 3]], area_m2: f64, height_m: f64, sill_m: f64, index: usize, count: usize) -> Vec<[f64; 3]> {
    if !own_vertices.is_empty() {
        return own_vertices.to_vec();
    }
    place_window(host, polygon_normal(host), count, index, area_m2, height_m, sill_m)
}

/// 🔶️ The aperture polygon of `window` on its host `surface`, in model coordinates, placed in bay
/// `index` of `count` when the window carries no polygon of its own. See [`place_aperture`].
pub fn fenestration_polygon_in_bay(surface: &model::Surface, window: &model::Fenestration, index: usize, count: usize) -> Vec<[f64; 3]> {
    place_aperture(&surface.vertices_m, &window.vertices_m, window.area_m2, window.height_m, window.sill_height_m, index, count)
}

/// 🔶️ The aperture polygon of `window` on its host `surface`, in model coordinates, treating the
/// window as the sole occupant of its host.
///
/// This is the form a viewer reaches for when it already knows a surface hosts one window; a host
/// with several windows splits into bays, so render those through
/// [`model_fenestration_polygon`] (which finds the siblings for you) or
/// [`fenestration_polygon_in_bay`].
pub fn fenestration_polygon(surface: &model::Surface, window: &model::Fenestration) -> Vec<[f64; 3]> {
    fenestration_polygon_in_bay(surface, window, 0, 1)
}

/// 🔶️ The aperture polygon of `window` inside `model` — finds the host surface and the window's
/// bay among its siblings the same way the engine does, so a viewer draws exactly what the
/// simulation shades. Answers an empty polygon when the host surface is missing.
pub fn model_fenestration_polygon(model: &Model, window: &model::Fenestration) -> Vec<[f64; 3]> {
    let Some(host) = model.surfaces.iter().find(|surface| surface.id == window.surface_id) else {
        return Vec::new();
    };
    let mut count = 0;
    let mut index = 0;
    for sibling in model.fenestrations.iter().filter(|other| other.surface_id == window.surface_id) {
        if sibling.id == window.id { index = count; }
        count += 1;
    }
    count += model.doors.iter().filter(|door| door.surface_id == window.surface_id).count();
    fenestration_polygon_in_bay(host, window, index, count.max(1))
}

/// 🔲️ Approximate view factors and gray-body exchange factors of an enclosure.
///
/// A face sees every other face except itself, faces in its own plane (azimuth and tilt within
/// 10°) and — for floors — other floors; the raw area-weighted factors are then made reciprocal
/// and complete by alternating row normalization and symmetrization. The exchange factors come from
/// the partial-radiosity system `C_ij = A_i F_ji − δ_ij A_i/(1−ε_i)` (Hottel's script-F), so the net
/// long-wave flux into face `i` is `Σ_j σ 𝓕[i][j] (T_j⁴ − T_i⁴)`.
pub fn enclosure_factors(areas: &[f64], emissivities: &[f64], descriptors: &[(f64, f64, bool)]) -> Option<(Vec<f64>, Vec<f64>)> {
    let n = areas.len();
    let mut view = Vec::new();
    let mut exchange = Vec::new();
    let mut work = Vec::new();
    let mut inverse = Vec::new();
    if view.try_reserve_exact(n * n).is_err() || exchange.try_reserve_exact(n * n).is_err() || work.try_reserve_exact(n * n).is_err() || inverse.try_reserve_exact(n * n).is_err() {
        return None;
    }
    view.resize(n * n, 0.0);
    exchange.resize(n * n, 0.0);
    work.resize(n * n, 0.0);
    inverse.resize(n * n, 0.0);
    if n == 0 {
        return Some((view, exchange));
    }
    let sees = |i: usize, j: usize| {
        let (azimuth_i, tilt_i, floor_i) = descriptors[i];
        let (azimuth_j, tilt_j, floor_j) = descriptors[j];
        if i == j || (floor_i && floor_j) {
            return false;
        }
        let azimuth = (azimuth_i - azimuth_j).abs();
        floor_i || floor_j || (azimuth > 10.0 && azimuth < 350.0) || (tilt_i - tilt_j).abs() > 10.0
    };
    for i in 0..n {
        let seen: f64 = (0..n).filter(|&j| sees(i, j)).map(|j| areas[j]).sum();
        if seen > 0.0 {
            for j in 0..n {
                if sees(i, j) {
                    view[i * n + j] = areas[j] / seen;
                }
            }
        }
    }
    for i in 0..n {
        for j in 0..n {
            work[i * n + j] = view[i * n + j] * areas[i];
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            let mean = 0.5 * (work[i * n + j] + work[j * n + i]);
            work[i * n + j] = mean;
            work[j * n + i] = mean;
        }
    }
    if n > 3 {
        let mut previous = 10.0;
        for _ in 0..400 {
            for i in 0..n {
                let row: f64 = (0..n).map(|j| work[i * n + j]).sum();
                let coefficient = if row.abs() > 1e-10 { areas[i] / row } else { 1.0 };
                for j in 0..n {
                    work[i * n + j] *= coefficient;
                }
            }
            for i in 0..n {
                for j in i + 1..n {
                    let mean = 0.5 * (work[i * n + j] + work[j * n + i]);
                    work[i * n + j] = mean;
                    work[j * n + i] = mean;
                }
            }
            let mut sum = 0.0;
            for i in 0..n {
                for j in 0..n {
                    let value = if areas[i] > 0.0 { work[i * n + j] / areas[i] } else { 0.0 };
                    view[i * n + j] = if value.abs() < 1e-10 { 0.0 } else { value };
                    sum += view[i * n + j];
                }
            }
            let convergence = (sum - n as f64).abs();
            if (previous - convergence).abs() < 1e-5 || convergence <= 0.001 {
                break;
            }
            previous = convergence;
        }
    } else {
        for i in 0..n {
            for j in 0..n {
                view[i * n + j] = if areas[i] > 0.0 { work[i * n + j] / areas[i] } else { 0.0 };
            }
        }
    }
    let emissivity = |i: usize| emissivities[i].min(0.99999);
    let mut matrix = Vec::new();
    if matrix.try_reserve_exact(n * n).is_err() {
        return None;
    }
    matrix.resize(n * n, 0.0);
    for i in 0..n {
        for j in 0..n {
            matrix[i * n + j] = areas[i] * view[j * n + i];
        }
        matrix[i * n + i] -= areas[i] / (1.0 - emissivity(i));
    }
    if !num::invert_dense(&matrix, &mut inverse, &mut work, n) {
        return None;
    }
    for receiver in 0..n {
        let excitation = -emissivity(receiver) * areas[receiver] / (1.0 - emissivity(receiver));
        for sender in 0..n {
            let factor = emissivity(sender) / (1.0 - emissivity(sender));
            exchange[receiver * n + sender] = factor * (inverse[sender * n + receiver] * excitation - if receiver == sender { emissivity(sender) } else { 0.0 });
        }
    }
    Some((view, exchange))
}
/// 🔲️ Carroll participation factors `p_i = σ ε_i / (ε_i / F_i + 1 − ε_i)` with the mean-radiant
/// "view factors" `F_i = 1 / (1 − A_i F_i / Σ A_j F_j)` found by fixed-point iteration.
pub fn mean_radiant_participation(areas: &[f64], emissivities: &[f64]) -> Option<Vec<f64>> {
    let n = areas.len();
    let mut factors = Vec::new();
    if factors.try_reserve_exact(n).is_err() {
        return None;
    }
    factors.resize(n, 1.0);
    let mut weighted: f64 = areas.iter().sum();
    for _ in 0..100 {
        let total = weighted;
        weighted = 0.0;
        let mut change = 0.0;
        for i in 0..n {
            let previous = factors[i];
            factors[i] = 1.0 / (1.0 - areas[i] * factors[i] / total.max(1e-12));
            if !(0.0..=100.0).contains(&factors[i]) {
                factors[i] = 100.0;
            }
            change += (factors[i] - previous).abs();
            weighted += areas[i] * factors[i];
        }
        if change / (n.max(1) as f64) < 1e-4 {
            break;
        }
    }
    for i in 0..n {
        let emissivity = emissivities[i];
        factors[i] = units::STEFAN_BOLTZMANN * emissivity / (emissivity / factors[i] + 1.0 - emissivity);
    }
    Some(factors)
}
// #endregion 🔖️Geometry
