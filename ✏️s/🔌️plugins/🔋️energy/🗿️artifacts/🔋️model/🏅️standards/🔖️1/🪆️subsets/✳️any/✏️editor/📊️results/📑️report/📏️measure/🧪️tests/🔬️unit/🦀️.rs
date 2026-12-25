//! 🧪️ Converted result figures against exact-rational fixtures, in both languages.

use super::*;
use serde_json::Value;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures")
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().expect("text")
}

fn dimension(row: &Value) -> Dimension {
    Dimension::from_id(text(row, "id")).expect("dimension")
}

/// 🔢️ IP figures carry the converted value with the language's decimal mark; SI figures are unchanged.
#[test]
fn figures_convert_and_localize() {
    for row in fixtures()["figures"].as_array().expect("figures") {
        let (si, decimals) = (row["si"].as_f64().expect("si"), row["decimals"].as_u64().expect("decimals") as usize);
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(Measure { system: UnitSystem::Ip, locale }.number(Some(dimension(row)), si, decimals), text(row, key), "{row}");
        }
        assert_eq!(Measure { system: UnitSystem::Si, locale: Locale::En }.number(Some(dimension(row)), si, decimals), text(row, "siEn"));
    }
}

/// ✒️ Only the bracketed unit of a label changes.
#[test]
fn labels_name_the_shown_unit() {
    let measure = Measure { system: UnitSystem::Ip, locale: Locale::En };
    for row in fixtures()["labels"].as_array().expect("labels") {
        assert_eq!(measure.relabel(text(row, "label"), Some(dimension(row))), text(row, "ip"));
        assert_eq!(Measure { system: UnitSystem::Si, ..measure }.relabel(text(row, "label"), Some(dimension(row))), text(row, "label"));
        assert_eq!(measure.relabel(text(row, "label"), None), text(row, "label"));
    }
}

/// 💬️ Thresholds and tolerances quoted in headers and sentences are restated; other text is untouched.
#[test]
fn quoted_figures_are_restated() {
    for row in fixtures()["quotes"].as_array().expect("quotes") {
        let locale = if text(row, "locale") == "de" { Locale::De } else { Locale::En };
        let (measure, si) = (Measure { system: UnitSystem::Ip, locale }, row["si"].as_f64().expect("si"));
        assert_eq!(measure.requote(text(row, "text"), dimension(row), si), text(row, "ip"), "{row}");
        assert_eq!(Measure { system: UnitSystem::Si, locale }.requote(text(row, "text"), dimension(row), si), text(row, "text"));
    }
    let measure = Measure { system: UnitSystem::Ip, locale: Locale::En };
    assert_eq!((measure.decimals(Dimension::AirFlow, 3), measure.decimals(Dimension::Capacity, 0)), (0, 0));
    assert_eq!(Measure { system: UnitSystem::Si, ..measure }.decimals(Dimension::AirFlow, 3), 3);
}

/// 🔌️ Electricity stays electric; heat and fuels convert; a run without floor area has no intensity.
#[test]
fn electricity_is_not_converted() {
    assert_eq!(carrier_dimension(Carrier::Electricity, true), None);
    assert_eq!(carrier_dimension(Carrier::OnSiteGeneration, false), None);
    assert_eq!(carrier_dimension(Carrier::NaturalGas, true), Some(Dimension::Load));
    assert_eq!(carrier_dimension(Carrier::IdealHeating, false), Some(Dimension::Capacity));
    assert_eq!(compared_dimension(8), None);
    assert_eq!(Measure { system: UnitSystem::Ip, locale: Locale::En }.intensity(100.0, 0.0), None);
}
