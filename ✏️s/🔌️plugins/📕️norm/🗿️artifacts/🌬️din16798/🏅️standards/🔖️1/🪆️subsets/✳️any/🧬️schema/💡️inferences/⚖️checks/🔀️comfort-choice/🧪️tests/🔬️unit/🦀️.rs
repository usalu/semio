//! 🧪️ The recorded mechanical cooling decides between the adaptive and the fixed limits, and no exceeded limit turns silent while it is not recorded.

use super::*;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use serde_json::Value;

#[test]
fn the_recorded_cooling_decides_which_comfort_limits_apply() {
    let law: Value = serde_json::from_str(include_str!("../../cases.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut document = Din16798Snapshot::compliant_office();
        document.annex = if case["annex"] == "en" { AnnexChoice::En } else { AnnexChoice::De };
        document.theta_rm_c = case["thetaRmC"].as_f64().unwrap();
        document.zones[0].comfort_model = case["comfortModel"].as_str().unwrap().into();
        let cooling = semio_s_artifact_norm_din16798_model::MechanicalCooling::parse(case["mechanicalCooling"].as_str().unwrap()).unwrap();
        document.zones[0].mechanical_cooling = cooling;
        document.zones[0].t_op_summer_c = case["tOpSummerC"].as_f64().unwrap();
        let report = check_full_environment(&document);
        for (key, status) in case["status"].as_object().unwrap() {
            let id = format!("din16798-1.{key}.zone-office");
            let rows: Vec<_> = report.checks.iter().filter(|row| row.id == id).collect();
            assert_eq!(rows.len(), 1, "{name}: {id} is reported exactly once");
            let expected = match status.as_str().unwrap() {
                "pass" => CheckStatus::Pass,
                "fail" => CheckStatus::Fail,
                "notApplicable" => CheckStatus::NotApplicable,
                "unverifiedBasis" => CheckStatus::UnverifiedBasis,
                other => panic!("unsupported status {other}"),
            };
            assert_eq!(rows[0].status, expected, "{name}: {id}: {}", rows[0].explanation.en);
            if expected == CheckStatus::UnverifiedBasis && case["comfortModel"] == "adaptive" && cooling == semio_s_artifact_norm_din16798_model::MechanicalCooling::Unknown && key != "temperature.hourly" {
                assert!(rows[0].remedies.iter().any(|remedy| remedy.target.path == "zones[id=zone-office].mechanicalCooling"), "{name}: {id}");
            }
        }
    }
}
