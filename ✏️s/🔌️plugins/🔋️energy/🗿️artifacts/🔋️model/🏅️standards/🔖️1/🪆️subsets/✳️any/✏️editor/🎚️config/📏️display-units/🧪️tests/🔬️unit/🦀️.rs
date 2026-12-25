//! 🧪️ The unit table and its conversions against the fixtures of the independent exact-rational oracle.

use super::*;
use serde_json::Value;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixtures")
}

fn rows<'a>(fixtures: &'a Value, key: &str) -> &'a [Value] {
    fixtures[key].as_array().expect("rows")
}

fn text(row: &Value, key: &str) -> String {
    row[key].as_str().expect("text").to_string()
}

fn number(row: &Value, key: &str) -> f64 {
    row[key].as_f64().expect("number")
}

fn dimension(row: &Value) -> Dimension {
    Dimension::from_id(&text(row, "id")).expect("dimension")
}

fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0)
}

/// ⚖️ Every row of the table equals the oracle's, position by position.
#[test]
fn table_equals_the_oracle() {
    let fixtures = fixtures();
    let expected = rows(&fixtures, "units");
    assert_eq!(expected.len(), UNITS.len());
    for ((row, unit), dimension) in expected.iter().zip(UNITS).zip(Dimension::ALL) {
        assert_eq!((text(row, "id"), text(row, "si"), text(row, "ip"), number(row, "siPerIpF64"), number(row, "ipZero")), (unit.id.to_string(), unit.si.to_string(), unit.ip.to_string(), unit.si_per_ip, unit.ip_zero));
        assert_eq!(dimension.unit(), &unit);
    }
}

/// 🔁️ Conversions agree with exact rational arithmetic and return to the SI value.
#[test]
fn conversions_round_trip() {
    for row in rows(&fixtures(), "conversions") {
        let (dimension, si, ip) = (dimension(row), number(row, "si"), number(row, "ip"));
        assert!(near(UnitSystem::Ip.convert(dimension, si), ip), "{row}");
        assert!(near(UnitSystem::Ip.to_si(dimension, ip), si), "{row}");
        assert!(near(UnitSystem::Ip.to_si(dimension, UnitSystem::Ip.convert(dimension, si)), si), "{row}");
        assert_eq!(UnitSystem::Si.convert(dimension, si), si);
    }
}

/// ⌨️ Inputs show and read the oracle's texts; an untouched field answers the held SI text.
#[test]
fn inputs_show_and_read_the_fixtures() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "display") {
        assert_eq!(UnitSystem::Ip.shown(dimension(row), &text(row, "si")), text(row, "shown"), "{row}");
        assert_eq!(UnitSystem::Si.shown(dimension(row), &text(row, "si")), text(row, "si"));
    }
    for row in rows(&fixtures, "typed") {
        assert_eq!(UnitSystem::Ip.entered(dimension(row), &text(row, "typed"), &text(row, "held")), text(row, "si"), "{row}");
        assert_eq!(UnitSystem::Si.entered(dimension(row), &text(row, "typed"), &text(row, "held")), text(row, "typed"));
    }
    for row in rows(&fixtures, "lists") {
        assert_eq!(UnitSystem::Ip.entered(dimension(row), &text(row, "typed"), ""), text(row, "si"), "{row}");
    }
}

/// 🫙️ Empty stays empty (unlimited capacity) and unreadable text reaches the field's refusal unchanged.
#[test]
fn unreadable_input_is_not_converted() {
    assert_eq!(UnitSystem::Ip.entered(Dimension::Capacity, "  ", "15000"), "");
    assert_eq!(UnitSystem::Ip.entered(Dimension::Length, "ten", "1"), "ten");
}

/// 🔌️ Electric watts and kilowatt-hours keep SI, schema units without an IP counterpart are left alone.
#[test]
fn fields_resolve_from_their_schema_unit() {
    for field in rows(&fixtures(), "electric") {
        assert_eq!(Dimension::of_field("kW", field.as_str().expect("field")), None);
        assert_eq!(Dimension::of_field("kWh", field.as_str().expect("field")), None);
    }
    assert_eq!(Dimension::of_field("kW", "heating_capacity_w"), Some(Dimension::Load));
    assert_eq!(Dimension::of_field("mm", "thickness_m"), Some(Dimension::Millimetre));
    assert_eq!(Dimension::of_field("m²", "area_m2"), Some(Dimension::Area));
    assert_eq!(Dimension::of_field("cm²", "effective_leakage_area_m2"), Some(Dimension::SquareCentimetre));
    for unit in ["deg", "h", "s", "lx", "%", "1/h", "kWp", ""] {
        assert_eq!(Dimension::of_field(unit, "value"), None);
    }
}

/// 🌍️ Ids and labels exist for both systems in both languages; inputs step by a power of ten.
#[test]
fn systems_are_named_and_step() {
    for system in UnitSystem::ALL {
        assert_eq!(UnitSystem::from_id(system.id()), Some(system));
        assert_ne!(system.label(Locale::En), system.label(Locale::De));
    }
    assert_eq!(UnitSystem::from_id("metric"), None);
    assert_eq!(UnitSystem::Ip.step(Dimension::Length, 0.01), 0.01);
    assert_eq!(UnitSystem::Ip.step(Dimension::Temperature, 0.1), 0.1);
    assert_eq!(UnitSystem::Si.step(Dimension::Area, 0.1), 0.1);
}

/// ⚠️ IP alone says in both languages what stays SI.
#[test]
fn ip_says_what_stays_si() {
    let fixtures = fixtures();
    for row in rows(&fixtures, "notices") {
        let system = UnitSystem::from_id(&text(row, "system")).expect("system");
        assert_eq!(system.notice(Locale::En), row["en"].as_str(), "{row}");
        assert_eq!(system.notice(Locale::De), row["de"].as_str(), "{row}");
    }
}
