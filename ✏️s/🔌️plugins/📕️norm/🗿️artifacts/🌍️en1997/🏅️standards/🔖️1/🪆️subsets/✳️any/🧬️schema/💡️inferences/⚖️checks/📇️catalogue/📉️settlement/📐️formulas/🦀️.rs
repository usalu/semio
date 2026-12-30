//! 📐️ Settlement stress, displacement and consolidation formulas.

use semio_s_artifact_norm_en1997_model::SoilLayer;

/// 📐️ Vertical stress under the centre of a uniformly loaded circle of radius a at depth z.
pub fn sigma_z_circle(sigma0: f64, a: f64, z: f64) -> f64 {
    sigma0 * (1.0 - (1.0 / (1.0 + (a / z).powi(2))).powf(1.5))
}

/// 📐️ Newmark influence factor of the corner of a rectangle m = a/z, n = b/z.
pub fn newmark_corner(m: f64, n: f64) -> f64 {
    let s = m * m + n * n + 1.0;
    let p = m * m * n * n;
    let first = 2.0 * m * n * s.sqrt() / (s + p) * (s + 1.0) / s;
    let den = s - p;
    let angle = (2.0 * m * n * s.sqrt()).atan2(den);
    (first + angle) / (4.0 * std::f64::consts::PI)
}

/// 📐️ Vertical stress under the centre of a rectangle B × L (corner method with four sub-rectangles).
pub fn sigma_z_rect_centre(sigma0: f64, b: f64, l: f64, z: f64) -> f64 {
    sigma0 * 4.0 * newmark_corner(0.5 * b / z, 0.5 * l / z)
}

/// 📐️ Vertical stress of a uniform `b × l` rectangle at offset `(px, py)` from its centre and depth `z` (corner method with signed corners, so the point may lie outside the loaded area).
pub fn sigma_z_rect_at(sigma0: f64, b: f64, l: f64, px: f64, py: f64, z: f64) -> f64 {
    let corner = |u: f64, v: f64| u.signum() * v.signum() * newmark_corner(u.abs() / z, v.abs() / z);
    let (u1, u2, v1, v2) = (0.5 * b - px, -0.5 * b - px, 0.5 * l - py, -0.5 * l - py);
    sigma0 * (corner(u1, v1) - corner(u2, v1) - corner(u1, v2) + corner(u2, v2))
}

/// 📐️ Vertical surface displacement of the elastic half-space at offset `(px, py)` from the centre of a flexible uniform `b × l` rectangle (Love's corner solution with signed corners); `e_pa` is Young's modulus.
pub fn displacement_rect_at(q_pa: f64, b: f64, l: f64, px: f64, py: f64, nu: f64, e_pa: f64) -> f64 {
    let corner = |u: f64, v: f64| {
        let (a, c) = (u.abs(), v.abs());
        if a < 1e-12 || c < 1e-12 {
            return 0.0;
        }
        let r = a.hypot(c);
        u.signum() * v.signum() * (a * ((c + r) / a).ln() + c * ((a + r) / c).ln())
    };
    let (u1, u2, v1, v2) = (0.5 * b - px, -0.5 * b - px, 0.5 * l - py, -0.5 * l - py);
    q_pa * (1.0 - nu * nu) / (std::f64::consts::PI * e_pa.max(1.0)) * (corner(u1, v1) - corner(u2, v1) - corner(u1, v2) + corner(u2, v2))
}

/// 📐️ Vertical stress under the centre of an infinitely long strip of width b.
pub fn sigma_z_strip_centre(sigma0: f64, b: f64, z: f64) -> f64 {
    let alpha = 2.0 * (0.5 * b / z).atan();
    sigma0 / std::f64::consts::PI * (alpha + alpha.sin())
}


/// 🧮️ Time factor T90 of the Terzaghi theory (U = 90 %), the root of [`degree_exact`], so `cv = T90 h² / t90`; theory, not a registry parameter.
pub fn t90_factor() -> f64 {
    time_factor_exact(0.9)
}

/// 📏️ Depth below a loaded base to which its influence on a neighbour is summed, as a multiple of its longer side, an own assumption in the registry.
pub fn neighbour_depth_factor() -> f64 {
    semio_s_plugin_norm_compliance::ndp_common("ndp.en1997.6.6.neighbour-depth-factor")
}

/// 🧮️ Stress-strain (oedometric) settlement at offset `(px, py)` from the centre of a loaded `b × l` rectangle at `embedment`: the layers below its base to [`neighbour_depth_factor`] times the longer side, 10 sub-layers each, stress by [`sigma_z_rect_at`] from the loaded base level.
pub fn stress_strain_settlement_at(layers: &[SoilLayer], b: f64, l: f64, embedment: f64, q_pa: f64, px: f64, py: f64) -> f64 {
    let limit = neighbour_depth_factor() * b.max(l);
    let mut total = 0.0;
    for layer in layers {
        let (top, bottom) = (layer.depth_top.max(embedment), layer.depth_bottom.min(embedment + limit));
        if bottom <= top || layer.oedometric_modulus <= 0.0 {
            continue;
        }
        let n = 10;
        let h = (bottom - top) / n as f64;
        total += (0..n).map(|i| sigma_z_rect_at(q_pa, b, l, px, py, (top + (i as f64 + 0.5) * h - embedment).max(1e-3)) * h / layer.oedometric_modulus).sum::<f64>();
    }
    total
}

/// 📐️ Time factor T_v(U) of one-dimensional consolidation.
pub fn time_factor(u: f64) -> f64 {
    if u < 0.6 { std::f64::consts::FRAC_PI_4 * u * u } else { -0.9332 * (1.0 - u).log10() - 0.0851 }
}

/// 📈️ Average degree of consolidation by the exact Terzaghi series, `U = 1 - Σ 2/M² e^(-M² Tv)` with `M = π(2m+1)/2`, for a layer drained on one side (or half of a layer drained on both); the single source of the catalogue and the scene curves.
pub fn degree_exact(tv: f64) -> f64 {
    if tv <= 0.0 {
        return 0.0;
    }
    (1.0 - (0..400).map(|m| { let k = std::f64::consts::FRAC_PI_2 * f64::from(2 * m + 1); 2.0 / (k * k) * (-k * k * tv).exp() }).sum::<f64>()).clamp(0.0, 1.0)
}

/// 📈️ Time factor `Tv` of the degree of consolidation `u` in (0, 1), the inverse of [`degree_exact`] by bisection.
pub fn time_factor_exact(u: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 20.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if degree_exact(mid) < u { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

