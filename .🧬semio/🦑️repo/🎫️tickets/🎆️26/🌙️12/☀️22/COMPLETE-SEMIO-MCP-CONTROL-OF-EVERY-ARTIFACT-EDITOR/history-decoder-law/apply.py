#!/usr/bin/env python3
"""🏁️ The taken-owner law sets its frontier directly, because no successful step leaves it behind: apply.py <tree>."""
import pathlib, sys

LAW = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🧩️composition-and-retained-decode/🦀️.rs"
NEW = '''/// 🏁️ No step of a decode leaves the frontier "owner taken, recipient empty, not closed" behind, because the step that reaches it closes; a decoder put there directly answers Ready with a counted receipt on its next step, under the smallest grant.
#[semio_framework_async_macros::async_test]
async fn a_decoder_with_its_owner_taken_and_its_recipient_empty_answers_ready_on_its_next_step() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, _, allocation) = retained_corpus();
    let loan = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 1_048_576, maximum_depth: 64 };
    let frontier = |line: String| line.contains("admitted=true") && line.contains("owner=taken") && line.contains("closed=false") && line.contains("recipient_empty=true") && line.contains("pending_close=false");
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    let (step, last) = 'settled: {
        for _ in 0..100_000 {
            assert!(!frontier(decode.diagnostic(loan.maximum_copy_bytes)), "a step left the taken-owner frontier behind: {}", decode.diagnostic(loan.maximum_copy_bytes));
            turn.work.store(1_000_000, std::sync::atomic::Ordering::Relaxed);
            let outcome = with_budget(&turn, |work| decode.step(&bytes, &turn, RetainedCloneGrant { maximum_items: 1, ..loan }, &mut history, work));
            settle_work(&turn, outcome.work);
            let step = outcome.result.expect("advance retained decode");
            let progress = decode.take_receipt().map_or_else(RetainedCloneProgress::default, |(_, progress)| progress);
            if matches!(step, RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) { break 'settled (step, progress) }
        }
        panic!("the decode starved: {}", decode.diagnostic(loan.maximum_copy_bytes))
    };
    assert_eq!(step, RetainedHistorySourceStep::Ready, "{:?}", decode.fault());
    assert!(last.copied_items >= 1, "the Ready step counts its item");
    assert_eq!(history, Some(log));

    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    decode.admitted = true;
    assert!(frontier(decode.diagnostic(0)), "{}", decode.diagnostic(0));
    turn.work.store(1_000_000, std::sync::atomic::Ordering::Relaxed);
    let smallest = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut history = None;
    assert_eq!(paid_turn(&mut decode, &bytes, &turn, smallest, &mut history), RetainedHistorySourceStep::Ready, "{}", decode.diagnostic(0));
    assert!(decode.diagnostic(0).contains("closed=true"), "{}", decode.diagnostic(0));
    assert_eq!(history, None);
}

'''
text = LAW.read_text()
start = text.index("/// 🏁️ ")
end = text.index("/// 🧱️ A recipient close the loan cannot fund")
assert "a_decoder_with_its_owner_taken_and_its_recipient_empty" in text[start:end]
if text[start:end] != NEW:
    LAW.write_text(text[:start] + NEW + text[end:])
    print("edited", LAW)
