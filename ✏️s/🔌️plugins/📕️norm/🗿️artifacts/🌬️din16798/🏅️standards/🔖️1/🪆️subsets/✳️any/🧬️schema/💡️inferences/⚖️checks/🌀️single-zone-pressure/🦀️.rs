//! 🌡️ One-zone reference pressure and envelope airflow at a documented steady condition.

const GRAVITY_M_S2: f64 = 9.80665;

/// 🏠️ Zone-level temperatures, density basis, corrected wind and prescribed mechanical mass flows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressureInputs {
    pub reference_temperature_k: f64,
    pub reference_density_kg_m3: f64,
    pub outside_temperature_k: f64,
    pub inside_temperature_k: f64,
    pub site_wind_m_s: f64,
    pub supply_kg_h: f64,
    pub extract_kg_h: f64,
}

/// 🪟️ One pressure-driven envelope path with an explicit project coefficient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowPath {
    pub height_m: f64,
    pub wind_pressure_coefficient: f64,
    pub coefficient_m3_h_pa_n: f64,
    pub exponent: f64,
}

/// 🍃 One-zone solution with positive inward and outward total magnitudes and signed path flows.
#[derive(Clone, Debug, PartialEq)]
pub struct PressureBalance {
    pub reference_pressure_pa: f64,
    pub natural_in_m3_h: f64,
    pub natural_out_m3_h: f64,
    pub total_in_m3_h: f64,
    pub path_flows_m3_h: Vec<f64>,
}

#[derive(Clone, Copy)]
struct PreparedPath {
    driving_pressure_pa: f64,
    coefficient: f64,
    exponent: f64,
}

impl PreparedPath {
    fn flow(self, reference_pressure_pa: f64) -> f64 {
        if self.coefficient == 0.0 { return 0.0; }
        let pressure = self.driving_pressure_pa - reference_pressure_pa;
        self.coefficient * pressure.signum() * pressure.abs().powf(self.exponent)
    }
}

/// ⚖️ Solves the steady mass balance for documented pressure paths and prescribed flow.
/// @see https://assets.publishing.service.gov.uk/media/6902358d3650bacb01af7086/hem-tp-06-infiltration-and-ventilation.pdf#page=7
pub fn solve_reference_pressure(inputs: &PressureInputs, paths: &[FlowPath]) -> Option<PressureBalance> {
    let thermal = [inputs.reference_temperature_k, inputs.reference_density_kg_m3,
        inputs.outside_temperature_k, inputs.inside_temperature_k];
    let loads = [inputs.site_wind_m_s, inputs.supply_kg_h, inputs.extract_kg_h];
    if thermal.iter().any(|value| !value.is_finite() || *value <= 0.0)
        || loads.iter().any(|value| !value.is_finite() || *value < 0.0)
    {
        return None;
    }
    let inside_density = inputs.reference_density_kg_m3 * (inputs.reference_temperature_k / inputs.inside_temperature_k);
    let outside_density = inputs.reference_density_kg_m3 * (inputs.reference_temperature_k / inputs.outside_temperature_k);
    if ![inside_density, outside_density].iter().all(|density| density.is_finite() && *density > 0.0) {
        return None;
    }

    let wind_head_pa = 0.5 * outside_density * inputs.site_wind_m_s.powi(2);
    let stack_head_pa_m = (inside_density - outside_density) * GRAVITY_M_S2;
    let mut prepared = Vec::with_capacity(paths.len());
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    let imposed = inputs.supply_kg_h - inputs.extract_kg_h;
    let driving_density = if imposed < 0.0 { outside_density } else { inside_density };
    let mut extra_pressure = f64::INFINITY;
    for path in paths {
        if !path.height_m.is_finite() || path.height_m < 0.0
            || !path.wind_pressure_coefficient.is_finite()
            || !path.coefficient_m3_h_pa_n.is_finite() || path.coefficient_m3_h_pa_n < 0.0
            || !(0.0 < path.exponent && path.exponent <= 1.0)
        {
            return None;
        }
        let driving = path.wind_pressure_coefficient * wind_head_pa + path.height_m * stack_head_pa_m;
        if !driving.is_finite() { return None; }
        let coefficient = path.coefficient_m3_h_pa_n;
        if coefficient > 0.0 {
            low = low.min(driving);
            high = high.max(driving);
            let loading = (imposed.abs() / driving_density / coefficient).powf(1.0 / path.exponent);
            extra_pressure = extra_pressure.min(loading);
        }
        prepared.push(PreparedPath { driving_pressure_pa: driving, coefficient, exponent: path.exponent });
    }
    if !low.is_finite() || !high.is_finite() || !extra_pressure.is_finite() { return None; }
    if imposed < 0.0 { low = (low - extra_pressure).next_down(); }
    if imposed > 0.0 { high = (high + extra_pressure).next_up(); }
    if !low.is_finite() || !high.is_finite() { return None; }
    let mut lower_rank = pressure_rank(low);
    let mut upper_rank = pressure_rank(high);

    while lower_rank <= upper_rank {
        let rank = lower_rank + (upper_rank - lower_rank) / 2;
        let pressure = pressure_at_rank(rank);
        let mut natural_in = 0.0;
        let mut natural_out = 0.0;
        for path in &prepared {
            let flow = path.flow(pressure);
            if !flow.is_finite() { return None; }
            natural_in += flow.max(0.0);
            natural_out += (-flow).max(0.0);
        }
        let mass_in = natural_in * outside_density + inputs.supply_kg_h;
        let mass_out = natural_out * inside_density + inputs.extract_kg_h;
        if !mass_in.is_finite() || !mass_out.is_finite() { return None; }
        let imbalance = mass_in - mass_out;
        if imbalance == 0.0 || imbalance.abs() / mass_in.max(mass_out) <= 1e-10 {
            let total_in_m3_h = mass_in / outside_density;
            return total_in_m3_h.is_finite().then(|| PressureBalance {
                reference_pressure_pa: pressure,
                natural_in_m3_h: natural_in,
                natural_out_m3_h: natural_out,
                total_in_m3_h,
                path_flows_m3_h: prepared.iter().map(|path| path.flow(pressure)).collect(),
            });
        }
        if imbalance > 0.0 { lower_rank = rank + 1; } else { upper_rank = rank - 1; }
    }
    None
}

