//! 🕸️ Multizone airflow network: cracks and large openings between zones and outdoors, stack and wind driven.
//!
//! 🔗️ EnergyPlus Engineering Reference, "AirflowNetwork Model": "Surface Crack" (`m = C_T C_Q ΔPⁿ`),
//! "Large Openings" (flow integrated over the opening height, both directions), "Wind Pressure" and
//! "Newton Method". Zone pressures are stated at the building datum; air at height `z` has pressure
//! `P - ρ g z`, outdoors `0.5 ρ Cp (r V)² - ρ g z`. Below 0.001 Pa the power law is linear in `ΔP`.

use crate::props::{moist_air_cp_j_per_kg_k, moist_air_density};
use crate::units::GRAVITY;
use serde::Deserialize;

const LAMINAR_PA: f64 = 1e-3;
const RESIDUAL_KG_S: f64 = 1e-9;
const REFERENCE_PRESSURE_PA: f64 = 101_325.0;
const REFERENCE_TEMPERATURE_C: f64 = 20.0;

/// 🔗️ What one path is made of; a crack coefficient is stated at 20 °C, 101325 Pa and dry air.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum AfComponent {
    Crack { flow_coefficient_kg_s: f64, flow_exponent: f64 },
    Opening { discharge_coefficient: f64, width_m: f64, height_m: f64 },
}

/// 🚪️ What lies on the far side of a path; wind pressure coefficients are equally spaced from north.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum AfBoundary {
    Zone(u32),
    Outdoors { wind_pressure_coefficients: Vec<f64> },
}

/// 🧵️ One path; `elevation_m` is the crack height or the opening centre above the building datum.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AfPath {
    pub zone_id: u32,
    pub neighbour: AfBoundary,
    pub elevation_m: f64,
    pub component: AfComponent,
}

/// 🕸️ The network; `wind_speed_ratio` is local reference wind speed over weather file wind speed.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AfMultizone {
    pub zone_ids: Vec<u32>,
    pub paths: Vec<AfPath>,
    pub wind_speed_ratio: f64,
}

/// 🌡️ State of one body of air.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct AfAir {
    pub temperature_c: f64,
    pub humidity_ratio: f64,
}

/// 🌦️ Boundary conditions of one solve; `zones` follows `zone_ids`, `open_fractions` follows `paths`.
#[derive(Clone, Copy, Debug)]
pub struct AfConditions<'a> {
    pub outdoor: AfAir,
    pub pressure_pa: f64,
    pub wind_speed_m_s: f64,
    pub wind_direction_deg: f64,
    pub zones: &'a [AfAir],
    pub open_fractions: &'a [f64],
}

/// 🧮️ Zone pressures at the datum and the progress of the Newton iteration that finds them.
#[derive(Clone, Debug, PartialEq)]
pub struct AfSolve {
    pub pressures_pa: Vec<f64>,
    pub residual_kg_s: f64,
    pub iterations: u32,
}

impl AfSolve {
    pub fn converged(&self) -> bool {
        self.residual_kg_s <= RESIDUAL_KG_S
    }
}

/// 💨️ What enters one zone: outdoor air as volume at outdoor density, and air from other zones.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AfZoneExchange {
    pub outdoor_air_m3_s: f64,
    pub outdoor_mass_kg_s: f64,
    pub mixing_mass_kg_s: f64,
    pub mixing_w_k: f64,
    pub mixing_temperature_c: f64,
    pub mixing_humidity_ratio: f64,
}

fn viscosity_m2_s(temperature_c: f64, density: f64) -> f64 {
    (1.714_32e-5 + 4.828e-8 * temperature_c) / density
}

