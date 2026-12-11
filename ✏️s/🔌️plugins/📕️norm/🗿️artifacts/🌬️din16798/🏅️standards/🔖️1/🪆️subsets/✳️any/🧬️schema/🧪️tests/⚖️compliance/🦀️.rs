//! ⚖️ DIN EN 16798 compliance numeric worked examples + Wave D DoD tests.

use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_norm_din16798_checks::{part_1, ComfortCategory, PollutionClass};
use semio_s_artifact_norm_din16798_checks::part_3;
use semio_s_artifact_norm_din16798_checks::{check_full_environment, parse_category, ComfortModel, VentMethod, VentSystemType};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};
use semio_s_artifact_norm_din16798_editor::field_meta::din16798_field_meta;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_framework_value::ToValue;
use std::path::PathBuf;

fn family_any_dir() -> PathBuf {
    fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any")
}

fn ticket_generated() -> PathBuf {
    std::env::temp_dir().join("semio-norm-din16798-oracle")
}

#[test]
fn german_local_thermal_comfort_reports_six_independent_measurements() {
    use semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence;

    let mut document = Din16798Snapshot::compliant_office();
    document.annex = AnnexChoice::De;
    let outcomes = |document: &Din16798Snapshot| {
        let report = check_full_environment(document);
        ["vertical", "floor", "warm-ceiling", "cool-wall", "cool-ceiling", "warm-wall"].map(|criterion| {
            let id = format!("din16798-1.local-comfort.{criterion}.zone-office");
            report.checks.iter().find(|check| check.id == id).unwrap().status
        })
    };
    assert_eq!(outcomes(&document), [CheckStatus::UnverifiedBasis; 6]);
    document.zones[0].local_thermal_comfort = Some(LocalThermalComfortEvidence {
        occupied_zone_basis: "Example design point in the occupied zone".into(),
        head_air_temperature_c: Some(23.0),
        ankle_air_temperature_c: Some(20.0),
        floor_surface_temperature_c: Some(19.0),
        warm_ceiling_asymmetry_k: Some(5.0),
        cool_wall_asymmetry_k: Some(9.9),
        cool_ceiling_asymmetry_k: None,
        warm_wall_asymmetry_k: Some(-1.0),
    });
    let expected = [
        CheckStatus::Pass, CheckStatus::Pass, CheckStatus::Fail, CheckStatus::Pass,
        CheckStatus::UnverifiedBasis, CheckStatus::UnverifiedBasis,
    ];
    assert_eq!(outcomes(&document), expected);
    document.zones[0].comfort_category = "unknown".into();
    assert_eq!(outcomes(&document), [CheckStatus::UnverifiedBasis; 6]);
}

#[test]
fn german_category_ii_report_uses_the_complete_hourly_record() {
    use semio_s_artifact_norm_din16798_model::{HourlyComfortEvidence, HourlyComfortSample};

    let mut document = Din16798Snapshot::compliant_office();
    document.annex = AnnexChoice::De;
    let zone = &mut document.zones[0];
    zone.comfort_model = "adaptive".into();
    zone.comfort_category = "II".into();
    zone.clothing_clo = 0.7;
    zone.metabolic_rate_met = 1.2;
    let id = format!("din16798-1.temperature.hourly.{}", zone.id);
    let status = |input: &Din16798Snapshot| {
        let report = check_full_environment(input);
        report.checks.iter().find(|check| check.id == id).unwrap().status
    };
    assert_eq!(status(&document), CheckStatus::UnverifiedBasis);
    let sample = HourlyComfortSample { outdoor_mean_c: 24.0, operative_c: 24.0, occupied_fraction: 1.0 };
    document.zones[0].hourly_comfort = Some(HourlyComfortEvidence {
        simulation_validation: "Validated dynamic example".into(),
        test_reference_year: "DWD TRY reference example".into(),
        reference_point: "Room centroid".into(),
        temperature_stratified: true,
        reference_height_m: 0.6,
        reference_height_justification: String::new(),
        adjustable_clothing: true,
        samples: vec![sample; 8760],
    });
    assert_eq!(status(&document), CheckStatus::Pass);
    document.zones[0].hourly_comfort.as_mut().unwrap().samples[0].operative_c = 28.1;
    assert_eq!(status(&document), CheckStatus::Fail);
    let evidence = document.zones[0].hourly_comfort.as_mut().unwrap();
    evidence.samples[0].occupied_fraction = 0.0;
    assert_eq!(status(&document), CheckStatus::Pass);
    let evidence = document.zones[0].hourly_comfort.as_mut().unwrap();
    evidence.reference_height_m = 0.8;
    assert_eq!(status(&document), CheckStatus::UnverifiedBasis);
    document.zones[0].hourly_comfort.as_mut().unwrap().reference_height_justification = "Agreed planning reference point".into();
    assert_eq!(status(&document), CheckStatus::Pass);
    document.zones[0].usage_type = "residential".into();
    assert_eq!(status(&document), CheckStatus::UnverifiedBasis);
    document.zones[0].usage_type = "office".into();
    document.zones[0].hourly_comfort.as_mut().unwrap().samples.pop();
    assert_eq!(status(&document), CheckStatus::UnverifiedBasis);
}

#[test]
fn office_ventilation_table_b6_b7_ida_cat_ii_low_pollution() {
    let q = part_1::required_outdoor_air_m3_h(20, 200.0, ComfortCategory::II, PollutionClass::Low);
    assert!((q - 1008.0).abs() < 1e-6, "q={q}");
}

#[test]
fn occupied_nonresidential_outdoor_air_respects_the_hygienic_minimum() {
    let directory = family_any_dir().join("🧬️schema/🧪️tests/⚖️compliance");
    let result = semio_s_plugin_norm_compliance::python_oracle::command()
        .arg(directory.join("🐍️.py"))
        .arg("--hygienic-fixture")
        .arg(directory.join("🔣️hygienic-airflow.json"))
        .output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️hygienic-airflow.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let number = |key: &str| case[key].as_f64().unwrap();
        let mut doc = Din16798Snapshot::compliant_office();
        doc.annex = if case["annex"] == "De" { AnnexChoice::De } else { AnnexChoice::En };
        let zone = &mut doc.zones[0];
        zone.comfort_category = case["category"].as_str().unwrap().into();
        zone.usage_type = case["usage"].as_str().unwrap().into();
        zone.vent_method = case["method"].as_str().unwrap().into();
        zone.occupants = case["occupants"].as_u64().unwrap().try_into().unwrap();
        zone.floor_area_m2 = number("areaM2");
        zone.outdoor_air_supplied_m3_h = number("supplyM3H");
        let expected_demand = zone.outdoor_air_supplied_m3_h.max(number("healthMinimumM3H"));
        let zone_id = zone.id.clone();
        doc.vent_systems[0].design_airflow_m3_h = number("supplyM3H");
        let report = check_full_environment(&doc);
        let airflow = report.checks.iter().find(|c| c.id == format!("din16798-1.vent.{zone_id}")).unwrap();
        assert!((airflow.limit.value - number("designMinimumM3H")).abs() < 1e-9, "{name}");
        assert_eq!(airflow.status, if case["passes"] == true { CheckStatus::Pass } else { CheckStatus::Fail }, "{name}");
        assert_eq!(airflow.remedies.is_empty(), case["passes"] == true, "{name}");
        let capacity = report.checks.iter().find(|c| c.id == "din16798-3.capacity.vent-central").unwrap();
        assert!((capacity.computed.value - expected_demand).abs() < 1e-9, "{name}");
        assert_eq!(capacity.status, if expected_demand > number("supplyM3H") { CheckStatus::Fail } else { CheckStatus::Pass }, "{name}");
    }
}

