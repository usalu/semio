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

