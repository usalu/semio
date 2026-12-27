/// 🗞️ Two thousand single appends decode like one whole write, and a head written halfway stays usable behind them.
#[semio_framework_async_macros::async_test]
async fn two_thousand_appends_decode_like_one_whole_write() {
    let options = EncodeOptions { write_backwards_section: true, ..EncodeOptions::default() };
    let full = DecodeOptions { verification: VerificationLevel::Full, ..Default::default() };
    let template = sample_log().await;
    let mut log = template.clone();
    let mut held = GrowingHistory::open(encode_history(&log, &options).await.unwrap()).await.unwrap().expect("a written log ends with a commit");
    let mut headed = Vec::new();
    for serial in 0..2_000 {
        let mut edit = template.edits.iter().next().unwrap().clone();
        edit.id = format!("grown-edit-{serial}");
        held.append(std::iter::once(&edit), &[]).await.unwrap();
        log.edits.push(edit);
        if serial == 999 {
            headed = held.bytes().to_vec();
            let head = history_head_record(&headed, b"state", log.edits.len() as u64, log.transitions.len() as u64).await.unwrap().expect("a head fits");
            headed.extend(head);
        }
    }
    let whole = encode_history(&log, &options).await.unwrap();
    assert_eq!(decode_history(held.bytes(), &full).await.unwrap(), decode_history(&whole, &full).await.unwrap());
    let tail = history_tail(&headed, &whole).await.unwrap().expect("an append has a tail");
    headed.extend(tail);
    assert!(matches!(history_head(&headed).await.unwrap(), HistoryHead::Current { later_edits: 1_000, .. }));
}

/// ✂️ An append cut at any byte reads as the history before it, or not at all.
#[semio_framework_async_macros::async_test]
async fn an_append_cut_at_any_byte_leaves_the_history_before_it() {
    let options = EncodeOptions { write_backwards_section: true, ..EncodeOptions::default() };
    let full = DecodeOptions { verification: VerificationLevel::Full, ..Default::default() };
    let template = sample_log().await;
    let mut held = GrowingHistory::open(encode_history(&template, &options).await.unwrap()).await.unwrap().expect("a written log ends with a commit");
    let before = held.bytes().to_vec();
    let mut edit = template.edits.iter().next().unwrap().clone();
    edit.id = "cut-edit".to_string();
    held.append(std::iter::once(&edit), &template.transitions[..1]).await.unwrap();
    let previous = decode_history(&before, &full).await.unwrap();
    for cut in before.len()..held.bytes().len() {
        if let Ok(read) = decode_history(&held.bytes()[..cut], &full).await {
            assert_eq!(read, previous, "cut at byte {cut}");
        }
    }
}

/// ➕️ A log kept by appending tails decodes like the log written whole, keeps its head, and each tail costs only its events.
#[semio_framework_async_macros::async_test]
async fn appended_tails_decode_to_the_whole_history_and_keep_its_head() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let options = EncodeOptions { write_backwards_section: true, ..EncodeOptions::default() };
    let template = sample_log().await;
    let mut log = template.clone();
    let seal = HistorySeal { state: b"state", edits: log.edits.len(), transitions: log.transitions.len() };
    let mut file = encode_history_sealed(&log, Some(seal), &options).await.unwrap();
    let mut serial = 0;
    for step in law["steps"].as_array().unwrap() {
        for _ in 0..step["edits"].as_u64().unwrap() {
            let mut edit = template.edits.iter().next().unwrap().clone();
            serial += 1;
            edit.id = format!("tail-edit-{serial}");
            log.edits.push(edit);
        }
        for _ in 0..step["transitions"].as_u64().unwrap() {
            let mut transition = template.transitions[0].clone();
            serial += 1;
            transition.id = format!("tail-transition-{serial}");
            log.transitions.push(transition);
        }
        let next = encode_history(&log, &options).await.unwrap();
        let tail = history_tail(&file, &next).await.unwrap().expect("an append has a tail");
        assert_eq!(tail.is_empty(), step["edits"] == 0 && step["transitions"] == 0);
        assert!(tail.len() < next.len(), "the tail holds only the new records");
        file.extend_from_slice(&tail);
        let full = DecodeOptions { verification: VerificationLevel::Full, ..Default::default() };
        assert_eq!(decode_history(&file, &full).await.unwrap(), decode_history(&next, &full).await.unwrap());
        assert!(matches!(history_head(&file).await.unwrap(), HistoryHead::Current { edits, .. } if edits == seal.edits));
    }
    let mut shorter = log.clone();
    shorter.transitions.pop();
    assert_eq!(history_tail(&file, &encode_history(&shorter, &options).await.unwrap()).await.unwrap(), None);
    let mut viewed = log.clone();
    viewed.viewer_line = Some("another-line".to_string());
    assert_eq!(history_tail(&file, &encode_history(&viewed, &options).await.unwrap()).await.unwrap(), None);
}

