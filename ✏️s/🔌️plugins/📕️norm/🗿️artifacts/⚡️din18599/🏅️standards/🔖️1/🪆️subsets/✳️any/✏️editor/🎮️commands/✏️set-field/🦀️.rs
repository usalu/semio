//! 📜️ Norm command — `set-field`.

use semio_s_artifact_norm_din18599_mutations::Din18599Mutation;
use semio_s_artifact_norm_din18599_model::{Din18599Snapshot, PvMonthlyEvidence, PvOperatingMode};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-field")]
pub struct SetField {
    pub path: String,
    pub value_json: String,
}

const LABELS_EN: [&str; 16] = ["Mean peak power (kW)", "Performance factor", "January (kWh/m²)", "February (kWh/m²)", "March (kWh/m²)", "April (kWh/m²)", "May (kWh/m²)", "June (kWh/m²)", "July (kWh/m²)", "August (kWh/m²)", "September (kWh/m²)", "October (kWh/m²)", "November (kWh/m²)", "December (kWh/m²)", "Potsdam plane (azimuth°/tilt°)", "Operating mode"];
const LABELS_DE: [&str; 16] = ["Mittlere Peakleistung (kW)", "Systemleistungsfaktor", "Januar (kWh/m²)", "Februar (kWh/m²)", "März (kWh/m²)", "April (kWh/m²)", "Mai (kWh/m²)", "Juni (kWh/m²)", "Juli (kWh/m²)", "August (kWh/m²)", "September (kWh/m²)", "Oktober (kWh/m²)", "November (kWh/m²)", "Dezember (kWh/m²)", "Potsdamer Modulebene (Azimut°/Neigung°)", "Betriebsweise"];

pub fn pv_draft(evidence: &Option<PvMonthlyEvidence>, locale: semio_ui_locale::Locale) -> String {
    let labels = match locale { semio_ui_locale::Locale::En => LABELS_EN, semio_ui_locale::Locale::De => LABELS_DE };
    let values = evidence.as_ref().map(|e| std::iter::once(e.mean_peak_power_kw).chain(std::iter::once(e.performance_factor)).chain(e.plane_irradiation_kwh_m2).collect::<Vec<_>>());
    let mode_label = evidence.as_ref().map(|saved| match (saved.operating_mode, locale) {
        (PvOperatingMode::SiteUse, semio_ui_locale::Locale::En) => "On-site use",
        (PvOperatingMode::SiteUse, semio_ui_locale::Locale::De) => "Eigenverbrauch",
        (PvOperatingMode::FullGridExport, semio_ui_locale::Locale::En) => "Full grid export",
        (PvOperatingMode::FullGridExport, semio_ui_locale::Locale::De) => "Volleinspeisung",
    }).unwrap_or_default();
    labels.iter().enumerate().map(|(i, label)| {
        if i == 15 { return format!("{label} = {mode_label}"); }
        let value = values.as_ref().and_then(|values| values.get(i)).map(ToString::to_string).unwrap_or_default();
        let value = match locale { semio_ui_locale::Locale::En => value, semio_ui_locale::Locale::De => value.replace('.', ",") };
        format!("{label} = {value}")
    }).collect::<Vec<_>>().join("\n")
}

