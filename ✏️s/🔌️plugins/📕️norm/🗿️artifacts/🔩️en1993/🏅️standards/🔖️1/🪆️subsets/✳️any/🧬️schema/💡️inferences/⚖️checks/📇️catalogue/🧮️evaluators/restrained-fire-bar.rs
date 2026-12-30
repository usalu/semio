//! 🔥️ Axial restraint of a uniformly heated prismatic carbon-steel bar.

use crate::clauses::fatigue_fire::fire_row;

#[derive(Clone, Copy)]
pub(super) struct CarbonSteel {
    pub modulus_pa: f64,
    pub proportional_limit_pa: f64,
    pub yield_pa: f64,
}

/// 🚧️ Why the bar has no response: a value that is no bar, a temperature outside the elongation law, a heating rate outside the steel law, no stress-strain curve, or no equilibrium.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    Input,
    Temperature,
    HeatingRate,
    Steel,
    Equilibrium,
}

/// 🧱️ Smallest section factor (1/m) and longest heating (s) of the prescribed heat flux.
pub(super) const LEAST_SECTION_FACTOR: f64 = 10.0;
pub(super) const LONGEST_HEATING: f64 = 7200.0;

pub(super) struct Response {
    pub force_n: f64,
    pub displacement_m: f64,
    pub stress_pa: f64,
}

enum CompressionCurve {
    ElasticPlateau,
    Ellipse { offset_pa: f64, a_sq: f64, b: f64, a: f64 },
}

impl CarbonSteel {
    fn curve(self) -> Option<CompressionCurve> {
        let CarbonSteel { modulus_pa, proportional_limit_pa, yield_pa } = self;
        if !modulus_pa.is_finite() || modulus_pa <= 0.0 || !yield_pa.is_finite()
            || !(0.0..=yield_pa).contains(&proportional_limit_pa) || yield_pa <= 0.0 {
            return None;
        }
        let span_pa = yield_pa - proportional_limit_pa;
        if span_pa == 0.0 {
            return Some(CompressionCurve::ElasticPlateau);
        }
        let strain_span = 0.02 - proportional_limit_pa / modulus_pa;
        let denominator = strain_span * modulus_pa - 2.0 * span_pa;
        if !denominator.is_finite() || denominator <= 0.0 {
            return None;
        }
        let offset_pa = span_pa * span_pa / denominator;
        let a_sq = strain_span * (strain_span + offset_pa / modulus_pa);
        let b = (offset_pa * (strain_span * modulus_pa + offset_pa)).sqrt();
        let a = a_sq.sqrt();
        (a.is_finite() && a > 0.0 && b.is_finite() && offset_pa.is_finite())
            .then_some(CompressionCurve::Ellipse { offset_pa, a_sq, b, a })
    }

    fn stress(self, curve: &CompressionCurve, compression_strain: f64) -> f64 {
        let elastic_pa = self.modulus_pa * compression_strain;
        if elastic_pa <= self.proportional_limit_pa {
            return elastic_pa;
        }
        if compression_strain >= 0.02 {
            return self.yield_pa;
        }
        match *curve {
            CompressionCurve::ElasticPlateau => self.yield_pa,
            CompressionCurve::Ellipse { offset_pa, a_sq, b, a } => {
                let remainder = 0.02 - compression_strain;
                self.proportional_limit_pa - offset_pa + b / a * (a_sq - remainder * remainder).max(0.0).sqrt()
            }
        }
    }
}

/// 🌡️ Relative expansion from the unstressed 20 °C length under EN 1993-1-2 equation 3.1.
fn thermal_elongation(temperature_c: f64) -> Option<f64> {
    if !(20.0..1200.0).contains(&temperature_c) {
        return None;
    }
    Some(if temperature_c < 750.0 {
        (temperature_c - 20.0) * (1.2e-5 + 4.0e-9 * (temperature_c + 20.0))
    } else if temperature_c <= 860.0 {
        0.011
    } else {
        2.0e-5 * temperature_c - 0.0062
    })
}

/// ⚖️ Balances the ascending uniaxial material response against an axial spring from zero initial stress.
pub(super) fn solve(temperature_c: f64, length_m: f64, area_m2: f64, restraint_n_m: f64, steel: CarbonSteel) -> Result<Response, Fault> {
    let thermal = thermal_elongation(temperature_c).ok_or(Fault::Temperature)?;
    let curve = steel.curve().ok_or(Fault::Steel)?;
    if [length_m, area_m2, restraint_n_m].iter().any(|v| !v.is_finite())
        || length_m <= 0.0 || area_m2 <= 0.0 || restraint_n_m < 0.0 {
        return Err(Fault::Input);
    }
    let free = thermal * length_m;
    if !free.is_finite() || !(restraint_n_m * free).is_finite() || !(steel.yield_pa * area_m2).is_finite() {
        return Err(Fault::Equilibrium);
    }
    if restraint_n_m == 0.0 || free == 0.0 {
        return Ok(Response { force_n: 0.0, displacement_m: free, stress_pa: 0.0 });
    }
    let (mut lo, mut hi) = (0.0, free);
    for _ in 0..64 {
        let displacement = lo + (hi - lo) * 0.5;
        let strain = (thermal - displacement / length_m).max(0.0);
        let force = steel.stress(&curve, strain) * area_m2;
        if force > restraint_n_m * displacement {
            lo = displacement;
        } else {
            hi = displacement;
        }
    }
    let displacement_m = lo + (hi - lo) * 0.5;
    let force_n = restraint_n_m * displacement_m;
    let stress_pa = force_n / area_m2;
    let material_force = steel.stress(&curve, (thermal - displacement_m / length_m).max(0.0)) * area_m2;
    (stress_pa.is_finite() && force_n.is_finite() && material_force.is_finite()
        && (material_force - force_n).abs() <= 1e-8 * force_n.max(material_force).max(1.0))
        .then_some(Response { force_n, displacement_m, stress_pa })
        .ok_or(Fault::Equilibrium)
}

