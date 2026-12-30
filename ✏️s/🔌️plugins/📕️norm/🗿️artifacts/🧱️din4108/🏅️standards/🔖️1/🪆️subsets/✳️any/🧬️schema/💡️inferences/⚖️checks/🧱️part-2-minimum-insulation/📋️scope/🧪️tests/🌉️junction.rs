//! 🧪️ Shared reference-climate junction scenarios through the public catalogue.
use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus, design_case::CaseCatalogue};

#[test]
fn junction_scenarios_and_documented_basis() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🌉️junction.json")).unwrap();
    let entry = Din4108Cases::entries().into_iter().find(|row| row.id == "DINM-03").unwrap();
    let mut case = Din4108Cases::new_document_case(&entry, "junction");
    for (key, value) in [("junction_id", "J-1"), ("junction_scope", "residential"), ("junction_location", "construction"), ("junction_scope_evidence", "room and non-equivalent exterior detail"), ("junction_worst_point", "north corner"), ("junction_evidence", "stationary 2D report, Rse per ISO 6946"), ("junction_method", "factor")] { case.values.texts.insert(key.into(), value.into()); }
    for (key, value) in [("junction_theta_i", 20.0), ("junction_theta_e", -5.0), ("junction_rsi", 0.25), ("junction_rse", 0.04), ("junction_rh", 50.0)] { case.values.numbers.insert(key.into(), value); }
    for row in rows.as_array().unwrap() {
        let status = |key: &str| if row[key] == "Pass" { CheckStatus::Pass } else { CheckStatus::Fail };
        case.values.texts.insert("junction_method".into(), "factor".into());
        case.values.numbers.insert("junction_factor".into(), row["factor"].as_f64().unwrap());
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, status("factorStatus"), "{}", row["id"]);
        case.values.texts.insert("junction_method".into(), "temperature".into());
        case.values.numbers.insert("junction_theta_si".into(), row["temperature"].as_f64().unwrap());
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, status("temperatureStatus"), "{}", row["id"]);
    }
    for key in ["junction_id", "junction_scope_evidence", "junction_worst_point", "junction_evidence"] {
        let old = case.values.texts.remove(key).unwrap();
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, CheckStatus::UnverifiedBasis, "{key}");
        case.values.texts.insert(key.into(), old);
    }
    for row in include_str!("junction-location.tsv").lines().skip(1) {
        let c: Vec<_> = row.split('\t').collect();
        case.values.texts.insert("junction_location".into(), c[0].into());
        case.values.texts.insert("junction_method".into(), c[1].into());
        case.values.numbers.insert("junction_factor".into(), 0.70);
        case.values.numbers.insert("junction_theta_si".into(), 12.6);
        let expected = match c[2] {
            "compare" => CheckStatus::Pass,
            "exempt" => CheckStatus::NotApplicable,
            _ => CheckStatus::UnverifiedBasis,
        };
        assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, expected, "{row}");
    }
    case.values.texts.insert("junction_location".into(), "construction".into());
    case.values.texts.insert("junction_method".into(), "factor".into());
    case.values.texts.insert("junction_scope".into(), "unknown".into());
    assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, CheckStatus::UnverifiedBasis);
    case.values.texts.insert("junction_scope".into(), "residential".into());
    case.values.numbers.insert("junction_theta_e".into(), 20.0);
    assert_eq!(Din4108Cases::compared(&entry, AnnexChoice::De, &case)[0].status, CheckStatus::UnverifiedBasis);
}
