//! 🧵️ Required FRP confinement pressure under EN 1998-3:2005 A.4.4.3(2).

/// 📐️ Curvature ductility, concrete strength and jacket strains for (A.34).
pub struct ConfinementDemand {
    pub target: f64,
    pub available: f64,
    pub concrete_mean_mpa: f64,
    pub confidence: f64,
    pub concrete_strain: f64,
    pub adopted_strain: f64,
    pub ultimate_strain: f64,
}

impl ConfinementDemand {
    /// 🧮️ Required pressure in MPa; does not establish available deformation capacity.
    pub fn pressure_mpa(&self) -> Option<f64> {
        if ![self.target, self.available, self.concrete_mean_mpa, self.confidence, self.concrete_strain, self.adopted_strain, self.ultimate_strain]
            .into_iter().all(|v| v.is_finite() && v > 0.0) || self.adopted_strain >= self.ultimate_strain {
            return None;
        }
        let ratio = self.target / self.available;
        let concrete = self.concrete_mean_mpa / self.confidence;
        let value = 0.4 * ratio.powi(2) * concrete * self.concrete_strain.powi(2) / self.adopted_strain.powf(1.5);
        (value.is_finite() && value > 0.0).then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_published_equation_vectors() {
        for line in include_str!("📊️cases.tsv").lines().skip(1) {
            let row = line.split('\t').map(|v| v.parse::<f64>().unwrap()).collect::<Vec<_>>();
            let demand = ConfinementDemand { target: row[0], available: row[1], concrete_mean_mpa: row[2], confidence: row[3], concrete_strain: row[4], adopted_strain: row[5], ultimate_strain: row[6] };
            assert!((demand.pressure_mpa().unwrap() - row[7]).abs() < 1e-10, "{line}");
        }
    }

    #[test]
    fn rejects_missing_strength_and_invalid_strain() {
        let mut demand = ConfinementDemand { target: 4.0, available: 2.0, concrete_mean_mpa: 30.0, confidence: 1.2, concrete_strain: 0.0035, adopted_strain: 0.01, ultimate_strain: 0.015 };
        assert!(demand.pressure_mpa().is_some());
        demand.adopted_strain = demand.ultimate_strain;
        assert!(demand.pressure_mpa().is_none());
        demand.adopted_strain = 0.01;
        demand.confidence = 0.0;
        assert!(demand.pressure_mpa().is_none());
        demand.confidence = 1.2;
        demand.available = 0.0;
        assert!(demand.pressure_mpa().is_none());
    }
}