#[test]
fn usage_category_sets_the_typical_occupancy_the_declared_occupancy_is_reported_against() {
    let directory = family_any_dir().join("🧬️schema/🧪️tests/⚖️compliance");
    let result = semio_s_plugin_norm_compliance::python_oracle::command()
        .arg(directory.join("🐍️.py"))
        .arg("--occupancy-fixture")
        .arg(directory.join("🔣️occupancy.json"))
        .output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️occupancy.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut doc = Din16798Snapshot::compliant_office();
        let zone = &mut doc.zones[0];
        zone.usage_type = case["usage"].as_str().unwrap().into();
        zone.floor_area_m2 = case["areaM2"].as_f64().unwrap();
        zone.occupants = case["occupants"].as_u64().unwrap().try_into().unwrap();
        let id = format!("din16798-1.occupancy.{}", zone.id);
        let report = check_full_environment(&doc);
        let check = report.checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{name}: {id} missing"));
        match case["typicalOccupants"].as_f64() {
            Some(typical) => {
                assert_eq!(check.status, CheckStatus::Info, "{name}: an informative row never blocks a verdict");
                assert!(check.explanation.en.contains("Unverified basis") && check.explanation.de.contains("Ungeprüfte Grundlage"), "{name}: the verdict must say the density is unverified");
                assert!((check.computed.value - typical).abs() < 1e-9, "{name}: {} vs {typical}", check.computed.value);
                let id = check.ndps.first().unwrap_or_else(|| panic!("{name}: no registry id cited"));
                assert!(id.starts_with("ndp.en16798-1.occupancy.") && !semio_s_plugin_norm_compliance::ndp_is_verified_for(id, doc.annex), "{name}: {id}");
                assert!(check.unverified_basis(), "{name}");
            }
            None => assert_eq!(check.status, CheckStatus::NotApplicable, "{name}"),
        }
    }
}

#[test]
fn inspection_age_reports_the_record_without_assuming_a_mandatory_interval() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️inspection-age.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut doc = Din16798Snapshot::compliant_office();
        doc.annex = if case["annex"] == "De" { AnnexChoice::De } else { AnnexChoice::En };
        let vent = &mut doc.vent_systems[0];
        vent.system_type = case["systemType"].as_str().unwrap().into();
        vent.years_since_inspection = case["yearsSinceInspection"].as_u64().unwrap().try_into().unwrap();
        let report = check_full_environment(&doc);
        let inspection = report.checks.iter().find(|c| c.id == "din16798-17.inspection-age.vent-central").unwrap();
        assert_eq!(serde_json::to_value(inspection.status).unwrap(), case["status"]);
        assert_eq!(inspection.clause.part, case["guidanceClause"].as_str().unwrap());
        assert_eq!(inspection.computed.value, case["computedYears"].as_f64().unwrap());
        assert!(inspection.remedies.is_empty());
    }
}

#[test]
fn inspection_evidence_checks_document_preparation_and_visual_report_separately() {
    use semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence;

    let mut document = Din16798Snapshot::compliant_office();
    document.vent_systems[0].years_since_inspection = 0;
    let outcomes = |document: &Din16798Snapshot| {
        let report = check_full_environment(document);
        ["pre-inspection-documents", "inspection-evidence"].map(|criterion| {
            let id = format!("din16798-17.{criterion}.vent-central");
            report.checks.iter().find(|check| check.id == id).unwrap().status
        })
    };
    assert_eq!(outcomes(&document), [CheckStatus::UnverifiedBasis; 2]);
    assert_eq!(check_full_environment(&document).checks.iter().find(|row| row.id == "din16798-17.recorded-fan-power.vent-central").unwrap().status, CheckStatus::UnverifiedBasis);
    document.vent_systems[0].inspection_evidence = Some(VentilationInspectionEvidence {
        original_documents: "reviewed".into(),
        original_documents_basis: "Drawing register A-12".into(),
        subsequent_alterations: "noneKnown".into(),
        subsequent_alterations_basis: "Compared operation logs with construction records".into(),
        design_documentation: "Design file D-2".into(),
        system_characteristics: "Equipment schedule M-3".into(),
        operations_and_maintenance: "Service log S-4".into(),
        visual_survey: "Walkthrough V-5".into(),
        inspection_report: "Report I-6".into(),
        recommendations: "Report I-6, section 4".into(),
        supply_airflow_m3_h: Some(1200.0),
        supply_airflow_reference: String::new(),
        extract_airflow_m3_h: Some(0.0),
        extract_airflow_reference: "Reading E-2".into(),
        building_use_periods: "".into(),
        control_operating_periods: "".into(),
        operating_period_comparison: "".into(), fan_power_kw: None, fan_power_reference: None, filter_findings: None,
    });
    assert_eq!(outcomes(&document), [CheckStatus::Info; 2]);
    let comparison_status = |document: &Din16798Snapshot| {
        check_full_environment(document).checks.iter().find(|row| row.id == "din16798-17.operating-period-comparison.vent-central").unwrap().status
    };
    assert_eq!(comparison_status(&document), CheckStatus::UnverifiedBasis);
    let evidence = document.vent_systems[0].inspection_evidence.as_mut().unwrap();
    evidence.building_use_periods = "Office 08-17, owner schedule".into();
    evidence.control_operating_periods = "06-18, BMS log".into();
    evidence.operating_period_comparison = "Two hours before and one hour after use".into();
    assert_eq!(comparison_status(&document), CheckStatus::Info);
    let mut natural = document.clone();
    natural.vent_systems[0].system_type = "natural".into();
    assert!(!check_full_environment(&natural).checks.iter().any(|row| row.id == "din16798-17.operating-period-comparison.vent-central"));
    let filter_status = |document: &Din16798Snapshot| check_full_environment(document).checks.iter().find(|row| row.id == "din16798-17.filter-findings.vent-central").map(|row| row.status);
    assert_eq!(filter_status(&document), Some(CheckStatus::UnverifiedBasis));
    document.vent_systems[0].inspection_evidence.as_mut().unwrap().filter_findings = Some("Missing extract filter and blocked supply filter".into());
    assert_eq!(filter_status(&document), Some(CheckStatus::Info));
    assert_eq!(filter_status(&natural), None);
    let fan_power_status = |document: &Din16798Snapshot| check_full_environment(document).checks.iter().find(|row| row.id == "din16798-17.recorded-fan-power.vent-central").map(|row| row.status);
    assert_eq!(fan_power_status(&document), Some(CheckStatus::UnverifiedBasis));
    let evidence = document.vent_systems[0].inspection_evidence.as_mut().unwrap();
    evidence.fan_power_kw = Some(1.25);
    evidence.fan_power_reference = Some("Meter A".into());
    assert_eq!(fan_power_status(&document), Some(CheckStatus::Info));
    assert_eq!(fan_power_status(&natural), None);
    let airflow_status = |document: &Din16798Snapshot, direction: &str| {
        let id = format!("din16798-17.recorded-airflow.{direction}.vent-central");
        check_full_environment(document).checks.iter().find(|row| row.id == id).map(|row| row.status)
    };
    assert_eq!(airflow_status(&document, "supply"), Some(CheckStatus::UnverifiedBasis));
    assert_eq!(airflow_status(&document, "extract"), Some(CheckStatus::Info));
    document.vent_systems[0].inspection_evidence.as_mut().unwrap().supply_airflow_reference = "Reading S-9".into();
    assert_eq!(airflow_status(&document, "supply"), Some(CheckStatus::Info));
    let record = document.vent_systems[0].inspection_evidence.as_mut().unwrap();
    record.recommendations.clear();
    assert_eq!(outcomes(&document), [CheckStatus::Info, CheckStatus::UnverifiedBasis]);
    document.vent_systems[0].inspection_evidence.as_mut().unwrap().subsequent_alterations = "unknown".into();
    assert_eq!(outcomes(&document), [CheckStatus::UnverifiedBasis; 2]);
}

