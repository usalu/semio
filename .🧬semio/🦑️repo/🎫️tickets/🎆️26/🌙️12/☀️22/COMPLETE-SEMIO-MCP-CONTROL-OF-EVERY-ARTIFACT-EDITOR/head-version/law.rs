/// 🕰️ A head of a fold version this reader does not know, below or above its own and laid out differently behind the position,
/// refuses nothing: the pair opens as it does without a head, and saving writes a head of this version and keeps every event.
#[semio_framework_async_macros::async_test]
async fn a_head_of_an_unknown_fold_version_is_replayed_and_written_anew() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let law = &law["unknownVersions"];
    let mut store = demo_store("head-of-an-unknown-version", Some(0)).await;
    apply(&mut store, vec![add(1)]).await;
    apply(&mut store, vec![add(2)]).await;
    fixture_author(&mut store, ArtifactCommand::CommitCheckpoint { message: Some("checkpoint".into()), authors: Vec::new() }).await.expect("a checkpoint commits");
    apply(&mut store, vec![add(3)]).await;
    fixture_author(&mut store, ArtifactCommand::Undo).await.expect("the last edit is undone");
    let saved = store.snapshot_pack().await.expect("the pair saves");
    let actor = store.local_actor_id().clone();
    let Ok(semio_os_spr::HistoryHead::Current { state, edits, transitions, .. }) = semio_os_spr::history_head(&saved.spr).await else { panic!("the saved pair carries its head") };
    let own = u32::from_le_bytes(state[..4].try_into().unwrap());
    let position_end = 52 + usize::try_from(u64::from_le_bytes(state[44..52].try_into().unwrap())).unwrap();
    let bare = without_head(&saved.spr).await;
    let mut expected = opened(&saved.pack, &bare, actor.clone()).await;
    let expected = observed(&mut expected.0);
    for offset in law["versionOffsets"].as_array().unwrap().iter().map(|offset| offset.as_i64().unwrap()) {
        let version = u32::try_from(i64::from(own) + offset).unwrap();
        let mut foreign = state.clone();
        foreign[..4].copy_from_slice(&version.to_le_bytes());
        foreign.splice(position_end..position_end, std::iter::repeat_n(0, usize::try_from(law["insertedZeroBytes"].as_u64().unwrap()).unwrap()));
        let tail = semio_os_spr::history_head_record(&bare, &foreign, edits as u64, transitions as u64).await.unwrap().expect("the foreign head binds");
        let mut reopened = opened(&saved.pack, &[bare.as_slice(), &tail].concat(), actor.clone()).await;
        assert_eq!(observed(&mut reopened.0), expected, "version {version}");
        let again = reopened.snapshot_pack().await.expect("the reopened pair saves");
        let Ok(semio_os_spr::HistoryHead::Current { state: written, later_edits: 0, later_transitions: 0, .. }) = semio_os_spr::history_head(&again.spr).await else { panic!("version {version}: the saved pair carries a head") };
        assert_eq!(u32::from_le_bytes(written[..4].try_into().unwrap()), own, "version {version}: the head is of this reader");
        assert_eq!(without_head(&again.spr).await, bare, "version {version}: every event is unchanged");
        assert_eq!(again.pack, saved.pack, "version {version}: the genesis pack is unchanged");
    }
}

