use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("sizing basis fixture")
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn design(value: &serde_json::Value) -> DesignCondition {
    let (kind, amount) = value["humidity"].as_object().expect("humidity").iter().next().expect("one kind");
    let humidity = match kind.as_str() {
        "Wetbulb" => DesignHumidity::Wetbulb(number(amount)),
        "Dewpoint" => DesignHumidity::Dewpoint(number(amount)),
        "Relative" => DesignHumidity::Relative(number(amount)),
        other => panic!("unexpected humidity {other}"),
    };
    DesignCondition { name: value["name"].as_str().expect("name").into(), month: number(&value["month"]) as u8, day: number(&value["day"]) as u8, dry_bulb_max_c: number(&value["dryBulbMaxC"]), daily_range_k: number(&value["dailyRangeK"]), humidity, wind_speed_m_s: number(&value["windSpeedMS"]), solar_model: value["solarModel"].as_bool().expect("solar") }
}

fn basis(value: &serde_json::Value) -> Option<SizingBasis> {
    (!value.is_null()).then(|| SizingBasis { heating: design(&value["heating"]), cooling: design(&value["cooling"]), sizing_factor: number(&value["sizingFactor"]), safety_factor: number(&value["safetyFactor"]), default_conditions: value["defaultConditions"].as_bool().expect("default") })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn the_basis_bytes_match_the_independent_encoding_and_read_back() {
    for case in law()["bases"].as_array().expect("bases") {
        let expected = basis(&case["basis"]);
        let mut bytes = Vec::new();
        encode_sizing_basis(expected.as_ref(), &mut bytes);
        assert_eq!(hex(&bytes), case["hex"].as_str().expect("hex"));
        assert_eq!(bytes.len(), sizing_basis_bytes(expected.as_ref()));
        let mut offset = 0;
        assert_eq!(decode_sizing_basis(&bytes.as_slice(), &mut offset), Some(expected));
        assert_eq!(offset, bytes.len());
        assert_eq!(decode_sizing_basis(&&bytes[..bytes.len() - 1], &mut 0), None);
    }
}

#[test]
fn zone_loads_match_the_independent_encoding_and_read_back() {
    for case in law()["zones"].as_array().expect("zones") {
        let values = &case["values"];
        let sizing = ZoneSizing { heating: SizedLoad { load_w: number(&values[0]), flow_m3_s: number(&values[1]) }, cooling: SizedLoad { load_w: number(&values[2]), flow_m3_s: number(&values[3]) } };
        assert_eq!(hex(&sizing.to_bytes()), case["hex"].as_str().expect("hex"));
        assert_eq!(ZoneSizing::from_bytes(sizing.to_bytes()), sizing);
    }
}

#[test]
fn every_text_has_english_and_german() {
    assert!(SIZING_TEXTS.iter().all(|(key, english, german)| !key.is_empty() && !english.is_empty() && !german.is_empty()));
}
