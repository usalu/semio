//! ⚡️ EnergyPlus IDF model serialization over the positional interchange codec.

#[path = "🧬️.rs"]
mod codec;
pub use codec::*;
use semio_framework_diagnostic::notice::Noticed;
use semio_framework_pack_json::Value;

/// 🏭️ Converts a native model to runnable positional IDF with the epJSON export refusal policy and every object it skipped or approximated.
pub fn serialize_noticed(snapshot: &crate::snapshot::EnergyModelSnapshot) -> Result<Noticed<String>, String> {
    let document = crate::epjson::serialize_noticed(snapshot).map_err(|error| error.to_string())?;
    let text = write_document(&document.value)?;
    Ok(Noticed { value: text, notices: document.notices })
}

/// 🏭️ [`serialize_noticed`] for callers that have no place to show notices.
pub fn serialize(snapshot: &crate::snapshot::EnergyModelSnapshot) -> Result<String, String> {
    Ok(serialize_noticed(snapshot)?.value)
}

/// 📨️ Writes the natural Save file when IDF represents the authored model and its links.
pub fn serialize_bytes(snapshot: &crate::snapshot::EnergyModelSnapshot) -> Result<Vec<u8>, String> {
    if snapshot.referenced_model.get().is_some() || snapshot.weather_link.get().is_some() || snapshot.portable_weather.get().is_some() {
        return Err("IDF cannot preserve links or embedded data. In Export model, choose JSON. / IDF kann Verknüpfungen oder eingebettete Daten nicht erhalten. Wählen Sie unter Modell exportieren JSON.".into());
    }
    let document = crate::epjson::serialize_noticed(snapshot).map_err(|error| error.to_string())?;
    if !document.notices.is_empty() {
        return Err("Saving as IDF would omit or adjust authored settings. Use Export model to review the IDF conversion or choose JSON. / Beim Speichern als IDF gehen Einstellungen verloren oder werden angepasst. Prüfen Sie unter Modell exportieren die IDF-Umwandlung oder wählen Sie JSON.".into());
    }
    write_document(&document.value).map(String::into_bytes)
}

fn write_document(document: &Value) -> Result<String, String> {
    write_records(&epjson_to_records(document, DICTIONARY)?)
}

/// 🌉️ Native model JSON to EnergyPlus IDF for application and independent test bridges.
pub fn idf_from_model_json(model_json: &str) -> Result<String, String> {
    let epjson = crate::epjson::epjson_from_model_json(model_json)?;
    let document = semio_framework_pack_json::parse(&epjson, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    write_document(&document)
}