#[test]
fn pmv_iso7730_near_neutral_at_office_defaults() {
    let pmv = part_1::pmv_iso7730(24.5, 45.0, 0.1, 1.2, 0.5);
    assert!(pmv.abs() < 0.5, "pmv={pmv}");
}

#[test]
fn ppd_from_pmv_zero_is_five_percent() {
    let ppd = part_1::ppd_from_pmv(0.0);
    assert!((ppd - 5.0).abs() < 0.1, "ppd={ppd}");
}

#[test]
fn sfp_class_3_bound_is_1250() {
    assert_eq!(part_3::sfp_bound(3), 1250.0);
}

#[test]
fn heat_recovery_min_for_mechanical_systems() {
    assert_eq!(part_3::heat_recovery_eta_min(VentSystemType::CentralMech.as_str()), Some(0.73));
    assert_eq!(part_3::heat_recovery_eta_min(VentSystemType::DecentralMech.as_str()), Some(0.73));
    assert_eq!(part_3::heat_recovery_eta_min(VentSystemType::Natural.as_str()), None);
}

#[test]
fn de_annex_uses_its_own_co2_deltas() {
    use semio_s_artifact_norm_din16798_checks::part_1::co2_above_outdoor_ppm;
    assert_eq!(co2_above_outdoor_ppm(AnnexChoice::De, ComfortCategory::II), 550.0);
    assert_eq!(co2_above_outdoor_ppm(AnnexChoice::En, ComfortCategory::II), 800.0);
}

#[test]
fn category_iv_parses() {
    assert_eq!(parse_category("IV"), ComfortCategory::IV);
}

#[test]
fn compliant_office_complies() {
    let report = check_full_environment(&Din16798Snapshot::compliant_office());
    assert!(!report.checks.is_empty());
    assert!(report.complies(), "fails: {:?}", report.failing().map(|c| &c.id).collect::<Vec<_>>());
}

#[test]
fn noncompliant_office_has_multiple_fails_with_remedies() {
    let report = check_full_environment(&Din16798Snapshot::noncompliant_office());
    assert!(!report.complies());
    let fails: Vec<_> = report.checks.iter().filter(|c| c.status == CheckStatus::Fail).collect();
    assert!(fails.len() >= 5, "fails={:?}", fails.iter().map(|c| &c.id).collect::<Vec<_>>());
    assert!(fails.iter().all(|c| !c.remedies.is_empty()), "every Fail needs ≥1 remedy");
    assert!(fails.iter().all(|c| c.remedies.iter().any(|r| r.applicable)), "every Fail needs an applicable remedy");
}

#[test]
fn de_annex_diverges_from_en_on_same_subject() {
    let mut de = Din16798Snapshot::compliant_office();
    de.annex = AnnexChoice::De;
    let mut en = de.clone();
    en.annex = AnnexChoice::En;
    de.zones[0].co2_ppm = 1150.0;
    en.zones[0].co2_ppm = 1150.0;
    let r_de = check_full_environment(&de);
    let r_en = check_full_environment(&en);
    let de_co2 = r_de.checks.iter().find(|c| c.id.contains("co2")).unwrap();
    let en_co2 = r_en.checks.iter().find(|c| c.id.contains("co2")).unwrap();
    assert_ne!(de_co2.status, en_co2.status, "DE Table NA.9 must diverge from EN Table B.9 at 1150 ppm");
}

#[test]
fn adaptive_model_runs_annex_b2_and_skips_pmv_ppd() {
    let mut doc = Din16798Snapshot { annex: AnnexChoice::En, ..Din16798Snapshot::compliant_office() };
    doc.zones[0].comfort_model = ComfortModel::Adaptive.as_str().into();
    doc.theta_rm_c = 15.0;
    doc.zones[0].t_op_summer_c = 24.5;
    let report = check_full_environment(&doc);
    let adaptive = report.checks.iter().find(|c| c.id.contains("adaptive")).expect("adaptive check");
    assert_ne!(adaptive.status, CheckStatus::NotApplicable, "adaptive must run when comfortModel=adaptive");
    assert_eq!(adaptive.status, CheckStatus::Pass, "Cat II band should pass at θ_rm=15");
    for id_part in ["pmv.summer", "ppd.summer", "pmv.winter", "ppd.winter"] {
        let c = report.checks.iter().find(|c| c.id.contains(id_part)).unwrap_or_else(|| panic!("missing {id_part}"));
        assert_eq!(c.status, CheckStatus::NotApplicable, "{id_part} must be N/A under adaptive");
    }
}

#[test]
fn thermal_report_uses_published_direction_and_applicability() {
    let mut doc = Din16798Snapshot { annex: AnnexChoice::En, ..Din16798Snapshot::compliant_office() };
    doc.theta_rm_c = 20.0;
    doc.zones[0].comfort_model = ComfortModel::Adaptive.as_str().into();
    for (temp, expected) in [(21.3, CheckStatus::Fail), (21.5, CheckStatus::Pass), (28.5, CheckStatus::Fail)] {
        doc.zones[0].t_op_summer_c = temp;
        let report = check_full_environment(&doc);
        let adaptive = report.checks.iter().find(|c| c.id == "din16798-1.adaptive.zone-office").unwrap();
        assert_eq!(adaptive.status, expected, "{temp}");
        if temp == 21.3 {
            assert!(adaptive.remedies.iter().any(|remedy| matches!(remedy.bound, semio_s_plugin_norm_compliance::RemedyBound::AtLeast)));
        }
    }
    doc.theta_rm_c = 10.0;
    let report = check_full_environment(&doc);
    assert!(report.checks.iter().any(|check| check.id == "din16798-1.adaptive.zone-office" && check.status == CheckStatus::UnverifiedBasis));
    doc.annex = AnnexChoice::De;
    doc.theta_rm_c = 20.0;
    let report = check_full_environment(&doc);
    assert!(report.checks.iter().any(|check| check.id == "din16798-1.temperature.hourly.zone-office" && check.status == CheckStatus::UnverifiedBasis));
    doc.zones[0].comfort_model = ComfortModel::FixedHvac.as_str().into();
    doc.zones[0].t_op_winter_c = 25.0;
    doc.zones[0].t_op_summer_c = 22.0;
    let report = check_full_environment(&doc);
    for id in ["din16798-1.top.summer.zone-office", "din16798-1.top.winter.zone-office"] {
        assert!(report.checks.iter().any(|check| check.id == id && check.status == CheckStatus::Pass));
    }
}

