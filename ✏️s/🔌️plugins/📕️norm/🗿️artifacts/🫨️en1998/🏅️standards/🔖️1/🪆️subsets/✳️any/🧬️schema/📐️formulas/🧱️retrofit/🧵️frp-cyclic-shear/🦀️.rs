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

impl HingeWrap {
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
}
