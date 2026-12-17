//! 💨 Monthly physical output of a building-associated wind turbine over a documented power curve.

/// 🌬️ Expected monthly and annual electrical energy from the documented wind classes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindProduction {
    pub monthly_kwh: [f64; 12],
    pub annual_kwh: f64,
}

/// 🌀 Integrates a documented net power curve using monthly hub-height Rayleigh distributions.
/// @see https://www.dena.de/fileadmin/dena/Publikationen/PDFs/2023/LEITFADEN_ENERGETISCHE_GEBAEUDEBILANZIERUNG_NACH_DIN_V_18599.pdf#page=194
pub fn wind_production(
    mean_speed_10m_mps: &[f64; 12],
    days_in_month: &[f64; 12],
    hub_height_m: f64,
    height_exponent: f64,
    rated_power_kw: f64,
    classes: impl Iterator<Item = (Option<f64>, f64)> + Clone,
) -> Option<WindProduction> {
    if !hub_height_m.is_finite() || hub_height_m <= 0.0
        || !height_exponent.is_finite() || height_exponent < 0.0
        || !(0.0 < rated_power_kw && rated_power_kw <= 75.0)
    {
        return None;
    }
    let mut previous_upper = 0.0;
    let mut open_end = false;
    let mut count = 0;
    for (upper, power) in classes.clone() {
        if open_end || !(0.0..=rated_power_kw).contains(&power) { return None; }
        match upper {
            Some(bound) if bound.is_finite() && bound > previous_upper => previous_upper = bound,
            None => open_end = true,
            _ => return None,
        }
        count += 1;
    }
    if count < 2 || !open_end { return None; }

    let height_factor = (hub_height_m / 10.0).powf(height_exponent);
    if !height_factor.is_finite() || height_factor <= 0.0 { return None; }
    let mut monthly_kwh = [0.0; 12];
    for ((slot, mean_10m), days) in monthly_kwh.iter_mut().zip(mean_speed_10m_mps).zip(days_in_month) {
        if !mean_10m.is_finite() || *mean_10m < 0.0 || !days.is_finite() || *days <= 0.0 {
            return None;
        }
        if *mean_10m == 0.0 { continue; }
        let scale = *mean_10m * height_factor * (2.0 / std::f64::consts::PI.sqrt());
        if !scale.is_finite() || scale <= 0.0 { return None; }

        let mut lower_survival = 1.0;
        let mut mean_power_kw = 0.0;
        for (upper, power_kw) in classes.clone() {
            let upper_survival = upper.map_or(0.0, |bound| (-(bound / scale).powi(2)).exp());
            mean_power_kw += (lower_survival - upper_survival) * power_kw;
            lower_survival = upper_survival;
        }
        *slot = mean_power_kw * (*days * 24.0);
    }
    let annual_kwh: f64 = monthly_kwh.iter().sum();
    annual_kwh.is_finite().then_some(WindProduction { monthly_kwh, annual_kwh })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monthly_physical_wind_energy_matches_neutral_vectors() {
        for line in include_str!("🔣️.tsv").lines().skip(1) {
            let columns: Vec<_> = line.split('\t').collect();
            let number = |column: usize| columns[column].parse::<f64>().unwrap();
            let classes = columns[6].split(';').map(|class| {
                let (upper, power) = class.split_once(':').unwrap();
                (upper.parse::<f64>().ok(), power.parse::<f64>().unwrap())
            });
            let actual = wind_production(&[number(1); 12], &[number(4); 12], number(2), number(3), number(5), classes);
            if columns[7] == "invalid" {
                assert!(actual.is_none(), "{}", columns[0]);
            } else {
                let expected = number(7);
                let actual = actual.unwrap();
                assert!((actual.monthly_kwh[0] - expected).abs() < 1e-10, "{}", columns[0]);
                assert!((actual.annual_kwh - 12.0 * expected).abs() < 1e-8, "{}", columns[0]);
            }
        }
    }

    #[test]
    fn monthly_power_uses_the_matching_calendar_length_and_does_not_borrow_other_months() {
        let days = [31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
        let mut means = [5.0; 12];
        means[1] = 0.0;
        let power = wind_production(&means, &days, 10.0, 0.14, 1.0, [(Some(3.0), 1.0), (None, 1.0)].into_iter()).unwrap();
        assert_eq!(power.monthly_kwh, [744., 0., 744., 720., 744., 720., 744., 744., 720., 744., 720., 744.]);
        assert_eq!(power.annual_kwh, 8_088.0);
    }
}
