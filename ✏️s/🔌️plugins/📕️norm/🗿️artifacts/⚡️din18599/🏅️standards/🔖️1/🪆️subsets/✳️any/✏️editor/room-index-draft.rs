//! 💡 Project evidence for the geometric room index of a rectangular artificial-light area.

use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din18599_checks::documented_lighting_room_index;
use semio_s_artifact_norm_din18599_model::{BuildingCategory, Din18599Snapshot, LightingRoomIndexEvidence, ThermalZone};
use semio_ui_locale::Locale;
use semio_s_plugin_norm_app_surface::evidence_draft::DraftCopy;

pub(crate) const DRAFT_SUFFIX: &str = "].lightingRoomIndexDraft";
const LABELS: [[&str; 5]; 2] = [
    ["Room length (m)", "Room width (m)", "Luminaire-plane height (m)", "Work-plane height (m)", "Measurement reference"],
    ["Raumlänge (m)", "Raumbreite (m)", "Höhe der Leuchtenebene (m)", "Höhe der Nutzebene (m)", "Messnachweis"],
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
    let mut evidence = LightingRoomIndexEvidence {
        room_length_m: number(0)?,
        room_width_m: number(1)?,
        luminaire_height_m: number(2)?,
        work_plane_height_m: number(3)?,
        reference: String::new(),
    };
    let reference = value(4)?;
    evidence.reference = if reference.starts_with('"') {
        semio_framework_pack_json::from_json_str(reference, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?
    } else {
        reference.into()
    };
    if lines.next().is_some() { return None; }
    documented_lighting_room_index(&evidence, zone.area_m2)?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

fn draft(evidence: Option<&LightingRoomIndexEvidence>, locale: Locale) -> String {
    let german = locale == Locale::De;
    let labels = &LABELS[usize::from(german)];
    let decimal = |value: f64| if german { value.to_string().replace('.', ",") } else { value.to_string() };
    let values = evidence.map(|item| [
        decimal(item.room_length_m),
        decimal(item.room_width_m),
        decimal(item.luminaire_height_m),
        decimal(item.work_plane_height_m),
        semio_framework_pack_json::to_json_string(&item.reference),
    ]).unwrap_or_default();
    labels.iter().zip(values).map(|(label, value)| format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}

pub(crate) fn render(zone: &ThermalZone, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::evidence_draft::render(
        format!("din18599-lighting-room-index/{}", zone.id),
        &format!("zones[id={}{DRAFT_SUFFIX}", zone.id),
        draft(zone.lighting_room_index.as_ref(), locale),
        locale,
        revision,
        [
            DraftCopy {
                name: "Artificial-light room geometry",
                save: "Save artificial-light room geometry",
                syntax: "Invalid artificial-light room geometry.",
                validation: "Check the room dimensions, plane heights and measurement reference.",
                instructions: "Enter the dimensions of one rectangular artificial-light calculation area. Measure the luminaire and work planes from the same floor datum and supply a measurement reference. Enter remove to clear.",
            },
            DraftCopy {
                name: "Kunstlicht-Raumgeometrie",
                save: "Kunstlicht-Raumgeometrie speichern",
                syntax: "Ungültige Kunstlicht-Raumgeometrie.",
                validation: "Raummaße, Ebenenhöhen und Messnachweis prüfen.",
                instructions: "Maße für einen rechteckigen Kunstlicht-Berechnungsbereich eingeben. Leuchten- und Nutzebene von derselben Bodenhöhe messen und einen Messnachweis angeben. Zum Löschen entfernen eingeben.",
            },
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_norm_din18599_model::subjects::cooled_office_building;

    #[test]
    fn both_locales_round_trip_independent_artificial_light_geometry() {
        let doc = cooled_office_building();
        let zone = &doc.zones[0];
        let evidence = LightingRoomIndexEvidence {
            room_length_m: 3.6, room_width_m: 4.8, luminaire_height_m: 2.75,
            work_plane_height_m: 0.8, reference: "Plan L-02".into(),
        };
        let path = format!("zones[id={}{DRAFT_SUFFIX}", zone.id);
        for locale in [Locale::En, Locale::De] {
            let text = draft(Some(&evidence), locale);
            assert_eq!(parse(&doc, &path, &text), Some(semio_framework_pack_json::to_json_string(&evidence)));
            assert_eq!(parse(&doc, &path, &draft(Some(&LightingRoomIndexEvidence { luminaire_height_m: 0.4, ..evidence.clone() }), locale)), None);
        }
        assert_eq!(parse(&doc, &path, "entfernen").as_deref(), Some("null"));
    }
}
