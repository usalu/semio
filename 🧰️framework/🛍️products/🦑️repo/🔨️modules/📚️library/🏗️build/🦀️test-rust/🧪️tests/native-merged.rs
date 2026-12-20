//! 🧪 Checks the admitted batch against language-neutral grouping and verdict cases.

use super::*;

const CASES: &str = include_str!("native-merged.json");

#[test]
fn batches_share_only_attributable_exact_filters() {
    let cases: serde_json::Value = serde_json::from_str(CASES).unwrap();
    for row in cases["grouping"].as_array().unwrap() {
        let parts: Vec<(String, String, Vec<String>)> = serde_json::from_value(row["parts"].clone()).unwrap();
        let parts: Vec<_> = parts.into_iter().map(|(package, binary, filters)| Part { package, binary, filters }).collect();
        let actual: Vec<Vec<_>> = batches(parts.iter()).into_iter()
            .map(|batch| batch.parts.into_iter().map(|part| part.package).collect()).collect();
        assert_eq!(json!(actual), row["groups"], "{}", row["name"]);
    }
}

#[test]
fn exit_code_and_exact_harness_evidence_both_constrain_the_verdict() {
    let cases: serde_json::Value = serde_json::from_str(CASES).unwrap();
    for row in cases["verdicts"].as_array().unwrap() {
        let evidence: Vec<Option<bool>> = serde_json::from_value(row["evidence"].clone()).unwrap();
        let trusted = evidence.into_iter().map(|result| trusted_evidence(row["status"] == 0, result));
        let result = verdict(trusted, row["shared"].as_bool().unwrap());
        let actual = match result {
            PartExit::Ok => "ok",
            PartExit::Failed => "failed",
            PartExit::Split => "split",
        };
        assert_eq!(actual, row["expected"].as_str().unwrap(), "{row}");
    }
}

#[test]
fn cargo_child_clears_the_scheduler_job_claim() {
    let child = cargo_child(Path::new("repo"), Path::new("."), "en");
    assert!(child.get_envs().any(|(key, value)| key == SCHEDULED_JOB && value.is_none()));
}

#[test]
fn scheduler_ids_cannot_address_logs_outside_the_job() {
    let directory = Path::new("scheduler");
    assert!(output_path(directory, "test-123-a", "test-456-b~1").unwrap().starts_with(directory));
    assert!(output_path(directory, "..", "valid").is_err());
    assert!(output_path(directory, "valid", "other/../file").is_err());
    assert!(output_path(directory, "valid", r"C:\private").is_err());
}