#[test]
fn decentral_mech_runs_heat_recovery_with_eta_min_0_73() {
    let mut doc = Din16798Snapshot::compliant_office();
    doc.vent_systems[0].system_type = VentSystemType::DecentralMech.as_str().into();
    doc.vent_systems[0].heat_recovery_eta = 0.80;
    let report = check_full_environment(&doc);
    let hr = report.checks.iter().find(|c| c.id.contains("din16798-3.hr")).expect("HR check");
    assert_ne!(hr.status, CheckStatus::NotApplicable, "decentral_mech must require heat recovery");
    assert!((hr.limit.value - 0.73).abs() < 1e-9, "η_min must be 0.73, got {}", hr.limit.value);
    assert_eq!(hr.status, CheckStatus::Pass);
}

#[test]
fn every_emitted_subject_path_parses_and_resolves_on_default_and_noncompliant() {
    for (label, doc) in [("compliant", Din16798Snapshot::compliant_office()), ("noncompliant", Din16798Snapshot::noncompliant_office())] {
        let report = check_full_environment(&doc);
        let root = semio_framework_value::ToValue::to_value(&doc);
        let mut seen = 0usize;
        for check in &report.checks {
            for path in std::iter::once(check.subject.path.as_str()).chain(check.remedies.iter().map(|r| r.target.path.as_str())) {
                if path.is_empty() {
                    continue;
                }
                semio_s_plugin_norm_app_surface::parse_path(path).unwrap_or_else(|e| panic!("{label} parse '{path}': {e}"));
                semio_s_plugin_norm_app_surface::get_value_at_path(&root, path).unwrap_or_else(|e| panic!("{label} resolve '{path}': {e}"));
                seen += 1;
                if path.contains("zones[") {
                    assert!(path.contains("zones[id="), "{label} zone path must use [id=…]: {path}");
                }
                if path.contains("ventSystems[") {
                    assert!(path.contains("ventSystems[id="), "{label} vent path must use [id=…]: {path}");
                }
            }
        }
        assert!(seen > 0, "{label}: expected subject/remedy paths");
    }
}

fn collect_leaf_paths(value: &semio_framework_value::DslValue, prefix: &str, out: &mut Vec<String>) {
    match value {
        semio_framework_value::DslValue::Object(fields) => {
            for (key, child) in fields {
                let next = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                match child {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => collect_leaf_paths(child, &next, out),
                    _ => out.push(next),
                }
            }
        }
        semio_framework_value::DslValue::Array(items) => {
            if items.is_empty() {
                out.push(format!("{prefix}[]"));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                let selector = match item {
                    semio_framework_value::DslValue::Object(fields) => fields
                        .iter()
                        .find(|(k, _)| k == "id")
                        .and_then(|(_, v)| match v {
                            semio_framework_value::DslValue::String(s) => Some(format!("[id={s}]")),
                            _ => None,
                        })
                        .unwrap_or_else(|| format!("[{i}]")),
                    _ => format!("[{i}]"),
                };
                let next = format!("{prefix}{selector}");
                match item {
                    semio_framework_value::DslValue::Object(_) | semio_framework_value::DslValue::Array(_) => collect_leaf_paths(item, &next, out),
                    _ => out.push(next),
                }
            }
        }
        _ => out.push(prefix.to_string()),
    }
}

#[test]
fn default_snapshot_editable_leaves_have_en_de_field_meta() {
    let doc = Din16798Snapshot::default();
    let root = semio_framework_value::ToValue::to_value(&doc);
    let mut paths = Vec::new();
    collect_leaf_paths(&root, "", &mut paths);
    assert!(!paths.is_empty());
    for wild in ["zones[]", "ventSystems[]"] {
        let meta = din16798_field_meta(wild.trim_end_matches("[]")).or_else(|| din16798_field_meta(wild));
        let _ = meta;
    }
    assert!(din16798_field_meta("zones").is_some());
    assert!(din16798_field_meta("ventSystems").is_some());
    for path in &paths {
        let meta = din16798_field_meta(path).unwrap_or_else(|| panic!("missing field meta for editable leaf '{path}'"));
        assert!(!meta.label.en.trim().is_empty(), "{path} missing label_en");
        assert!(!meta.label.de.trim().is_empty(), "{path} missing label_de");
        let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
        let needs_unit = matches!(
            leaf,
            "thetaRmC"
                | "outdoorCo2Ppm"
                | "envelopeN50HInv"
                | "envelopeVolumeM3"
                | "cellarAreaM2"
                | "cellarVentilationM3H"
                | "nightSetbackK"
                | "floorAreaM2"
                | "tOpWinterC"
                | "tOpSummerC"
                | "airSpeedMS"
                | "clothingClo"
                | "metabolicRateMet"
                | "rhPercent"
                | "outdoorAirSuppliedM3H"
                | "co2Ppm"
                | "illuminanceLx"
                | "noiseDb"
                | "sfpWM3S"
                | "heatRecoveryEta"
                | "yearsSinceInspection"
                | "humidificationRequiredKgH"
                | "humidificationProvidedKgH"
                | "fanQVM3S"
                | "fanTRunH"
                | "ductTestPressurePa"
                | "ductLeakageM3SM2"
                | "designAirflowM3H"
                | "turbulenceIntensityPercent"
        );
        if needs_unit {
            assert!(meta.unit().is_some(), "{path} requires a unit");
        }
        if let Some(choices) = meta.choices() {
            for choice in choices.iter() {
                assert!(!choice.label_en.is_empty() && !choice.label_de.is_empty(), "{path} choice missing labels");
                assert!(choice.label_en != choice.value || choice.value.len() <= 2, "{path} choice label_en must not be bare wire token '{}'", choice.value);
            }
        }
    }
}

fn apply_required_numeric(doc: &mut Din16798Snapshot, path: &str, value: f64) {
    if let Some(rest) = path.strip_prefix("zones[id=").and_then(|s| s.split_once(']')).map(|(id, rest)| (id, rest.trim_start_matches('.'))) {
        let (id, field) = rest;
        let zone = doc.zones.iter_mut().find(|z| z.id == id).expect("zone");
        match field {
            "outdoorAirSuppliedM3H" => zone.outdoor_air_supplied_m3_h = value,
            "tOpSummerC" => zone.t_op_summer_c = value,
            "tOpWinterC" => zone.t_op_winter_c = value,
            "co2Ppm" => zone.co2_ppm = value,
            "rhPercent" => zone.rh_percent = value,
            "illuminanceLx" => zone.illuminance_lx = value,
            "noiseDb" => zone.noise_db = value,
            other => panic!("unsupported zone field {other}"),
        }
        return;
    }
    if let Some(rest) = path.strip_prefix("ventSystems[id=").and_then(|s| s.split_once(']')).map(|(id, rest)| (id, rest.trim_start_matches('.'))) {
        let (id, field) = rest;
        let vent = doc.vent_systems.iter_mut().find(|v| v.id == id).expect("vent");
        match field {
            "sfpWM3S" => vent.sfp_w_m3_s = value,
            "heatRecoveryEta" => vent.heat_recovery_eta = value,
            "yearsSinceInspection" => vent.years_since_inspection = value as u32,
            "ductLeakageM3SM2" => vent.duct_leakage_m3_s_m2 = value,
            other => panic!("unsupported vent field {other}"),
        }
        return;
    }
    match path {
        "envelopeN50HInv" => doc.envelope_n50_h_inv = value,
        "cellarVentilationM3H" => doc.cellar_ventilation_m3_h = value,
        "nightSetbackK" => doc.night_setback_k = value,
        other => panic!("unsupported path {other}"),
    }
}

