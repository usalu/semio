//! 🌡️ Bilingual entry for a steady airflow condition and its documented pressure paths.

use super::airflow_evidence_draft::{decimal, number, reference, take_fields};
use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, SteadyPressureEvidence, SteadyPressurePath, SteadyPressurePathKind};
use semio_s_plugin_norm_app_surface::evidence_draft::{self, DraftCopy};
use semio_ui_locale::Locale;

pub(crate) const DRAFT_PATH: &str = "steadyPressureDraft";

const CONDITION: [[&str; 9]; 2] = [
    ["Ventilation zone ID", "Reference temperature (K)", "Reference air density (kg/m³)", "Outdoor temperature (K)", "Indoor temperature (K)", "Mechanical outdoor-air supply (kg/h)", "Mechanical exhaust to outside (kg/h)", "Condition reference", "Matching site wind weather reference"],
    ["Kennung der Lüftungszone", "Referenztemperatur (K)", "Referenzluftdichte (kg/m³)", "Außentemperatur (K)", "Innentemperatur (K)", "Mechanische Außenluftzufuhr (kg/h)", "Mechanische Fortluft (kg/h)", "Nachweis des Betriebszustands", "Passender Wetternachweis des Standortwinds"],
];

const PATH: [[&str; 7]; 2] = [
    ["Path ID", "Path kind", "Height above reference plane (m)", "Wind pressure coefficient", "Flow coefficient (m³/h per Paⁿ)", "Path pressure exponent", "Path reference"],
    ["Pfadkennung", "Pfadart", "Höhe über der Bezugsebene (m)", "Winddruckbeiwert", "Strömungskoeffizient (m³/h je Paⁿ)", "Druckexponent des Pfads", "Pfadnachweis"],
];

fn finite(text: &str) -> Option<f64> {
    number(text).filter(|value| value.is_finite())
}

