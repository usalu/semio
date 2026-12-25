//! 🗜️ Refrigeration system: identical compressors on manufacturer polynomials and one air cooled condenser.
//!
//! 🔗️ EnergyPlus Engineering Reference, "Refrigeration Compressor Racks and Detailed Systems": compressor
//! capacity and power from the ten AHRI 540 coefficients in suction `S` and discharge `D` saturation
//! temperature, air cooled condenser `Q = (Q_rated / TD_rated) (T_cond - T_db)` with a lowest condensing
//! temperature and fans cycling there, compressors cycling at part load.

use semio_s_plugin_energy_engine_results::ledger::{Carrier, EndUse};
use serde::Deserialize;

/// ❄️ Everything the user states about one system; no field has a default.
///
/// Coefficients follow AHRI 540: `c1 + c2 S + c3 D + c4 S² + c5 S D + c6 D² + c7 S³ + c8 D S² + c9 S D² + c10 D³`
/// in W and °C.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct RefrigerationPlant {
    pub design_load_w: f64,
    pub evaporating_temperature_c: f64,
    pub compressor_count: u32,
    pub capacity_coefficients: [f64; 10],
    pub power_coefficients: [f64; 10],
    pub condenser_rated_rejection_w: f64,
    pub condenser_rated_temperature_difference_k: f64,
    pub condenser_fan_power_w: f64,
    pub minimum_condensing_temperature_c: f64,
    pub maximum_condensing_temperature_c: f64,
    pub defrost_power_w: f64,
}

/// 📊️ Mean powers over one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefrigerationStep {
    pub condensing_temperature_c: f64,
    pub served_w: f64,
    pub compressor_w: f64,
    pub fan_w: f64,
    pub defrost_w: f64,
    pub rejected_w: f64,
    pub unmet_w: f64,
}

impl RefrigerationStep {
    /// ⚡️ The entry booked with `Ledger::book`.
    pub fn purchase(&self) -> (Carrier, EndUse, f64) {
        (Carrier::Electricity, EndUse::Refrigeration, self.compressor_w + self.fan_w + self.defrost_w)
    }
}

fn polynomial(c: &[f64; 10], s: f64, d: f64) -> f64 {
    c[0] + c[1] * s + c[2] * d + c[3] * s * s + c[4] * s * d + c[5] * d * d + c[6] * s * s * s + c[7] * d * s * s + c[8] * s * d * d + c[9] * d * d * d
}

impl RefrigerationPlant {
    /// ✅️ The code of the first impossible statement, translated by [`refrigeration_text`].
    pub fn refusal(&self) -> Option<&'static str> {
        let positive = |value: f64| value.is_finite() && value > 0.0;
        let not_negative = |value: f64| value.is_finite() && value >= 0.0;
        [
            (not_negative(self.design_load_w), "refrigeration-load"),
            (self.evaporating_temperature_c.is_finite() && self.evaporating_temperature_c < self.minimum_condensing_temperature_c, "refrigeration-evaporating"),
            (self.compressor_count > 0, "refrigeration-compressors"),
            (self.capacity_coefficients.iter().chain(&self.power_coefficients).all(|c| c.is_finite()), "refrigeration-curve"),
            (positive(self.condenser_rated_rejection_w), "refrigeration-condenser"),
            (positive(self.condenser_rated_temperature_difference_k), "refrigeration-temperature-difference"),
            (not_negative(self.condenser_fan_power_w), "refrigeration-fan"),
            (self.maximum_condensing_temperature_c.is_finite() && self.minimum_condensing_temperature_c < self.maximum_condensing_temperature_c, "refrigeration-condensing-range"),
            (not_negative(self.defrost_power_w), "refrigeration-defrost"),
        ]
        .into_iter()
        .find_map(|(holds, code)| (!holds).then_some(code))
    }

    /// 🌡️ Cooling served, compressor power and run fraction at one condensing temperature.
    fn compressors(&self, load_w: f64, condensing_c: f64) -> Result<(f64, f64), &'static str> {
        let count = f64::from(self.compressor_count);
        let capacity = count * polynomial(&self.capacity_coefficients, self.evaporating_temperature_c, condensing_c);
        let power = count * polynomial(&self.power_coefficients, self.evaporating_temperature_c, condensing_c);
        if !(capacity > 0.0 && power > 0.0) {
            return Err("refrigeration-curve");
        }
        let served = load_w.min(capacity);
        Ok((served, power * served / capacity))
    }

    /// ⏱️ One step at a load fraction, a defrost fraction and the outdoor dry-bulb.
    pub fn step(&self, load_fraction: f64, defrost_fraction: f64, outdoor_c: f64) -> Result<RefrigerationStep, &'static str> {
        if let Some(code) = self.refusal() {
            return Err(code);
        }
        if !(0.0..=1.0).contains(&load_fraction) || !(0.0..=1.0).contains(&defrost_fraction) {
            return Err("refrigeration-fraction");
        }
        let load_w = self.design_load_w * load_fraction;
        let defrost_w = self.defrost_power_w * defrost_fraction;
        let conductance = self.condenser_rated_rejection_w / self.condenser_rated_temperature_difference_k;
        let required = |condensing_c: f64| {
            let (served, power) = self.compressors(load_w, condensing_c)?;
            Ok::<f64, &'static str>(self.minimum_condensing_temperature_c.max(outdoor_c + (served + power) / conductance))
        };
        let tripped = RefrigerationStep { condensing_temperature_c: self.maximum_condensing_temperature_c, defrost_w, unmet_w: load_w, ..RefrigerationStep::default() };
        let mut low = self.minimum_condensing_temperature_c.max(outdoor_c);
        let mut high = self.maximum_condensing_temperature_c;
        if low > high || (load_w > 0.0 && required(high)? > high) {
            return Ok(tripped);
        }
        if load_w == 0.0 {
            return Ok(RefrigerationStep { condensing_temperature_c: low, defrost_w, ..RefrigerationStep::default() });
        }
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            if required(middle)? > middle {
                low = middle;
            } else {
                high = middle;
            }
        }
        let (served_w, compressor_w) = self.compressors(load_w, high)?;
        let rejected_w = served_w + compressor_w;
        let fan_share = (rejected_w / (conductance * (high - outdoor_c))).min(1.0);
        Ok(RefrigerationStep { condensing_temperature_c: high, served_w, compressor_w, fan_w: self.condenser_fan_power_w * fan_share, defrost_w, rejected_w, unmet_w: load_w - served_w })
    }
}

