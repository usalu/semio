//! 🌬️ Independent envelope pressure-test and site-exposure draft editors.

use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, UiAssemblyResult, UiPublicationRevision};
use semio_s_artifact_norm_din16798_checks::{documented_envelope_leakage, documented_site_wind};
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, EnvelopePressureTestEvidence, SiteWindEvidence};
use semio_s_plugin_norm_app_surface::{evidence_draft::{self, DraftCopy}, handcrafted_panels::stack, ui_error};
use semio_ui_locale::Locale;

/// 🔑️ A finished node in a column with the id `key`: a column replaces the key of an unnamed child by its position, so drafts stacked in one column are named by the column around them.
pub(crate) fn keyed(key: &str, node: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let column = ui::column().try_id(key).map_err(|_| ui_error("ui.node.id"))?;
    column.try_children(vec![node]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}

pub(crate) const PRESSURE_DRAFT: &str = "envelopePressureTestDraft";
pub(crate) const WIND_DRAFT: &str = "siteWindDraft";

const PRESSURE_LABELS: [[&str; 5]; 2] = [
    ["Air permeability (m³/h per m²)", "Envelope reference area (m²)", "Reference pressure (Pa)", "Pressure exponent", "Pressure-test reference"],
    ["Luftdurchlässigkeit (m³/h je m²)", "Bezugsfläche der Hülle (m²)", "Referenzdruck (Pa)", "Druckexponent", "Prüfnachweis"],
];

const WIND_LABELS: [[&str; 7]; 2] = [
    ["Reference wind at 10 m (m/s)", "Site roughness factor", "Site topography factor", "Meteorological roughness factor", "Meteorological topography factor", "Weather reference", "Exposure reference"],
    ["Referenzwind in 10 m Höhe (m/s)", "Rauigkeitsfaktor am Standort", "Topografiefaktor am Standort", "Rauigkeitsfaktor der Messstation", "Topografiefaktor der Messstation", "Wetternachweis", "Expositionsnachweis"],
];

fn fields<'a, const N: usize>(text: &'a str, labels: &[[&str; N]; 2]) -> Option<[&'a str; N]> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let values = take_fields(&mut lines, labels)?;
    lines.next().is_none().then_some(values)
}

pub(super) fn take_fields<'a, const N: usize>(lines: &mut impl Iterator<Item = &'a str>, labels: &[[&str; N]; 2]) -> Option<[&'a str; N]> {
    let mut values = [""; N];
    for (index, value) in values.iter_mut().enumerate() {
        let (key, field) = lines.next()?.split_once('=')?;
        if !labels.iter().any(|language| key.trim() == language[index]) { return None; }
        *value = field.trim();
    }
    Some(values)
}

pub(super) fn number(text: &str) -> Option<f64> {
    text.replace(',', ".").parse().ok()
}

pub(super) fn reference(text: &str) -> Option<String> {
    if text.starts_with('"') {
        return semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
    }
    Some(text.into())
}

