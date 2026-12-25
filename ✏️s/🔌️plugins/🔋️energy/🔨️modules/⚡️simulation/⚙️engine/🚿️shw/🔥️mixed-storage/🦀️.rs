//! 🛢️ Fully mixed domestic hot water storage tank, solved exactly over one step with constant draw.
//!
//! 🔗️ EnergyPlus Engineering Reference, "Water Thermal Tanks (includes Water Heaters)", mixed tank
//! model (`WaterHeater:Mixed`, Modulate control): `m cp dT/dt = Q + UA (Ta - T) + ṁ cp (Tm - T)`.
//! The heater runs at capacity below the setpoint, modulates to hold it and is off above it. Draw is the
//! peak flow times the schedule fraction, taken from the tank at tank temperature and replaced by mains
//! water. Water properties are [`crate::props`] at the setpoint. No parasitics, part load curve or
//! dependence of the heat pump COP on temperature.

use crate::props::{water_cp_j_per_kg_k, water_density};
use semio_s_plugin_energy_engine_model::HeatSourceKind;
use semio_s_plugin_energy_engine_results::ledger::{Carrier, EndUse};
use serde::Deserialize;

/// 🛢️ Everything the user states about one tank and its heater; no field has a default.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct ShwTank {
    pub storage_volume_m3: f64,
    pub ua_w_per_k: f64,
    pub source: HeatSourceKind,
    pub efficiency: f64,
    pub heater_capacity_w: f64,
    pub setpoint_c: f64,
    pub mains_temperature_c: f64,
    pub ambient_temperature_c: f64,
    pub peak_draw_l_s: f64,
}

/// 📊️ Mean powers over one step and the tank temperature it ends at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShwStep {
    pub temperature_c: f64,
    pub mean_temperature_c: f64,
    pub heat_w: f64,
    pub purchased_w: f64,
    pub draw_w: f64,
    pub loss_w: f64,
    pub stored_w: f64,
    pub unmet_w: f64,
    pub carrier: Carrier,
}

impl ShwStep {
    /// ⚡️ The entry booked with `Ledger::book`.
    pub fn purchase(&self) -> (Carrier, EndUse, f64) {
        (self.carrier, EndUse::WaterSystems, self.purchased_w)
    }
}

impl ShwTank {
    /// ✅️ The code of the first impossible statement, translated by [`shw_text`].
    pub fn refusal(&self) -> Option<&'static str> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let not_negative = |value: f64| value.is_finite() && value >= 0.0;
        let efficiency = match self.source {
            HeatSourceKind::HeatPump => (self.efficiency.is_finite() && self.efficiency >= 1.0, "shw-cop"),
            HeatSourceKind::Electricity | HeatSourceKind::NaturalGas => (self.efficiency > 0.0 && self.efficiency <= 1.0, "shw-efficiency"),
        };
        [
            (positive(self.storage_volume_m3), "shw-volume"),
            (not_negative(self.ua_w_per_k), "shw-loss-coefficient"),
            efficiency,
            (positive(self.heater_capacity_w), "shw-capacity"),
            (self.setpoint_c > 0.0 && self.setpoint_c < 100.0, "shw-setpoint"),
            (self.mains_temperature_c >= 0.0 && self.mains_temperature_c < self.setpoint_c, "shw-mains-temperature"),
            (self.ambient_temperature_c.is_finite(), "shw-ambient-temperature"),
            (not_negative(self.peak_draw_l_s), "shw-peak-draw"),
        ]
        .into_iter()
        .find_map(|(holds, code)| (!holds).then_some(code))
    }

    /// ⏱️ Advances the tank by `dt_s` from `temperature_c`; a run starts at the setpoint.
    pub fn step(&self, temperature_c: f64, draw_fraction: f64, dt_s: f64) -> Result<ShwStep, &'static str> {
        if let Some(code) = self.refusal() {
            return Err(code);
        }
        if !(0.0..=1.0).contains(&draw_fraction) {
            return Err("shw-draw-fraction");
        }
        let density = water_density(self.setpoint_c);
        let cp = water_cp_j_per_kg_k(self.setpoint_c);
        let capacitance_j_k = density * self.storage_volume_m3 * cp;
        let draw_w_k = self.peak_draw_l_s / 1000.0 * draw_fraction * density * cp;
        let conductance_w_k = self.ua_w_per_k + draw_w_k;
        let surroundings_w = self.ua_w_per_k * self.ambient_temperature_c + draw_w_k * self.mains_temperature_c;
        let holding_w = conductance_w_k * self.setpoint_c - surroundings_w;
        let (mut temperature, mut remaining_s) = (temperature_c, dt_s);
        let (mut heat_j, mut temperature_s, mut deficit_k_s) = (0.0, 0.0, 0.0);
        while remaining_s > 0.0 {
            let heater_w = if temperature < self.setpoint_c {
                self.heater_capacity_w
            } else if temperature > self.setpoint_c {
                0.0
            } else if holding_w > self.heater_capacity_w {
                self.heater_capacity_w
            } else if holding_w < 0.0 {
                0.0
            } else {
                heat_j += holding_w * remaining_s;
                temperature_s += self.setpoint_c * remaining_s;
                break;
            };
            let source_w = heater_w + surroundings_w;
            let after = |time_s: f64| {
                if conductance_w_k == 0.0 {
                    temperature + source_w / capacitance_j_k * time_s
                } else {
                    let limit = source_w / conductance_w_k;
                    limit + (temperature - limit) * (-conductance_w_k * time_s / capacitance_j_k).exp()
                }
            };
            let (mut time_s, mut end) = (remaining_s, after(remaining_s));
            if temperature != self.setpoint_c && (temperature - self.setpoint_c) * (end - self.setpoint_c) <= 0.0 {
                let reached_s = if conductance_w_k == 0.0 {
                    capacitance_j_k * (self.setpoint_c - temperature) / source_w
                } else {
                    let limit = source_w / conductance_w_k;
                    capacitance_j_k / conductance_w_k * ((temperature - limit) / (self.setpoint_c - limit)).ln()
                };
                time_s = reached_s.min(remaining_s);
                end = self.setpoint_c;
            }
            let integral = if conductance_w_k == 0.0 { 0.5 * (temperature + end) * time_s } else { source_w / conductance_w_k * time_s + capacitance_j_k / conductance_w_k * (temperature - end) };
            heat_j += heater_w * time_s;
            temperature_s += integral;
            if temperature.min(end) < self.setpoint_c {
                deficit_k_s += self.setpoint_c * time_s - integral;
            }
            temperature = end;
            remaining_s -= time_s;
        }
        let mean_temperature_c = temperature_s / dt_s;
        let heat_w = heat_j / dt_s;
        let carrier = match self.source {
            HeatSourceKind::NaturalGas => Carrier::NaturalGas,
            HeatSourceKind::Electricity | HeatSourceKind::HeatPump => Carrier::Electricity,
        };
        Ok(ShwStep {
            temperature_c: temperature,
            mean_temperature_c,
            heat_w,
            purchased_w: heat_w / self.efficiency,
            draw_w: draw_w_k * (mean_temperature_c - self.mains_temperature_c),
            loss_w: self.ua_w_per_k * (mean_temperature_c - self.ambient_temperature_c),
            stored_w: capacitance_j_k * (temperature - temperature_c) / dt_s,
            unmet_w: draw_w_k * deficit_k_s / dt_s,
            carrier,
        })
    }
}

