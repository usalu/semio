//! 📏️ The one place a typed IP value becomes SI: an action whose arguments carry `unit` (a
//! [`Dimension`](semio_s_artifact_energy_model_editor_config::display_units::Dimension) id) holds its `value` in the IP unit of that
//! quantity. Commands, mutations and history stay SI; without `unit` an action is SI already.

use semio_framework_value::DslValue;
use semio_s_artifact_energy_model_editor_config::display_units::{Dimension, UnitSystem};

fn text_of(value: &DslValue) -> Option<String> {
    value.as_str().map(str::to_owned).or_else(|| value.as_f64().map(|number| number.to_string()))
}

/// 🔁️ `args` with `value` in SI, or `None` when they name no `unit`. `held` is the SI text the control was filled
/// from; when absent, the entry `field` names holds it (the thermostat restates all its values). An unknown `unit`
/// drops `value`, so the command's own refusal answers instead of an unconverted number entering the model.
pub fn in_si(args: Option<&DslValue>) -> Option<DslValue> {
    let args = args?;
    let unit = args.get("unit")?.as_str()?;
    let DslValue::Object(entries) = args else { return None };
    let held = args.get("held").or_else(|| args.get(args.get("field")?.as_str()?)).and_then(text_of).unwrap_or_default();
    let value = Dimension::from_id(unit).and_then(|dimension| Some(UnitSystem::Ip.entered(dimension, &text_of(args.get("value")?)?, &held)));
    let mut out: Vec<(String, DslValue)> = entries.iter().filter(|(key, _)| !matches!(key.as_str(), "unit" | "held" | "value")).cloned().collect();
    out.extend(value.map(|value| ("value".to_string(), DslValue::String(value))));
    Some(DslValue::Object(out))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
