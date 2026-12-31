/// ✂️ Rewrites a log record by record, so one record can be changed or left out without breaking a frame.
async fn rewritten(bytes: &[u8], change: impl Fn(u8, usize, &mut Vec<u8>) -> bool) -> Vec<u8> {
    let options = WriteOptions { required_flags: protocol::REQUIRED_HASH_CHAIN, optional_flags: protocol::OPTIONAL_CANONICAL };
    let mut writer = SprWriter::begin(Vec::<u8>::new(), &options).await.unwrap();
    let mut cursor = FrameCursor::new(bytes, HEADER_SIZE as u64).await;
    let mut index = 0;
    while let Some(frame) = cursor.next_frame().await.unwrap() {
        if frame.kind == protocol::REC_COMMIT {
            continue;
        }
        let mut payload = frame.payload().await.to_vec();
        if change(frame.kind, index, &mut payload) {
            writer.write_record(frame.kind, frame.kind != REC_HEAD, &payload, CodecId(0)).await.unwrap();
        }
        index += 1;
    }
    writer.commit().await.unwrap();
    writer.into_sink().await
}

#[semio_framework_async_macros::async_test]
async fn a_history_head_is_current_only_for_the_records_it_covers() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📇️head-record/🔣️.json")).unwrap();
    let state = law["state"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let log = sample_log().await;
    for row in law["rows"].as_array().unwrap() {
        let change = row["change"].as_str().unwrap();
        let mut appender = HistoryAppender::begin(Vec::<u8>::new(), &log.doc_id, &log.schema, &WriteOptions { required_flags: protocol::REQUIRED_HASH_CHAIN, optional_flags: protocol::OPTIONAL_CANONICAL }).await.unwrap();
        for edit in log.edits.iter() {
            appender.append_edit(edit).await.unwrap();
        }
        appender.append_head(&state).await.unwrap();
        match change {
            "append-edit" => {
                let mut edit = log.edits.iter().next().unwrap().clone();
                edit.id = "after-the-head".into();
                appender.append_edit(&edit).await.unwrap();
            }
            "append-transition" => {
                appender.append_transition(&log.transitions[0]).await.unwrap();
            }
            "append-viewer" => {
                appender.append_viewer(Some("another-line"), None).await.unwrap();
            }
            _ => {}
        }
        appender.commit().await.unwrap();
        let bytes = appender.into_sink().await;
        let bytes = match change {
            "alter-earlier-record" => rewritten(&bytes, |kind, index, payload| {
                if kind == protocol::REC_STR_DICT && index == 0 {
                    *payload.last_mut().unwrap() ^= 1;
                }
                true
            })
            .await,
            "alter-state" => rewritten(&bytes, |kind, _, payload| {
                if kind == REC_HEAD {
                    *payload.last_mut().unwrap() ^= 1;
                }
                true
            })
            .await,
            "truncate-head" => rewritten(&bytes, |kind, _, payload| {
                if kind == REC_HEAD {
                    payload.truncate(40);
                }
                true
            })
            .await,
            "remove-head" => rewritten(&bytes, |kind, _, _| kind != REC_HEAD).await,
            _ => bytes,
        };
        let covered = log.edits.len();
        let current = |later_edits, later_transitions| HistoryHead::Current { state: state.clone(), edits: covered, transitions: 0, later_edits, later_transitions };
        let expected = match row["outcome"].as_str().unwrap() {
            "current" => current(row["laterEdits"].as_u64().unwrap() as usize, row["laterTransitions"].as_u64().unwrap() as usize),
            "stale" => HistoryHead::Stale,
            "corrupt" => HistoryHead::Corrupt,
            "absent" => HistoryHead::Absent,
            other => panic!("unknown outcome {other}"),
        };
        assert_eq!(history_head(&bytes).await.unwrap(), expected, "{change}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_sealed_history_decodes_to_the_same_log_and_carries_its_head() {
    let log = sample_log().await;
    let options = EncodeOptions { write_backwards_section: true, ..EncodeOptions::default() };
    let seal = HistorySeal { state: b"state", edits: log.edits.len(), transitions: log.transitions.len() };
    let sealed = encode_history_sealed(&log, Some(seal), &options).await.unwrap();
    let plain = encode_history(&log, &options).await.unwrap();
    assert_eq!(measure_history_sealed(&log, Some(seal), &options).await.unwrap(), sealed.len() as u64);
    assert_eq!(measure_history_sealed(&log, None, &options).await.unwrap(), plain.len() as u64);
    assert_eq!(decode_history(&sealed, &DecodeOptions::default()).await.unwrap(), decode_history(&plain, &DecodeOptions::default()).await.unwrap());
    assert_eq!(history_head(&sealed).await.unwrap(), HistoryHead::Current { state: b"state".to_vec(), edits: seal.edits, transitions: seal.transitions, later_edits: 0, later_transitions: 0 });
    let earlier = encode_history_sealed(&log, Some(HistorySeal { edits: 1, transitions: 0, ..seal }), &options).await.unwrap();
    assert_eq!(history_head(&earlier).await.unwrap(), HistoryHead::Current { state: b"state".to_vec(), edits: 1, transitions: 0, later_edits: seal.edits - 1, later_transitions: seal.transitions });
    assert_eq!(history_head(&plain).await.unwrap(), HistoryHead::Absent);
}
