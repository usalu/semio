use super::*;
use protocol::ColdMutation;
use semio_s_artifact_process_process3d_config::{Process3dConfigAddContributions, Process3dConfigSetIsolated};

#[test]
fn prepared_new_config_mutations_match_cold_semantics_and_inverse() {
    let rows: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut base = Process3dConfig::default();
        let mutation = match row["kind"].as_str().unwrap() {
            "isolate" => { base.isolated_piece = row["base"].as_str().map(str::to_owned); Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: row["value"].as_str().map(str::to_owned) }) }
            "append" => { base.contributions_json = row["base"].as_str().unwrap().to_owned(); Process3dConfigMutation::AddContributions(Process3dConfigAddContributions { json: row["value"].as_str().unwrap().to_owned() }) }
            _ => panic!("unknown config fixture"),
        };
        let (actual, inverse) = prepare_process3d_config(&base, &mutation).unwrap();
        let expected = protocol::apply_diff_cold(&mutation.diff(&base).into_parts().0, &base).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(inverse, mutation.inverse(&base).unwrap());
        match row["kind"].as_str().unwrap() {
            "isolate" => assert_eq!(actual.isolated_piece.as_deref(), row["expected"].as_str()),
            "append" => assert_eq!(actual.contributions_json, row["expected"].as_str().unwrap()),
            _ => unreachable!(),
        }
    }
}

#[test]
fn new_mutations_respect_their_retained_limits() {
    let tracked = Process3dConfig { isolated_piece: Some("ä".into()), ..Default::default() };
    let mut baseline = tracked.clone();
    baseline.isolated_piece = None;
    assert_eq!(process3d_config_retained_bytes(&tracked), process3d_config_retained_bytes(&baseline).map(|bytes| bytes + 2));
    let isolated = Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: Some("x".repeat(PROCESS3D_RETAINED_RAW_BYTES + 1)) });
    assert!(admit_process3d_config_mutation(&isolated).is_err());
    let base = Process3dConfig { contributions_json: format!("[{}]", "x".repeat(PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES - 2)), ..Default::default() };
    let append = Process3dConfigMutation::AddContributions(Process3dConfigAddContributions { json: "[1]".into() });
    assert!(prepare_process3d_config(&base, &append).is_err());
}