/// 🌐️ English and German field labels and refusals. There is no default language.
pub const REFRIGERATION_TEXTS: &[(&str, &str, &str)] = &[
    ("design_load_w", "Design cooling load of the cases [W]", "Auslegungs-Kühllast der Kühlstellen [W]"),
    ("load_schedule_id", "Load schedule", "Lastzeitplan"),
    ("evaporating_temperature_c", "Evaporating temperature [°C]", "Verdampfungstemperatur [°C]"),
    ("compressor_count", "Number of identical compressors", "Anzahl gleicher Verdichter"),
    ("capacity_coefficients", "Compressor capacity coefficients (AHRI 540) [W]", "Verdichter-Kälteleistungskoeffizienten (AHRI 540) [W]"),
    ("power_coefficients", "Compressor power coefficients (AHRI 540) [W]", "Verdichter-Leistungsaufnahmekoeffizienten (AHRI 540) [W]"),
    ("condenser_rated_rejection_w", "Rated condenser heat rejection [W]", "Nenn-Verflüssigerleistung [W]"),
    ("condenser_rated_temperature_difference_k", "Rated condenser temperature difference [K]", "Nenn-Temperaturdifferenz des Verflüssigers [K]"),
    ("condenser_fan_power_w", "Condenser fan power [W]", "Ventilatorleistung des Verflüssigers [W]"),
    ("minimum_condensing_temperature_c", "Lowest condensing temperature [°C]", "Niedrigste Verflüssigungstemperatur [°C]"),
    ("maximum_condensing_temperature_c", "Highest condensing temperature [°C]", "Höchste Verflüssigungstemperatur [°C]"),
    ("defrost_power_w", "Electric defrost power [W]", "Elektrische Abtauleistung [W]"),
    ("defrost_schedule_id", "Defrost schedule", "Abtauzeitplan"),
    ("refrigeration-load", "The design load must not be negative.", "Die Auslegungslast darf nicht negativ sein."),
    ("refrigeration-evaporating", "The evaporating temperature must lie below the lowest condensing temperature.", "Die Verdampfungstemperatur muss unter der niedrigsten Verflüssigungstemperatur liegen."),
    ("refrigeration-compressors", "At least one compressor is required.", "Mindestens ein Verdichter ist erforderlich."),
    ("refrigeration-curve", "The compressor coefficients give no positive capacity and power at the operating point.", "Die Verdichterkoeffizienten ergeben am Betriebspunkt keine positive Kälteleistung und Leistungsaufnahme."),
    ("refrigeration-condenser", "The rated heat rejection must be greater than zero.", "Die Nenn-Verflüssigerleistung muss größer als null sein."),
    ("refrigeration-temperature-difference", "The rated temperature difference must be greater than zero.", "Die Nenn-Temperaturdifferenz muss größer als null sein."),
    ("refrigeration-fan", "The fan power must not be negative.", "Die Ventilatorleistung darf nicht negativ sein."),
    ("refrigeration-condensing-range", "The highest condensing temperature must exceed the lowest.", "Die höchste Verflüssigungstemperatur muss über der niedrigsten liegen."),
    ("refrigeration-defrost", "The defrost power must not be negative.", "Die Abtauleistung darf nicht negativ sein."),
    ("refrigeration-fraction", "Load and defrost schedules must lie between 0 and 1.", "Last- und Abtauzeitplan müssen zwischen 0 und 1 liegen."),
];

/// 🌐️ The text of a code in `en` or `de`.
pub fn refrigeration_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = REFRIGERATION_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