pub(crate) fn parse(text: &str) -> Option<String> {
    if matches!(text.trim(), "remove" | "entfernen") { return Some("null".into()); }
    let mut lines = text.lines().filter(|line| !line.trim().is_empty()).peekable();
    let [zone, temperature, density, outdoor, indoor, supply, extract, condition, weather] = take_fields(&mut lines, &CONDITION)?;
    let mut paths = Vec::new();
    while lines.peek().is_some() {
        let [id, kind, height, wind, flow, exponent, source] = take_fields(&mut lines, &PATH)?;
        let kind = match kind {
            "leakage" | "Leckage" => SteadyPressurePathKind::EnvelopeLeakage,
            "vent" | "Lüftungsöffnung" => SteadyPressurePathKind::Vent,
            "window" | "Fenster" => SteadyPressurePathKind::Window,
            _ => return None,
        };
        paths.push(SteadyPressurePath {
            id: reference(id)?,
            kind,
            height_m: finite(height)?,
            wind_pressure_coefficient: finite(wind)?,
            flow_coefficient_m3_h_pa_n: finite(flow)?,
            pressure_exponent: finite(exponent)?,
            reference: reference(source)?,
        });
    }
    if paths.is_empty() { return None; }
    let evidence = SteadyPressureEvidence {
        zone_id: reference(zone)?,
        reference_temperature_k: finite(temperature)?,
        reference_density_kg_m3: finite(density)?,
        outside_temperature_k: finite(outdoor)?,
        inside_temperature_k: finite(indoor)?,
        supply_kg_h: finite(supply)?,
        extract_kg_h: finite(extract)?,
        paths,
        condition_reference: reference(condition)?,
        site_wind_weather_reference: reference(weather)?,
    };
    for path in &evidence.paths { path.validate().ok()?; }
    evidence.validate().ok()?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

fn block<const N: usize>(labels: &[&str; N], values: [String; N]) -> String {
    labels.iter().zip(values).map(|(label, value)| format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}

fn draft(document: &Din16798Snapshot, locale: Locale) -> String {
    let german = locale == Locale::De;
    let language = usize::from(german);
    let decimal = |number| decimal(number, locale);
    let quoted = |value: &str| semio_framework_pack_json::to_json_string(&value.to_owned());
    let mut values = document.steady_pressure.as_ref().map(|value| [
        quoted(&value.zone_id), decimal(value.reference_temperature_k), decimal(value.reference_density_kg_m3),
        decimal(value.outside_temperature_k), decimal(value.inside_temperature_k), decimal(value.supply_kg_h),
        decimal(value.extract_kg_h), quoted(&value.condition_reference), quoted(&value.site_wind_weather_reference),
    ]).unwrap_or_default();
    if document.steady_pressure.is_none() {
        if let [zone] = document.zones.as_slice() { values[0] = quoted(&zone.id); }
        if let Some(wind) = &document.site_wind { values[8] = quoted(&wind.weather_reference); }
    }

    let mut blocks = vec![block(&CONDITION[language], values)];
    if let Some(evidence) = &document.steady_pressure {
        blocks.extend(evidence.paths.iter().map(|path| {
            let kind = match (path.kind, german) {
                (SteadyPressurePathKind::EnvelopeLeakage, false) => "leakage",
                (SteadyPressurePathKind::EnvelopeLeakage, true) => "Leckage",
                (SteadyPressurePathKind::Vent, false) => "vent",
                (SteadyPressurePathKind::Vent, true) => "Lüftungsöffnung",
                (SteadyPressurePathKind::Window, false) => "window",
                (SteadyPressurePathKind::Window, true) => "Fenster",
            };
            block(&PATH[language], [
                quoted(&path.id), kind.into(), decimal(path.height_m), decimal(path.wind_pressure_coefficient),
                decimal(path.flow_coefficient_m3_h_pa_n), decimal(path.pressure_exponent), quoted(&path.reference),
            ])
        }));
    }
    if blocks.len() == 1 { blocks.push(block(&PATH[language], Default::default())); }
    blocks.join("\n\n")
}

pub(crate) fn render(document: &Din16798Snapshot, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    evidence_draft::render(
        "din16798-steady-pressure".into(), DRAFT_PATH, draft(document, locale), locale, revision, [
            DraftCopy {
                name: "Steady zone airflow condition",
                save: "Save steady airflow condition",
                syntax: "Invalid steady airflow condition.",
                validation: "Check the condition and complete every pressure-path group.",
                instructions: "Enter the ventilation zone ID and copy the matching weather reference from the site wind record. Enter all temperatures in Kelvin. Repeat the path group for every documented path. Use leakage, vent or window as the path kind and measure heights from the same reference plane. Enter remove to clear.",
            },
            DraftCopy {
                name: "Stationärer Lüftungszustand der Zone",
                save: "Stationären Lüftungszustand speichern",
                syntax: "Ungültiger stationärer Lüftungszustand.",
                validation: "Betriebszustand und alle Strömungspfadgruppen auf Vollständigkeit prüfen.",
                instructions: "Zonenkennung und Wetternachweis des passenden Standortwinds angeben. Temperaturen in Kelvin eingeben. Die Pfadgruppe für jeden dokumentierten Pfad wiederholen. Als Pfadart Leckage, Lüftungsöffnung oder Fenster verwenden und Höhen von derselben Bezugsebene messen. Zum Löschen entfernen eingeben.",
            },
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_locales_round_trip_independent_path_identity_and_source() {
        let mut document = Din16798Snapshot::compliant_office();
        let evidence = SteadyPressureEvidence {
            zone_id: document.zones[0].id.clone(), reference_temperature_k: 293.15, reference_density_kg_m3: 1.2,
            outside_temperature_k: 280.0, inside_temperature_k: 295.0, supply_kg_h: 36.0, extract_kg_h: 48.0,
            condition_reference: "Condition H-1".into(), site_wind_weather_reference: "Weather W-1".into(),
            paths: vec![SteadyPressurePath {
                id: "west = leak | A".into(), kind: SteadyPressurePathKind::EnvelopeLeakage,
                height_m: 1.4, wind_pressure_coefficient: -0.5, flow_coefficient_m3_h_pa_n: 24.0,
                pressure_exponent: 0.677, reference: "Survey\nW".into(),
            }],
        };
        let expected = semio_framework_pack_json::to_json_string(&evidence);
        document.steady_pressure = Some(evidence);
        for locale in [Locale::En, Locale::De] {
            let draft = draft(&document, locale);
            assert_eq!(parse(&draft).as_deref(), Some(expected.as_str()));
            assert!(parse(&draft.lines().take(11).collect::<Vec<_>>().join("\n")).is_none());
            for (valid, forbidden) in [("0.677", "1.677"), ("293.15", "0"), ("24", "-24")] {
                let decimal = |text: &str| if locale == Locale::De { text.replace('.', ",") } else { text.to_owned() };
                let wrong = draft.replace(&format!("= {}\n", decimal(valid)), &format!("= {}\n", decimal(forbidden)));
                assert_ne!(wrong, draft, "{valid}");
                assert!(parse(&wrong).is_none(), "{forbidden}");
            }
        }
        assert_eq!(parse("entfernen").as_deref(), Some("null"));
    }
}
