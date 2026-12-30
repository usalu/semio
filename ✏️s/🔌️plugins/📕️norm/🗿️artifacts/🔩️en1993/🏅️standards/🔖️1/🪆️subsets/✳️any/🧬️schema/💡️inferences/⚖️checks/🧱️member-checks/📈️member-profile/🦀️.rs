//! 📈️ Member profile: relative bending moment and shear along a member from its declared moment diagram, the basis of every station emitted by the member checks. See [`super`] and EN 1993-1-1 6.3.

use super::*;

pub(super) const STATIONS: usize = 10;

fn cantilever(member: &SteelMember) -> bool {
    member.warping_support == semio_s_artifact_norm_en1993_model::WarpingSupport::Cantilever
}

/// 📈️ `M(s)/max|M|` at the member coordinate `s` in `[0, 1]`: constant for `uniform`, the simply supported parabola `4s(1-s)` for `parabolic`, the straight line between the end moments `M` and `ψ·M` otherwise.
pub(super) fn moment_shape(member: &SteelMember, s: f64) -> f64 {
    match member.moment_diagram {
        semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic if cantilever(member) => (1.0 - s).powi(2),
        semio_s_artifact_norm_en1993_model::MomentDiagram::Linear if cantilever(member) => 1.0 - s,
        semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform => 1.0,
        semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic => 4.0 * s * (1.0 - s),
        _ => {
            let psi = member.end_moment_ratio_psi;
            ((1.0 - (1.0 - psi) * s) / psi.abs().max(1.0)).abs()
        }
    }
}

/// 📈️ `V(s)/max|V|`: the antisymmetric `|1-2s|` of a uniformly loaded span for `parabolic`, constant (the slope of the moment line) otherwise.
pub(super) fn shear_shape(member: &SteelMember, s: f64) -> f64 {
    match (member.moment_diagram == semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic, cantilever(member)) {
        (true, true) => 1.0 - s,
        (true, false) => (1.0 - 2.0 * s).abs(),
        _ => 1.0,
    }
}

/// 🧮️ `demand / capacity`, saturating to infinity (capped by the station) for a vanishing capacity.
pub(super) fn util(demand: f64, capacity: f64) -> f64 {
    if capacity > 1e-12 { demand / capacity } else if demand > 0.0 { f64::INFINITY } else { 0.0 }
}

/// 📐️ `|w(s)| / max|w|` of the elastic deflection line under the declared moment diagram (`EI w'' = -M`, simply supported): `s - 2s³ + s⁴` for `parabolic`, `s(1-s)` for `uniform`, the cubic of the end moments `M` and `ψ M` otherwise; normalised on the sampled stations so the largest station carries the governing deflection.
pub(super) fn deflection_shape(member: &SteelMember, s: f64) -> f64 {
    let c = 1.0 - member.end_moment_ratio_psi;
    let w = |s: f64| {
        match member.moment_diagram {
            semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform if cantilever(member) => s * s,
            semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic if cantilever(member) => 6.0 * s * s - 4.0 * s.powi(3) + s.powi(4),
            _ if cantilever(member) => 3.0 * s * s - s.powi(3),
            semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform => s * (1.0 - s),
            semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic => s - 2.0 * s.powi(3) + s.powi(4),
            _ => s * (0.5 - c / 6.0) - s * s / 2.0 + c * s.powi(3) / 6.0,
        }
        .abs()
    };
    let peak = (0..=STATIONS).map(|i| w(i as f64 / STATIONS as f64)).fold(0.0, f64::max);
    if peak > 0.0 { w(s) / peak } else { 0.0 }
}

/// 📐️ The peak deflection of the member relative to `5 M L²/(48 E I)` of the uniformly loaded simple span, never below 1: `M L²/(8 E I)` under a uniform moment, the peak of the cubic between the end moments, and for a cantilever `M L²/(4 E I)` (uniform load), `M L²/(3 E I)` (end load) or `M L²/(2 E I)` (end moment).
pub(super) fn deflection_factor(member: &SteelMember) -> f64 {
    use semio_s_artifact_norm_en1993_model::MomentDiagram;
    let psi = member.end_moment_ratio_psi;
    let line = |s: f64| ((2.0 * s - 3.0 * s * s + s.powi(3)) + psi * (s - s.powi(3))).abs() / 6.0 / psi.abs().max(1.0);
    let coefficient = match (cantilever(member), member.moment_diagram) {
        (true, MomentDiagram::Parabolic) => 1.0 / 4.0,
        (true, MomentDiagram::Uniform) => 1.0 / 2.0,
        (true, _) => 1.0 / 3.0,
        (false, MomentDiagram::Parabolic) => 5.0 / 48.0,
        (false, MomentDiagram::Uniform) => 1.0 / 8.0,
        (false, _) => (0..=100).map(|i| line(f64::from(i) / 100.0)).fold(0.0, f64::max),
    };
    (coefficient * 48.0 / 5.0).max(1.0)
}
