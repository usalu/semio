//! 🚰️ Water use: the volume drawn in a step and the electricity of the booster pump that lifts it.
//!
//! 🔗️ EnergyPlus Engineering Reference, "Water System Components" (`WaterUse:Equipment`, peak flow rate
//! times schedule fraction) and "Pumps" (`P = V̇ Δp / η`). A pumping head of zero means mains pressure.

use semio_s_plugin_energy_engine_results::ledger::{Carrier, EndUse};
use serde::Deserialize;

/// 🚰️ Everything the user states about one water use; no field has a default.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct WaterUse {
    pub peak_flow_l_s: f64,
    pub pumping_head_pa: f64,
    pub pump_efficiency: f64,
}

/// 📊️ Water drawn over one step and the mean pump power.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterStep {
    pub volume_m3: f64,
    pub pump_w: f64,
}

impl WaterStep {
    /// ⚡️ The entry booked with `Ledger::book`; the volume is booked with `Ledger::book_water`.
    pub fn purchase(&self) -> (Carrier, EndUse, f64) {
        (Carrier::Electricity, EndUse::Pumps, self.pump_w)
    }
}

impl WaterUse {
    /// ✅️ The code of the first impossible statement, translated by [`water_text`].
    pub fn refusal(&self) -> Option<&'static str> {
        let not_negative = |value: f64| value.is_finite() && value >= 0.0;
        [(not_negative(self.peak_flow_l_s), "water-peak-flow"), (not_negative(self.pumping_head_pa), "water-pumping-head"), (self.pump_efficiency > 0.0 && self.pump_efficiency <= 1.0, "water-pump-efficiency")]
            .into_iter()
            .find_map(|(holds, code)| (!holds).then_some(code))
    }

    /// ⏱️ One step of `dt_s` at a use fraction.
    pub fn step(&self, fraction: f64, dt_s: f64) -> Result<WaterStep, &'static str> {
        if let Some(code) = self.refusal() {
            return Err(code);
        }
        if !(0.0..=1.0).contains(&fraction) {
            return Err("water-fraction");
        }
        let flow_m3_s = self.peak_flow_l_s / 1000.0 * fraction;
        Ok(WaterStep { volume_m3: flow_m3_s * dt_s, pump_w: flow_m3_s * self.pumping_head_pa / self.pump_efficiency })
    }
}

/// 🌐️ English and German field labels and refusals. There is no default language.
pub const WATER_TEXTS: &[(&str, &str, &str)] = &[
    ("peak_flow_l_s", "Peak water flow [l/s]", "Maximaler Wasservolumenstrom [l/s]"),
    ("schedule_id", "Use schedule", "Nutzungsprofil"),
    ("pumping_head_pa", "Booster pump pressure rise [Pa]", "Druckerhöhung der Pumpe [Pa]"),
    ("pump_efficiency", "Total pump efficiency", "Gesamtwirkungsgrad der Pumpe"),
    ("water_volume_m3", "Water use [m³]", "Wasserverbrauch [m³]"),
    ("water-peak-flow", "The peak flow must not be negative.", "Der maximale Volumenstrom darf nicht negativ sein."),
    ("water-pumping-head", "The pressure rise must not be negative.", "Die Druckerhöhung darf nicht negativ sein."),
    ("water-pump-efficiency", "The pump efficiency must be greater than zero and at most one.", "Der Pumpenwirkungsgrad muss größer als null und höchstens eins sein."),
    ("water-fraction", "The use schedule must lie between 0 and 1.", "Das Nutzungsprofil muss zwischen 0 und 1 liegen."),
];

/// 🌐️ The text of a code in `en` or `de`.
pub fn water_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = WATER_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
