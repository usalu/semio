//! 🌬️ Bounded envelope leakage and site wind inputs for EN 16798-7:2017.

/// 🕳️ Returns the measured-envelope leakage coefficient in m³/(h·Paⁿ).
///
/// 🔗️ https://assets.publishing.service.gov.uk/media/6902358d3650bacb01af7086/hem-tp-06-infiltration-and-ventilation.pdf#page=12
pub fn leakage_coefficient(q_ref: f64, area_m2: f64, pressure_pa: f64, exponent: f64) -> Option<f64> {
    if ![q_ref, area_m2, pressure_pa, exponent].iter().all(|x| x.is_finite())
        || q_ref < 0.0 || area_m2 <= 0.0 || pressure_pa <= 0.0 || exponent <= 0.0 || exponent > 1.0 {
        return None;
    }
    let value = q_ref * area_m2 / pressure_pa.powf(exponent);
    value.is_finite().then_some(value)
}

/// 💨 Returns the site wind speed in m/s from explicit meteorological and site coefficients.
///
/// 🔗️ https://assets.publishing.service.gov.uk/media/6902358d3650bacb01af7086/hem-tp-06-infiltration-and-ventilation.pdf#page=10
pub fn site_wind_speed(speed: f64, site_roughness: f64, site_topography: f64, met_roughness: f64, met_topography: f64) -> Option<f64> {
    if ![speed, site_roughness, site_topography, met_roughness, met_topography].iter().all(|x| x.is_finite())
        || speed < 0.0 || [site_roughness, site_topography, met_roughness, met_topography].iter().any(|x| *x <= 0.0) {
        return None;
    }
    let site = site_roughness * site_topography;
    let met = met_roughness * met_topography;
    if !site.is_finite() || site <= 0.0 || !met.is_finite() || met <= 0.0 {
        return None;
    }
    let value = speed * site / met;
    value.is_finite().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_cases() {
        for (index, line) in include_str!("cases.tsv").lines().enumerate().skip(1) {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 7, "line {}", index + 1);
            let v: Vec<f64> = fields[1..6].iter().map(|x| x.parse().unwrap()).collect();
            let actual = match fields[0] {
                "leak" => leakage_coefficient(v[0], v[1], v[2], v[3]),
                "wind" => site_wind_speed(v[0], v[1], v[2], v[3], v[4]),
                _ => panic!("unknown case"),
            };
            if fields[6] == "invalid" {
                assert!(actual.is_none(), "line {}", index + 1);
            } else {
                let expected: f64 = fields[6].parse().unwrap();
                assert!((actual.unwrap() - expected).abs() <= 1e-10 * expected.abs().max(1.0), "line {}", index + 1);
            }
        }
    }
}