pub(crate) fn parse_pressure(text: &str) -> Option<String> {
    if matches!(text.trim(), "remove" | "entfernen") { return Some("null".into()); }
    let [permeability, area, pressure, exponent, test] = fields(text, &PRESSURE_LABELS)?;
    let evidence = EnvelopePressureTestEvidence {
        permeability_m3_h_m2: number(permeability)?,
        reference_area_m2: number(area)?,
        reference_pressure_pa: number(pressure)?,
        pressure_exponent: number(exponent)?,
        test_reference: reference(test)?,
    };
    documented_envelope_leakage(&evidence)?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

pub(crate) fn parse_wind(text: &str) -> Option<String> {
    if matches!(text.trim(), "remove" | "entfernen") { return Some("null".into()); }
    let [speed, site_roughness, site_topography, met_roughness, met_topography, weather, exposure] = fields(text, &WIND_LABELS)?;
    let evidence = SiteWindEvidence {
        reference_wind_speed_mps: number(speed)?,
        site_roughness_factor: number(site_roughness)?,
        site_topography_factor: number(site_topography)?,
        meteorological_roughness_factor: number(met_roughness)?,
        meteorological_topography_factor: number(met_topography)?,
        weather_reference: reference(weather)?,
        exposure_reference: reference(exposure)?,
    };
    documented_site_wind(&evidence)?;
    Some(semio_framework_pack_json::to_json_string(&evidence))
}

fn text<const N: usize>(labels: &[[&str; N]; 2], values: Option<[String; N]>, locale: Locale) -> String {
    labels[usize::from(locale == Locale::De)].iter().zip(values.unwrap_or_else(|| std::array::from_fn(|_| String::new())))
        .map(|(label, value)| format!("{label} = {value}")).collect::<Vec<_>>().join("\n")
}

pub(super) fn decimal(n: f64, locale: Locale) -> String {
    if locale == Locale::De { n.to_string().replace('.', ",") } else { n.to_string() }
}

pub(crate) fn render(document: &Din16798Snapshot, locale: Locale, revision: UiPublicationRevision) -> UiAssemblyResult<BuiltNode> {
    let pressure = text(&PRESSURE_LABELS, document.envelope_pressure_test.as_ref().map(|value| [
        decimal(value.permeability_m3_h_m2, locale), decimal(value.reference_area_m2, locale),
        decimal(value.reference_pressure_pa, locale), decimal(value.pressure_exponent, locale),
        semio_framework_pack_json::to_json_string(&value.test_reference),
    ]), locale);
    let wind = text(&WIND_LABELS, document.site_wind.as_ref().map(|value| [
        decimal(value.reference_wind_speed_mps, locale), decimal(value.site_roughness_factor, locale),
        decimal(value.site_topography_factor, locale), decimal(value.meteorological_roughness_factor, locale),
        decimal(value.meteorological_topography_factor, locale),
        semio_framework_pack_json::to_json_string(&value.weather_reference),
        semio_framework_pack_json::to_json_string(&value.exposure_reference),
    ]), locale);

    let pressure = evidence_draft::render(
        "din16798-envelope-pressure-test".into(), PRESSURE_DRAFT, pressure, locale, revision, [
            DraftCopy {
                name: "Envelope pressure test", save: "Save envelope pressure test", syntax: "Invalid pressure-test evidence.",
                validation: "Check permeability, reference area, pressure, exponent and test source.",
                instructions: "Use permeability, area, pressure and exponent from the same test. Include its method and report reference. Enter remove to clear.",
            },
            DraftCopy {
                name: "Gebäudehüllen-Druckprüfung", save: "Druckprüfung speichern", syntax: "Ungültiger Druckprüfnachweis.",
                validation: "Luftdurchlässigkeit, Bezugsfläche, Druck, Exponent und Prüfnachweis prüfen.",
                instructions: "Luftdurchlässigkeit, Fläche, Druck und Exponent derselben Prüfung verwenden. Messmethode und Prüfbericht angeben. Zum Löschen entfernen eingeben.",
            },
        ],
    )?;
    let wind = evidence_draft::render(
        "din16798-site-wind".into(), WIND_DRAFT, wind, locale, revision, [
            DraftCopy {
                name: "Site wind evidence", save: "Save site wind evidence", syntax: "Invalid site wind evidence.",
                validation: "Check the reference wind, exposure factors and both sources.",
                instructions: "Use the meteorological wind at 10 m above ground and enter the documented site and station factors. Enter remove to clear.",
            },
            DraftCopy {
                name: "Standortwindnachweis", save: "Standortwindnachweis speichern", syntax: "Ungültiger Standortwindnachweis.",
                validation: "Referenzwind, Expositionsfaktoren und beide Quellen prüfen.",
                instructions: "Den meteorologischen Wind in 10 m Höhe über Grund sowie die dokumentierten Faktoren für Standort und Messstation eingeben. Zum Löschen entfernen eingeben.",
            },
        ],
    )?;
    stack(vec![keyed("din16798-envelope-pressure-test.draft", pressure)?, keyed("din16798-site-wind.draft", wind)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_locales_admit_separate_documented_inputs() {
        let pressure = "Luftdurchlässigkeit (m³/h je m²) = 2\nBezugsfläche der Hülle (m²) = 100\nReferenzdruck (Pa) = 50\nDruckexponent = 0,677\nPrüfnachweis = Messbericht T-19";
        let wind = "Reference wind at 10 m (m/s) = 4\nSite roughness factor = 0.6\nSite topography factor = 1.1\nMeteorological roughness factor = 0.8\nMeteorological topography factor = 1\nWeather reference = Weather W-1\nExposure reference = Exposure E-2";
        assert!(parse_pressure(pressure).unwrap().contains("Messbericht T-19"));
        assert!(parse_wind(wind).unwrap().contains("Exposure E-2"));
        assert!(parse_pressure(&pressure.replace("= 50", "= 0")).is_none());
        assert!(parse_wind(&wind.replace("Exposure E-2", "")).is_none());
        assert_eq!(parse_pressure("entfernen").as_deref(), Some("null"));
        assert_eq!(parse_wind("remove").as_deref(), Some("null"));
    }

    #[test]
    fn stacked_drafts_have_keys_of_their_own() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        for locale in [Locale::En, Locale::De] {
            let node = render(&Din16798Snapshot::compliant_office(), locale, UiPublicationRevision(1)).expect("drafts");
            assert_eq!(node.children.iter().map(|child| child.key.as_str()).collect::<Vec<_>>(), ["din16798-envelope-pressure-test.draft", "din16798-site-wind.draft"]);
        }
    }
}
