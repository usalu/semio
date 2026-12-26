/// 🪟️ A window holds the newest edits, the rest is fetched by position, and what the window's owner appends reaches the whole log
/// exactly as a save of the whole history would.
#[semio_framework_async_macros::async_test]
async fn a_window_loads_fetches_and_saves_like_the_whole_history() {
    let mut log = sample_log().await;
    let edit = log.edits.iter().next().cloned().expect("an edit");
    log.edits = (0..40).map(|index| HistoryEdit { id: format!("edit-{index}"), ..edit.clone() }).collect::<Vec<_>>().into();
    let options = EncodeOptions { write_backwards_section: true, ..Default::default() };
    let spr = encode_history(&log, &options).await.expect("encodes");
    let window = history_window(&spr, 16).await.expect("window");
    assert_eq!((window.omitted, window.log.edits.len()), (24, 16));
    assert_eq!(history_window_edits(&spr, 3, 2, 24, Some("edit-24")).await.expect("fetch").iter().map(|edit| edit.id.clone()).collect::<Vec<_>>(), ["edit-3", "edit-4"]);
    assert_eq!(history_window_edits(&spr, 3, 2, 24, Some("edit-9")).await, Err(HistoryWindowError::Moved));
    let mut after = window.log.clone();
    after.edits = after.edits.iter().cloned().chain([HistoryEdit { id: "edit-40".into(), ..edit.clone() }]).collect::<Vec<_>>().into();
    let tail = history_window_tail(&spr, &window, &after).await.expect("tail");
    let saved = decode_history(&[spr.as_slice(), &tail].concat(), &DecodeOptions::default()).await.expect("saved log decodes");
    assert_eq!(saved.edits.iter().map(|edit| edit.id.as_str()).collect::<Vec<_>>(), (0..41).map(|index| format!("edit-{index}")).collect::<Vec<_>>());
    let moved = [spr.as_slice(), &tail].concat();
    assert_eq!(history_window_tail(&moved, &window, &after).await, Err(HistoryWindowError::Moved));
    let mut damaged = spr.clone();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 0xff;
    assert_eq!(history_window(&damaged, 16).await, Err(HistoryWindowError::Damaged));
}
