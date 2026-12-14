//! ☀️ Localized project evidence entry for a rectangular single-façade daylight area.

use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din18599_checks::documented_facade_daylight;
use semio_s_artifact_norm_din18599_model::{BuildingCategory, Din18599Snapshot, FacadeDaylightEvidence, ThermalZone};
use semio_s_plugin_norm_app_surface::evidence_draft::DraftCopy;
use semio_ui_locale::Locale;

pub(crate) const DRAFT_SUFFIX: &str = "].facadeDaylightDraft";
const LABELS: [[&str; 7]; 2] = [
    ["Room depth (m)", "Room width (m)", "Opening width (m)", "Lintel height (m)", "Work-plane height (m)", "Allow extended daylight depth", "Measurement reference"],
    ["Raumtiefe (m)", "Raumbreite (m)", "Öffnungsbreite (m)", "Sturzhöhe (m)", "Höhe der Nutzebene (m)", "Erweiterte Tageslichttiefe zulassen", "Messnachweis"],
];

pub(crate) fn parse(doc: &Din18599Snapshot, path: &str, text: &str) -> Option<String> {
    let id = path.strip_prefix("zones[id=")?.strip_suffix(DRAFT_SUFFIX)?;
    let zone = doc.zones.iter().find(|zone| zone.id == id)?;
    if matches!(text.trim(), "remove" | "entfernen") { return Some("null".into()); }
    if doc.building_category != BuildingCategory::NonResidential { return None; }

    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let mut value = |index: usize| {
        let (key, value) = lines.next()?.split_once('=')?;
        LABELS.iter().any(|labels| labels[index] == key.trim()).then(|| value.trim())
    };
    let mut number = |index| value(index)?.replace(',', ".").parse::<f64>().ok();
    let mut evidence = FacadeDaylightEvidence {
        room_depth_m: number(0)?,
        room_width_m: number(1)?,
        opening_width_m: number(2)?,
        lintel_height_m: number(3)?,
        work_plane_height_m: number(4)?,
        allow_extended_depth: match value(5)? { "yes" | "ja" => true, "no" | "nein" => false, _ => return None },
        reference: String::new(),
    };
    let reference = value(6)?;
    evidence.reference = if reference.starts_with('"') {
        semio_framework_pack_json::from_json_str(reference, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?
    } else {
        reference.into()
    };
    if lines.next().is_some() { return None; }
    documented_facade_daylight(&evidence, zone.area_m2)?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

fn draft(evidence: Option<&FacadeDaylightEvidence>, locale: Locale) -> String {
    let german = locale == Locale::De;
    let labels = &LABELS[usize::from(german)];
    let decimal = |value: f64| if german { value.to_string().replace('.', ",") } else { value.to_string() };
    let values = evidence.map(|item| [
        decimal(item.room_depth_m),
        decimal(item.room_width_m),
        decimal(item.opening_width_m),
        decimal(item.lintel_height_m),
        decimal(item.work_plane_height_m),
        match (item.allow_extended_depth, german) { (true, false) => "yes", (true, true) => "ja", (false, false) => "no", (false, true) => "nein" }.into(),
        semio_framework_pack_json::to_json_string(&item.reference),
    ]).unwrap_or_default();
    labels.iter().zip(values).map(|(label, value)| format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}

pub(crate) fn render(zone: &ThermalZone, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::evidence_draft::render(
        format!("din18599-facade-daylight/{}", zone.id),
        &format!("zones[id={}{DRAFT_SUFFIX}", zone.id),
        draft(zone.facade_daylight.as_ref(), locale),
        locale,
        revision,
        [
            DraftCopy {
                name: "Façade daylight evidence",
                save: "Save façade daylight evidence",
                syntax: "Invalid façade daylight evidence.",
                validation: "Check the room and opening dimensions, extension setting and measurement reference.",
                instructions: "Enter dimensions for one rectangular calculation area with one façade opening. Enter yes or no for the optional depth extension and supply a measurement reference. Enter remove to clear.",
            },
            DraftCopy {
                name: "Fassaden-Tageslichtnachweis",
                save: "Fassaden-Tageslichtnachweis speichern",
                syntax: "Ungültiger Fassaden-Tageslichtnachweis.",
                validation: "Raum- und Öffnungsmaße, Einstellung der Tiefenerweiterung und Messnachweis prüfen.",
                instructions: "Maße für einen rechteckigen Berechnungsbereich mit einer Fassadenöffnung eingeben. Optionale Tiefenerweiterung mit ja oder nein angeben und Messnachweis ergänzen. Zum Löschen entfernen eingeben.",
            },
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_din18599_model::subjects::cooled_office_building;

    #[test]
    fn both_locales_round_trip_scoped_geometry_and_require_a_source() {
        let doc = cooled_office_building();
        let zone = &doc.zones[0];
        let evidence = FacadeDaylightEvidence {
            room_depth_m: 5.0, room_width_m: 4.2, opening_width_m: 2.0,
            lintel_height_m: 2.2, work_plane_height_m: 0.8, allow_extended_depth: true,
            reference: "A-17\nSouth, revision 2".into(),
        };
        let path = format!("zones[id={}].facadeDaylightDraft", zone.id);
        for locale in [Locale::En, Locale::De] {
            let text = draft(Some(&evidence), locale);
            assert_eq!(parse(&doc, &path, &text), Some(semio_framework_pack_json::to_json_string(&evidence)));
            assert_eq!(parse(&doc, &path, &draft(Some(&FacadeDaylightEvidence { reference: " ".into(), ..evidence.clone() }), locale)), None);
        }
        assert_eq!(parse(&doc, &path, "entfernen").as_deref(), Some("null"));
        assert_eq!(parse(&doc, "zones[id=missing].facadeDaylightDraft", "remove"), None);
    }
}