impl AfMultizone {
    /// ✅️ The code of the first impossible statement, translated by [`airflow_text`].
    pub fn refusal(&self) -> Option<&'static str> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if self.zone_ids.is_empty() || self.zone_ids.iter().enumerate().any(|(index, id)| self.zone_ids[..index].contains(id)) {
            return Some("airflow-zones");
        }
        if !(self.wind_speed_ratio > 0.0 && self.wind_speed_ratio <= 2.0) {
            return Some("airflow-wind-speed-ratio");
        }
        for path in &self.paths {
            let known = |id: &u32| self.zone_ids.contains(id);
            let ends = match &path.neighbour {
                AfBoundary::Zone(other) => known(other) && *other != path.zone_id,
                AfBoundary::Outdoors { .. } => true,
            };
            if !known(&path.zone_id) || !ends || !path.elevation_m.is_finite() {
                return Some("airflow-zone-reference");
            }
            if let AfBoundary::Outdoors { wind_pressure_coefficients: table } = &path.neighbour {
                if table.is_empty() || table.len() > 36 || table.iter().any(|cp| !(cp.abs() <= 2.0)) {
                    return Some("airflow-wind-coefficients");
                }
            }
            match path.component {
                AfComponent::Crack { flow_coefficient_kg_s, flow_exponent } => {
                    if !positive(flow_coefficient_kg_s) {
                        return Some("airflow-coefficient");
                    }
                    if !(0.5..=1.0).contains(&flow_exponent) {
                        return Some("airflow-exponent");
                    }
                }
                AfComponent::Opening { discharge_coefficient, width_m, height_m } => {
                    if !(discharge_coefficient > 0.0 && discharge_coefficient <= 1.0) {
                        return Some("airflow-discharge");
                    }
                    if !positive(width_m) || !positive(height_m) {
                        return Some("airflow-opening-size");
                    }
                }
            }
        }
        let mut reached: Vec<u32> = self.paths.iter().filter(|path| matches!(path.neighbour, AfBoundary::Outdoors { .. })).map(|path| path.zone_id).collect();
        let mut next = 0;
        while next < reached.len() {
            let from = reached[next];
            for path in &self.paths {
                if let AfBoundary::Zone(other) = path.neighbour {
                    for (here, there) in [(path.zone_id, other), (other, path.zone_id)] {
                        if here == from && !reached.contains(&there) {
                            reached.push(there);
                        }
                    }
                }
            }
            next += 1;
        }
        (!self.zone_ids.iter().all(|id| reached.contains(id))).then_some("airflow-isolated-zone")
    }

    /// 🏁️ Admits one solve; every following [`Self::iterate`] is one bounded Newton step.
    pub fn start(&self, conditions: &AfConditions<'_>) -> Result<AfSolve, &'static str> {
        if let Some(code) = self.refusal() {
            return Err(code);
        }
        let fits = conditions.zones.len() == self.zone_ids.len() && conditions.open_fractions.len() == self.paths.len();
        if !fits || conditions.open_fractions.iter().any(|open| !(0.0..=1.0).contains(open)) || !(conditions.pressure_pa > 0.0) || !(conditions.wind_speed_m_s >= 0.0) {
            return Err("airflow-conditions");
        }
        let pressures_pa = vec![0.0; self.zone_ids.len()];
        let residual_kg_s = norm(&self.residuals(&pressures_pa, conditions));
        Ok(AfSolve { pressures_pa, residual_kg_s, iterations: 0 })
    }

    fn zone(&self, id: u32) -> usize {
        self.zone_ids.iter().position(|candidate| *candidate == id).unwrap_or(0)
    }

    fn wind_coefficient(table: &[f64], direction_deg: f64) -> f64 {
        let position = direction_deg.rem_euclid(360.0) * table.len() as f64 / 360.0;
        let below = position.floor();
        let at = |index: usize| table[index % table.len()];
        at(below as usize) + (position - below) * (at(below as usize + 1) - at(below as usize))
    }

    /// ↔️ Mass flows of one path, out of `zone_id` and into it, both not negative.
    fn flows(&self, index: usize, pressures: &[f64], conditions: &AfConditions<'_>) -> (f64, f64) {
        let path = &self.paths[index];
        let here = self.zone(path.zone_id);
        let near = conditions.zones[here];
        let (far, far_pa) = match &path.neighbour {
            AfBoundary::Zone(other) => (conditions.zones[self.zone(*other)], pressures[self.zone(*other)]),
            AfBoundary::Outdoors { wind_pressure_coefficients } => {
                let speed = self.wind_speed_ratio * conditions.wind_speed_m_s;
                let density = moist_air_density(conditions.outdoor.temperature_c, conditions.outdoor.humidity_ratio, conditions.pressure_pa);
                (conditions.outdoor, 0.5 * density * Self::wind_coefficient(wind_pressure_coefficients, conditions.wind_direction_deg) * speed * speed)
            }
        };
        let density = |air: AfAir| moist_air_density(air.temperature_c, air.humidity_ratio, conditions.pressure_pa);
        let (near_density, far_density) = (density(near), density(far));
        let at_datum = pressures[here] - far_pa;
        let slope = -(near_density - far_density) * GRAVITY;
        match path.component {
            AfComponent::Crack { flow_coefficient_kg_s, flow_exponent: n } => {
                let difference = at_datum + slope * path.elevation_m;
                let (air, upstream) = if difference >= 0.0 { (near, near_density) } else { (far, far_density) };
                let reference = moist_air_density(REFERENCE_TEMPERATURE_C, 0.0, REFERENCE_PRESSURE_PA);
                let correction = (reference / upstream).powf(n - 1.0) * (viscosity_m2_s(REFERENCE_TEMPERATURE_C, reference) / viscosity_m2_s(air.temperature_c, upstream)).powf(2.0 * n - 1.0);
                let magnitude = difference.abs();
                let flow = correction * flow_coefficient_kg_s * if magnitude < LAMINAR_PA { magnitude * LAMINAR_PA.powf(n - 1.0) } else { magnitude.powf(n) };
                if difference >= 0.0 {
                    (flow, 0.0)
                } else {
                    (0.0, flow)
                }
            }
            AfComponent::Opening { discharge_coefficient, width_m, height_m } => {
                let width = discharge_coefficient * width_m * conditions.open_fractions[index];
                let bottom = at_datum + slope * (path.elevation_m - 0.5 * height_m);
                let top = bottom + slope * height_m;
                let integral = |sign: f64| {
                    if (top - bottom).abs() < 1e-7 {
                        let difference = (sign * 0.5 * (top + bottom)).max(0.0);
                        height_m * if difference < LAMINAR_PA { difference / LAMINAR_PA.sqrt() } else { difference.sqrt() }
                    } else {
                        2.0 / (3.0 * sign * slope) * ((sign * top).max(0.0).powf(1.5) - (sign * bottom).max(0.0).powf(1.5))
                    }
                };
                (width * (2.0 * near_density).sqrt() * integral(1.0), width * (2.0 * far_density).sqrt() * integral(-1.0))
            }
        }
    }

    fn residuals(&self, pressures: &[f64], conditions: &AfConditions<'_>) -> Vec<f64> {
        let mut residuals = vec![0.0; self.zone_ids.len()];
        for (index, path) in self.paths.iter().enumerate() {
            let (out, into) = self.flows(index, pressures, conditions);
            residuals[self.zone(path.zone_id)] += into - out;
            if let AfBoundary::Zone(other) = path.neighbour {
                residuals[self.zone(other)] += out - into;
            }
        }
        residuals
    }

    /// 🔁️ One Newton step with backtracking; `true` once every zone's mass balance closes.
    pub fn iterate(&self, solve: &mut AfSolve, conditions: &AfConditions<'_>) -> bool {
        if solve.converged() {
            return true;
        }
        let order = self.zone_ids.len();
        let residuals = self.residuals(&solve.pressures_pa, conditions);
        let mut matrix = vec![0.0; order * order];
        for (index, path) in self.paths.iter().enumerate() {
            let here = self.zone(path.zone_id);
            let step = 1e-6;
            let net = |shift: f64| {
                let mut pressures = solve.pressures_pa.clone();
                pressures[here] += shift;
                let (out, into) = self.flows(index, &pressures, conditions);
                out - into
            };
            let slope = (net(step) - net(-step)) / (2.0 * step);
            matrix[here * order + here] -= slope;
            if let AfBoundary::Zone(other) = path.neighbour {
                let there = self.zone(other);
                matrix[there * order + there] -= slope;
                matrix[here * order + there] += slope;
                matrix[there * order + here] += slope;
            }
        }
        let change = solve_linear(matrix, residuals.iter().map(|residual| -residual).collect());
        let before = norm(&residuals);
        let mut factor = 1.0;
        for _ in 0..30 {
            let trial: Vec<f64> = solve.pressures_pa.iter().zip(&change).map(|(pressure, delta)| pressure + factor * delta).collect();
            let after = norm(&self.residuals(&trial, conditions));
            if after < before {
                solve.pressures_pa = trial;
                solve.residual_kg_s = after;
                break;
            }
            factor *= 0.5;
        }
        solve.iterations += 1;
        solve.converged()
    }

    /// 📤️ Inflows per zone, in `zone_ids` order, at the solved pressures.
    pub fn exchange(&self, solve: &AfSolve, conditions: &AfConditions<'_>) -> Vec<AfZoneExchange> {
        let mut zones = vec![AfZoneExchange::default(); self.zone_ids.len()];
        let mix = |zone: &mut AfZoneExchange, mass: f64, air: AfAir| {
            let capacity = mass * moist_air_cp_j_per_kg_k(air.humidity_ratio);
            zone.mixing_mass_kg_s += mass;
            zone.mixing_w_k += capacity;
            zone.mixing_temperature_c += capacity * air.temperature_c;
            zone.mixing_humidity_ratio += mass * air.humidity_ratio;
        };
        for (index, path) in self.paths.iter().enumerate() {
            let (out, into) = self.flows(index, &solve.pressures_pa, conditions);
            let here = self.zone(path.zone_id);
            match path.neighbour {
                AfBoundary::Zone(other) => {
                    let there = self.zone(other);
                    mix(&mut zones[here], into, conditions.zones[there]);
                    mix(&mut zones[there], out, conditions.zones[here]);
                }
                AfBoundary::Outdoors { .. } => zones[here].outdoor_mass_kg_s += into,
            }
        }
        let outdoor_density = moist_air_density(conditions.outdoor.temperature_c, conditions.outdoor.humidity_ratio, conditions.pressure_pa);
        for zone in &mut zones {
            zone.outdoor_air_m3_s = zone.outdoor_mass_kg_s / outdoor_density;
            if zone.mixing_mass_kg_s > 0.0 {
                zone.mixing_temperature_c /= zone.mixing_w_k;
                zone.mixing_humidity_ratio /= zone.mixing_mass_kg_s;
            }
        }
        zones
    }
}

