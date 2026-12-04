use super::*;

#[test]
fn language_neutral_units_dates_and_unconfigured_report() {
    let cases = parse(include_bytes!("🔣️cases.json")).unwrap();
    for row in cases["utcHours"].as_array().unwrap() {
        let fields = row.as_array().unwrap();
        assert_eq!(utc_hour(fields[0].as_u64().unwrap()).as_deref(),fields[1].as_str());
    }
    for row in cases["retentionBytes"].as_array().unwrap() {
        let fields = row.as_array().unwrap();
        assert_eq!(format_bytes(fields[0].as_f64().unwrap()),fields[1].as_str().unwrap());
    }
    let report = report(json::to_string(&cases["unconfigured"]).as_bytes(), Value::Null,&||false).unwrap();
    assert_eq!(report["configured"].as_bool(),Some(false));
    assert!(report["remote"].is_null());
    assert!(report.get("divergenceHours").is_none());
    VALIDATOR.validate_value_observing(&report,&ValidationControl::default(),&||false).unwrap();
}

#[test]
fn observation_refuses_extra_and_duplicate_properties() {
    for frame in [
        b"{\"version\":1,\"configured\":false,\"token\":\"secret\"}".as_slice(),
        b"{\"version\":1,\"configured\":false,\"configured\":true}".as_slice(),
    ] { assert!(report(frame,Value::Null,&||false).is_err()); }
}
