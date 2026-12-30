//! 🌡️ DIN 4108-2:2026-05 room applicability by documented heating and occupation.
//! @see https://www.dinmedia.de/de/norm/din-4108-2/401017482

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, SubjectRef, UnitId};

pub const ROOM_ENTRY: &str = "DINM-01";
const STANDARD: &str = "DIN 4108-2:2026-05";
const KEYS: &[&str] = &["room_subject", "room_heat_mode", "room_direct_setpoint", "room_heated_reference", "room_connected_setpoint", "room_occupied"];
const INPUTS: &[InputSpec] = &[
    InputSpec::text("room_subject", "Assessed room or applicable element reference", "Referenz des bewerteten Raums oder Bauteils").scope(ROOM_ENTRY),
    InputSpec::choice("room_heat_mode", "Heating basis", "Heizungsgrundlage", &[InputChoice::new("direct", "Directly heated by intended setpoint", "Direkt nach Raum-Solltemperatur beheizt"), InputChoice::new("connected", "Heated through a connected room", "Durch Raumverbund beheizt"), InputChoice::new("unheated", "Neither directly nor via a connected room", "Weder direkt noch durch Raumverbund beheizt"), InputChoice::new("unknown", "Unconfirmed", "Unbestätigt")]).example_text("unknown").scope(ROOM_ENTRY),
    InputSpec::number("room_direct_setpoint", "Assessed room intended setpoint", "Raum-Solltemperatur des bewerteten Raums", UnitId::Celsius).scope(ROOM_ENTRY),
    InputSpec::text("room_heated_reference", "Connected heating room reference", "Referenz des beheizenden Verbundraums").scope(ROOM_ENTRY),
    InputSpec::number("room_connected_setpoint", "Connected heating room intended setpoint", "Raum-Solltemperatur des beheizenden Verbundraums", UnitId::Celsius).scope(ROOM_ENTRY),
    InputSpec::choice("room_occupied", "Occupied room (Aufenthaltsraum)", "Aufenthaltsraum", &[InputChoice::new("yes", "Yes", "Ja"), InputChoice::new("no", "No", "Nein"), InputChoice::new("unknown", "Unconfirmed", "Unbestätigt")]).example_text("unknown").scope(ROOM_ENTRY),
];

fn room_scope(room: &str, mode: &str, heating_room: &str, direct: Option<f64>, connected: Option<f64>, occupied: &str, section: &str) -> CheckStatus {
    if room.trim().is_empty() { return CheckStatus::UnverifiedBasis; }
    if section == "8" { return match occupied { "yes" => CheckStatus::Info, "no" => CheckStatus::NotApplicable, _ => CheckStatus::UnverifiedBasis }; }
    if mode == "unheated" { return CheckStatus::NotApplicable; }
    let temperature = match mode { "direct" => direct, "connected" if !heating_room.trim().is_empty() => connected, _ => None };
    let Some(temperature) = temperature.filter(|value| value.is_finite()) else { return CheckStatus::UnverifiedBasis; };
    let threshold = semio_s_plugin_norm_compliance::ndp_common(match section { "5" => "ndp.din4108-2.scope.5.temperature-min", "6" => "ndp.din4108-2.scope.6.temperature-min", _ => return CheckStatus::UnverifiedBasis });
    if temperature >= threshold { CheckStatus::Info } else { CheckStatus::NotApplicable }
}

/// 🏠️ A documented room and its independent section applicability.
pub struct Din4108RoomScopeCases;

impl CaseCatalogue for Din4108RoomScopeCases {
    fn entries() -> Vec<CaseEntry> {
        vec![CaseEntry { id: ROOM_ENTRY, part: STANDARD, clause: "1 / 5 / 6 / 8", en: "Room applicability for thermal protection", de: "Raumanwendbarkeit des Wärmeschutzes", inputs: KEYS, geometry: None }]
    }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(_entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let text = |key: &str| case.values.texts.get(key).map_or("", String::as_str);
        let number = |key: &str| case.values.numbers.get(key).copied();
        [("5", "Minimum thermal resistance applicability", "Anwendbarkeit Mindestwärmedurchlasswiderstand"), ("6", "Thermal bridge applicability", "Anwendbarkeit Wärmebrücken"), ("8", "Summer thermal protection applicability", "Anwendbarkeit sommerlicher Wärmeschutz")].into_iter().map(|(section,en,de)| {
            let status = room_scope(text("room_subject"), text("room_heat_mode"), text("room_heated_reference"), number("room_direct_setpoint"), number("room_connected_setpoint"), text("room_occupied"), section);
            let explanation = match status {
                CheckStatus::Info => LocalizedCopy::new("The recorded room conditions place this room within this section's stated scope. No thermal performance requirement has been assessed.", "Die erfassten Raumbedingungen ordnen diesen Raum dem angegebenen Anwendungsbereich dieses Abschnitts zu. Eine wärmetechnische Anforderung wurde nicht bewertet."),
                CheckStatus::NotApplicable => LocalizedCopy::new("The recorded room conditions fall outside this section's stated scope; no performance verdict is made.", "Die erfassten Raumbedingungen liegen außerhalb des angegebenen Anwendungsbereichs dieses Abschnitts; die wärmetechnische Leistung wird nicht bewertet."),
                _ => LocalizedCopy::new("Document the room and applicable heating or occupancy basis; for room connection, identify the heated room and its intended setpoint.", "Raum und Heizungs- beziehungsweise Nutzungsgrundlage dokumentieren; beim Raumverbund den beheizenden Raum und seine Raum-Solltemperatur angeben."),
            };
            let title=LocalizedCopy::new(en,de);let subject=SubjectRef::new(&case.id,format!("cases[id={}].room_subject",case.id),title.clone());
            CheckResult::assess(format!("din4108-2.scope.{section}.{}",case.id),STANDARD,ClauseId::new("DIN 4108-2",section,section),subject,title).annex(annex).status(status).explanation(explanation).build()
        }).collect()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[path = "🌉️junction/🦀️.rs"]
mod junction;
pub use junction::{JunctionCases, ENTRY as JUNCTION_ENTRY};