fn norm(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |largest, value| value.abs().max(largest))
}

/// 🧮️ Gaussian elimination with partial pivoting; an unconnected unknown stays unchanged.
fn solve_linear(mut matrix: Vec<f64>, mut rhs: Vec<f64>) -> Vec<f64> {
    let order = rhs.len();
    for column in 0..order {
        let pivot = (column..order).max_by(|a, b| matrix[a * order + column].abs().total_cmp(&matrix[b * order + column].abs())).unwrap_or(column);
        for entry in 0..order {
            matrix.swap(column * order + entry, pivot * order + entry);
        }
        rhs.swap(column, pivot);
        let diagonal = matrix[column * order + column];
        if diagonal.abs() < 1e-14 {
            continue;
        }
        for row in column + 1..order {
            let factor = matrix[row * order + column] / diagonal;
            for entry in column..order {
                matrix[row * order + entry] -= factor * matrix[column * order + entry];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    let mut solution = vec![0.0; order];
    for row in (0..order).rev() {
        let diagonal = matrix[row * order + row];
        if diagonal.abs() >= 1e-14 {
            let known: f64 = (row + 1..order).map(|column| matrix[row * order + column] * solution[column]).sum();
            solution[row] = (rhs[row] - known) / diagonal;
        }
    }
    solution
}

/// 🌐️ English and German field labels and refusals. There is no default language.
pub const AIRFLOW_TEXTS: &[(&str, &str, &str)] = &[
    ("zone_ids", "Zones in the airflow network", "Zonen im Luftströmungsnetz"),
    ("paths", "Airflow paths", "Strömungswege"),
    ("zone_id", "Zone", "Zone"),
    ("neighbour", "Other side", "Gegenseite"),
    ("elevation_m", "Height of the crack or opening centre [m]", "Höhe der Fuge oder Öffnungsmitte [m]"),
    ("flow_coefficient_kg_s", "Air mass flow coefficient at 1 Pa [kg/s]", "Luftmassenstrom-Koeffizient bei 1 Pa [kg/s]"),
    ("flow_exponent", "Flow exponent", "Strömungsexponent"),
    ("discharge_coefficient", "Discharge coefficient", "Durchflussbeiwert"),
    ("width_m", "Opening width [m]", "Öffnungsbreite [m]"),
    ("height_m", "Opening height [m]", "Öffnungshöhe [m]"),
    ("schedule_id", "Opening schedule", "Öffnungszeitplan"),
    ("wind_pressure_coefficients", "Wind pressure coefficients by wind direction", "Winddruckbeiwerte je Windrichtung"),
    ("wind_speed_ratio", "Local wind speed over weather file wind speed", "Verhältnis der lokalen Windgeschwindigkeit zur Wetterdatei"),
    ("airflow-zones", "The network needs at least one zone and names each zone once.", "Das Netz braucht mindestens eine Zone und nennt jede Zone nur einmal."),
    ("airflow-zone-reference", "A path must join a network zone to another network zone or to outdoors.", "Ein Strömungsweg muss eine Netzzone mit einer anderen Netzzone oder mit außen verbinden."),
    ("airflow-coefficient", "The flow coefficient must be greater than zero.", "Der Strömungskoeffizient muss größer als null sein."),
    ("airflow-exponent", "The flow exponent must lie between 0.5 and 1.", "Der Strömungsexponent muss zwischen 0,5 und 1 liegen."),
    ("airflow-discharge", "The discharge coefficient must be greater than zero and at most one.", "Der Durchflussbeiwert muss größer als null und höchstens eins sein."),
    ("airflow-opening-size", "Width and height of an opening must be greater than zero.", "Breite und Höhe einer Öffnung müssen größer als null sein."),
    ("airflow-wind-coefficients", "State 1 to 36 wind pressure coefficients between -2 and 2.", "Geben Sie 1 bis 36 Winddruckbeiwerte zwischen -2 und 2 an."),
    ("airflow-wind-speed-ratio", "The wind speed ratio must be greater than zero and at most two.", "Das Windgeschwindigkeitsverhältnis muss größer als null und höchstens zwei sein."),
    ("airflow-isolated-zone", "Every zone needs a chain of paths to outdoors.", "Jede Zone braucht eine Kette von Strömungswegen nach außen."),
    ("airflow-conditions", "The boundary conditions do not fit the network.", "Die Randbedingungen passen nicht zum Netz."),
];

/// 🌐️ The text of a code in `en` or `de`.
pub fn airflow_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = AIRFLOW_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
