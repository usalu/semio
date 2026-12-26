/// 📇️ A document saved while it is viewed on an alternative opens by its head exactly as a full replay opens it.
#[semio_framework_async_macros::async_test]
async fn a_document_viewed_on_an_alternative_opens_by_its_head_as_by_replay() {
    let mut store = demo_store("history-head-alternative", Some(0)).await;
    fixture_author(&mut store, ArtifactCommand::Apply { mutations: vec![add(1)], transaction: None }).await.expect("an edit on the trunk");
    fixture_author(&mut store, ArtifactCommand::CreateAlternative { name: "branch".into() }).await.expect("a branch");
    fixture_author(&mut store, ArtifactCommand::Apply { mutations: vec![add(2)], transaction: None }).await.expect("an edit on the branch");
    assert!(store.envelope().active_alternative_id.is_some(), "the law views an alternative");
    let files = store.snapshot_pack().await.expect("the pair saves");
    assert!(matches!(semio_os_spr::history_head(&files.spr).await, Ok(semio_os_spr::HistoryHead::Current { .. })), "the saved pair carries a head");
    let actor = store.local_actor_id().clone();
    let mut by_head = opened(&files.pack, &files.spr, actor.clone()).await;
    let mut by_replay = opened(&files.pack, &without_head(&files.spr).await, actor).await;
    assert_eq!(observed(&mut by_head.0), observed(&mut by_replay.0));
}
