//! 🧪️ The original page queue preserves exact bytes and retires unfinished backing.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnPrimary};
use semio_framework_value::RetainedCloneGrant;

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 17, maximum_release_bytes: 1 << 17, maximum_depth: 128 };
fn size_fault() -> Fault { Fault::from("prepared.size") }
fn memory_fault() -> Fault { Fault::from("prepared.memory") }

#[test]
fn exact_pages_and_unfinished_output_retire_on_the_original_source() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let size = case["size"].as_u64().unwrap() as usize;
        let maximum = case["maximum"].as_u64().unwrap() as usize;
        let source: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(631), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 25);
        let mut pages = OriginalDownloadPages::new("test.sbrep", "application/octet-stream", size_fault, memory_fault);
        let mut queue = None;
        assert!(caller.turn(STOCK, |cx| ArtifactOutputChunks::original_birth_admit(maximum, &mut queue, cx)).unwrap());
        assert!(!caller.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..TURN }, |cx| pages.receive(&mut queue, cx)).unwrap());
        assert!(queue.is_some());
        assert!(caller.turn(TURN, |cx| pages.receive(&mut queue, cx)).unwrap());
        let mut outcome = "none";
        for turn in 0..1000 {
            if case["stopAfterTurns"].as_u64() == Some(turn) { outcome = "cancel"; break; }
            let result = caller.turn(TURN, |cx| if pages.is_sealed() { pages.publish(cx) } else { pages.write_text(&source, cx).map(|()| None) });
            match result {
                Ok(None) => (),
                Ok(Some(output)) => {
                    let mut actual = Vec::new();
                    while let Some(page) = output.chunks.take_chunk().unwrap() { actual.extend_from_slice(&page); }
                    assert_eq!(actual, source);
                    outcome = "complete";
                    break;
                }
                Err(failure) => {
                    let OriginalTurnPrimary::Fault(fault) = failure.primary else { panic!("expected a size fault") };
                    assert_eq!(fault.code.0, "prepared.size");
                    outcome = "size";
                    break;
                }
            }
        }
        assert_eq!(outcome, case["outcome"].as_str().unwrap(), "{}", case["id"]);
        for _ in 0..1000 {
            if pages.terminal_is_empty() { break; }
            caller.retirement_turn(STOCK, |cx| pages.close_step(cx).map(|_| ())).unwrap();
        }
        assert!(pages.terminal_is_empty());
        drop(pages);
        caller.retire(STOCK);
    }
}

#[test]
fn partial_fill_refusal_retains_its_fault_and_receipts_the_written_prefix() {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(632), Generation(1), STOCK, || Some(1), u64::MAX, 1 << 25);
    let mut pages = OriginalDownloadPages::new("test.sbrep", "application/octet-stream", size_fault, memory_fault);
    let mut queue = None;
    assert!(caller.turn(STOCK, |cx| ArtifactOutputChunks::original_birth_admit(8192, &mut queue, cx)).unwrap());
    assert!(caller.turn(TURN, |cx| pages.receive(&mut queue, cx)).unwrap());
    caller.turn(TURN, |cx| pages.write(false, cx, |_| unreachable!("first turn allocates a page"))).unwrap();
    let failure = caller.turn(TURN, |cx| pages.write(false, cx, |page| {
        page[..3].copy_from_slice(b"abc");
        Err((Fault::from("prepared.partial"), 3))
    })).unwrap_err();
    assert_eq!(failure.effects.copied_items, 1);
    assert_eq!(failure.effects.copied_bytes, 3 + std::mem::size_of::<usize>());
    assert!(failure.receipt_refusal.is_none());
    let OriginalTurnPrimary::Fault(fault) = failure.primary else { panic!("expected the original fault") };
    assert_eq!(fault.code.0, "prepared.partial");
    assert_eq!(pages.copied(), 3);
    for _ in 0..1000 {
        if pages.terminal_is_empty() { break; }
        caller.retirement_turn(STOCK, |cx| pages.close_step(cx).map(|_| ())).unwrap();
    }
    assert!(pages.terminal_is_empty());
    drop(pages);
    caller.retire(STOCK);
}