const SIGN_BIT: u64 = 1 << 63;

/// 🔢 Preserves the ascending order of finite floating-point pressures as integer ranks.
fn pressure_rank(pressure: f64) -> u64 {
    let bits = pressure.to_bits();
    if pressure.is_sign_negative() { !bits } else { bits | SIGN_BIT }
}

fn pressure_at_rank(rank: u64) -> f64 {
    f64::from_bits(if rank & SIGN_BIT == 0 { !rank } else { rank & !SIGN_BIT })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equilibrium_matches_independent_neutral_witnesses() {
        for line in include_str!("🔣️.tsv").lines().skip(1) {
            let columns: Vec<_> = line.split('\t').collect();
            let at = |i: usize| columns[i].parse::<f64>().unwrap();
            let inputs = PressureInputs {
                reference_temperature_k: 293.15, reference_density_kg_m3: 1.2,
                outside_temperature_k: at(1), inside_temperature_k: at(2), site_wind_m_s: at(3),
                supply_kg_h: at(4), extract_kg_h: at(5),
            };
            let paths: Vec<_> = columns[6].split(';').map(|record| {
                let v: Vec<_> = record.split(':').map(|field| field.parse::<f64>().unwrap()).collect();
                FlowPath { height_m: v[0], wind_pressure_coefficient: v[1], coefficient_m3_h_pa_n: v[2], exponent: v[3] }
            }).collect();
            let result = solve_reference_pressure(&inputs, &paths);
            if columns[7] == "invalid" {
                assert!(result.is_none(), "{}", columns[0]);
                continue;
            }

            let result = result.unwrap();
            let actual = [result.reference_pressure_pa, result.natural_in_m3_h, result.natural_out_m3_h, result.total_in_m3_h];
            for (index, value) in actual.into_iter().enumerate() {
                let expected = at(7 + index);
                assert!((value - expected).abs() <= 1e-8 * expected.abs().max(1.0), "{}: {value} versus {expected}", columns[0]);
            }
            assert_eq!(result.path_flows_m3_h.len(), paths.len());
            assert!((result.path_flows_m3_h.iter().sum::<f64>() - (result.natural_in_m3_h - result.natural_out_m3_h)).abs() < 1e-10);
        }
    }


    #[test]
    fn small_exponents_and_small_imposed_loads_keep_relative_mass_accuracy() {
        let path = |coefficient, exponent| FlowPath {
            height_m: 0.0, wind_pressure_coefficient: 0.0, coefficient_m3_h_pa_n: coefficient, exponent,
        };
        let inputs = PressureInputs {
            reference_temperature_k: 293.15, reference_density_kg_m3: 1.2,
            outside_temperature_k: 293.15, inside_temperature_k: 293.15, site_wind_m_s: 0.0,
            supply_kg_h: 0.0, extract_kg_h: 3.6,
        };
        let tiny_pressure = solve_reference_pressure(&inputs, &[path(30.0, 0.01)]).unwrap();
        assert!((tiny_pressure.reference_pressure_pa / -1e-100 - 1.0).abs() < 1e-7);
        assert!((tiny_pressure.natural_in_m3_h - 3.0).abs() < 1e-9);
        let tiny_load = solve_reference_pressure(&PressureInputs { extract_kg_h: 1.2e-14, ..inputs }, &[path(1.0, 1.0)]).unwrap();
        assert!((tiny_load.reference_pressure_pa / -1e-14 - 1.0).abs() < 1e-9);
        assert!((tiny_load.total_in_m3_h / 1e-14 - 1.0).abs() < 1e-9);
    }
}
