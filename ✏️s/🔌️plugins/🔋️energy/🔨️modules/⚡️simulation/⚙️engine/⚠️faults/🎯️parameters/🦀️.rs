//! 🎯️ Type specific fault parameters and the model input each fault changes. A fault books no energy itself:
//! the changed setpoint, efficiency, capacity or outdoor air is what the booking stages then use.
//!
//! 🔗️ EnergyPlus Engineering Reference, "Fault Models": "Thermostat/Humidistat Offset Faults" (a positive
//! offset means the thermostat reads high), "Boiler Fouling" and "Chiller Fouling" (rated values times a
//! factor). The stuck damper has no EnergyPlus counterpart. Severity and availability scale every effect.

use crate::error::Severity;
use crate::{DamperFault, DamperFaultKind, SensorOffsetFault, SensorUnit, SeveritySchedule};
use serde::Deserialize;

/// 🚪️ Where a faulty outdoor air damper goes.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum DamperStuckAt {
    Closed,
    Open,
    Leaking { leakage_fraction: f64 },
}

/// 🎛️ What one fault type needs stated.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum FaultParameters {
    ThermostatOffset { offset_k: f64 },
    BoilerDegradation { efficiency_factor: f64 },
    ChillerFouling { capacity_factor: f64, cop_factor: f64 },
    DamperStuck { stuck: DamperStuckAt },
}

/// ⚠️ One fault of one target.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Fault {
    pub severity: f64,
    pub parameters: FaultParameters,
}

fn scaled(value: f64, factor: f64, activation: f64) -> f64 {
    value * (1.0 - activation * (1.0 - factor))
}

impl Fault {
    /// ✅️ The code of the first impossible statement, translated by [`fault_text`].
    pub fn refusal(&self) -> Option<&'static str> {
        let factor = |value: f64| value > 0.0 && value <= 1.0;
        if !(0.0..=1.0).contains(&self.severity) {
            return Some("fault-severity");
        }
        let (holds, code) = match self.parameters {
            FaultParameters::ThermostatOffset { offset_k } => (offset_k.abs() <= 20.0, "fault-offset"),
            FaultParameters::BoilerDegradation { efficiency_factor } => (factor(efficiency_factor), "fault-factor"),
            FaultParameters::ChillerFouling { capacity_factor, cop_factor } => (factor(capacity_factor) && factor(cop_factor), "fault-factor"),
            FaultParameters::DamperStuck { stuck: DamperStuckAt::Leaking { leakage_fraction } } => (factor(leakage_fraction), "fault-leakage"),
            FaultParameters::DamperStuck { .. } => (true, ""),
        };
        (!holds).then_some(code)
    }

    /// 📅️ Severity times the availability schedule value of the hour.
    pub fn activation(&self, availability: f64) -> f64 {
        self.severity * availability.clamp(0.0, 1.0)
    }

    /// 🌡️ The setpoint the zone is really controlled to.
    pub fn setpoint_c(&self, stated_c: f64, availability: f64) -> f64 {
        let FaultParameters::ThermostatOffset { offset_k } = self.parameters else { return stated_c };
        let sensor = SensorOffsetFault { offset: offset_k, unit: SensorUnit::Celsius, schedule: SeveritySchedule::constant(self.activation(availability)), diagnostic_severity: Severity::Warning };
        sensor.correct_reading(stated_c, 0)
    }

    /// 🔥️ Boiler nominal efficiency.
    pub fn boiler_efficiency(&self, stated: f64, availability: f64) -> f64 {
        let FaultParameters::BoilerDegradation { efficiency_factor } = self.parameters else { return stated };
        scaled(stated, efficiency_factor, self.activation(availability))
    }

    /// 🌀️ Chiller reference capacity and COP.
    pub fn chiller(&self, capacity_w: f64, cop: f64, availability: f64) -> (f64, f64) {
        let FaultParameters::ChillerFouling { capacity_factor, cop_factor } = self.parameters else { return (capacity_w, cop) };
        let activation = self.activation(availability);
        (scaled(capacity_w, capacity_factor, activation), scaled(cop, cop_factor, activation))
    }

    /// 🌬️ Outdoor air fraction that passes when the controller commands `commanded`.
    pub fn outdoor_air_fraction(&self, commanded: f64, availability: f64) -> f64 {
        let FaultParameters::DamperStuck { stuck } = self.parameters else { return commanded };
        let kind = match stuck {
            DamperStuckAt::Closed => DamperFaultKind::StuckClosed,
            DamperStuckAt::Open => DamperFaultKind::StuckOpen,
            DamperStuckAt::Leaking { leakage_fraction } => DamperFaultKind::Leaking { leakage_fraction },
        };
        let damper = DamperFault { kind, design_position: commanded, schedule: SeveritySchedule::constant(self.activation(availability)), diagnostic_severity: Severity::Warning };
        damper.effective_position(commanded, 0)
    }
}

/// 🌐️ English and German field labels and refusals. There is no default language.
pub const FAULT_TEXTS: &[(&str, &str, &str)] = &[
    ("severity", "Fault severity (0 to 1)", "Fehlerschwere (0 bis 1)"),
    ("availability_schedule_id", "Fault availability schedule", "Verfügbarkeitszeitplan des Fehlers"),
    ("offset_k", "Thermostat reading error [K]", "Messfehler des Thermostats [K]"),
    ("efficiency_factor", "Remaining fraction of boiler efficiency", "Verbleibender Anteil des Kesselwirkungsgrads"),
    ("capacity_factor", "Remaining fraction of chiller capacity", "Verbleibender Anteil der Kälteleistung"),
    ("cop_factor", "Remaining fraction of chiller COP", "Verbleibender Anteil der Leistungszahl"),
    ("stuck", "Damper failure", "Klappenfehler"),
    ("leakage_fraction", "Damper leakage fraction", "Leckageanteil der Klappe"),
    ("fault-severity", "The severity must lie between 0 and 1.", "Die Fehlerschwere muss zwischen 0 und 1 liegen."),
    ("fault-offset", "The reading error must lie between -20 and 20 K.", "Der Messfehler muss zwischen -20 und 20 K liegen."),
    ("fault-factor", "A remaining fraction must be greater than zero and at most one.", "Ein verbleibender Anteil muss größer als null und höchstens eins sein."),
    ("fault-leakage", "The leakage fraction must be greater than zero and at most one.", "Der Leckageanteil muss größer als null und höchstens eins sein."),
];

/// 🌐️ The text of a code in `en` or `de`.
pub fn fault_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = FAULT_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
