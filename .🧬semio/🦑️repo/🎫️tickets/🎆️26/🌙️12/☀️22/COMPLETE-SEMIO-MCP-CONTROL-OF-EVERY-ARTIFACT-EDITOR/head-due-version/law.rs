/// 🕰️ A pair whose head is of an earlier fold version is due for a new one at once, not after further edits.
#[semio_framework_async_macros::async_test]
async fn a_head_of_an_earlier_fold_version_is_due_for_a_new_one() {
    use semio_os_store_text_io::text_format::history_head_due;
    let mut store = demo_store("head-of-an-earlier-version", Some(0)).await;
    apply(&mut store, vec![add(1)]).await;
    apply(&mut store, vec![add(2)]).await;
    let saved = store.snapshot_pack().await.expect("the pair saves");
    let Ok(semio_os_spr::HistoryHead::Current { mut state, edits, transitions, .. }) = semio_os_spr::history_head(&saved.spr).await else { panic!("the saved pair carries its head") };
    assert_eq!(history_head_due(&saved.spr).await.unwrap(), None, "a head of this version covers the pair");
    state[..4].copy_from_slice(&1u32.to_le_bytes());
    let bare = without_head(&saved.spr).await;
    let tail = semio_os_spr::history_head_record(&bare, &state, edits as u64, transitions as u64).await.unwrap().expect("the earlier head binds");
    let earlier = [bare, tail].concat();
    assert_eq!(history_head_due(&earlier).await.unwrap(), Some((edits as u64, transitions as u64)), "no open reads the earlier head");
}