#[test]
fn apply_remedy_flips_vent_fail_to_pass() {
    let mut doc = Din16798Snapshot::noncompliant_office();
    let before = check_full_environment(&doc);
    let check = before.checks.iter().find(|c| c.id.starts_with("din16798-1.vent.") && c.status == CheckStatus::Fail).expect("vent fail");
    let remedy = check.remedies.iter().find(|r| r.applicable).expect("applicable vent remedy");
    apply_required_numeric(&mut doc, &remedy.target.path, remedy.required.value);
    let after = check_full_environment(&doc);
    let again = after.checks.iter().find(|c| c.id == check.id).expect("vent check after");
    assert_eq!(again.status, CheckStatus::Pass, "vent remedy must flip to Pass, got {:?} u={}", again.status, again.utilization);
}

#[test]
fn apply_remedy_flips_sfp_fail_to_pass() {
    let mut doc = Din16798Snapshot::noncompliant_office();
    let before = check_full_environment(&doc);
    let check = before.checks.iter().find(|c| c.id.starts_with("din16798-3.sfp.") && c.status == CheckStatus::Fail).expect("sfp fail");
    let remedy = check.remedies.iter().find(|r| r.applicable).expect("applicable sfp remedy");
    apply_required_numeric(&mut doc, &remedy.target.path, remedy.required.value);
    let after = check_full_environment(&doc);
    let again = after.checks.iter().find(|c| c.id == check.id).expect("sfp check after");
    assert_eq!(again.status, CheckStatus::Pass, "sfp remedy must flip to Pass");
}

#[test]
fn apply_remedy_flips_filter_fail_to_pass_via_oneof() {
    let mut doc = Din16798Snapshot::noncompliant_office();
    let before = check_full_environment(&doc);
    let check = before.checks.iter().find(|c| c.id.starts_with("din16798-3.filter.") && c.status == CheckStatus::Fail).expect("filter fail");
    let remedy = check.remedies.iter().find(|r| r.applicable && matches!(r.bound, semio_s_plugin_norm_compliance::RemedyBound::OneOf)).expect("applicable OneOf filter remedy");
    let required = remedy.options.first().expect("filter option").clone();
    let path = &remedy.target.path;
    let vent_id = path.strip_prefix("ventSystems[id=").and_then(|s| s.split_once(']')).map(|(id, _)| id).expect("vent id");
    let vent = doc.vent_systems.iter_mut().find(|v| v.id == vent_id).unwrap();
    vent.filter_sup_class = required;
    let after = check_full_environment(&doc);
    let again = after.checks.iter().find(|c| c.id == check.id).unwrap();
    assert_eq!(again.status, CheckStatus::Pass, "filter OneOf remedy must flip to Pass");
}

#[test]
fn python_oracle_matches_rust_q_sfp_co2_within_half_percent() {
    let tmp = ticket_generated();
    let _ = std::fs::create_dir_all(&tmp);
    for (name, doc) in [("compliant", Din16798Snapshot::compliant_office()), ("noncompliant", Din16798Snapshot::noncompliant_office())] {
        let report = check_full_environment(&doc);
        let snap_path = tmp.join(format!("{name}.snap.json"));
        let report_path = tmp.join(format!("{name}.report.json"));
        std::fs::write(&snap_path, serde_json::to_string_pretty(&doc).expect("snap json")).unwrap();
        std::fs::write(&report_path, serde_json::to_string_pretty(&report).expect("report json")).unwrap();
        let oracle = family_any_dir().join("🧬️schema/🧪️tests/⚖️compliance/🐍️.py");
        let output = semio_s_plugin_norm_compliance::python_oracle::command()
            .arg(&oracle)
            .arg("--report")
            .arg(&snap_path)
            .stdin(std::fs::File::open(&report_path).unwrap())
            .output()
            .unwrap_or_else(|e| panic!("oracle spawn: {e}"));
        assert!(
            output.status.success(),
            "{name} oracle failed: {}{}",
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout)
        );
        let body: serde_json::Value = serde_json::from_slice(&output.stdout).expect("oracle json");
        assert_eq!(body["ok"], true, "{name} oracle body={body}");
    }
}

