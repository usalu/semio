//! 🌉️ Documented coldest-point comparison against the DIN 4108-2:2013 reference climate.
//! @see https://www.niedersachsen.de/download/93781
use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputChoice, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef, UnitId, ndp_common};

pub const ENTRY: &str = "DINM-03";
const STANDARD: &str = "DIN 4108-2:2013-02";
const KEYS: &[&str] = &["junction_id", "junction_scope", "junction_scope_evidence", "junction_location", "junction_worst_point", "junction_evidence", "junction_theta_i", "junction_theta_e", "junction_rsi", "junction_rse", "junction_rh", "junction_method", "junction_factor", "junction_theta_si"];
const INPUTS: &[InputSpec] = &[
    InputSpec::text("junction_id", "Junction reference", "Anschlussreferenz").scope(ENTRY),
    InputSpec::choice("junction_scope", "Residential exterior junction", "Außenanschluss bei wohnähnlicher Nutzung", &[InputChoice::new("residential", "Residential or equivalent use", "Wohnähnliche Nutzung"), InputChoice::new("unknown", "Unconfirmed or another case", "Unbestätigt oder anderer Fall")]).scope(ENTRY),
    InputSpec::text("junction_scope_evidence", "Room, construction and applicability evidence", "Nachweis zu Raum, Konstruktion und Anwendbarkeit").scope(ENTRY),
    InputSpec::choice("junction_location", "Coldest point location under the 2013 edition", "Lage des ungünstigsten Punkts nach der Ausgabe 2013", &[
        InputChoice::new("construction", "Non-exempt construction junction", "Nicht ausgenommener Bauanschluss"),
        InputChoice::new("window-interface", "Window element to building junction", "Anschluss zwischen Fensterelement und Baukörper"),
        InputChoice::new("window", "Within the window element", "Innerhalb des Fensterelements"),
        InputChoice::new("unknown", "Unconfirmed or another location", "Unbestätigt oder andere Lage"),
    ]).scope(ENTRY),
    InputSpec::text("junction_worst_point", "Identified coldest point", "Bezeichneter ungünstigster Punkt").scope(ENTRY),
    InputSpec::text("junction_evidence", "Independent stationary calculation and boundary evidence", "Nachweis der unabhängigen stationären Berechnung und Randbedingungen").scope(ENTRY),
    InputSpec::number("junction_theta_i", "Reference indoor temperature", "Referenz-Innentemperatur", UnitId::Celsius).scope(ENTRY),
    InputSpec::number("junction_theta_e", "Reference outdoor temperature", "Referenz-Außentemperatur", UnitId::Celsius).scope(ENTRY),
    InputSpec::number("junction_rsi", "Indoor surface resistance", "Raumseitiger Wärmeübergangswiderstand", UnitId::SquareMetreKelvinPerWatt).scope(ENTRY),
    InputSpec::number("junction_rse", "Outdoor surface resistance", "Außenseitiger Wärmeübergangswiderstand", UnitId::SquareMetreKelvinPerWatt).scope(ENTRY),
    InputSpec::number("junction_rh", "Reference indoor relative humidity", "Relative Referenz-Innenluftfeuchte", UnitId::Percent).scope(ENTRY),
    InputSpec::choice("junction_method", "Recorded result", "Erfasstes Ergebnis", &[InputChoice::new("factor", "Coldest-point temperature factor", "Temperaturfaktor am ungünstigsten Punkt"), InputChoice::new("temperature", "Coldest-point surface temperature at a linear junction", "Oberflächentemperatur am ungünstigsten Punkt eines linienförmigen Anschlusses")]).scope(ENTRY),
    InputSpec::number("junction_factor", "Coldest-point factor fRsi", "Temperaturfaktor fRsi am ungünstigsten Punkt", UnitId::One).scope(ENTRY),
    InputSpec::number("junction_theta_si", "Coldest surface temperature", "Niedrigste Oberflächentemperatur", UnitId::Celsius).scope(ENTRY),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReferenceRoute { Compare, Exempt, Unverified }

fn reference_route(location: &str, method: &str, documented: bool) -> ReferenceRoute {
    match (location, method, documented) {
        ("window", _, true) => ReferenceRoute::Exempt,
        ("construction", "factor" | "temperature", true) | ("window-interface", "factor", true) => ReferenceRoute::Compare,
        _ => ReferenceRoute::Unverified,
    }
}

fn measurement(method: &str, factor: Option<f64>, surface: Option<f64>) -> Option<(QuantityKind, f64, f64)> {
    match method {
        "factor" => factor.filter(|value| (0.0..=1.0).contains(value)).map(|value| (QuantityKind::Dimensionless, value, ndp_common("ndp.din4108-2.mould.f_rsi_min"))),
        "temperature" => surface.filter(|value| (ndp_common("ndp.din4108-2.mould.theta_e")..=ndp_common("ndp.din4108-2.mould.theta_i")).contains(value)).map(|value| {
            (QuantityKind::Temperature, value + 273.15, ndp_common("ndp.din4108-2.mould.theta-si-min") + 273.15)
        }),
        _ => None,
    }
}

pub struct JunctionCases;
impl CaseCatalogue for JunctionCases {
    fn entries() -> Vec<CaseEntry> { vec![CaseEntry { id: ENTRY, part: STANDARD, clause: "6.2–6.3", en: "Junction coldest-point result (2013 reference)", de: "Ergebnis am ungünstigsten Punkt des Anschlusses (Referenz 2013)", inputs: KEYS, geometry: None }] }
    fn vocabulary() -> &'static [InputSpec] { INPUTS }
    fn evaluate(_: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        let text = |key: &str| case.values.texts.get(key).map_or("", String::as_str);
        let num = |key: &str| case.values.numbers.get(key).copied().filter(|n| n.is_finite());
        let documented = text("junction_scope") == "residential"
            && ["junction_id", "junction_scope_evidence", "junction_worst_point"].iter().all(|key| !text(key).trim().is_empty());
        let climate = [("junction_theta_i", "theta_i", 1.0), ("junction_theta_e", "theta_e", 1.0), ("junction_rsi", "r_si", 1.0), ("junction_rse", "r-se", 1.0), ("junction_rh", "phi-i", 100.0)].iter().all(|(key, row, scale)| num(key) == Some(ndp_common(&format!("ndp.din4108-2.mould.{row}")) * scale));
        let method = text("junction_method");
        let measured = measurement(method, num("junction_factor"), num("junction_theta_si"));
        let title = LocalizedCopy::new("Coldest-point result, 2013 reference climate", "Ergebnis am ungünstigsten Punkt, Referenzklima 2013");
        let subject = SubjectRef::new(&case.id, format!("cases[id={}].junction_id", case.id), title.clone());
        let builder = CheckResult::assess(format!("din4108-2.junction.frsi.{}", case.id), STANDARD, ClauseId::new("DIN 4108-2:2013-02", "6.2–6.3", "6.2–6.3"), subject, title).annex(annex);
        let route = reference_route(text("junction_location"), method, documented);
        let result = if route == ReferenceRoute::Exempt {
            builder.status(CheckStatus::NotApplicable).explanation(LocalizedCopy::new(
                "The 2013 junction threshold excludes points within the window element. The interface between the window and building has its own temperature-factor requirement.",
                "Der Anschlussgrenzwert von 2013 nimmt Punkte innerhalb des Fensterelements aus. Für den Anschluss zwischen Fenster und Baukörper gilt die Anforderung an den Temperaturfaktor.",
            ))
        } else if route == ReferenceRoute::Compare && climate && !text("junction_evidence").trim().is_empty() {
            if let Some((kind, value, limit)) = measured {
                let explanation = if method == "temperature" {
                    LocalizedCopy::new(format!("The coldest surface temperature at the linear junction is compared with {:.1} °C under the documented 2013 reference climate.", limit - 273.15), format!("Die niedrigste Oberflächentemperatur am linienförmigen Anschluss wird unter dokumentiertem Referenzklima 2013 mit {} °C verglichen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit - 273.15))))
                } else {
                    LocalizedCopy::new(format!("The coldest-point factor is compared with {limit:.2} under the documented 2013 reference climate."), format!("Der Temperaturfaktor am ungünstigsten Punkt wird unter dokumentiertem Referenzklima 2013 mit {} verglichen.", semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.2}"))))
                };
                let status = if value >= limit { CheckStatus::Pass } else { CheckStatus::Fail };
                builder.minimum(Quantity::new(kind, value), Quantity::new(kind, limit)).status(status).explanation(explanation)
            }
            else { builder.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Provide a finite, physically consistent coldest-point result.", "Ein endliches, physikalisch konsistentes Ergebnis am ungünstigsten Punkt angeben.")) }
        } else { builder.status(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new("Document the coldest point, its location, the calculation and the 2013 reference conditions. At the window-to-building interface enter the calculated temperature factor.", "Ungünstigsten Punkt, seine Lage, die Berechnung und die Referenzbedingungen von 2013 dokumentieren. Am Anschluss von Fenster und Baukörper den berechneten Temperaturfaktor eingeben.")) };
        vec![result.build()]
    }
}
