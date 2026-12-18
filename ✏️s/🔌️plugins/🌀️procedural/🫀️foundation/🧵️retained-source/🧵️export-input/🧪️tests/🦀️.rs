use super::ExportEvaluationProof;

#[test]
fn only_the_current_committed_settled_evaluation_authorizes_export() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows["cases"].as_array().unwrap() {
        let revision = |name: &str| [row[name].as_u64().unwrap() as u8; 32];
        let mut proof = ExportEvaluationProof::default();
        proof.begin(row["startedStore"].as_u64().unwrap(), revision("started"), (row["startedRun"].as_u64().unwrap(), row["startedGeneration"].as_u64().unwrap() as u32), row["startedHop"].as_u64().unwrap(), row["provisional"].as_bool().unwrap());
        if row["confirmed"].as_bool().unwrap() { proof.confirm(row["finishedStore"].as_u64().unwrap(), revision("finished"), (row["finishedRun"].as_u64().unwrap(), row["finishedGeneration"].as_u64().unwrap() as u32), row["finishedHop"].as_u64().unwrap()); }
        proof.complete(row["finishedStore"].as_u64().unwrap(), revision("finished"), (row["finishedRun"].as_u64().unwrap(), row["finishedGeneration"].as_u64().unwrap() as u32), row["inFlight"].as_u64().unwrap(), row["failed"].as_bool().unwrap());
        assert_eq!(proof.authorizes(row["requestStore"].as_u64().unwrap(), revision("request")), row["expect"].as_bool().unwrap(), "{}", row["name"]);
        assert_eq!(proof.failed(row["requestStore"].as_u64().unwrap(), revision("request")), row["expectFailed"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn new_evaluation_and_invalidation_revoke_old_proof() {
    let mut proof = ExportEvaluationProof::default();
    proof.begin(4, [1; 32], (1, 0), 1, false);
    proof.confirm(4, [1; 32], (1, 0), 1);
    proof.complete(4, [1; 32], (1, 0), 0, false);
    assert!(proof.authorizes(4, [1; 32]));
    proof.begin(4, [2; 32], (2, 0), 2, false);
    assert!(!proof.authorizes(4, [1; 32]));
    proof.complete(4, [1; 32], (1, 0), 0, false);
    assert!(!proof.authorizes(4, [2; 32]));
    proof.confirm(4, [2; 32], (2, 0), 2);
    proof.complete(4, [2; 32], (2, 0), 0, false);
    assert!(proof.authorizes(4, [2; 32]));
    proof.invalidate();
    assert!(!proof.authorizes(4, [2; 32]));
}

#[test]
fn pending_answer_requires_a_new_confirmed_hop() {
    let mut proof = ExportEvaluationProof::default();
    proof.begin(4, [1; 32], (1, 0), 1, false);
    proof.confirm(4, [1; 32], (1, 0), 1);
    proof.complete(4, [1; 32], (1, 0), 1, false);
    proof.complete(4, [1; 32], (1, 0), 0, false);
    assert!(!proof.authorizes(4, [1; 32]));
}

#[test]
fn only_the_matching_cancelled_hop_releases_the_waiter() {
    let mut proof = ExportEvaluationProof::default();
    proof.begin(4, [1; 32], (1, 0), 2, false);
    assert!(proof.awaiting([1; 32], (1, 0)));
    proof.cancel(4, [1; 32], (1, 0), 1);
    assert!(proof.awaiting([1; 32], (1, 0)));
    proof.cancel(4, [1; 32], (1, 0), 2);
    assert!(!proof.awaiting([1; 32], (1, 0)));
    assert!(!proof.authorizes(4, [1; 32]));
}

#[test]
fn failed_evidence_is_revoked_by_replacement_and_invalidation() {
    let mut proof=ExportEvaluationProof::default();
    proof.begin(4,[1;32],(1,0),1,false); proof.confirm(4,[1;32],(1,0),1); proof.complete(4,[1;32],(1,0),0,true);
    assert!(proof.failed(4,[1;32])); assert!(!proof.authorizes(4,[1;32]));
    proof.begin(4,[1;32],(2,0),2,false); assert!(!proof.failed(4,[1;32]));
    proof.confirm(4,[1;32],(2,0),2); proof.complete(4,[1;32],(2,0),0,false); assert!(proof.authorizes(4,[1;32]));
    proof.invalidate(); assert!(!proof.failed(4,[1;32])); assert!(!proof.authorizes(4,[1;32]));
}
