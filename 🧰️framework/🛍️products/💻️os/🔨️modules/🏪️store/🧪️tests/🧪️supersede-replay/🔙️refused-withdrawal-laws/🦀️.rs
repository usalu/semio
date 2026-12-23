// 🔙️ Refused withdrawal laws: an operation the hub did not take leaves its author by id, and both replicas hold one content.

//#region 🧪️RefusedWithdrawalLaws
/// 🔙️ `BackboneMessage::Retract` naming ordinary operations (corpus `🔙️refused-withdrawal`): the author drops them, an edit
/// left without operations included, replays the later edits and holds the content of the hub, which never took them —
/// before and after its own undo and redo.
#[semio_framework_async_macros::async_test]
async fn a_refused_operation_is_withdrawn_and_both_replicas_hold_one_content() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔙️refused-withdrawal/🔣️.json")).unwrap();
    let domain = corpus["digestDomain"].as_str().unwrap();
    let content = |store: &ArtifactStore<DemoSnapshot, DemoMutation>| {
        let json = format!("{{\"n\":{}}}", store.snapshot_ref().n.expect("a set value"));
        CursorRevisionAccumulator::hash_record(domain.as_bytes(), &[json.as_bytes()]).iter().map(|byte| format!("{byte:02x}")).collect::<String>()
    };
    for row in corpus["cases"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let (channel, remote) = ChannelBackbone::pair(id).await;
        let mut author = demo_store(id, Some(0)).await;
        author.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
        for edit in row["edits"].as_array().unwrap() {
            let operations = edit.as_array().unwrap().iter().map(|operation| match operation["set"].as_i64() {
                Some(n) => set(n as i32),
                None => add(operation["add"].as_i64().unwrap() as i32),
            });
            apply(&mut author, operations.collect()).await;
        }
        let ids = operation_ids(&author);
        let refused: Vec<String> = row["refusedOperations"].as_array().unwrap().iter().map(|index| ids[index.as_u64().unwrap() as usize].0.clone()).collect();
        let mut hub = demo_store(id, Some(0)).await;
        let mut known = std::collections::HashSet::new();
        for event in author.event_log().expect("log") {
            known.insert(event.mutation_id.0.clone());
            if !refused.contains(&event.mutation_id.0) {
                hub.ingest_remote(event).await.expect("the hub takes the edit");
            }
        }
        let _ = drain_channel_for_test(&remote).expect("drain outbound");
        remote.push(BackboneMessage::Retract { mutation_ids: refused.clone() }).await.expect("push retraction");
        author.tick().await.expect("tick");
        assert_eq!(author.snapshot_ref().n.map(i64::from), row["expectedN"].as_i64(), "{id}");
        assert_eq!(content(&author), row["contentSha256"].as_str().unwrap(), "{id}: the author");
        assert_eq!(content(&hub), content(&author), "{id}: the hub");
        for step in row["steps"].as_array().unwrap() {
            let command = if step["command"] == "undo" { ArtifactCommand::Undo } else { ArtifactCommand::Redo };
            fixture_author(&mut author, command).await.expect("a history step");
            for event in author.event_log().expect("log") {
                if known.insert(event.mutation_id.0.clone()) {
                    hub.ingest_remote(event).await.expect("the hub takes the history step");
                }
            }
            assert_eq!(content(&author), step["contentSha256"].as_str().unwrap(), "{id}: the author after {}", step["command"]);
            assert_eq!(content(&hub), content(&author), "{id}: the hub after {}", step["command"]);
        }
    }
}

/// 🧱️ A later edit that cannot apply without the withdrawn one (corpus `unreplayable`) stays in history with its message,
/// and the pump reports the severity, so the shell can tell the user.
#[semio_framework_async_macros::async_test]
async fn a_later_edit_that_cannot_apply_is_kept_and_reported() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔙️refused-withdrawal/🔣️.json")).unwrap();
    let row = &corpus["unreplayable"];
    let (channel, remote) = ChannelBackbone::pair("unreplayable").await;
    let mut author = demo_store("unreplayable", None).await;
    author.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    apply(&mut author, vec![DemoMutation::AssignN(AssignN { n: Some(row["edits"][0][0]["assign"].as_i64().unwrap() as i32) })]).await;
    apply(&mut author, vec![add(row["edits"][1][0]["add"].as_i64().unwrap() as i32)]).await;
    let refused = vec![operation_ids(&author)[0].0.clone()];
    let _ = drain_channel_for_test(&remote).expect("drain outbound");
    remote.push(BackboneMessage::Retract { mutation_ids: refused }).await.expect("push retraction");
    let reports = author.tick_backbone_reports().await.expect("tick");
    assert_eq!(author.snapshot_ref().n, None);
    assert_eq!(operation_ids(&author).len() as u64, row["keptOperations"].as_u64().unwrap());
    let report = reports.last().expect("the withdrawal reports");
    assert_eq!((report.worst, report.conflict.is_none()), (Some(semio_framework_diagnostic::Severity::Error), true));
}
//#endregion 🧪️RefusedWithdrawalLaws
