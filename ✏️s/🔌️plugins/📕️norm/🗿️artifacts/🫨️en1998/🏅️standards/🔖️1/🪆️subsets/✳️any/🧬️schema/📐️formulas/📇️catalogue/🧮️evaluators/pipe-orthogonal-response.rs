//! 🧭️ Combination of independently evaluated horizontal pipeline actions.

use crate::part_1::horizontal_component_envelope;

#[derive(Clone, Copy)]
pub enum Method {
    Srss,
    HundredThirty,
}

impl Method {
    /// 🧮️ Combines signed effects for the same response component and refuses nonfinite results.
    pub fn combine(self, x: f64, y: f64) -> Option<f64> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        let value = match self {
            Self::Srss => x.hypot(y),
            Self::HundredThirty => horizontal_component_envelope(x, y),
        };
        value.is_finite().then_some(value)
    }

    /// 🏷️ Describes the calculation selected for the component.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Self::Srss => ("Square root of the sum of squares", "Quadratwurzel aus der Summe der Quadrate"),
            Self::HundredThirty => ("Envelope of both 100% and 30% combinations", "Einhüllende beider Kombinationen aus 100 % und 30 %"),
        }
    }
}
