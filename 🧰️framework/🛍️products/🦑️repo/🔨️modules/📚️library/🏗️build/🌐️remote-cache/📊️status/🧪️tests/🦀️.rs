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

#[test]
fn measured_cas_margin_is_reported_without_retention_data() {
    let cases = parse(include_bytes!("🔣️cases.json")).unwrap();
    for row in cases["casMargins"].as_array().unwrap() {
        let server = object([("casCapacity",object([("freeBytes",row["free"].clone()),("reserveBytes",row["reserve"].clone())]))]);
        for language in LANGUAGES {
            assert!(status_text(language,&server).iter().any(|line| Some(line.as_str())==row[language].as_str()));
        }
    }
}

#[test]
fn server_fault_text_uses_the_selected_language_and_status() {
    let cases = parse(include_bytes!("🔣️cases.json")).unwrap();
    for fault in cases["faults"].as_array().unwrap() {
        let status = object([("configured",true.into()),("serverFault",fault.clone())]);
        for language in LANGUAGES {
            let args = Arguments { directory: None, language: Some(language.into()), text: true };
            let code = fault["status"].as_i64().unwrap_or(0).to_string();
            let key = format!("status.fault.{}",fault["reason"].as_str().unwrap());
            let rendered = render(&status,&args,None).unwrap();
            assert_eq!(rendered.lines().next(),Some(text(language,&key,&[("status",&code)]).as_str()));
        }
    }
}

#[test]
fn protocol_access_requires_a_definitive_response() {
    let cases = parse(include_bytes!("🔣️cases.json")).unwrap();
    for row in cases["probeAccess"].as_array().unwrap() {
        let mut probes: Vec<_> = row["codes"].as_array().unwrap().iter()
            .map(|code| object([("status",code.clone())])).collect();
        assert_eq!(probe_access(&mut probes).unwrap(), row["aggregate"]);
        let access = Value::Array(probes.iter().map(|probe| probe["authorized"].clone()).collect());
        assert_eq!(access, row["probes"]);
    }
}
