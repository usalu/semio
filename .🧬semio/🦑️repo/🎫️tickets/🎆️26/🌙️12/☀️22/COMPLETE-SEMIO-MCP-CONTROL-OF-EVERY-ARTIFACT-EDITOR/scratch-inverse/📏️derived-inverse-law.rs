/// ↩️ A withdrawal changes what later edits undo to, never their records: the saved log keeps every inverse as written,
/// and a reopened document undoes and redoes exactly as the one that was never closed.
#[semio_framework_async_macros::async_test]
async fn a_reopened_history_undoes_by_derived_inverses_and_keeps_the_written_records() {
    let decode = |spr: Vec<u8>| async move { semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes") };
    let mut store = demo_store("derived-inverse", Some(0)).await;
    for n in [10, 20, 30] {
        apply(&mut store, vec![set(n)]).await;
    }
    let written = decode(store.snapshot_pack().await.expect("the pair saves").spr).await;
    let first = operation_ids(&store)[0].clone();
    fixture_author(&mut store, ArtifactCommand::Supersede { scope: None, inputs: vec![input(&first, None)] }).await.expect("the first edit is withdrawn");
    fixture_author(&mut store, ArtifactCommand::CommitCheckpoint { message: Some("withdrawn".into()), authors: Vec::new() }).await.expect("a checkpoint commits");
    let files = store.snapshot_pack().await.expect("the pair saves again");
    let saved = decode(files.spr.clone()).await;
    for (before, after) in written.edits.iter().zip(saved.edits.iter()) {
        assert_eq!(before, after, "a saved record never changes");
    }
    let mut reopened = opened(&files.pack, &files.spr, store.local_actor_id().clone()).await;
    assert_eq!(observed(&mut reopened.0), observed(&mut store.0));
    for command in [ArtifactCommand::Undo, ArtifactCommand::Undo, ArtifactCommand::Redo, ArtifactCommand::Redo] {
        let live = fixture_author(&mut store, command.clone()).await.map(|_| ()).map_err(|error| error.to_string());
        let again = fixture_author(&mut reopened, command).await.map(|_| ()).map_err(|error| error.to_string());
        assert_eq!(live, again);
        assert_eq!(observed(&mut reopened.0), observed(&mut store.0));
    }
}