#[test]
fn jsonschema_validates_compliant_and_noncompliant_snapshots() {
    let schema = family_any_dir().join("🧬️schema/📸️snapshot/🔣️.json");
    assert!(schema.exists(), "{}", schema.display());
    let validate = family_any_dir().join("🔮️oracles/🧬️snapshot-schema/🐍️.py");
    let tmp = ticket_generated();
    let _ = std::fs::create_dir_all(&tmp);
    for (name, doc) in [("compliant", Din16798Snapshot::compliant_office()), ("noncompliant", Din16798Snapshot::noncompliant_office())] {
        let snap = tmp.join(format!("{name}.schema.snap.json"));
        std::fs::write(&snap, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        let output = semio_s_plugin_norm_compliance::python_oracle::command().arg(&validate).arg(&schema).arg(&snap).output().expect("jsonschema spawn");
        assert!(output.status.success(), "{name} jsonschema: {}{}", String::from_utf8_lossy(&output.stderr), String::from_utf8_lossy(&output.stdout));
        semio_s_plugin_norm_compliance::python_oracle::assert_serde_snapshot_law(&schema, &format!("din16798-{name}"), &doc);
    }
}

#[test]
fn bundled_dsl_examples_decode_and_evaluate() {
    let demo = include_str!("../../../🖼️assets/🏢️compliant-office/🗣️.dsl.semio");
    let failing = include_str!("../../../🖼️assets/⚠️noncompliant-office/🗣️.dsl.semio");
    let compliant = semio_s_artifact_norm_din16798_io::text::snapshot::decode_din16798_dsl(demo).expect("demo dsl");
    let noncompliant = semio_s_artifact_norm_din16798_io::text::snapshot::decode_din16798_dsl(failing).expect("failing dsl");
    assert!(check_full_environment(&compliant).complies());
    let fails = check_full_environment(&noncompliant).failing().count();
    assert!(fails >= 2, "noncompliant DSL must fail ≥2 checks, got {fails}");
}

#[test]
fn winter_and_summer_operative_bands_both_evaluated() {
    let report = check_full_environment(&Din16798Snapshot::compliant_office());
    assert!(report.checks.iter().any(|c| c.id.contains("top.summer")));
    assert!(report.checks.iter().any(|c| c.id.contains("top.winter")));
    assert!(report.checks.iter().any(|c| c.id.contains("pmv.summer")));
    assert!(report.checks.iter().any(|c| c.id.contains("pmv.winter")));
}

#[test]
fn two_vent_relink_changes_capacity_on_both_systems() {
    let mut doc = Din16798Snapshot::compliant_office();
    let mut v2 = semio_s_artifact_norm_din16798_model::VentSystemDocument::default();
    v2.id = "vent-other".into();
    v2.name = "Secondary AHU".into();
    v2.design_airflow_m3_h = 200.0;
    v2.fan_q_v_m3_s = 200.0 / 3600.0;
    doc.vent_systems.push(v2);
    let before = check_full_environment(&doc);
    let cap_central = before.checks.iter().find(|c| c.id == "din16798-3.capacity.vent-central").unwrap().clone();
    let cap_other = before.checks.iter().find(|c| c.id == "din16798-3.capacity.vent-other").unwrap().clone();
    assert_eq!(cap_other.status, CheckStatus::NotApplicable, "unlinked secondary must be N/A");
    assert!(cap_central.computed.value > 0.0);
    doc.zones[0].vent_system_id = "vent-other".into();
    let after = check_full_environment(&doc);
    let cap_central2 = after.checks.iter().find(|c| c.id == "din16798-3.capacity.vent-central").unwrap();
    let cap_other2 = after.checks.iter().find(|c| c.id == "din16798-3.capacity.vent-other").unwrap();
    assert_eq!(cap_central2.status, CheckStatus::NotApplicable, "central becomes unlinked N/A");
    assert_ne!(cap_other2.status, CheckStatus::NotApplicable, "secondary now serves the zone");
    assert_ne!(cap_other2.computed.value, cap_other.computed.value);
    assert_ne!(cap_central2.status, cap_central.status);
}

#[test]
fn dangling_vent_system_id_fail_apply_remedy_to_pass() {
    let mut doc = Din16798Snapshot::compliant_office();
    doc.zones[0].vent_system_id = "vent-missing".into();
    let before = check_full_environment(&doc);
    let check = before
        .checks
        .iter()
        .find(|c| c.id.starts_with("din16798.zone.ventSystem.") && c.status == CheckStatus::Fail)
        .expect("dangling link Fail");
    let remedy = check.remedies.iter().find(|r| r.applicable).expect("applicable OneOf");
    assert!(!remedy.options.is_empty());
    doc.zones[0].vent_system_id = remedy.options[0].clone();
    let after = check_full_environment(&doc);
    let again = after.checks.iter().find(|c| c.id == check.id).unwrap();
    assert_eq!(again.status, CheckStatus::Pass);
}

#[test]
fn duplicate_zone_id_fails_integrity() {
    let mut doc = Din16798Snapshot::compliant_office();
    let mut twin = doc.zones[0].clone();
    twin.name = "Clone office".into();
    doc.zones.push(twin);
    let report = check_full_environment(&doc);
    let check = report
        .checks
        .iter()
        .find(|c| c.id == "din16798.integrity.duplicate.zones.zone-office")
        .expect("duplicate zone id check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.subject.path.contains("zones[id=zone-office].id"));
    let remedy = check.remedies.iter().find(|r| r.applicable).expect("applicable OneOf");
    assert!(matches!(remedy.bound, semio_s_plugin_norm_compliance::RemedyBound::OneOf));
    assert!(!remedy.options.is_empty());
    assert!(!remedy.options.iter().any(|o| o == "zone-office"));
    assert_ne!(check.explanation.en, check.explanation.de);
}

#[test]
fn duplicate_vent_system_id_fails_integrity() {
    let mut doc = Din16798Snapshot::compliant_office();
    let mut twin = doc.vent_systems[0].clone();
    twin.name = "Clone AHU".into();
    doc.vent_systems.push(twin);
    let report = check_full_environment(&doc);
    let check = report
        .checks
        .iter()
        .find(|c| c.id == "din16798.integrity.duplicate.ventSystems.vent-central")
        .expect("duplicate vent system id check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.subject.path.contains("ventSystems[id=vent-central].id"));
    let remedy = check.remedies.iter().find(|r| r.applicable).expect("applicable OneOf");
    assert!(matches!(remedy.bound, semio_s_plugin_norm_compliance::RemedyBound::OneOf));
    assert!(!remedy.options.is_empty());
    assert!(!remedy.options.iter().any(|o| o == "vent-central"));
    assert_ne!(check.explanation.en, check.explanation.de);
}

#[test]
fn residential_method3_uses_predefined_rates() {
    let doc = Din16798Snapshot::residential_method3();
    assert_eq!(VentMethod::parse(&doc.zones[0].vent_method), VentMethod::Method3PredefinedRates);
    let report = check_full_environment(&doc);
    let vent = report.checks.iter().find(|c| c.id.contains("din16798-1.vent.")).unwrap();
    assert!((vent.limit.value - 75.6).abs() < 0.5, "method3 limit={}", vent.limit.value);
    assert_eq!(vent.status, CheckStatus::Pass);
    let german = Din16798Snapshot { annex: AnnexChoice::De, ..doc };
    let report = check_full_environment(&german);
    for id in ["din16798-1.vent.zone-flat", "din16798-1.co2.zone-flat"] {
        assert_eq!(report.checks.iter().find(|check| check.id == id).unwrap().status, CheckStatus::UnverifiedBasis);
    }
}

#[test]
fn draught_rate_respects_category_limit() {
    let dr = part_1::draught_rate_percent(24.5, 0.1, 40.0).unwrap();
    let lim = part_1::draught_limit_percent(AnnexChoice::De, ComfortCategory::II).unwrap();
    assert!(dr < lim, "DR={dr} lim={lim}");
    let mut doc = Din16798Snapshot::compliant_office();
    doc.zones[0].air_speed_m_s = 0.35;
    let report = check_full_environment(&doc);
    let d = report.checks.iter().find(|c| c.id.contains("draught")).unwrap();
    assert_eq!(d.status, CheckStatus::Fail);
    assert!(d.remedies.iter().any(|r| r.applicable && r.target.path.contains("airSpeedMS")));
}

#[test]
fn german_humidity_and_draught_use_the_national_design_values() {
    let mut doc = Din16798Snapshot::compliant_office();
    doc.zones[0].rh_percent = 27.0;
    let check_id = "din16798-1.rh.zone-office";
    let report = check_full_environment(&doc);
    assert!(report.checks.iter().any(|c| c.id == check_id && c.status == CheckStatus::Info));
    doc.vent_systems[0].humidification_provided_kg_h = 1.0;
    let report = check_full_environment(&doc);
    assert!(report.checks.iter().any(|c| c.id == check_id && c.status == CheckStatus::Fail && c.limit.value == 30.0));
    doc.annex = AnnexChoice::En;
    let report = check_full_environment(&doc);
    assert!(report.checks.iter().any(|c| c.id == check_id && c.status == CheckStatus::Pass && c.limit.value == 25.0));
    doc.zones[0].air_speed_m_s = 0.5;
    let report = check_full_environment(&doc);
    assert!(report.checks.iter().any(|c| c.id == "din16798-1.draught.zone-office" && c.status == CheckStatus::UnverifiedBasis));
}

fn report_fingerprint(report: &semio_s_plugin_norm_compliance::CheckReport) -> Vec<(String, CheckStatus, u64, u64, u64)> {
    report
        .checks
        .iter()
        .map(|c| (c.id.clone(), c.status, c.computed.value.to_bits(), c.limit.value.to_bits(), c.utilization.to_bits()))
        .collect()
}

fn perturb_leaf_value(doc: &mut Din16798Snapshot, path: &str) {
    let mut tree = semio_framework_value::ToValue::to_value(&*doc);
    let cur = semio_s_plugin_norm_app_surface::get_value_at_path(&tree, path).expect("get").clone();
    let next = match cur {
        semio_framework_value::DslValue::Bool(b) => semio_framework_value::DslValue::Bool(!b),
        semio_framework_value::DslValue::Number(n) => {
            let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
            let int_leaf = matches!(
                leaf,
                "occupants" | "yearsSinceInspection" | "sfpRequiredClass" | "index"
            );
            match n {
                semio_framework_value::Number::Int(i) => {
                    let bumped = if i == 0 { 1 } else { i + 1 };
                    semio_framework_value::DslValue::Number(semio_framework_value::Number::Int(bumped))
                }
                semio_framework_value::Number::UInt(u) => {
                    let bumped = if u == 0 { 1 } else { u + 1 };
                    semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(bumped))
                }
                semio_framework_value::Number::Float(f) => {
                    if int_leaf {
                        let base = f.round() as i64;
                        let bumped = if base == 0 { 1 } else { base + 1 };
                        semio_framework_value::DslValue::Number(semio_framework_value::Number::Int(bumped))
                    } else {
                        let bumped = if path.contains("Percent") || path.ends_with("rhPercent") {
                            (f + 8.0).clamp(5.0, 95.0)
                        } else if f.abs() < 1e-9 {
                            1.0
                        } else {
                            f * 1.2 + 1.0
                        };
                        semio_framework_value::DslValue::float(bumped)
                    }
                }
            }
        }
        semio_framework_value::DslValue::String(s) => {
            let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
            let alt: String = match leaf {
                "operation" => if s == "nonResidentialPurge" { "residentialReduced" } else { "nonResidentialPurge" }.into(),
                "annex" => if s.eq_ignore_ascii_case("de") { "En" } else { "De" }.into(),
                "usageType" => "classroom".into(),
                "comfortCategory" => "III".into(),
                "pollutionClass" => "non_low".into(),
                "comfortModel" => if s == "adaptive" { "fixed_hvac" } else { "adaptive" }.into(),
                "ventMethod" => if s.contains("method_3") {
                    "method_1_perceived_air_quality".into()
                } else {
                    "method_2_limit_concentration".into()
                },
                "systemType" => if s == "natural" { "central_mech" } else { "natural" }.into(),
                "odaClass" => match s.as_str() {
                    "ODA1" => "ODA4".into(),
                    "ODA4" => "ODA2".into(),
                    _ => "ODA1".into(),
                },
                "filterSupClass" => "ePM1_80".into(),
                "ductClass" => if s == "A" { "D" } else { "A" }.into(),
                "ventSystemId" => if s == "vent-central" { "vent-other" } else { "vent-central" }.into(),
                _ => format!("{s}-x"),
            };
            semio_framework_value::DslValue::String(alt)
        }
        semio_framework_value::DslValue::Null if path.ends_with(".unoccupiedVentilation") => {
            let field = |key: &str, value: semio_framework_value::DslValue| (key.to_string(), value);
            semio_framework_value::DslValue::object([
                field("operation", semio_framework_value::DslValue::String("nonResidentialPurge".into())),
                field("assessedAreaM2", semio_framework_value::DslValue::float(200.0)),
                field("zoneVolumeM3", semio_framework_value::DslValue::float(600.0)),
                field("minutesBeforeOccupancy", semio_framework_value::DslValue::float(60.0)),
                field("residentialDesignRateLPerSM2", semio_framework_value::DslValue::float(0.0)),
                field("outdoorAirM3H", semio_framework_value::DslValue::float(700.0)),
            ])
        }
        other => panic!("unsupported leaf value at {path}: {other:?}"),
    };
    semio_s_plugin_norm_app_surface::set_value_at_path(&mut tree, path, next).expect("set");
    *doc = <Din16798Snapshot as semio_framework_value::FromValue>::from_value(tree).expect("from_value");
}

fn zone_id_from_leaf_path(path: &str) -> Option<&str> {
    let start = path.find("zones[id=")?;
    let rest = &path[start + "zones[id=".len()..];
    let end = rest.find(']')?;
    Some(&rest[..end])
}

fn leaf_applies_in_example(doc: &Din16798Snapshot, path: &str, leaf: &str) -> bool {
    match leaf {
        "thetaRmC" => doc
            .zones
            .iter()
            .any(|z| ComfortModel::parse(&z.comfort_model) == ComfortModel::Adaptive),
        "clothingClo" => {
            let Some(id) = zone_id_from_leaf_path(path) else {
                return true;
            };
            doc.zones
                .iter()
                .find(|z| z.id == id)
                .map(|z| ComfortModel::parse(&z.comfort_model) == ComfortModel::FixedHvac)
                .unwrap_or(true)
        }
        "metabolicRateMet" => {
            let Some(id) = zone_id_from_leaf_path(path) else {
                return true;
            };
            doc.zones
                .iter()
                .find(|z| z.id == id)
                .map(|z| {
                    ComfortModel::parse(&z.comfort_model) == ComfortModel::FixedHvac
                })
                .unwrap_or(true)
        }
        "floorAreaM2" | "pollutionClass" => {
            let Some(zone) = zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id)) else {
                return true;
            };
            match (leaf, VentMethod::parse(&zone.vent_method), zone.usage_type.as_str()) {
                (_, VentMethod::Method2LimitConcentration, _) => false,
                (_, VentMethod::Method3PredefinedRates, "residential") => false,
                ("pollutionClass", VentMethod::Method1PerceivedAirQuality, "residential") => false,
                _ => true,
            }
        }
        "illuminanceLx" => zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id))
            .is_none_or(|zone| part_1::illuminance_min_lx(semio_s_artifact_norm_din16798_checks::parse_usage(&zone.usage_type)).is_some()),
        "turbulenceIntensityPercent" => {
            let Some(zone) = zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id)) else {
                return true;
            };
            part_1::draught_limit_percent(doc.annex, parse_category(&zone.comfort_category)).is_some()
                && part_1::draught_rate_percent(zone.t_op_summer_c, zone.air_speed_m_s, zone.turbulence_intensity_percent).is_some()
        }
        "cellarVentilationM3H" => doc.cellar_area_m2 > 0.0,
        "zoneVolumeM3" | "minutesBeforeOccupancy" => zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id))
            .and_then(|zone| zone.unoccupied_ventilation.as_ref())
            .is_none_or(|record| record.operation == semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::NonResidentialPurge),
        "assessedAreaM2" => zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id))
            .and_then(|zone| zone.unoccupied_ventilation.as_ref())
            .is_none_or(|record| record.operation != semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::NonResidentialPurge),
        "residentialDesignRateLPerSM2" => zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id))
            .and_then(|zone| zone.unoccupied_ventilation.as_ref())
            .is_none_or(|record| record.operation == semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::ResidentialReduced),
        _ => true,
    }
}

