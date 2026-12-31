use super::*;
use protocol::format::{FrameCursor, SprWriter, WriteOptions, HEADER_SIZE};
use protocol::codec::ids::CodecId;

async fn bytes(change: &str) -> Vec<u8> {
    let options = WriteOptions { required_flags: protocol::REQUIRED_HASH_CHAIN, optional_flags: protocol::OPTIONAL_CANONICAL };
    let mut writer = SprWriter::begin(Vec::new(), &options).await.unwrap();
    writer.write_record(protocol::REC_DOC, true, b"document", CodecId(0)).await.unwrap();
    writer.write_record(protocol::REC_EDIT, true, b"edit", CodecId(0)).await.unwrap();
    writer.commit().await.unwrap();
    let mut source = writer.into_sink().await;
    if change == "absent" { return source; }
    let tail = semio_os_history::history_head_record(&source, b"snapshot-state", 1, 0).await.unwrap().unwrap();
    source.extend(tail);
    if change == "none" { return source; }
    if change == "suffix" {
        let mut cursor = FrameCursor::new(&source, HEADER_SIZE as u64).await;
        let mut last = None;
        while let Some(frame) = cursor.next_frame().await.unwrap() {
            if frame.kind == protocol::REC_COMMIT {
                let commit = protocol::format::parse_commit_payload(frame.payload().await).unwrap();
                last = Some((commit.chain_hash, commit.commit_seq, frame.offset));
            }
        }
        drop(cursor);
        let (chain, sequence, offset) = last.unwrap();
        let mut writer = SprWriter::resume_after_commit(source, chain, sequence, offset).unwrap();
        writer.write_record(protocol::REC_EDIT, true, b"later edit", CodecId(0)).await.unwrap();
        writer.commit().await.unwrap();
        return writer.into_sink().await;
    }
    let mut writer = SprWriter::begin(Vec::new(), &options).await.unwrap();
    let mut cursor = FrameCursor::new(&source, HEADER_SIZE as u64).await;
    while let Some(frame) = cursor.next_frame().await.unwrap() {
        if frame.kind == protocol::REC_COMMIT { continue; }
        let mut payload = frame.payload().await.to_vec();
        if frame.kind == semio_os_history::REC_HEAD {
            match change {
                "state" => *payload.last_mut().unwrap() ^= 1,
                "binding" => payload[17] ^= 1,
                "short" => payload.truncate(40),
                _ => unreachable!(),
            }
        }
        writer.write_record(frame.kind, frame.kind != semio_os_history::REC_HEAD, &payload, CodecId(0)).await.unwrap();
    }
    writer.commit().await.unwrap();
    writer.into_sink().await
}

struct Pages<'a>(&'a [u8]);
impl RetainedWireByteSource for Pages<'_> {
    fn original_source_identity(&self) -> OriginalWireSourceIdentity { OriginalWireSourceIdentity { address: self.0.as_ptr() as usize, extent: self.0.len(), range_start: 0, authority: Some((7, 11)) } }
    fn byte_at(&self, index: usize) -> Option<u8> { self.0.get(index).copied() }
    fn contiguous_prefix(&self, index: usize, maximum: usize) -> Option<&[u8]> {
        let end = (index / 7 * 7 + 7).min(self.0.len()).min(index.checked_add(maximum)?);
        if index >= end { None } else { self.0.get(index..end) }
    }
}

fn grant(bytes: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 8 } }

#[test]
fn shared_head_cases_match_whole_history_and_independent_hash() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let change = row["change"].as_str().unwrap();
        let bytes = semio_framework_async::poll::resolve_ready(bytes(change));
        let source = Pages(&bytes);
        let mut callback = |_| true;
        let mut control = NativeDecodeControl::new(1 << 20, &mut callback);
        for cancel_after in [0, 3, 25, usize::MAX] {
            let birth = grant(std::mem::size_of::<RetainedHistoryHeadScan>());
            let mut scan = RetainedHistoryHeadScan::admit(&source, (0, bytes.len()), HistoryReadLimits::DOCUMENT, &control, birth).unwrap().unwrap();
            assert!(scan.take_receipt().unwrap().1.fits(birth));
            let denied = RetainedCloneGrant { maximum_items: 0, ..grant(7) };
            scan.step(&source, &mut control, denied).unwrap();
            assert!(scan.take_receipt().is_none());
            if cancel_after == usize::MAX {
                let changed = bytes.clone();
                assert!(scan.step(&Pages(&changed), &mut control, grant(7)).is_err());
                assert!(scan.take_receipt().is_none());
                let mut foreign_callback = |_| true;
                let mut foreign = NativeDecodeControl::new(1 << 20, &mut foreign_callback);
                assert!(scan.step(&source, &mut foreign, grant(7)).is_err());
                assert!(scan.take_receipt().is_none());
            }
            let page = grant(7);
            for _ in 0..cancel_after.min(100_000) {
                if scan.result().is_some() { break; }
                scan.step(&source, &mut control, page).unwrap();
                if let Some((issued, progress)) = scan.take_receipt() { assert!(progress.fits(issued)); assert!(scan.last_work() <= 7); }
            }
            if cancel_after == usize::MAX {
                let result = scan.result().expect("scanner completed");
                match (row["result"].as_str().unwrap(), result) {
                    ("absent", HistoryHeadResult::Absent) | ("unusable", HistoryHeadResult::Unusable) => {},
                    (expected @ ("current" | "suffix"), HistoryHeadResult::Current(head)) => {
                        assert_eq!(head.edits, 1);
                        assert_eq!(head.is_exact_current(), expected == "current");
                        assert_eq!(head.later_edits(), usize::from(expected == "suffix"));
                        assert_eq!(&bytes[head.state.0..head.state.1], b"snapshot-state");
                        assert_eq!(blake3::hash(&bytes[head.state.0..head.state.1]).as_bytes(), &bytes[head.state.0 - 32..head.state.0]);
                        assert!(matches!(semio_framework_async::poll::resolve_ready(semio_os_history::history_head(&bytes)).unwrap(), semio_os_history::HistoryHead::Current { edits: 1, later_transitions: 0, .. }));
                    }
                    _ => panic!("case {change} returned {result:?}"),
                }
            }
            scan.cancel();
            for _ in 0..100_000 {
                if scan.terminal_is_empty() { break; }
                scan.step(&source, &mut control, page).unwrap();
                scan.take_receipt();
            }
            assert!(scan.terminal_is_empty());
        }
    }
}

