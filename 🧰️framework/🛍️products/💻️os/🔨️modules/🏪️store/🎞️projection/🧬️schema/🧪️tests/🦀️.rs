use super::*;

fn stamp(value: &serde_json::Value) -> ArtifactProjectionStamp {
    let strings = |key| value[key].as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect();
    ArtifactProjectionStamp {
        revision: ArtifactRevision {
            artifact_id: value["artifactId"].as_str().unwrap().into(),
            schema: value["schema"].as_str().unwrap().into(),
            applied_edit_ids: strings("applied"),
            redo_edit_ids: strings("redo"),
            checkpoint_id: value["checkpoint"].as_str().map(str::to_string),
        },
        generation: value["generation"].as_u64().unwrap(),
    }
}

#[test]
fn projection_stamp_comparison_matches_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let computed = stamp(&row["computed"]);
        let current = stamp(&row["current"]);
        let verdict = computed.clone().require_current(current.clone());
        assert_eq!(verdict.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
        if let Err(stale) = verdict {
            assert_eq!(stale.computed_for, computed);
            assert_eq!(stale.current, current);
        }
    }
}