#[test]
fn editable_leaves_perturb_at_least_one_check_across_examples() {
    const EXEMPT_LEAVES: &[&str] = &["id", "name"];
    let mut compliant = Din16798Snapshot::compliant_office();
    let mut v2 = semio_s_artifact_norm_din16798_model::VentSystemDocument::default();
    v2.id = "vent-other".into();
    v2.name = "Secondary AHU".into();
    v2.design_airflow_m3_h = 500.0;
    v2.fan_q_v_m3_s = 500.0 / 3600.0;
    compliant.vent_systems.push(v2);

    let mut adaptive = Din16798Snapshot { annex: AnnexChoice::En, ..Din16798Snapshot::compliant_office() };
    adaptive.zones[0].comfort_model = "adaptive".into();
    adaptive.theta_rm_c = 18.0;

    let mut seen_theta_rm = false;
    let mut seen_clothing = false;
    let mut seen_cellar_vent = false;

    for (label, base) in [
        ("compliant-two-vent", compliant),
        ("noncompliant", Din16798Snapshot::noncompliant_office()),
        ("residential-method3", Din16798Snapshot::residential_method3()),
        ("adaptive-office", adaptive),
    ] {
        let root = semio_framework_value::ToValue::to_value(&base);
        let mut paths = Vec::new();
        collect_leaf_paths(&root, "", &mut paths);
        let baseline = report_fingerprint(&check_full_environment(&base));
        assert!(!paths.is_empty(), "{label}: no leaves");
        for path in &paths {
            let leaf = path.rsplit(['.', '[']).next().unwrap_or(path).trim_end_matches(']');
            if EXEMPT_LEAVES.contains(&leaf) {
                continue;
            }
            if !leaf_applies_in_example(&base, path, leaf) {
                continue;
            }
            let mut doc = base.clone();
            perturb_leaf_value(&mut doc, path);
            let after = report_fingerprint(&check_full_environment(&doc));
            assert_ne!(
                after, baseline,
                "{label}: perturbing editable leaf '{path}' must change ≥1 check computed/limit/utilization/status"
            );
            match leaf {
                "thetaRmC" => seen_theta_rm = true,
                "clothingClo" => seen_clothing = true,
                "cellarVentilationM3H" => seen_cellar_vent = true,
                _ => {}
            }
        }
    }
    assert!(seen_theta_rm, "thetaRmC must be perturbed in an adaptive example");
    assert!(seen_clothing, "clothingClo must be perturbed under fixed_hvac");
    assert!(seen_cellar_vent, "cellarVentilationM3H must be perturbed when cellarAreaM2>0");
}

