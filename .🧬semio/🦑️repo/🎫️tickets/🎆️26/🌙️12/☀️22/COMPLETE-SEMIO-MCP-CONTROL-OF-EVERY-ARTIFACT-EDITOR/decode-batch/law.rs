
/// 🚜️ The batched history decode against single steps, over the shared corpus.
#[cfg(test)]
mod history_decode_batch_tests {
    use super::*;

    /// 🧾️ Runs one decode to its end under `items` per turn: the summed receipts, the turns, the log and the last step.
    fn decode(bytes: &Vec<u8>, items: usize, cancel_after: Option<usize>) -> (usize, usize, Option<protocol::HistoryLog>, protocol::RetainedHistorySourceStep) {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/history-decode-batch.json")).expect("corpus");
        let axis = |key: &str| law["grant"][key].as_u64().expect("grant axis") as usize;
        let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: axis("copyBytes"), maximum_capacity_bytes: axis("capacityBytes"), maximum_release_bytes: axis("releaseBytes"), maximum_depth: axis("depth") };
        let limits: protocol::codec::HistoryReadLimits = serde_json::from_value(law["limits"].clone()).expect("limits");
        let mut decoder = protocol::RetainedHistoryDecode::new((0, bytes.len()), limits, false, axis("allocationBytes")).expect("decoder");
        let mut work = semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(semio_plugin_document_media::ArchiveWorkProducer);
        let stock = RetainedCloneGrant { maximum_items: 1 << 40, maximum_copy_bytes: 1 << 50, maximum_capacity_bytes: 1 << 50, maximum_release_bytes: 1 << 50, maximum_depth: grant.maximum_depth };
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(7), semio_framework_job::Generation(1), stock, || Some(1), u64::MAX, 1 << 50);
        let (mut total, mut turns, mut log) = (0, 0, None);
        let last = loop {
            turns += 1;
            assert!(turns < 1_000_000, "the decode did not settle under {items} items");
            if cancel_after == Some(turns) {
                break protocol::RetainedHistorySourceStep::Blocked;
            }
            let (step, spent) = caller
                .turn(grant, |cx| {
                    let fuel = cx.fuel_remaining();
                    let actual = StepTurn { actual: std::sync::Mutex::new(&mut *cx), closing: false, spent: Default::default() };
                    let batch = history_decode_batch(&mut decoder, &mut work, bytes, &actual, grant, &mut log).expect("batch");
                    drop(actual);
                    assert!(batch.progress.fits(grant), "one receipt fits the grant of its call");
                    let progress = batch.progress;
                    let step = receive_archive(cx, grant, fuel, batch.turn, progress, batch.observed).map_err(|failure| format!("{:?}", failure.effects));
                    Ok((step, progress))
                })
                .expect("turn");
            total += spent.copied_items;
            match step {
                Err(_) => break protocol::RetainedHistorySourceStep::Fault,
                Ok(protocol::RetainedHistorySourceStep::Progress) => {}
                Ok(protocol::RetainedHistorySourceStep::Blocked) => assert!(spent != RetainedCloneProgress::default(), "a call that gets nowhere under {items} items would never end"),
                Ok(step) => break step,
            }
        };
        std::mem::forget((decoder, caller));
        (total, turns, log, last)
    }

    #[test]
    fn batches_of_every_size_decode_the_same_log_with_the_same_total() {
        let bytes = history_bytes();
        let (total, turns, log, last) = decode(&bytes, 1, None);
        assert_eq!(last, protocol::RetainedHistorySourceStep::Ready);
        for items in 2..=64 {
            let batched = decode(&bytes, items, None);
            assert_eq!((batched.0, &batched.2, batched.3), (total, &log, last), "{items} items");
            assert!(batched.1 < turns, "{items} items end in fewer calls");
        }
    }

    #[test]
    fn a_damaged_record_ends_every_batch_size_alike() {
        let mut bytes = history_bytes();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 0xff;
        let single = decode(&bytes, 1, None);
        assert_eq!(single.3, protocol::RetainedHistorySourceStep::Fault);
        for items in [2, 5, 64] {
            assert_eq!(decode(&bytes, items, None).3, single.3, "{items} items");
        }
    }

    #[test]
    fn a_cut_after_any_call_keeps_the_receipts_exact() {
        let bytes = history_bytes();
        let turns = decode(&bytes, 8, None).1;
        for cut in 1..turns {
            assert!(decode(&bytes, 8, Some(cut)).2.is_none(), "cut {cut}");
        }
    }

    #[test]
    fn a_cancelled_turn_takes_no_step_and_keeps_the_frontier() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/history-decode-batch.json")).expect("corpus");
        let axis = |key: &str| law["grant"][key].as_u64().expect("grant axis") as usize;
        let grant = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: axis("copyBytes"), maximum_capacity_bytes: axis("capacityBytes"), maximum_release_bytes: axis("releaseBytes"), maximum_depth: axis("depth") };
        let limits: protocol::codec::HistoryReadLimits = serde_json::from_value(law["limits"].clone()).expect("limits");
        let bytes = history_bytes();
        let mut decoder = protocol::RetainedHistoryDecode::new((0, bytes.len()), limits, false, axis("allocationBytes")).expect("decoder");
        let mut work = semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(semio_plugin_document_media::ArchiveWorkProducer);
        let stock = RetainedCloneGrant { maximum_items: 1 << 40, maximum_copy_bytes: 1 << 50, maximum_capacity_bytes: 1 << 50, maximum_release_bytes: 1 << 50, maximum_depth: grant.maximum_depth };
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(7), semio_framework_job::Generation(1), stock, || Some(1), u64::MAX, 1 << 50);
        let cancel = caller.admit_alias(stock);
        let mut log = None;
        let mut call = |caller: &mut semio_framework_job::OriginalJobFixtureCaller, decoder: &mut protocol::RetainedHistoryDecode| {
            caller.turn(grant, |cx| {
                let fuel = cx.fuel_remaining();
                let actual = StepTurn { actual: std::sync::Mutex::new(&mut *cx), closing: false, spent: Default::default() };
                let batch = history_decode_batch(decoder, &mut work, &bytes, &actual, grant, &mut log).expect("batch");
                drop(actual);
                let progress = batch.progress;
                let step = receive_archive(cx, grant, fuel, batch.turn, progress, batch.observed).ok();
                Ok((step, progress))
            })
        };
        call(&mut caller, &mut decoder).expect("first call");
        let before = decoder.consumed_end();
        cancel.cancel_now();
        if let Ok((step, progress)) = call(&mut caller, &mut decoder) {
            assert_eq!((step, progress), (Some(protocol::RetainedHistorySourceStep::Blocked), RetainedCloneProgress::default()));
        }
        assert_eq!(decoder.consumed_end(), before);
        std::mem::forget((decoder, caller, cancel));
    }

    fn history_bytes() -> Vec<u8> {
        let edit = |index: usize| protocol::HistoryEdit { line: None, id: format!("edit-{index}"), actor: Some("alice".into()), started_at: "2024-01-15T10:30:00Z".into(), finished_at: None, verb: None, ops: vec![protocol::OpPayload { text: Some(format!("set foo={index}")), binary: None }], inverse: Vec::new(), meta: None, lane: None };
        let log = protocol::HistoryLog { doc_id: "doc-1".into(), schema: "org.semio.demo.v1".into(), edits: (0..4).map(edit).collect::<Vec<_>>().into(), ..Default::default() };
        semio_framework_async::poll::resolve_ready(protocol::encode_history(&log, &protocol::EncodeOptions::default())).expect("encodes")
    }
}
