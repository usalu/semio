//! 🛢️ Steel tank shell limits under EN 1998-4:2006 Annex A.10.2 and A.10.3.

pub struct Shell {
    radius_to_thickness: f64,
    critical_stress: f64,
    yield_stress: f64,
}

impl Shell {
    /// 📏️ Establishes the cylindrical shell section and ideal critical stress in pascals.
    pub fn new(radius: f64, thickness: f64, modulus: f64, yield_stress: f64) -> Option<Self> {
        if [radius, thickness, modulus, yield_stress].into_iter().any(|value| !value.is_finite() || value <= 0.0) || thickness >= radius {
            return None;
        }
        let radius_to_thickness = radius / thickness;
        let critical_stress = 0.6 * (modulus / radius_to_thickness);
        if !radius_to_thickness.is_finite() || critical_stress <= 0.0 || !critical_stress.is_finite() {
            return None;
        }
        Some(Self { radius_to_thickness, critical_stress, yield_stress })
    }

    /// 📏️ The smallest wall thickness, from the given one upwards, whose section satisfies `holds`; none when no thickness below the radius does. Both limits grow with the thickness.
    pub fn least_thickness(radius: f64, thickness: f64, modulus: f64, yield_stress: f64, holds: impl Fn(&Self) -> bool) -> Option<f64> {
        if !(thickness > 0.0 && thickness < radius) {
            return None;
        }
        let passes = |value: f64| Self::new(radius, value, modulus, yield_stress).is_some_and(|shell| holds(&shell));
        let thickest = radius * 0.999;
        let (mut low, mut high) = (thickness, thickness);
        while !passes(high) {
            if high >= thickest {
                return None;
            }
            (low, high) = (high, (2.0 * high).min(thickest));
        }
        for _ in 0..50 {
            let middle = 0.5 * (low + high);
            if passes(middle) { high = middle } else { low = middle }
        }
        Some(high)
    }

    /// 🫧️ Takes the minimum interior pressure and the documented fabrication class; the limit never exceeds the yield stress, which a thick wall reaches before it buckles.
    pub fn elastic_limit(&self, minimum_pressure: f64, quality: &str) -> Option<f64> {
        let fabrication = match quality {
            "normal" => 1.0,
            "quality" => 1.5,
            "very-high" => 2.5,
            _ => return None,
        };
        let pressure_ratio = minimum_pressure * self.radius_to_thickness / self.critical_stress;
        if !(0.0..5.0).contains(&pressure_ratio) {
            return None;
        }
        let imperfection = 1.24 * 0.06 * self.radius_to_thickness.sqrt() / fabrication;
        let reduction = 1.0 - 2.0 / ((1.0 + 2.0 / imperfection).sqrt() + 1.0);
        let imperfect_stress = reduction * self.critical_stress;
        let slenderness_squared = self.yield_stress / imperfect_stress;
        let zero_pressure_stress = if slenderness_squared <= 2.0 {
            self.yield_stress * (1.0 - slenderness_squared / 4.0)
        } else {
            imperfect_stress
        };
        let remaining = (1.0 - pressure_ratio / 5.0) * (1.0 - zero_pressure_stress / self.critical_stress);
        let pressure_stress = ((1.0 - remaining) * (1.0 + remaining)).sqrt();
        Some((self.critical_stress * (0.19 + 0.81 * pressure_stress)).min(self.yield_stress))
    }

    /// 🪵️ Takes the maximum interior pressure for elastic-plastic collapse; the limit never exceeds the yield stress.
    pub fn plastic_limit(&self, maximum_pressure: f64) -> Option<f64> {
        let hoop_ratio = maximum_pressure * self.radius_to_thickness / self.yield_stress;
        if !(0.0..=1.0).contains(&hoop_ratio) {
            return None;
        }
        let r = self.radius_to_thickness / 400.0;
        let shell_factor = 1.0 - 1.0 / (1.12 + r.powf(1.15));
        let yield_factor = (r + self.yield_stress / 250_000_000.0) / (r + 1.0);
        let limit = self.critical_stress * (1.0 - hoop_ratio.powi(2)) * shell_factor * yield_factor;
        limit.is_finite().then_some(limit.min(self.yield_stress))
    }
}
