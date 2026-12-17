use super::*;


#[test]
fn acknowledged_ready_obeys_the_original_stop_and_retires_the_instance() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut load = store::DocumentArchiveLoadHost::new(store::DocumentArchivePack { parent_pack: vec![1], parent_spr: vec![2], members: Vec::new() });
        let store::DocumentArchiveLoadStep::Send { seq: operation, .. } = load.step(|| 1) else { panic!("archive admission") };
        load.answer(operation, &store::AppFrame::Done { in_reply_to: operation }).unwrap();
        let store::DocumentArchiveLoadStep::Send { seq, .. } = load.step(|| 2) else { panic!("archive poll") };
        let stopped = row["stopped"].as_bool().unwrap();
        if stopped { load.request_cancel(); }
        let status = store::DocumentArchiveLoadStatus { operation, state: store::DocumentArchiveLoadState::Ready, completed: 1, total: 1, ahead: 0, fault: Vec::new() };
        load.answer(seq, &store::AppFrame::DocumentArchiveLoad { in_reply_to: seq, status }).unwrap();
        let store::DocumentArchiveLoadStep::Send { seq, .. } = load.step(|| 3) else { panic!("terminal acknowledgement") };
        load.answer(seq, &store::AppFrame::Done { in_reply_to: seq }).unwrap();
        assert!(matches!(load.step(|| 4), store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Ready)));
        let mut retired = false;
        let stop = stopped.then(|| Fault { code: "cancelled".into(), message: "cancelled".into() });
        let result = archive_load_ready(stop, |fault| { retired = true; fault });
        assert_eq!(retired, row["discard"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(result.is_ok(), row["success"].as_bool().unwrap(), "{}", row["id"]);
    }
}


#[test]
fn export_archive_preserves_owned_closure_and_rejects_stale_root() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("export-archive.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let wire: Vec<u8> = row["wire"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        let archive = checked_archive_carrier(&wire, b"root-pack", b"root-spr").expect("current sealed archive");
        let members: Vec<&str> = archive.members.iter().map(|member| member.reference.artifact_id.as_str()).collect();
        let parents: Vec<&str> = archive.members.iter().map(|member| member.owner.parent.artifact_id.as_str()).collect();
        let expected: Vec<&str> = row["members"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        let expected_parents: Vec<&str> = row["parents"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        assert_eq!(members, expected);
        assert_eq!(parents, expected_parents);
        assert_eq!(PluginArtifactChannel::archive_has_owned_members(&wire, b"root-pack", b"root-spr").unwrap(), !expected.is_empty());
        assert!(checked_archive_carrier(&wire, b"stale", b"root-spr").is_err());
        assert!(checked_archive_carrier(&wire, b"root-pack", b"stale").is_err());
    }
}

#[test]
fn archive_load_budget_covers_bim_genesis_and_reserves_caller_cleanup() {
    use std::time::{Duration, Instant};

    let rows: serde_json::Value = serde_json::from_str(include_str!("load-budgets.json")).unwrap();
    let started = Instant::now();
    for row in rows.as_array().unwrap() {
        let duration = |key: &str| Duration::from_millis(row[key].as_u64().unwrap());
        let mut scope = ActivationScope::detached();
        if let Some(milliseconds) = row["callerMilliseconds"].as_u64() {
            scope = scope.with_deadline(started + Duration::from_millis(milliseconds));
        }
        let mut budget = ArchiveLoadBudget::new(started, &scope);
        for sample in row["polls"].as_array().into_iter().flatten() {
            let state = match sample[3].as_str().unwrap() {
                "running" => store::DocumentArchiveLoadState::Running,
                "pending" => store::DocumentArchiveLoadState::Pending,
                "ready" => store::DocumentArchiveLoadState::Ready,
                state => panic!("unknown archive state {state}"),
            };
            let status = store::DocumentArchiveLoadStatus { operation: 1, state, completed: sample[1].as_u64().unwrap(), total: sample[2].as_u64().unwrap(), ahead: 0, fault: Vec::new() };
            budget.observe(started + Duration::from_millis(sample[0].as_u64().unwrap()), &status);
        }
        assert_eq!(budget.stop - started, duration("stopMilliseconds"), "{}", row["id"]);
        assert_eq!(budget.settle_by(budget.stop, &scope) - started, duration("settleMilliseconds"), "{}", row["id"]);
        assert_eq!(started + duration("readyMilliseconds") < budget.stop, row["success"].as_bool().unwrap(), "{}", row["id"]);
    }
}