fn pv_draft_json(text: &str) -> Option<String> {
    if matches!(text.trim().to_lowercase().as_str(), "remove" | "entfernen") { return Some("null".into()); }
    let lines: Vec<_> = text.lines().collect();
    if lines.len() != LABELS_EN.len() { return None; }
    let (label, mode) = lines[15].split_once('=')?;
    if label.trim() != LABELS_EN[15] && label.trim() != LABELS_DE[15] { return None; }
    let operating_mode = match mode.trim().to_lowercase().as_str() {
        "on-site use" | "eigenverbrauch" => PvOperatingMode::SiteUse,
        "full grid export" | "volleinspeisung" => PvOperatingMode::FullGridExport,
        _ => return None,
    };
    let (label, preset) = lines[14].split_once('=')?;
    if label.trim() != LABELS_EN[14] && label.trim() != LABELS_DE[14] { return None; }
    let reference = if preset.trim().is_empty() {
        None
    } else {
        let (azimuth, tilt) = preset.split_once('/')?;
        let azimuth = azimuth.trim().replace(',', ".").parse().ok()?;
        let tilt = tilt.trim().replace(',', ".").parse().ok()?;
        Some(semio_s_artifact_norm_din18599_checks::potsdam_pv_irradiation_kwh_m2(azimuth, tilt)?)
    };
    let mut values = Vec::with_capacity(14);
    let mut standard_crystalline_peak = false;
    for (i, line) in lines[..14].iter().enumerate() {
        let (label, value) = line.split_once('=')?;
        if label.trim() != LABELS_EN[i] && label.trim() != LABELS_DE[i] { return None; }
        if let Some(months) = reference.as_ref().filter(|_| i >= 2) {
            if !value.trim().is_empty() { return None; }
            values.push(months[i - 2]);
            continue;
        }
        let selection = value.trim().to_lowercase();
        let parts: Vec<_> = selection.split('/').map(str::trim).collect();
        let value: f64 = if i == 0 && parts.len() == 3 {
            let cell = match parts[0] {
                "mono" => semio_s_artifact_norm_din18599_checks::PvCrystallineCell::Mono,
                "poly" => semio_s_artifact_norm_din18599_checks::PvCrystallineCell::Poly,
                _ => return None,
            };
            standard_crystalline_peak = true;
            let year = parts[1].parse().ok()?;
            let area = parts[2].replace(',', ".").parse().ok()?;
            semio_s_artifact_norm_din18599_checks::standard_photovoltaic_mean_peak_kw(area, cell, year)?
        } else if i == 1 && parts.len() == 2 {
            if standard_crystalline_peak && !matches!(parts[0], "crystalline" | "kristallin") { return None; }
            let mounting = match parts[1] {
                "unventilated" | "unbelüftet" => 0,
                "moderately ventilated" | "mäßig belüftet" => 1,
                "strongly ventilated" | "freestanding" | "stark belüftet" | "freistehend" => 2,
                _ => return None,
            };
            match parts[0] {
                "crystalline" | "kristallin" | "cis" | "cdte" => [0.70, 0.75, 0.80][mounting],
                "amorphous triple" | "amorph dreifach" | "hit" => [0.75, 0.77, 0.80][mounting],
                "organic" | "organisch" => [0.90, 0.89, 0.88][mounting],
                _ => return None,
            }
        } else { value.trim().replace(',', ".").parse().ok()? };
        if !value.is_finite() || value < 0.0 { return None; }
        values.push(value);
    }
    let evidence = PvMonthlyEvidence {
        operating_mode,
        mean_peak_power_kw: values[0],
        performance_factor: values[1],
        plane_irradiation_kwh_m2: values[2..].try_into().ok()?,
    };
    Some(semio_framework_pack_json::to_json_string(&evidence))
}
//#endregion 🔖️Payload