#[test]
fn oda4_requires_stricter_filter_than_oda3() {
    let (_, rank3) = part_3::required_filter_for_oda("ODA3");
    let (filt4, rank4) = part_3::required_filter_for_oda("ODA4");
    assert!(rank4 > rank3, "ODA4 rank {rank4} must exceed ODA3 rank {rank3}");
    assert_eq!(filt4, "ePM1_80_G");
    assert_eq!(part_3::filter_rank(filt4), rank4);
    let meta = din16798_field_meta("odaClass").expect("odaClass meta");
    let choices = meta.choices().expect("odaClass choices");
    assert!(choices.iter().any(|c| c.value == "ODA4"), "ODA4 must be a field-meta choice");
}

#[test]
fn sfp_catalogue_class3_matches_sfp_bound_and_check_limit() {
    let tables = semio_s_artifact_norm_din16798_editor::panels::catalogue::reference_tables();
    let sfp = tables.iter().find(|t| t.id == "sfp-class-bounds").expect("sfp table");
    let row = sfp.rows.iter().find(|r| r.id == "3").expect("class 3 row");
    let cell = match &row.cells[1] {
        semio_s_plugin_norm_app_surface::CatalogueCell::Number { value, .. } => *value,
        other => panic!("expected number cell, got {other:?}"),
    };
    let bound = part_3::sfp_bound(3);
    assert_eq!(cell, bound, "catalogue SFP class-3 cell must equal sfp_bound(3)");
    let mut doc = Din16798Snapshot::compliant_office();
    doc.vent_systems[0].sfp_required_class = 3;
    doc.vent_systems[0].sfp_w_m3_s = bound - 50.0;
    let report = check_full_environment(&doc);
    let check = report
        .checks
        .iter()
        .find(|c| c.id.contains("sfp") && c.id.contains(&doc.vent_systems[0].id))
        .expect("sfp check");
    assert!(
        (check.limit.value - bound).abs() < 1e-9,
        "SFP check limit {} must equal sfp_bound(3)={}",
        check.limit.value,
        bound
    );
}

#[test]
fn schema_ts_facets_forbid_unknown_record_and_placeholder() {
    let root = family_any_dir().join("🧬️schema");
    for rel in ["🟦️.ts", "📸️snapshot/🟦️.ts"] {
        let text = std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
        assert!(!text.contains("unknown[]"), "{rel} must not use unknown[]");
        assert!(!text.contains("Record<string, unknown>"), "{rel} must not use Record<string, unknown>");
        assert!(!text.contains("_placeholder"), "{rel} must not use _placeholder");
    }
    fn scan_ts(dir: &std::path::Path) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                scan_ts(&p);
                continue;
            }
            if p.extension().and_then(|e| e.to_str()) != Some("ts") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            assert!(
                !text.contains("Record<string, unknown>"),
                "{} must not export Record<string, unknown>",
                p.display()
            );
            assert!(!text.contains("_placeholder"), "{} must not use _placeholder", p.display());
        }
    }
    scan_ts(&root);
}

#[test]
fn a_rich_editor_shows_no_read_only_input_for_any_leaf_of_the_example_documents() {
    for (label, doc) in [("compliant", Din16798Snapshot::compliant_office()), ("residential", Din16798Snapshot::residential_method3()), ("noncompliant", Din16798Snapshot::noncompliant_office())] {
        let root = ToValue::to_value(&doc);
        let mut paths = Vec::new();
        collect_leaf_paths(&root, "", &mut paths);
        for path in paths.iter().filter(|path| !path.ends_with("[]")) {
            let meta = din16798_field_meta(path).unwrap_or_else(|| panic!("{label}: no field meta for '{path}'"));
            assert!(!meta.read_only, "{label}: '{path}' is a read-only input");
        }
    }
}

#[test]
fn duct_leakage_table_19_si_and_invalid_basis() {
    let path = family_any_dir().join("🧬️schema/💡️inferences/⚖️checks/🌀️vent-and-envelope-evaluation/duct-leakage.tsv");
    let fixture = std::fs::read_to_string(path).unwrap();
    let mut document = Din16798Snapshot::compliant_office();
    for line in fixture.lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        document.vent_systems[0].duct_class = c[0].into();
        document.vent_systems[0].duct_test_pressure_pa = c[1].parse().unwrap();
        document.vent_systems[0].duct_leakage_m3_s_m2 = c[2].parse().unwrap();
        let report = check_full_environment(&document);
        let row = report.checks.iter().find(|r| r.id.starts_with("din16798-3.duct.")).unwrap();
        let expected = match c[3] { "pass" => CheckStatus::Pass, "fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(row.status, expected, "{line}");
    }
}

#[test]
fn envelope_report_never_claims_an_unsubstantiated_limit() {
    let mut document = Din16798Snapshot::compliant_office();
    let fixture = std::fs::read_to_string(family_any_dir().join("🧬️schema/💡️inferences/⚖️checks/🌀️vent-and-envelope-evaluation/envelope-evidence.tsv")).unwrap();
    for line in fixture.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        document.envelope_n50_h_inv = fields[1].parse().unwrap();
        document.envelope_volume_m3 = fields[2].parse().unwrap();
        document.cellar_area_m2 = fields[3].parse().unwrap();
        assert_eq!(fields[4], "unverified");
        let report = check_full_environment(&document);
        for id in ["din16798-7.n50", "din16798-7.infiltration", "din16798-7.cellar"] {
            let check = report.checks.iter().find(|row| row.id == id).unwrap();
            assert_eq!(check.status, CheckStatus::UnverifiedBasis, "{id}");
            assert!(check.remedies.is_empty(), "{id}");
        }
    }
}
