/// 🧹️ The saved pair of the projection law's history, and its author.
async fn projection_pair() -> (serde_json::Value, semio_os_store_text_io::ArtifactPackFiles, ActorId) {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut store = demo_store("projection-twice", Some(0)).await;
    for step in law["steps"].as_array().unwrap() {
        match step[0].as_str().unwrap() {
            "add" => apply(&mut store, vec![add(i32::try_from(step[1].as_i64().unwrap()).unwrap())]).await,
            "checkpoint" => {
                fixture_author(&mut store, ArtifactCommand::CommitCheckpoint { message: Some("checkpoint".into()), authors: Vec::new() }).await.expect("the checkpoint commits");
            }
            other => panic!("the law names no step {other}"),
        }
    }
    let files = store.snapshot_pack().await.expect("the pair saves");
    let actor = store.local_actor_id().clone();
    (law, files, actor)
}

/// 🔁️ Projecting a parsed history again replaces its ledgers.
#[semio_framework_async_macros::async_test]
async fn a_history_with_a_checkpoint_is_projected_twice() {
    use semio_os_store_text_io::text_format::{discard_parsed_envelope, project_envelope_history};
    let (law, files, _) = projection_pair().await;
    let parsed = parse_document_pack::<DemoSnapshot, DemoMutation>(&files.pack, &files.spr, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("the pair parses");
    let mut envelope = parsed.into_envelope();
    project_envelope_history(&mut envelope).expect("the history projects again");
    assert_eq!(envelope.vcs.checkpoints.iter().count() as u64, law["checkpoints"].as_u64().unwrap());
    discard_parsed_envelope(envelope);
}

/// 🛃️ A check-in replays onto a document with a checkpoint.
#[semio_framework_async_macros::async_test]
async fn a_check_in_replays_onto_a_history_with_a_checkpoint() {
    let (_, files, _) = projection_pair().await;
    let checked_in = replay_envelopes_onto_pair::<DemoSnapshot, DemoMutation>(&files.pack, &files.spr, &semio_os_spr::encode_envelopes(&[]), || Ok(fixture_demo_owners())).await.expect("the check-in replays");
    assert!(!checked_in.spr.is_empty());
}

/// 🚪️ A pair without a usable head, opened by replaying its log, opens with its checkpoint.
#[semio_framework_async_macros::async_test]
async fn a_history_with_a_checkpoint_opens_by_replay() {
    let (law, files, actor) = projection_pair().await;
    let mut reopened = opened(&files.pack, &without_head(&files.spr).await, actor).await;
    assert_eq!(reopened.snapshot_ref().n.map(i64::from), law["value"].as_i64());
    assert_eq!(reopened.envelope().vcs.checkpoints.iter().count() as u64, law["checkpoints"].as_u64().unwrap());
}