/// 🌡️ End temperature and the greatest sampled axial response during monotonic heating.
pub(super) struct HeatingHistory {
    pub end_temperature_c: f64,
    pub peak_time_s: f64,
    pub peak_response: Response,
}

/// ⏱️ Advances a uniformly exposed convex steel section with constant prescribed net flux.
/// Uses EN 1993-1-2:2005 §§3.2.1 and 4.2.5.1 and a five-second maximum step.
pub(super) fn prescribed_flux_history(
    net_flux_w_m2: f64,
    design_section_m_inv: f64,
    duration_s: f64,
    specific_heat: impl Fn(f64) -> f64,
    response_at: impl Fn(f64) -> Result<Response, Fault>,
) -> Result<HeatingHistory, Fault> {
    if !net_flux_w_m2.is_finite() || net_flux_w_m2 <= 0.0
        || !design_section_m_inv.is_finite() || design_section_m_inv < LEAST_SECTION_FACTOR
        || !(0.0 < duration_s && duration_s <= LONGEST_HEATING)
    {
        return Err(Fault::Input);
    }
    let heating_power_w_kg = net_flux_w_m2 * design_section_m_inv / fire_row("3.2.2.density");
    let mut time_s: f64 = 0.0;
    let mut temperature_c: f64 = fire_row("standard-fire.start");
    let step_s = fire_row("4.2.5.time-step");
    let mut peak_time_s = 0.0;
    let mut peak_response = response_at(temperature_c)?;
    while time_s < duration_s {
        let next_time_s = (time_s + step_s).min(duration_s);
        let rise_per_s = heating_power_w_kg / specific_heat(temperature_c);
        if !(2.0..=50.0).contains(&(rise_per_s * 60.0)) {
            return Err(Fault::HeatingRate);
        }
        temperature_c += rise_per_s * (next_time_s - time_s);
        if temperature_c >= 1200.0 {
            return Err(Fault::Temperature);
        }
        time_s = next_time_s;
        let response = response_at(temperature_c)?;
        if response.force_n > peak_response.force_n {
            peak_time_s = time_s;
            peak_response = response;
        }
    }
    Ok(HeatingHistory { end_temperature_c: temperature_c, peak_time_s, peak_response })
}

#[cfg(test)]
mod tests {
    use super::{CarbonSteel, Fault, Response, prescribed_flux_history, solve};

    #[test]
    fn response_matches_inverse_stress_oracle() {
        for line in include_str!("restrained-fire-bar.tsv").lines().skip(1) {
            let [name, theta, length, area, stiffness, modulus, proportional, yield_stress, force, displacement] =
                line.split('\t').collect::<Vec<_>>().try_into().unwrap();
            let n = |value: &str| value.parse::<f64>().unwrap();
            let steel = CarbonSteel { modulus_pa: n(modulus), proportional_limit_pa: n(proportional), yield_pa: n(yield_stress) };
            let result = solve(n(theta), n(length), n(area), n(stiffness), steel).unwrap();
            assert!((result.force_n - n(force)).abs() < 1e-6, "{name}: {}", result.force_n);
            assert!((result.displacement_m - n(displacement)).abs() < 1e-12, "{name}: {}", result.displacement_m);
            assert!((result.stress_pa * n(area) - result.force_n).abs() < 1e-6, "{name}");
        }
    }

    #[test]
    fn bounded_flux_history_matches_independent_peak_witness() {
        for line in include_str!("prescribed-flux-bar.tsv").lines().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            let number = |i: usize| fields[i].parse::<f64>().unwrap();
            let peak = prescribed_flux_history(number(1), number(2), number(3), |_| 600.0, |theta| {
                let rise = theta - 20.0;
                Ok(Response { force_n: rise * (40.0 - rise).max(0.0), displacement_m: 0.0, stress_pa: 0.0 })
            });
            if fields[4] == "-" {
                assert!(peak.is_err(), "{}", fields[0]);
            } else {
                let solved = peak.unwrap();
                assert!((solved.end_temperature_c - number(4)).abs() < 1e-8, "{}", fields[0]);
                assert!((solved.peak_time_s - number(5)).abs() < 1e-8, "{}", fields[0]);
                assert!((solved.peak_response.force_n - number(6)).abs() < 1e-8, "{}", fields[0]);
            }
        }
    }

    #[test]
    fn rejects_nonphysical_geometry_and_material() {
        let steel = CarbonSteel { modulus_pa: 210e9, proportional_limit_pa: 355e6, yield_pa: 355e6 };
        let fault = |theta: f64, length: f64, spring: f64, steel: CarbonSteel| solve(theta, length, 0.01, spring, steel).err();
        assert_eq!(fault(f64::NAN, 1.0, 1e5, steel), Some(Fault::Temperature));
        assert_eq!(fault(1200.0, 1.0, 1e5, steel), Some(Fault::Temperature));
        assert_eq!(fault(100.0, 0.0, 1e5, steel), Some(Fault::Input));
        assert_eq!(fault(100.0, 1.0, -1.0, steel), Some(Fault::Input));
        let invalid = CarbonSteel { proportional_limit_pa: 356e6, ..steel };
        assert_eq!(fault(100.0, 1.0, 1e5, invalid), Some(Fault::Steel));
    }
}