//#region 🔖️Handler
pub fn handle(payload: &SetField, doc: &ArtifactView<'_, Din18599Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Din18599Mutation, NoConfigMutation>, Fault> {
    let (path, value) = match payload.path.as_str() {
        "renewables.pvMonthlyDraft" => ("renewables.pvMonthly", pv_draft_json(&payload.value_json).unwrap_or_default()),
        crate::wind_production_draft::DRAFT_PATH => ("renewables.windProduction", crate::wind_production_draft::parse(&payload.value_json).unwrap_or_default()),
        crate::cogeneration_draft::DRAFT_PATH => ("renewables.heatLedCogeneration", crate::cogeneration_draft::parse(&payload.value_json).unwrap_or_default()),
        crate::air_treatment_draft::DRAFT_PATH => ("airTreatmentEvidence", crate::air_treatment_draft::parse(&payload.value_json).unwrap_or_default()),
        crate::bridge_draft::DRAFT_PATH => ("thermalBridgeCorrection", crate::bridge_draft::parse(&payload.value_json).unwrap_or_default()),
        path if path.starts_with("zones[id=") && path.ends_with(crate::facade_daylight_draft::DRAFT_SUFFIX) => (
            path.trim_end_matches("Draft"),
            crate::facade_daylight_draft::parse(doc.snapshot, path, &payload.value_json).unwrap_or_default(),
        ),
        path if path.starts_with("zones[id=") && path.ends_with(crate::room_index_draft::DRAFT_SUFFIX) => (
            path.trim_end_matches("Draft"),
            crate::room_index_draft::parse(doc.snapshot, path, &payload.value_json).unwrap_or_default(),
        ),
        path => (path, payload.value_json.clone()),
    };
    semio_s_plugin_norm_app_surface::dispatch_set_field(doc.snapshot, path, &value, |document, edit| semio_s_artifact_norm_din18599_mutations::resolve_edit(document, edit))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn potsdam_preset_resolves_all_months_and_refuses_mixed_evidence() {
        let blank = pv_draft(&None, semio_ui_locale::Locale::En);
        let draft = blank.replace("Mean peak power (kW) = ", "Mean peak power (kW) = 5")
            .replace("Performance factor = ", "Performance factor = 0.8")
            .replace("Potsdam plane (azimuth°/tilt°) = ", "Potsdam plane (azimuth°/tilt°) = 180/0")
            .replace("Operating mode = ", "Operating mode = On-site use");
        let value: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(&pv_draft_json(&draft).unwrap()).unwrap();
        for (row, actual) in include_str!("pv-potsdam.tsv").lines().skip(1).zip(value.plane_irradiation_kwh_m2) {
            let c: Vec<_> = row.split('\t').collect();
            let expected = 24.0 * c[1].parse::<f64>().unwrap() * c[2].parse::<f64>().unwrap() / 1000.0;
            assert_eq!(actual, expected, "month {}", c[0]);
        }
        let west: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(&pv_draft_json(&draft.replace("180/0", "270/10")).unwrap()).unwrap();
        for (row, actual) in include_str!("pv-potsdam.tsv").lines().skip(1).zip(west.plane_irradiation_kwh_m2) {
            let c: Vec<_> = row.split('\t').collect();
            let horizontal = c[2].parse::<f64>().unwrap();
            let west30 = c[3].parse::<f64>().unwrap();
            let expected = 24.0 * c[1].parse::<f64>().unwrap() * (2.0 * horizontal + west30) / 3000.0;
            assert!((actual - expected).abs() < 1e-12, "month {}", c[0]);
        }
        assert!(pv_draft_json(&draft.replace("180/0", "180/91")).is_none());
        assert!(pv_draft_json(&draft.replace("January (kWh/m²) = ", "January (kWh/m²) = 12")).is_none());
    }

    #[test]
    fn operating_mode_is_explicit_and_localized() {
        let saved: PvMonthlyEvidence = serde_json::from_str(include_str!("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/pv-monthly.json")).unwrap();
        for (locale, local_site, local_export) in [
            (semio_ui_locale::Locale::En, "On-site use", "Full grid export"),
            (semio_ui_locale::Locale::De, "Eigenverbrauch", "Volleinspeisung"),
        ] {
            let draft = pv_draft(&Some(saved.clone()), locale);
            assert!(pv_draft_json(&draft.replace(local_site, "")).is_none());
            let export = draft.replace(local_site, local_export);
            let restored: PvMonthlyEvidence = serde_json::from_str(&pv_draft_json(&export).unwrap()).unwrap();
            assert_eq!(restored.operating_mode, PvOperatingMode::FullGridExport);
            assert!(pv_draft(&Some(restored), locale).contains(local_export));
        }
    }

    #[test]
    fn annex_b1_selection_resolves_in_atomic_draft() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("pv-factors.json")).unwrap();
        let evidence: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(include_str!("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/pv-monthly.json")).unwrap();
        let draft = pv_draft(&Some(evidence), semio_ui_locale::Locale::En);
        for case in cases.as_array().unwrap() {
            let selection = case["selection"].as_str().unwrap();
            let edited = draft.replace("Performance factor = 0.82", &format!("Performance factor = {selection}"));
            let result: serde_json::Value = serde_json::from_str(&pv_draft_json(&edited).unwrap()).unwrap();
            assert_eq!(result["performanceFactor"], case["factor"]);
        }
        assert!(pv_draft_json(&draft.replace("Performance factor = 0.82", "Performance factor = unknown/unventilated")).is_none());
        assert!(pv_draft_json(&draft.replace("Performance factor = 0.82", "Performance factor = crystalline")).is_none());
    }
    #[test]
    fn annex_b2_selection_resolves_mean_peak_power_in_atomic_draft() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("pv-peak.json")).unwrap();
        let evidence: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(include_str!("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/pv-monthly.json")).unwrap();
        let draft = pv_draft(&Some(evidence), semio_ui_locale::Locale::En);
        let first = draft.lines().next().unwrap();
        for case in cases.as_array().unwrap() {
            let edited = draft.replacen(first, &format!("Mean peak power (kW) = {}", case["selection"].as_str().unwrap()), 1);
            let result: serde_json::Value = serde_json::from_str(&pv_draft_json(&edited).unwrap()).unwrap();
            assert!((result["meanPeakPowerKw"].as_f64().unwrap() - case["mean"].as_f64().unwrap()).abs() < 1e-10);
        }
        assert!(pv_draft_json(&draft.replacen(first, "Mean peak power (kW) = mono/2017/-1", 1)).is_none());
        assert!(pv_draft_json(&draft.replacen(first, "Mean peak power (kW) = organic/2017/100", 1)).is_none());
        let standard = draft.replacen(first, "Mean peak power (kW) = mono/2017/66", 1);
        for technology in ["cis", "cdte", "hit", "organic"] {
            assert!(pv_draft_json(&standard.replace("Performance factor = 0.82", &format!("Performance factor = {technology}/unventilated"))).is_none());
        }
        assert!(pv_draft_json(&standard.replace("Performance factor = 0.82", "Performance factor = crystalline/unventilated")).is_some());
        assert!(pv_draft_json(&standard).is_some());
    }
    #[test]
    fn monthly_draft_requires_all_labeled_values_and_supports_explicit_removal() {
        let e: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(include_str!("../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/pv-monthly.json")).unwrap();
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            let draft = pv_draft(&Some(e.clone()), locale);
            let decoded: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(&pv_draft_json(&draft).unwrap()).unwrap();
            assert_eq!(decoded, e);
            assert!(pv_draft_json(&draft.lines().take(13).collect::<Vec<_>>().join("\n")).is_none());
            let (saved, custom) = match locale { semio_ui_locale::Locale::En => ("0.82", "1.2"), semio_ui_locale::Locale::De => ("0,82", "1,2") };
            assert!(draft.contains(&format!("= {saved}")));
            assert!(pv_draft_json(&draft.replace(saved, "-0.1")).is_none());
            let decoded: semio_s_artifact_norm_din18599_model::PvMonthlyEvidence = serde_json::from_str(&pv_draft_json(&draft.replace(saved, custom)).unwrap()).unwrap();
            assert_eq!(decoded.performance_factor, 1.2);
            assert!(pv_draft(&Some(decoded), locale).contains(&format!("= {custom}")));
        }
        assert_eq!(pv_draft_json("remove"), Some("null".into()));
        assert_eq!(pv_draft_json("entfernen"), Some("null".into()));
    }
}
//#endregion 🔖️Handler

#[cfg(test)]
mod whole_number_law {
    use super::*;

    #[test]
    fn every_whole_number_field_takes_a_typed_whole_number() {
        let history = semio_plugin::HistoryView::empty();
        let config = NoConfig {};
        let refused = semio_s_plugin_norm_app_surface::whole_number_refusals(&Din18599Snapshot::default(), |document, path, value_json| {
            handle(&SetField { path, value_json }, &ArtifactView::new(document, &history), &ConfigView { snapshot: &config, window: None }).map(|_| ()).map_err(|fault| fault.message)
        });
        assert!(refused.is_empty(), "{refused:#?}");
    }
}
