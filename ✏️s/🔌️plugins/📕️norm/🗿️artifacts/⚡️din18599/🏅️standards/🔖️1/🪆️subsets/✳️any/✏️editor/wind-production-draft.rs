//! 🌬️ English and German entry for documented wind climate and turbine power classes.

use semio_plugin::{BuiltNode, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din18599_checks::documented_wind_production;
use semio_s_artifact_norm_din18599_model::{WindPowerClass, WindProductionEvidence};
use semio_ui_locale::Locale;
use semio_s_plugin_norm_app_surface::evidence_draft::DraftCopy;

pub(crate) const DRAFT_PATH: &str = "renewables.windProductionDraft";
const LABELS: [[&str; 6]; 2] = [
    ["Building-associated turbine", "Hub height (m)", "Terrain height exponent", "Rated net power (kW)", "Wind data reference", "Power-curve reference"],
    ["Gebäudenahe Anlage", "Nabenhöhe (m)", "Geländeabhängiger Höhenexponent", "Nettonennleistung (kW)", "Winddatennachweis", "Kennliniennachweis"],
];
const MONTHS: [[&str; 12]; 2] = [
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
    ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
];

pub(crate) fn parse(text: &str) -> Option<String> {
    if matches!(text.trim(), "remove" | "entfernen") { return Some("null".into()); }
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let mut field = |en: &str, de: &str| {
        let (key, value) = lines.next()?.split_once('=')?;
        (key.trim() == en || key.trim() == de).then(|| value.trim())
    };
    let number = |value: &str| value.replace(',', ".").parse::<f64>().ok();
    let reference = |value: &str| {
        if value.starts_with('"') {
            semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
        } else {
            Some(value.to_string())
        }
    };
    let near_building = match field(LABELS[0][0], LABELS[1][0])? {
        "yes" | "ja" => true,
        "no" | "nein" => false,
        _ => return None,
    };
    let hub_height_m = number(field(LABELS[0][1], LABELS[1][1])?)?;
    let height_exponent = number(field(LABELS[0][2], LABELS[1][2])?)?;
    let rated_power_kw = number(field(LABELS[0][3], LABELS[1][3])?)?;
    let wind_source = reference(field(LABELS[0][4], LABELS[1][4])?)?;
    let power_source = reference(field(LABELS[0][5], LABELS[1][5])?)?;
    let mut wind_speed_at_10m_mps = [0.0; 12];
    for (index, speed) in wind_speed_at_10m_mps.iter_mut().enumerate() {
        *speed = number(field(&month_label(0, index), &month_label(1, index))?)?;
    }
    let power_classes = lines.map(|line| {
        let (upper, power) = line.split_once('|')?;
        let upper_mps = match upper.trim() {
            "open" | "offen" => None,
            bound => Some(number(bound)?),
        };
        Some(WindPowerClass { upper_mps, net_power_kw: number(power.trim())? })
    }).collect::<Option<Vec<_>>>()?;
    let evidence = WindProductionEvidence {
        near_building, hub_height_m, height_exponent, rated_power_kw, wind_speed_at_10m_mps,
        wind_source, power_source, power_classes,
    };
    documented_wind_production(&evidence)?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

fn month_label(language: usize, index: usize) -> String {
    format!("{} (m/s)", MONTHS[language][index])
}

fn draft(evidence: Option<&WindProductionEvidence>, locale: Locale) -> String {
    let german = locale == Locale::De;
    let language = usize::from(german);
    let decimal = |value: f64| if german { value.to_string().replace('.', ",") } else { value.to_string() };
    let labels = &LABELS[language];
    let yes = if german { "ja" } else { "yes" };
    let no = if german { "nein" } else { "no" };
    let values = evidence.map(|item| [
        if item.near_building { yes.into() } else { no.into() },
        decimal(item.hub_height_m),
        decimal(item.height_exponent),
        decimal(item.rated_power_kw),
        semio_framework_pack_json::to_json_string(&item.wind_source),
        semio_framework_pack_json::to_json_string(&item.power_source),
    ]).unwrap_or_else(|| [no.into(), String::new(), decimal(0.14), String::new(), String::new(), String::new()]);
    let mut rows: Vec<_> = labels.iter().zip(values).map(|(label, value)| format!("{label} = {value}")).collect();
    for index in 0..12 {
        let speed = evidence.map(|item| decimal(item.wind_speed_at_10m_mps[index])).unwrap_or_default();
        rows.push(format!("{} = {speed}", month_label(language, index)));
    }
    if let Some(item) = evidence {
        let open = if german { "offen" } else { "open" };
        rows.extend(item.power_classes.iter().map(|class| format!("{} | {}",
            class.upper_mps.map_or_else(|| open.to_string(), decimal),
            decimal(class.net_power_kw),
        )));
    }
    rows.join("\n")
}

pub(crate) fn render(evidence: Option<&WindProductionEvidence>, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::evidence_draft::render(
        "din18599-wind-production".into(),
        DRAFT_PATH,
        draft(evidence, locale),
        locale,
        revision,
        [
            DraftCopy {
                name: "Wind production evidence",
                save: "Save wind production evidence",
                syntax: "Invalid wind production evidence.",
                validation: "Check turbine scope, all twelve means, data references and the increasing power class bounds.",
                instructions: "Enter January to December mean wind speeds at 10 m above ground. Add one line per documented net power class as upper speed in m/s | power in kW. Start at calm conditions and use open for the final upper bound. Enter remove to clear.",
            },
            DraftCopy {
                name: "Nachweis des Windstromertrags",
                save: "Windstromnachweis speichern",
                syntax: "Ungültiger Windstromnachweis.",
                validation: "Anwendungsbereich der Anlage, zwölf Monatsmittel, Quellen und aufsteigende Klassengrenzen prüfen.",
                instructions: "Windmonatsmittel Januar bis Dezember in 10 m Höhe über Grund eingeben. Je dokumentierter Netto-Leistungsklasse eine Zeile als Obergrenze in m/s | Leistung in kW ergänzen. Bei Windstille beginnen und für die letzte Obergrenze offen eingeben. Zum Löschen entfernen eingeben.",
            },
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_locales_round_trip_months_and_documented_power_classes() {
        let evidence = WindProductionEvidence {
            near_building: true, hub_height_m: 12.0, height_exponent: 0.14, rated_power_kw: 2.0,
            wind_speed_at_10m_mps: [5.0; 12], wind_source: "Measured 10 m\nseries".into(), power_source: "Curve 14".into(),
            power_classes: vec![
                WindPowerClass { upper_mps: Some(3.0), net_power_kw: 0.0 },
                WindPowerClass { upper_mps: Some(15.0), net_power_kw: 1.5 },
                WindPowerClass { upper_mps: None, net_power_kw: 0.0 },
            ],
        };
        let expected = semio_framework_pack_json::to_json_string(&evidence);
        for locale in [Locale::En, Locale::De] {
            let text = draft(Some(&evidence), locale);
            assert_eq!(parse(&text).as_deref(), Some(expected.as_str()));
            assert!(parse(text.lines().take(17).collect::<Vec<_>>().join("\n").as_str()).is_none());
        }
        assert_eq!(parse("entfernen").as_deref(), Some("null"));
    }
}
