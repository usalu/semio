// 🚧️ Hub history bound: the authority never accepts what a replica of the document cannot hold (fixture `🚧️history-room`, `hub`).

/// 🛑️ Submits the fixture's batches against a small configured bound.
#[semio_framework_async_macros::async_test]
async fn the_hub_refuses_a_batch_a_replica_could_not_hold() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚧️history-room/🔣️.json")).unwrap();
    let law = &law["hub"];
    let mut config = ArtifactEngineConfig::default();
    config.limits.max_document_operations = law["limit"].as_u64().unwrap();
    let mut engine = ArtifactEngine::create(document_id().await, storage().await, config, 0).unwrap();
    for (tick, step) in law["steps"].as_array().unwrap().iter().enumerate() {
        let mut envelopes = Vec::new();
        for id in step["ids"].as_array().unwrap() {
            let id = id.as_str().unwrap();
            envelopes.push(envelope(id, &[], step["actor"].as_str().unwrap(), &[(id, serde_json::json!(1))]).await);
        }
        let outcome = engine.submit(CommandBatch::new(envelopes).await.unwrap(), SubmitOptions { durability: DurabilityClass::Fsync, ..Default::default() }, tick as u64 + 1).await;
        match (step["accepted"].as_bool().unwrap(), outcome) {
            (true, Ok(_)) => {}
            (false, Err(DbError::Rejected { messages, .. })) => assert_eq!(messages[0].code.as_str(), law["refusal"].as_str().unwrap(), "step {tick}"),
            (wanted, outcome) => panic!("step {tick}: wanted accepted={wanted}, got {outcome:?}"),
        }
    }
    close_for_reopen(&mut engine).await;
}
