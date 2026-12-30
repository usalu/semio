//! 🌉️ The serializer leaf registration and the JSON bridge entry points.

use super::*;
use crate::report::{object_of, to_json};
use semio_framework_diagnostic::notice::{Notice, Noticed};

//#region 🔖️Leaf
// 🚫️async: E1 pure codec registration hook, no io — see R9.
pub fn register() {}

/// 🚨️ The diagnostics that make a document unusable rather than merely lossy: a refusal is
/// something EnergyPlus would have had to be told and this subset cannot say, so the export stops.
/// A lossy-but-runnable note (a dropped surface multiplier, a dropped frame conductance) is
/// reported and the document is still written.
pub fn refusals(diagnostics: &[Notice]) -> Vec<&Notice> {
    diagnostics.iter().filter(|diagnostic| diagnostic.code.as_str().ends_with("-unsupported") || diagnostic.code.as_str().ends_with("dangling-zone")).collect()
}

fn require_central_air_supported(model: &Model) -> Result<(), &'static str> {
    if model.air_loops.is_empty() && model.air_system_designs.is_empty() { return Ok(()); }
    Err("This EnergyPlus export would omit central air loops or designs. Save the energy model as native JSON. / Beim EnergyPlus-Export gehen zentrale Luftkreisläufe oder Luftauslegungen verloren. Speichern Sie das Energiemodell als natives JSON.")
}

fn refusal_detail(refused: &[&Notice]) -> String {
    refused.iter().map(|diagnostic| format!("{} ({}) / {}", diagnostic.text.en, object_of(diagnostic).1, diagnostic.text.de)).collect::<Vec<_>>().join("; ")
}

/// 📤️ The io-leaf entry point: this artifact's snapshot as an epJSON document tree with every object it skipped or approximated.
pub fn serialize_noticed(snapshot: &EnergyModelSnapshot) -> Result<Noticed<Value>, semio_framework_diagnostic::TextError> {
    let model = <Model as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&snapshot.model)).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("model -> epJSON: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    require_central_air_supported(&model).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error, semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    let (document, notices) = encode_model_with_diagnostics(&model);
    let refused = refusals(&notices);
    if !refused.is_empty() {
        return Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("model -> epJSON: {}", refusal_detail(&refused)), semio_framework_diagnostic::TextSpan::at(1, 1)));
    }
    Ok(Noticed { value: document, notices })
}

/// 📤️ [`serialize_noticed`] for callers that have no place to show notices.
pub fn serialize(snapshot: &EnergyModelSnapshot) -> Result<Value, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}

/// 📤️ The io-leaf byte entry point: pretty-printed epJSON, the form EnergyPlus reads.
pub fn serialize_bytes(snapshot: &EnergyModelSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_bytes_noticed(snapshot)?.value)
}

/// 📤️ [`serialize_bytes`] with every object it skipped or approximated.
pub fn serialize_bytes_noticed(snapshot: &EnergyModelSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.map(|document| format!("{}\n", semio_framework_pack_json::to_string_pretty(&document)).into_bytes()))
}
//#endregion 🔖️Leaf

//#region 🌉️Bridge
/// 🌉️ Text in, text out. The out-of-crate test adapter for
/// `🧪️tests/🏛️export-epjson-runs-in-energyplus` cannot name [`Model`], [`EnergyModelSnapshot`] or
/// [`Value`], so the case's one committed input — `🧫️fixtures/🏛️bestest-<case>/🔋️model.json` — goes
/// in as its own canonical JSON and the epJSON comes back as the exact bytes EnergyPlus is handed.
/// Same shape and same reason as `bestest::model_json`.
pub fn epjson_from_model_json(model_json: &str) -> Result<String, String> {
    let model: Model = semio_framework_pack_json::from_json_str(model_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("the committed model does not decode: {error}"))?;
    require_central_air_supported(&model).map_err(str::to_string)?;
    let (document, diagnostics) = encode_model_with_diagnostics(&model);
    let refused = refusals(&diagnostics);
    if !refused.is_empty() {
        return Err(format!("model -> epJSON refused: {}", refusal_detail(&refused)));
    }
    Ok(format!("{}\n", semio_framework_pack_json::to_string_pretty(&document)))
}

/// 🌉️ The same export's full diagnostic list as a JSON array, so a scenario can assert that a
/// document carrying no refusals also dropped nothing quietly.
pub fn epjson_diagnostics_json(model_json: &str) -> Result<String, String> {
    let model: Model = semio_framework_pack_json::from_json_str(model_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("the committed model does not decode: {error}"))?;
    let (_, diagnostics) = encode_model_with_diagnostics(&model);
    Ok(semio_framework_pack_json::to_string(&Value::Array(diagnostics.iter().map(to_json).collect())))
}
//#endregion 🌉️Bridge
