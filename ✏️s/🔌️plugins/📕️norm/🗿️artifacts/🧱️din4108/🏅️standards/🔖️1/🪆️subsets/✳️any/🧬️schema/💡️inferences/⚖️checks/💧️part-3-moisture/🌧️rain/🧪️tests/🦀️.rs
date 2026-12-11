use semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases;
use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

#[test]
fn rain_cases_reach_design_catalogue() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("cases.json")).unwrap();
    let entries = Din4108Cases::entries();
    for row in rows {
        let entry = entries.iter().find(|entry| entry.id == row["entry"].as_str().unwrap()).unwrap();
        assert!(entry.inputs.iter().all(|key| Din4108Cases::vocabulary().iter().any(|input| input.key == *key)));
        let mut case = Din4108Cases::new_document_case(entry, row["id"].as_str().unwrap());
        for (field, key) in [("ww", "rain_ww"), ("sd", "rain_sd"), ("height", "rain_joint_height")] {
            if let Some(value) = row[field].as_str() { case.values.numbers.insert(key.into(), value.parse().unwrap()); }
        }
        for (field, key) in [("wwReport", "rain_ww_report"), ("sdReport", "rain_sd_report"), ("group", "rain_group"), ("shape", "rain_joint_shape"), ("jointReport", "rain_joint_report")] {
            if let Some(value) = row[field].as_str() { case.values.texts.insert(key.into(), value.into()); }
        }
        let expected = match row["expected"].as_str().unwrap() { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::evaluate(entry, AnnexChoice::De, &case)[0].status, expected, "{}", row["id"]);
    }
}

#[test]
fn rain_exposure_cases_reach_design_catalogue() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("exposure-cases.json")).unwrap();
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-23").unwrap();
    for row in rows {
        let mut case = Din4108Cases::new_document_case(&entry, row["id"].as_str().unwrap());
        for (field, key) in [("primary", "rain_map_primary"), ("second", "rain_map_second"), ("mapRef", "rain_map_reference"), ("site", "rain_site"), ("siteRef", "rain_site_reference"), ("local", "rain_local_group"), ("localRef", "rain_local_reference")] {
            case.values.texts.insert(key.into(), row[field].as_str().unwrap().into());
        }
        let check = &Din4108Cases::evaluate(&entry, AnnexChoice::De, &case)[0];
        assert_eq!(check.status, if row["group"].is_null() { CheckStatus::UnverifiedBasis } else { CheckStatus::Info }, "{}", row["id"]);
        if let Some(group) = row["group"].as_u64() {
            let group = ["I", "II", "III"][(group - 1) as usize];
            assert!(check.explanation.en.contains(&format!("group {group}")), "{}", row["id"]);
        }
    }
}

#[test]
fn rain_masonry_wall_examples_reach_design_catalogue() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("wall-cases.json")).unwrap();
    let entry = Din4108Cases::entries().into_iter().find(|entry| entry.id == "DINA-26").unwrap();
    assert!(entry.inputs.iter().all(|key| Din4108Cases::vocabulary().iter().any(|input| input.key == *key)));
    for row in rows {
        let mut case = Din4108Cases::new_document_case(&entry, row["id"].as_str().unwrap());
        for (field, key) in [("group", "rain_wall_group"), ("wall", "rain_wall_type"), ("plaster", "rain_wall_plaster"), ("evidence", "rain_wall_evidence")] {
            case.values.texts.insert(key.into(), row[field].as_str().unwrap().into());
        }
        if let Some(value) = row["thickness"].as_str() { case.values.numbers.insert("rain_wall_thickness".into(), value.parse().unwrap()); }
        let expected = if row["status"] == "Info" { CheckStatus::Info } else { CheckStatus::UnverifiedBasis };
        assert_eq!(Din4108Cases::evaluate(&entry, AnnexChoice::De, &case)[0].status, expected, "{}", row["id"]);
    }
}
