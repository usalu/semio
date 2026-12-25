//! 🎚️ Hours outside the thermostat setpoint band: the hourly rule and its English and German texts.

/// 🤏️ How far the hourly mean air temperature may miss a setpoint before the hour counts.
pub const SETPOINT_TOLERANCE_K: f64 = 0.2;

/// 🚧️ Whether an hour lies `[below the heating, above the cooling]` setpoint; a missing setpoint never counts.
pub fn setpoint_misses(air_temperature_c: f64, heating_setpoint_c: Option<f64>, cooling_setpoint_c: Option<f64>) -> [bool; 2] {
    [heating_setpoint_c.is_some_and(|setpoint| air_temperature_c < setpoint - SETPOINT_TOLERANCE_K), cooling_setpoint_c.is_some_and(|setpoint| air_temperature_c > setpoint + SETPOINT_TOLERANCE_K)]
}

/// 💬️ `(key, English, German)` of every text a setpoint hours table shows.
pub const SETPOINT_TEXTS: [(&str, &str, &str); 3] = [
    ("setpoint-below-heating", "Below heating setpoint [h]", "Unter Heizsollwert [h]"),
    ("setpoint-above-cooling", "Above cooling setpoint [h]", "Über Kühlsollwert [h]"),
    ("setpoint-rule", "Hours whose mean air temperature misses the setpoint by more than 0.2 K; zones without a thermostat count none.", "Stunden, deren mittlere Lufttemperatur den Sollwert um mehr als 0,2 K verfehlt; Zonen ohne Thermostat zählen keine."),
];

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
