//! 🎼️ Lateral seismic action effects of a building in one direction: storey forces, storey shears and base moment by the lateral force method (EN 1998-1 4.3.3.2) or by modal response spectrum analysis of the shear building (4.3.3.3). Every effect of the modal analysis is combined over the modes by itself, because combined storey forces are not in equilibrium with combined shears.

use super::part_1;

/// 🔗️ Rule that combines the modal maxima (EN 1998-1 4.3.3.3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combination {
    Srss,
    Cqc,
}

impl Combination {
    /// 🎚️ Viscous damping of the complete quadratic combination, the 5 % the design spectrum rests on.
    pub const DAMPING: f64 = 0.05;

    /// 🔗️ SRSS while every two modes are independent, T_j ≤ 0.9 T_i (registry row, unverified), else CQC.
    pub fn of(periods_s: &[f64]) -> Self {
        let limit = semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.modal.independent-period-ratio");
        let independent = periods_s.iter().enumerate().all(|(i, a)| periods_s[i + 1..].iter().all(|b| a.min(*b) <= limit * a.max(*b)));
        if independent { Self::Srss } else { Self::Cqc }
    }

    pub const fn token(self) -> &'static str {
        match self {
            Self::Srss => "SRSS",
            Self::Cqc => "CQC",
        }
    }

    fn combine(self, modal: &[f64], periods_s: &[f64]) -> f64 {
        match self {
            Self::Srss => part_1::srss_combine(modal),
            Self::Cqc => part_1::cqc_combine(modal, periods_s, Self::DAMPING),
        }
    }
}

/// 🎵️ The modes behind modal effects: periods in descending order, their shares of the total mass and the rule that combined them. All modes of the shear building take part, so the shares add up to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Modes {
    pub periods_s: Vec<f64>,
    pub mass_shares: Vec<f64>,
    pub combination: Combination,
}

/// 🏢️ Action effects of one direction, bottom storey first; `modes` is `None` for the lateral force method.
#[derive(Clone, Debug, PartialEq)]
pub struct LateralEffects {
    pub base_shear_n: f64,
    pub forces_n: Vec<f64>,
    pub shears_n: Vec<f64>,
    pub base_moment_nm: f64,
    pub modes: Option<Modes>,
}

fn elevations(heights_m: &[f64]) -> Vec<f64> {
    heights_m.iter().scan(0.0, |z, h| { *z += h; Some(*z) }).collect()
}

fn shears(base_shear_n: f64, forces_n: &[f64]) -> Vec<f64> {
    forces_n.iter().scan(base_shear_n, |left, f| { let shear = *left; *left = (*left - f).max(0.0); Some(shear) }).collect()
}

fn moment(forces_n: &[f64], elevations_m: &[f64]) -> f64 {
    forces_n.iter().zip(elevations_m).map(|(f, z)| f * z).sum()
}

impl LateralEffects {
    /// 📊️ Lateral force method: F_i = F_b z_i m_i / Σ z_j m_j.
    pub fn from_static(base_shear_n: f64, masses_kg: &[f64], heights_m: &[f64]) -> Self {
        let forces_n = part_1::storey_forces_n(base_shear_n, masses_kg, heights_m);
        Self { base_shear_n, shears_n: shears(base_shear_n, &forces_n), base_moment_nm: moment(&forces_n, &elevations(heights_m)), forces_n, modes: None }
    }

    /// 🕳️ Effects nobody can state because an entry is missing: undefined values, which exceed no resistance and prompt no remedy. A check built on them has to stay open.
    pub fn unknown(storeys: usize) -> Self {
        Self { base_shear_n: f64::NAN, forces_n: vec![f64::NAN; storeys], shears_n: vec![f64::NAN; storeys], base_moment_nm: f64::NAN, modes: None }
    }

    /// 🎼️ Modal response spectrum analysis: F_i,n = m_i φ_i,n Γ_n S_d(T_n) with Γ_n = Σ m φ_n / Σ m φ_n²; `None` without a positive mass and stiffness in every storey.
    pub fn from_modes(masses_kg: &[f64], stiffness_n_per_m: &[f64], heights_m: &[f64], spectrum: impl Fn(f64) -> f64) -> Option<Self> {
        let given = |values: &[f64]| values.len() == masses_kg.len() && values.iter().all(|v| v.is_finite() && *v > 0.0);
        if masses_kg.is_empty() || !given(masses_kg) || !given(stiffness_n_per_m) || heights_m.len() != masses_kg.len() {
            return None;
        }
        let (periods_s, shapes) = part_1::shear_building_modes(masses_kg, stiffness_n_per_m);
        let combination = Combination::of(&periods_s);
        let levels = elevations(heights_m);
        let forces: Vec<Vec<f64>> = shapes.iter().zip(&periods_s).map(|(phi, period)| {
            let excited: f64 = phi.iter().zip(masses_kg).map(|(p, m)| p * m).sum();
            let generalised: f64 = phi.iter().zip(masses_kg).map(|(p, m)| p * p * m).sum();
            phi.iter().zip(masses_kg).map(|(p, m)| m * p * excited / generalised * spectrum(*period)).collect()
        }).collect();
        let combined = |effect: &dyn Fn(&[f64]) -> f64| combination.combine(&forces.iter().map(|f| effect(f)).collect::<Vec<_>>(), &periods_s);
        let shears_n: Vec<f64> = (0..masses_kg.len()).map(|i| combined(&|f| f[i..].iter().sum())).collect();
        let total: f64 = masses_kg.iter().sum();
        Some(Self {
            base_shear_n: shears_n[0],
            forces_n: (0..masses_kg.len()).map(|i| combined(&|f| f[i])).collect(),
            base_moment_nm: combined(&|f| moment(f, &levels)),
            shears_n,
            modes: Some(Modes { mass_shares: part_1::effective_modal_masses(masses_kg, &shapes).into_iter().map(|m| m / total).collect(), periods_s, combination }),
        })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