/// 🧹️ Heads appended after the edits they cover never outweigh the edit records and two heads once the file is compacted.
#[semio_framework_async_macros::async_test]
async fn appended_heads_stay_within_the_edit_records_and_two_snapshots() {
    let template = sample_log().await;
    let options = EncodeOptions { write_backwards_section: true, ..EncodeOptions::default() };
    let mut log = template.clone();
    let mut file = encode_history(&log, &options).await.unwrap();
    let state = vec![7u8; 4096];
    let mut compactions = 0;
    for serial in 0..40 {
        let mut edit = template.edits.iter().next().unwrap().clone();
        edit.id = format!("headed-edit-{serial}");
        log.edits.push(edit);
        let next = encode_history_sealed(&log, Some(HistorySeal { state: &state, edits: log.edits.len(), transitions: log.transitions.len() }), &options).await.unwrap();
        let tail = history_tail(&file, &next).await.unwrap().unwrap();
        file.extend_from_slice(&tail);
        let head = history_head_tail(&file, &next).await.unwrap().unwrap();
        file.extend_from_slice(&head);
        assert_eq!(history_head_tail(&file, &next).await.unwrap(), None, "a current head is not appended again");
        if let Some(compacted) = compacted_history(&file).await.unwrap() {
            file = compacted;
            compactions += 1;
        }
        assert!(matches!(history_head(&file).await.unwrap(), HistoryHead::Current { later_edits: 0, later_transitions: 0, .. }));
        assert!(file.len() <= 2 * encode_history(&log, &options).await.unwrap().len() + 3 * (state.len() + 256), "{serial}: {} bytes", file.len());
    }
    assert!(compactions > 0, "superseded heads were dropped");
}

/// ⏱️ A head is due exactly when none is current, a transition follows it or more edits follow it than the bound allows.
#[semio_framework_async_macros::async_test]
async fn a_head_is_due_past_the_bound_and_its_record_settles_it() {
    let template = sample_log().await;
    let options = EncodeOptions { write_backwards_section: true, ..EncodeOptions::default() };
    let mut log = template.clone();
    let mut file = encode_history(&log, &options).await.unwrap();
    let counts = |log: &HistoryLog| (log.edits.len() as u64, log.transitions.len() as u64);
    assert_eq!(history_head_due(&file).await.unwrap(), Some(counts(&log)), "a log without a head is due");
    let (edits, transitions) = counts(&log);
    file.extend(history_head_record(&file, b"state", edits, transitions).await.unwrap().unwrap());
    for serial in 0..=HISTORY_HEAD_MAXIMUM_LATER_EDITS {
        assert_eq!(history_head_due(&file).await.unwrap(), None, "{serial} later edits stay under the bound");
        let mut edit = template.edits.iter().next().unwrap().clone();
        edit.id = format!("due-edit-{serial}");
        log.edits.push(edit);
        let tail = history_tail(&file, &encode_history(&log, &options).await.unwrap()).await.unwrap().unwrap();
        file.extend(tail);
    }
    assert_eq!(history_head_due(&file).await.unwrap(), Some(counts(&log)));
    assert_eq!(history_head_record(&file, b"state", edits + 100, transitions).await.unwrap(), None, "a head never covers more than the log holds");
}
