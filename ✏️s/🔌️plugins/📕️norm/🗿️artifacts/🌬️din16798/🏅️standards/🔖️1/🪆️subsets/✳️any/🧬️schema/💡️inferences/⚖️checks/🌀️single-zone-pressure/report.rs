//! 🌀️ Reports one documented EN 16798-7 steady zone pressure condition.

use super::*;
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, SteadyPressureEvidence, SteadyPressurePathKind};
use std::collections::BTreeSet;

use super::single_zone_pressure::{solve_reference_pressure, FlowPath, PressureBalance, PressureInputs};

/// 📐 Solves one recorded condition using the matching site wind and documented path coefficients.
fn documented_steady_pressure(doc: &Din16798Snapshot, evidence: &SteadyPressureEvidence) -> Option<PressureBalance> {
    let wind = doc.site_wind.as_ref()?;
    if evidence.condition_reference.trim().is_empty()
        || evidence.site_wind_weather_reference.trim() != wind.weather_reference.trim()
        || !doc.zones.iter().any(|zone| zone.id == evidence.zone_id)
    {
        return None;
    }
    let inputs = PressureInputs {
        reference_temperature_k: evidence.reference_temperature_k,
        reference_density_kg_m3: evidence.reference_density_kg_m3,
        outside_temperature_k: evidence.outside_temperature_k,
        inside_temperature_k: evidence.inside_temperature_k,
        site_wind_m_s: documented_site_wind(wind)?,
        supply_kg_h: evidence.supply_kg_h,
        extract_kg_h: evidence.extract_kg_h,
    };
    let mut ids = BTreeSet::new();
    let mut paths = Vec::with_capacity(evidence.paths.len());
    for path in &evidence.paths {
        let id = path.id.trim();
        if id.is_empty() || path.reference.trim().is_empty() || !ids.insert(id) { return None; }
        paths.push(FlowPath {
            height_m: path.height_m,
            wind_pressure_coefficient: path.wind_pressure_coefficient,
            coefficient_m3_h_pa_n: path.flow_coefficient_m3_h_pa_n,
            exponent: path.pressure_exponent,
        });
    }
    solve_reference_pressure(&inputs, &paths)
}

pub(super) fn append_steady_pressure(doc: &Din16798Snapshot, out: &mut Vec<CheckResult>) {
    let Some(evidence) = &doc.steady_pressure else { return };
    let title = || loc("Steady zone pressure", "Stationärer Zonendruck");
    let assess = |suffix: &str, label| CheckResult::assess(
        format!("din16798-7.steady-pressure.{suffix}"),
        "DIN EN 16798-7",
        ClauseId::new("EN 16798-7:2017", "6.4.2", "Equations 67–68"),
        SubjectRef::new("", "steadyPressure", title()),
        label,
    ).annex(doc.annex);
    let Some(balance) = documented_steady_pressure(doc, evidence) else {
        out.push(assess("reference", title()).status(CheckStatus::UnverifiedBasis).explanation(loc(
            "Record an existing ventilation zone, the matching weather reference, and complete pressure-path and mechanical flow evidence. The pressure balance must have a finite solution.",
            "Eine vorhandene Lüftungszone, den passenden Wetternachweis und vollständige Nachweise zu Strömungswegen und mechanischen Massenströmen erfassen. Die Druckbilanz muss eine endliche Lösung haben.",
        )).build());
        return;
    };
    let mut leakage_m3 = 0.0;
    let mut opening_m3 = 0.0;
    for (path, flow_m3_h) in evidence.paths.iter().zip(&balance.path_flows_m3_h) {
        let incoming = flow_m3_h.max(0.0);
        match path.kind {
            SteadyPressurePathKind::EnvelopeLeakage => leakage_m3 += incoming,
            SteadyPressurePathKind::Vent | SteadyPressurePathKind::Window => opening_m3 += incoming,
        }
    }
    let source = evidence.condition_reference.trim();
    let mut paths_en = String::new();
    let mut paths_de = String::new();
    for (path, flow) in evidence.paths.iter().zip(&balance.path_flows_m3_h) {
        use std::fmt::Write as _;
        let _ = write!(paths_en, "\n{}: {flow:+.3} m³/h.", path.id);
        let value = semio_s_plugin_norm_compliance::german_number(format_args!("{flow:+.3}"));
        let _ = write!(paths_de, "\n{}: {value} m³/h.", path.id);
    }
    out.push(assess("reference", title())
        .informative(Quantity::new(QuantityKind::Pressure, balance.reference_pressure_pa))
        .explanation(loc(
            format!("The pressure balances incoming and outgoing mass for the recorded condition {source}. Positive path flow is inward.{paths_en}"),
            format!("Der Druck gleicht die ein- und ausströmenden Massenströme für den dokumentierten Zustand {source} aus. Positive Werte kennzeichnen einströmende Pfade.{paths_de}"),
        )).build());
    for (suffix, label, volume, explanation) in [
        ("leakage-in", loc("Envelope leakage inlet volume over one hour", "Einströmendes Leckageluftvolumen in einer Stunde"), leakage_m3,
            loc("Inward flow through the recorded envelope leakage paths.", "Einströmung durch die dokumentierten Leckagepfade der Gebäudehülle.")),
        ("openings-in", loc("Opening inlet volume over one hour", "Einströmendes Luftvolumen durch Öffnungen in einer Stunde"), opening_m3,
            loc("Inward flow through the recorded vents and windows.", "Einströmung durch die dokumentierten Lüftungsöffnungen und Fenster.")),
        ("total-in", loc("Total outdoor air inlet volume over one hour", "Gesamtes einströmendes Außenluftvolumen in einer Stunde"), balance.total_in_m3_h,
            loc("All inward path flows plus prescribed mechanical supply converted at the outdoor density.", "Alle einströmenden Pfadmengen und die vorgegebene mechanische Zuluft bei Außenluftdichte.")),
    ] {
        out.push(assess(suffix, label).informative(Quantity::new(QuantityKind::Volume, volume)).explanation(explanation).build());
    }
}
