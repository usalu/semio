//! 🧵️ Cyclic plastic-hinge FRP contribution under EN 1998-3:2005 A.4.4.2(9).

/// 📐️ A fully wrapped rectangular hinge, in millimetres and MPa.
pub struct HingeWrap {
    pub width: f64,
    pub height: f64,
    pub effective_depth: f64,
    pub wrap_length: f64,
    pub thickness: f64,
    pub ultimate_strength: f64,
    pub partial_factor: f64,
}

/// 📋️ Documented evidence and existing A.12 terms for one assessed hinge.
pub struct ShearEvidence<'a> {
    pub confirmed: bool,
    pub source: &'a str,
    pub assessment_id: &'a str,
    pub associated_assessment_id: &'a str,
    pub base_resistance_n: f64,
    pub degradation: f64,
    pub gamma_el: f64,
    pub demand_n: f64,
}

/// ⚖️ The scoped FRP-retrofitted cyclic shear verification.
pub struct ShearCheck {
    pub resistance_n: f64,
    pub passed: bool,
}

impl HingeWrap {
    /// ⚖️ Adds A.33 inside the degraded A.12 reinforcement term for the documented assessment.
    pub fn assessment_shear(&self, evidence: &ShearEvidence<'_>) -> Option<ShearCheck> {
        if !evidence.confirmed || evidence.source.trim().is_empty() || evidence.assessment_id.trim().is_empty() || evidence.assessment_id != evidence.associated_assessment_id || !evidence.base_resistance_n.is_finite() || evidence.base_resistance_n < 0.0 || !evidence.degradation.is_finite() || !(0.0..=1.0).contains(&evidence.degradation) || !evidence.gamma_el.is_finite() || evidence.gamma_el <= 0.0 || !evidence.demand_n.is_finite() || evidence.demand_n <= 0.0 { return None; }
        let resistance_n = evidence.base_resistance_n + evidence.degradation * self.contribution_n()? / evidence.gamma_el;
        (resistance_n.is_finite() && resistance_n > 0.0).then_some(ShearCheck { resistance_n, passed: evidence.demand_n <= resistance_n })
    }

    /// 🧮️ FRP contribution Vw,f in newtons under (A.33); not the total cyclic shear resistance.
    pub fn contribution_n(&self) -> Option<f64> {
        if ![self.width, self.height, self.effective_depth, self.wrap_length, self.thickness, self.ultimate_strength, self.partial_factor]
            .into_iter().all(|v| v.is_finite() && v > 0.0)
            || self.effective_depth > self.height || self.wrap_length < self.height {
            return None;
        }
        let ratio = 2.0 * self.thickness / self.width;
        let strength = self.ultimate_strength / self.partial_factor;
        let value = 0.5 * ratio * self.width * self.effective_depth * strength;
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
            let hinge = HingeWrap { width: row[0], height: row[1], effective_depth: row[2], wrap_length: row[3], thickness: row[4], ultimate_strength: row[5], partial_factor: row[6] };
            assert!((hinge.contribution_n().unwrap() - row[7]).abs() < 1e-6, "{line}");
        }
    }

    #[test]
    fn rejects_invalid_hinge_and_wrap() {
        let mut hinge = HingeWrap { width: 300.0, height: 500.0, effective_depth: 450.0, wrap_length: 500.0, thickness: 1.2, ultimate_strength: 2400.0, partial_factor: 1.5 };
        assert!(hinge.contribution_n().is_some());
        hinge.wrap_length = 499.0;
        assert!(hinge.contribution_n().is_none());
        hinge.wrap_length = 500.0;
        hinge.effective_depth = 501.0;
        assert!(hinge.contribution_n().is_none());
        hinge.effective_depth = 450.0;
        hinge.partial_factor = 0.0;
        assert!(hinge.contribution_n().is_none());
    }

    #[test]
    fn documented_assessment_shear_matches_independent_fixture() {
        for line in include_str!("🧪️tests/🔣️assessment.tsv").lines().skip(1) {
            let row = line.split('\t').collect::<Vec<_>>();
            let number = |i: usize| row[i].parse::<f64>().unwrap();
            let wrap = HingeWrap { width: number(5), height: number(6), effective_depth: number(7), wrap_length: number(8), thickness: number(9), ultimate_strength: number(10), partial_factor: number(11) };
            let evidence = ShearEvidence { confirmed: row[1] == "confirmed", source: row[2], assessment_id: row[3], associated_assessment_id: row[4], base_resistance_n: number(12), degradation: number(13), gamma_el: number(14), demand_n: number(15) };
            match (row[16], wrap.assessment_shear(&evidence)) {
                ("unverified", None) => (),
                (status, Some(check)) => {
                    assert_eq!(status, if check.passed { "pass" } else { "fail" }, "{}", row[0]);
                    assert!((check.resistance_n - number(17)).abs() < 1e-6, "{}", row[0]);
                }
                _ => panic!("{}", row[0]),
            }
        }
    }
}
