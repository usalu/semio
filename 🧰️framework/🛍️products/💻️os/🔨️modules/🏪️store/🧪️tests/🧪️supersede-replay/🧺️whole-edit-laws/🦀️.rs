// 🧺️ Whole edit laws: the operations of one commit are stamped as one unit, travel in one batch and are withdrawn together.

//#region 🧪️WholeEditLaws
/// 🧺️ Corpus `🧺️whole-edit`: a commit of several operations carries one transaction ref, one clock tick and identities that
/// sort in authoring order; the hub takes or refuses its batch whole, and both replicas hold one content.
#[semio_framework_async_macros::async_test]
async fn a_refused_operation_withdraws_its_whole_edit() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧺️whole-edit/🔣️.json")).unwrap();
    let domain = corpus["digestDomain"].as_str().unwrap();
    let content = |store: &ArtifactStore<DemoSnapshot, DemoMutation>| {
        let json = format!("{{\"n\":{}}}", store.snapshot_ref().n.expect("a set value"));
        CursorRevisionAccumulator::hash_record(domain.as_bytes(), &[json.as_bytes()]).iter().map(|byte| format!("{byte:02x}")).collect::<String>()
    };
    let row = &corpus["replicas"];
    let (channel, remote) = ChannelBackbone::pair("whole-edit").await;
    let mut author = demo_store("whole-edit", Some(0)).await;
    author.attach_backbone(Backbones::Channel(channel)).await.expect("attach");
    for edit in row["edits"].as_array().unwrap() {
        let operations = edit.as_array().unwrap().iter().map(|operation| match operation["set"].as_i64() {
            Some(n) => set(n as i32),
            None => add(operation["add"].as_i64().unwrap() as i32),
        });
        apply(&mut author, operations.collect()).await;
    }
    let refused = operation_ids(&author)[row["refusedOperation"].as_u64().unwrap() as usize].clone();
    let mut hub = demo_store("whole-edit", Some(0)).await;
    let mut withdrawn = Vec::new();
    for batch in author.event_log().expect("log").chunk_by(|left, right| left.transaction.is_some() && left.transaction == right.transaction) {
        assert_eq!(semio_os_store_engine::document_backbone_batches(batch.to_vec()).len(), 1);
        assert!(batch.windows(2).all(|pair| pair[0].timestamp == pair[1].timestamp && pair[0].mutation_id.0 < pair[1].mutation_id.0));
        if batch.iter().any(|envelope| envelope.mutation_id == refused) {
            withdrawn.extend(batch.iter().map(|envelope| envelope.mutation_id.0.clone()));
        } else {
            for envelope in batch {
                hub.ingest_remote(envelope.clone()).await.expect("the hub takes the edit");
            }
        }
    }
    assert_eq!(withdrawn.len(), row["edits"][1].as_array().unwrap().len());
    let _ = drain_channel_for_test(&remote).expect("drain outbound");
    remote.push(BackboneMessage::Retract { mutation_ids: withdrawn }).await.expect("push retraction");
    author.tick().await.expect("tick");
    assert_eq!(author.snapshot_ref().n.map(i64::from), row["expectedN"].as_i64());
    assert_eq!(content(&author), row["contentSha256"].as_str().unwrap());
    assert_eq!(content(&hub), content(&author));
}

/// ✂️ Corpus `🧺️whole-edit` cuts: the store's batches are the browser actor's.
#[test]
fn a_batch_never_cuts_an_edit() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧺️whole-edit/🔣️.json")).unwrap();
    for case in corpus["cuts"].as_array().unwrap().iter().filter(|case| case["store"] == true) {
        let envelopes = case["rows"].as_array().unwrap().iter().map(|row| semio_os_spr::MutationEnvelope {
            mutation_id: MutationId(row["id"].as_str().unwrap().to_string()),
            document_id: semio_os_spr::ArtifactId("whole-edit".to_string()),
            actor: ActorId("author".into()),
            dependencies: Vec::new(),
            observed: None,
            target: Vec::new(),
            diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId("demo".to_string()), payload: semio_os_spr::CausalPayload::try_from_slice(&vec![0; row["bytes"].as_u64().unwrap() as usize]).expect("payload") },
            inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId("demo".to_string()), payload: Default::default() },
            timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 0, physical_ms: 0, logical: 0 },
            transaction: row["edit"].as_str().map(|edit| protocol::TransactionRef::edit_group(edit.to_string())),
            verb: None,
            line: None,
            references: None,
        });
        let batches: Vec<Vec<String>> = semio_os_store_engine::document_backbone_batches(envelopes.collect()).into_iter().map(|batch| batch.into_iter().map(|envelope| envelope.mutation_id.0).collect()).collect();
        assert_eq!(serde_json::json!(batches), case["batches"], "{}", case["name"]);
    }
}
//#endregion 🧪️WholeEditLaws
