// 📬️ Batch resubmit laws: every operation of a batch is judged by its own id, also after a reopen.

//#region 🔖️Batch resubmit
async fn close_for_reopen(engine: &mut ArtifactEngine) {
    engine.wal.close().await.unwrap();
    while engine.state.values.close_step().unwrap() {
        semio_framework_async::yield_once().await;
    }
}

/// 🧫️ Fixture law `🧫️fixtures/📬️batch-resubmit`; its oracle is `🧪️tests/📬️batch-resubmit-oracle`.
#[semio_framework_async_macros::async_test]
async fn every_operation_of_a_batch_is_judged_by_its_own_id() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📬️batch-resubmit/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let storage = storage().await;
        let mut engine = ArtifactEngine::create(document_id().await, storage.clone(), ArtifactEngineConfig::default(), 0).unwrap();
        let mut values: HashMap<String, serde_json::Value> = HashMap::new();
        for (tick, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let now_ms = tick as u64 + 1;
            if step["reopen"].as_bool().unwrap_or(false) {
                close_for_reopen(&mut engine).await;
                engine = ArtifactEngine::open(document_id().await, &storage, ArtifactEngineConfig::default(), now_ms).unwrap().0;
            }
            let mut envelopes = Vec::new();
            for row in step["batch"].as_array().unwrap() {
                let deps: Vec<&str> = row["deps"].as_array().map(|deps| deps.iter().map(|dep| dep.as_str().unwrap()).collect()).unwrap_or_default();
                envelopes.push(envelope(row["id"].as_str().unwrap(), &deps, step["actor"].as_str().unwrap_or("alice"), &[(row["path"].as_str().unwrap(), row["value"].clone())]).await);
            }
            let outcome = engine.submit(CommandBatch::new(envelopes).await.unwrap(), SubmitOptions { durability: DurabilityClass::Fsync, ..Default::default() }, now_ms).await;
            let expected = &step["expect"];
            match (expected["outcome"].as_str().unwrap(), outcome) {
                ("accepted", Ok(receipt)) => {
                    let judged: Vec<(&str, &str)> = receipt.operations.iter().map(|operation| (operation.mutation_id.0.as_str(), match operation.outcome { db_artifact_contract::OperationOutcome::Applied => "applied", db_artifact_contract::OperationOutcome::AlreadyApplied => "already-applied" })).collect();
                    let stated: Vec<(&str, &str)> = step["batch"].as_array().unwrap().iter().zip(expected["operations"].as_array().unwrap()).map(|(row, outcome)| (row["id"].as_str().unwrap(), outcome.as_str().unwrap())).collect();
                    assert_eq!(judged, stated, "{name} step {tick}");
                    for row in step["batch"].as_array().unwrap() {
                        values.insert(row["path"].as_str().unwrap().to_string(), row["value"].clone());
                    }
                }
                ("conflict", Err(DbError::Conflict(_))) | ("unseen-dependency", Err(DbError::InvalidArgument(_))) => {}
                (wanted, outcome) => panic!("{name} step {tick}: wanted {wanted}, got {outcome:?}"),
            }
            let frontier = engine.frontier().await;
            assert_eq!((frontier.head_seq, frontier.commit_seq), (expected["headSeq"].as_u64().unwrap(), expected["commitSeq"].as_u64().unwrap()), "{name} step {tick}");
            assert_eq!(engine.checkpoint_publication_snapshot().await.head_edit_id, Some(protocol::MutationId(expected["headEditId"].as_str().unwrap().to_string())), "{name} step {tick}");
            for (path, value) in &values {
                assert_eq!(&stored_json(engine.get(path).await.unwrap().unwrap()).await, value, "{name} step {tick} {path}");
            }
        }
        close_for_reopen(&mut engine).await;
    }
}
//#endregion 🔖️Batch resubmit