#[test]
fn saved_state_header_keeps_position_and_snapshot_in_the_original_pages() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🪟️state-layout.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let position = row["position"].as_str().unwrap().as_bytes();
        let snapshot = row["snapshot"].as_str().unwrap().as_bytes();
        let mut bytes = vec![99];
        bytes.extend_from_slice(&(row["version"].as_u64().unwrap() as u32).to_le_bytes());
        bytes.extend_from_slice(&7u64.to_le_bytes());
        bytes.extend_from_slice(&[42; 32]);
        bytes.extend_from_slice(&row["declared"].as_u64().unwrap_or(position.len() as u64).to_le_bytes());
        bytes.extend_from_slice(position);
        bytes.extend_from_slice(snapshot);
        let source = Pages(&bytes);
        let head = VerifiedHistoryHead { source: source.original_source_identity(), state: (1, bytes.len()), edits: 9, later_edits: 0 };
        let mut callback = |_| true;
        let mut control = NativeDecodeControl::new(1 << 20, &mut callback);
        let birth = grant(std::mem::size_of::<RetainedHistoryHeadStateLayout>());
        let mut parser = RetainedHistoryHeadStateLayout::admit(head, 1, &source, &control, birth).unwrap().unwrap();
        parser.take_receipt().unwrap();
        while parser.result().is_none() {
            parser.step(&source, &mut control, grant(3)).unwrap();
            let (_, progress) = parser.take_receipt().unwrap();
            assert!(progress.copied_bytes <= 3);
        }
        if row["valid"].as_bool().unwrap() {
            let layout = parser.result().unwrap().unwrap();
            assert_eq!(layout.through, 7);
            assert_eq!(layout.revision, [42; 32]);
            assert_eq!(layout.edits, 9);
            assert_eq!(&bytes[layout.position.0..layout.position.1], position);
            assert_eq!(&bytes[layout.snapshot.0..layout.snapshot.1], snapshot);
            let _: serde_json::Value = serde_json::from_slice(&bytes[layout.position.0..layout.position.1]).unwrap();
        } else { assert!(parser.result().unwrap().is_none()); }
        parser.cancel(); parser.step(&source, &mut control, grant(3)).unwrap(); parser.take_receipt();
        assert!(parser.terminal_is_empty());
    }
}

#[test]
fn original_job_turns_close_the_scanner_on_completion_and_cancellation() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    let mut state = Vec::new();
    state.extend_from_slice(&1u32.to_le_bytes());
    state.extend_from_slice(&1u64.to_le_bytes());
    state.extend_from_slice(&[42; 32]);
    state.extend_from_slice(&2u64.to_le_bytes());
    state.extend_from_slice(b"{}pack");
    let bytes = semio_framework_async::poll::resolve_ready(async {
        let options = WriteOptions { required_flags: protocol::REQUIRED_HASH_CHAIN, optional_flags: protocol::OPTIONAL_CANONICAL };
        let mut writer = SprWriter::begin(Vec::new(), &options).await.unwrap();
        writer.write_record(protocol::REC_DOC, true, b"document", CodecId(0)).await.unwrap();
        writer.write_record(protocol::REC_EDIT, true, b"edit", CodecId(0)).await.unwrap();
        writer.commit().await.unwrap();
        let mut bytes = writer.into_sink().await;
        let tail = semio_os_history::history_head_record(&bytes, &state, 1, 0).await.unwrap().unwrap();
        bytes.extend(tail);
        bytes
    });
    let source = Pages(&bytes);
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 256 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 256 };
    let turn = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 256 };
    for stop in [0, 3, 20, usize::MAX] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(9041), Generation(1), stock, || Some(1), u64::MAX, 10_000_000);
        let mut job = RetainedHistoryHeadJob::new(1);
        for _ in 0..stop.min(100_000) {
            if job.stage() == HistoryHeadJobStage::Ready { break; }
            caller.turn(turn, |cx| cx.with_original_work_loan(1 << 20, cx.deadline_us(), |cx| { job.step(&source, cx)?; Ok(()) })).unwrap();
        }
        if stop == usize::MAX {
            let layout = job.result().expect("job reached ready").expect("current head selected");
            assert_eq!(layout.edits, 1);
            assert_eq!(&bytes[layout.snapshot.0..layout.snapshot.1], b"pack");
        }
        job.cancel();
        for _ in 0..100_000 {
            if job.terminal_is_empty() { break; }
            caller.turn(turn, |cx| cx.with_original_retirement(|cx| { job.close_step(&source, cx)?; Ok(()) })).unwrap();
        }
        assert!(job.terminal_is_empty());
        caller.retire(turn);
    }
}