/// 🌐️ English and German field labels and refusals. There is no default language.
pub const SHW_TEXTS: &[(&str, &str, &str)] = &[
    ("storage_volume_m3", "Storage tank volume [m³]", "Speichervolumen [m³]"),
    ("ua_w_per_k", "Tank heat loss coefficient UA [W/K]", "Wärmeverlustkoeffizient UA des Speichers [W/K]"),
    ("source", "Heater energy source", "Energieträger des Wärmeerzeugers"),
    ("efficiency", "Efficiency or coefficient of performance", "Wirkungsgrad oder Leistungszahl"),
    ("heater_capacity_w", "Heating capacity [W]", "Heizleistung [W]"),
    ("setpoint_c", "Hot water setpoint temperature [°C]", "Warmwasser-Solltemperatur [°C]"),
    ("mains_temperature_c", "Mains water temperature [°C]", "Kaltwassertemperatur [°C]"),
    ("ambient_temperature_c", "Temperature around the tank [°C]", "Umgebungstemperatur des Speichers [°C]"),
    ("peak_draw_l_s", "Peak hot water draw [l/s]", "Maximale Warmwasserzapfung [l/s]"),
    ("schedule_id", "Draw schedule", "Zapfprofil"),
    ("shw-volume", "The tank volume must be greater than zero.", "Das Speichervolumen muss größer als null sein."),
    ("shw-loss-coefficient", "The heat loss coefficient must not be negative.", "Der Wärmeverlustkoeffizient darf nicht negativ sein."),
    ("shw-efficiency", "The efficiency must be greater than zero and at most one.", "Der Wirkungsgrad muss größer als null und höchstens eins sein."),
    ("shw-cop", "The coefficient of performance must be at least one.", "Die Leistungszahl muss mindestens eins sein."),
    ("shw-capacity", "The heating capacity must be greater than zero.", "Die Heizleistung muss größer als null sein."),
    ("shw-setpoint", "The setpoint must lie between 0 and 100 °C.", "Die Solltemperatur muss zwischen 0 und 100 °C liegen."),
    ("shw-mains-temperature", "The mains water temperature must be at least 0 °C and below the setpoint.", "Die Kaltwassertemperatur muss mindestens 0 °C betragen und unter der Solltemperatur liegen."),
    ("shw-ambient-temperature", "The temperature around the tank must be a number.", "Die Umgebungstemperatur des Speichers muss eine Zahl sein."),
    ("shw-peak-draw", "The peak draw must not be negative.", "Die maximale Zapfung darf nicht negativ sein."),
    ("shw-draw-fraction", "The draw schedule must lie between 0 and 1.", "Das Zapfprofil muss zwischen 0 und 1 liegen."),
];

/// 🌐️ The text of a code in `en` or `de`.
pub fn shw_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = SHW_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
