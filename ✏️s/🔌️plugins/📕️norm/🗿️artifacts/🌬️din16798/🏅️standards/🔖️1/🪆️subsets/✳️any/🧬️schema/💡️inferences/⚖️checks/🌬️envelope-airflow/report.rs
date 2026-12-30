//! 🧾️ Reports the documented EN 16798-7 leakage and exposure inputs separately.

use super::*;
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, EnvelopePressureTestEvidence, SiteWindEvidence};

pub fn documented_envelope_leakage(evidence: &EnvelopePressureTestEvidence) -> Option<f64> {
    if evidence.test_reference.trim().is_empty() { return None; }
    envelope_airflow::leakage_coefficient(
        evidence.permeability_m3_h_m2, evidence.reference_area_m2,
        evidence.reference_pressure_pa, evidence.pressure_exponent,
    )
}

pub fn documented_site_wind(evidence: &SiteWindEvidence) -> Option<f64> {
    if evidence.weather_reference.trim().is_empty() || evidence.exposure_reference.trim().is_empty() {
        return None;
    }
    envelope_airflow::site_wind_speed(
        evidence.reference_wind_speed_mps, evidence.site_roughness_factor,
        evidence.site_topography_factor, evidence.meteorological_roughness_factor,
        evidence.meteorological_topography_factor,
    )
}

pub(super) fn append_documented_airflow_inputs(doc: &Din16798Snapshot, out: &mut Vec<CheckResult>) {
    if let Some(evidence) = &doc.envelope_pressure_test {
        let report = CheckResult::assess(
            "din16798-7.envelope-pressure-leakage", "DIN EN 16798-7",
            ClauseId::new("EN 16798-7:2017", "Annex B", "B.3.3.15"),
            SubjectRef::new("", "envelopePressureTest", loc("Envelope pressure test", "Gebäudehüllen-Druckprüfung")),
            loc("Envelope leakage volume over one hour at 1 Pa", "Leckageluftvolumen der Gebäudehülle in einer Stunde bei 1 Pa"),
        ).annex(doc.annex);
        let report = if let Some(coefficient) = documented_envelope_leakage(evidence) {
            report.informative(Quantity::new(QuantityKind::Volume, coefficient)).explanation(loc(
                format!("The recorded test basis gives Cₗₑₐₖ = {coefficient:.6} m³/(h·Pa^{:.3}). Source: {}.", evidence.pressure_exponent, evidence.test_reference.trim()),
                format!("Die dokumentierte Prüfgrundlage ergibt Cₗₑₐₖ = {} m³/(h·Pa^{}). Quelle: {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{coefficient:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", evidence.pressure_exponent)), evidence.test_reference.trim()),
            ))
        } else {
            report.status(CheckStatus::UnverifiedBasis).explanation(loc(
                "Record permeability, envelope reference area, reference pressure and exponent from a coherent test basis with its source.",
                "Luftdurchlässigkeit, Bezugsfläche, Referenzdruck und Exponent aus einer gemeinsamen Prüfgrundlage mit Quelle erfassen.",
            ))
        };
        out.push(report.build());
    }
    if let Some(evidence) = &doc.site_wind {
        let report = CheckResult::assess(
            "din16798-7.site-wind", "DIN EN 16798-7",
            ClauseId::new("EN 16798-7:2017", "6.4.2.2", "site wind"),
            SubjectRef::new("", "siteWind", loc("Reference wind and exposure", "Referenzwind und Exposition")),
            loc("Exposure-corrected site wind speed", "Expositionsbereinigte Standortwindgeschwindigkeit"),
        ).annex(doc.annex);
        let report = if let Some(speed) = documented_site_wind(evidence) {
            report.informative(Quantity::new(QuantityKind::Velocity, speed)).explanation(loc(
                format!("The 10 m reference wind is corrected by the documented site-to-meteorological exposure ratio. Weather: {}. Exposure: {}.", evidence.weather_reference.trim(), evidence.exposure_reference.trim()),
                format!("Der Referenzwind in 10 m Höhe wird mit dem dokumentierten Expositionsverhältnis zwischen Standort und Messstation korrigiert. Wetter: {}. Exposition: {}.", evidence.weather_reference.trim(), evidence.exposure_reference.trim()),
            ))
        } else {
            report.status(CheckStatus::UnverifiedBasis).explanation(loc(
                "Provide the reference wind, four positive exposure factors and the weather and exposure sources.",
                "Referenzwind, vier positive Expositionsfaktoren sowie Wetter- und Expositionsquellen angeben.",
            ))
        };
        out.push(report.build());
    }
}
