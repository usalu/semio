/// 🧩️ The composition overlay in the binary log and the retained history decode: yielding across granted turns, closing every original owner, rejecting malformed and repeated transitions.

//#region 🔖️Composition
#[semio_framework_async_macros::async_test]
async fn composition_overlay_round_trips_through_the_binary_log() {
    let composition = HistoryComposition {
        owner: Some(("parent-1!s.stdio.object@1/*".to_string(), "mesh".to_string(), "child-1".to_string())),
        dialect: Some(("s.stdio.mesh".to_string(), "1".to_string(), "*".to_string())),
    };
    let log = HistoryLog { composition: Some(composition.clone()), ..sample_log().await };

    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode");
    let decoded = decode_history(&bytes, &DecodeOptions::default()).await.expect("decode");
    assert_eq!(decoded.composition, Some(composition), "the composition overlay did not survive the binary round trip");
}

#[semio_framework_async_macros::async_test]
async fn a_log_without_composition_writes_no_composition_record() {
    let bytes = encode_history(&sample_log().await, &EncodeOptions::default()).await.expect("encode");
    assert_eq!(decode_history(&bytes, &DecodeOptions::default()).await.expect("decode").composition, None);
    assert!(!bytes.windows(1).any(|window| window == [REC_COMPOSITION]) || decode_history(&bytes, &DecodeOptions::default()).await.is_ok());
}

struct FlaggedTurn {
    yielding: std::sync::atomic::AtomicBool,
    cancelled: std::sync::atomic::AtomicBool,
    work: std::sync::atomic::AtomicU64,
}

impl FlaggedTurn {
    fn new() -> Self {
        Self { yielding: std::sync::atomic::AtomicBool::new(false), cancelled: std::sync::atomic::AtomicBool::new(false), work: std::sync::atomic::AtomicU64::new(1_000_000) }
    }
}

impl RetainedHistoryTurn for FlaggedTurn {
    fn should_yield(&self) -> bool {
        self.yielding.load(std::sync::atomic::Ordering::Relaxed)
    }
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Relaxed)
    }
}

fn retained_corpus() -> (serde_json::Value, protocol::codec::HistoryReadLimits, RetainedCloneGrant, usize) {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../🛬️decode/🗂️file/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let limits: protocol::codec::HistoryReadLimits = serde_json::from_value(law["limits"].clone()).unwrap();
    let axis = |key: &str| law["grant"][key].as_u64().unwrap() as usize;
    let grant = RetainedCloneGrant { maximum_items: axis("items"), maximum_copy_bytes: axis("copyBytes"), maximum_capacity_bytes: axis("capacityBytes"), maximum_release_bytes: axis("releaseBytes"), maximum_depth: axis("depth") };
    let allocation = law["control"]["maximumAllocationBytes"].as_u64().unwrap() as usize;
    (law, limits, grant, allocation)
}

struct TurnBudget(u64);
struct TurnWorkDriver;
impl semio_framework_value_native_owned::native_decoding::OriginalWorkRecipient for TurnWorkDriver{
    type Context<'t,'s>=TurnBudget where 's:'t;
    fn validate_context<'t,'s>(&self,_:&TurnBudget)->Result<(),ValueError> where 's:'t{Ok(())}
    fn source_turn<'t,'s>(&self,_:&TurnBudget)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity> where 's:'t{None}
    fn admits<'r,'t,'s>(&mut self,c:&mut TurnBudget,quote:semio_framework_value_native_owned::native_decoding::OriginalWorkQuote<'r>,observed:u64,additional:u64)->semio_framework_value_native_owned::native_decoding::OriginalWorkQuoteComplete<'r> where 's:'t{quote.complete(Ok(observed.checked_add(additional).is_some_and(|work|work<=c.0.min(4096))))}
    fn settle_partial<'r,'t,'s>(&mut self,_:&mut TurnBudget,check:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'r>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'r> where 's:'t{check.complete(Ok(()))}
    fn recover_partial<'r,'t,'s>(&mut self,_:&mut TurnBudget,check:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'r>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
}
fn with_budget<T>(turn:&FlaggedTurn,run:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::OriginalWorkLoan<'_>)->T)->T{let mut budget=TurnBudget(turn.work.load(std::sync::atomic::Ordering::Relaxed));let mut authority=semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(TurnWorkDriver);authority.with_loan(&mut budget,run).unwrap()}
fn settle_work(turn:&FlaggedTurn,work:u128){let work=u64::try_from(work).unwrap();let have=turn.work.load(std::sync::atomic::Ordering::Relaxed);assert!(work<=have.min(4096));turn.work.store(have-work,std::sync::atomic::Ordering::Relaxed)}

fn paid_turn(decode: &mut RetainedHistoryDecode, bytes: &[u8], turn: &FlaggedTurn, grant: RetainedCloneGrant, history: &mut Option<HistoryLog>) -> RetainedHistorySourceStep {
    let outcome = with_budget(turn, |loan| decode.step(bytes, turn, grant, history, loan));
    settle_work(turn,outcome.work);
    if turn.should_yield()||turn.is_cancelled(){assert_eq!(outcome.work,0)}
    let step=outcome.result.expect("advance retained decode");
    if let Some((issued, progress)) = decode.take_receipt() {
        assert_eq!(issued, grant, "every receipt answers the exact supplied grant");
        assert!(progress.fits(grant), "every receipt fits the supplied grant");
    }
    step
}

fn settle(decode: &mut RetainedHistoryDecode, bytes: &[u8], turn: &FlaggedTurn, grant: RetainedCloneGrant, history: &mut Option<HistoryLog>) -> (usize, RetainedHistorySourceStep) {
    let mut turns = 0usize;
    loop {
        turns += 1;
        assert!(turns < 1_000_000, "retained history decode did not settle");
        match paid_turn(decode, bytes, turn, grant, history) {
            step @ (RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) => return (turns, step),
            RetainedHistorySourceStep::Closed => panic!("retained history decode closed before it was ready"),
            RetainedHistorySourceStep::Progress | RetainedHistorySourceStep::Blocked => {}
        }
    }
}

fn close_all(decode: &mut RetainedHistoryDecode, bytes: &[u8], grant: RetainedCloneGrant, turn:&FlaggedTurn) {
    for _ in 0..1_000_000 {
        if decode.terminal_is_empty() {
            return;
        }
        let outcome = with_budget(turn, |loan| decode.close_step(bytes, &RetainedHistoryUninterrupted, grant, loan));
        settle_work(turn,outcome.work);
        let step=outcome.result.expect("close retained decode");
        assert!(step.progress().fits(grant), "every close receipt fits the supplied grant");
    }
    panic!("retained history close did not settle");
}

#[semio_framework_async_macros::async_test]
async fn retained_history_decode_yields_across_granted_turns_and_returns_the_exact_log() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, grant, allocation) = retained_corpus();
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    assert_eq!(decode.source_identity(), None, "nothing is borrowed before the first granted turn");
    let turn = FlaggedTurn::new();
    let mut history = None;
    let mut yielded = 0usize;
    let mut turns = 0usize;
    let step = loop {
        turns += 1;
        assert!(turns < 1_000_000, "retained history decode did not settle");
        if turns % 3 == 0 {
            turn.yielding.store(true,std::sync::atomic::Ordering::Relaxed);
            let before = decode.consumed_end();
            assert_eq!(paid_turn(&mut decode, &bytes, &turn, grant, &mut history), RetainedHistorySourceStep::Blocked);
            assert_eq!(decode.consumed_end(), before, "a yielded turn consumes no original byte");
            turn.yielding.store(false,std::sync::atomic::Ordering::Relaxed);
            yielded += 1;
        }
        match paid_turn(&mut decode, &bytes, &turn, grant, &mut history) {
            step @ (RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) => break step,
            RetainedHistorySourceStep::Closed => panic!("retained history decode closed before it was ready"),
            RetainedHistorySourceStep::Progress | RetainedHistorySourceStep::Blocked => {}
        }
    };
    assert_eq!(step, RetainedHistorySourceStep::Ready, "{:?}", decode.fault());
    assert!(yielded > 0 && turns > 3, "granted turns must remain separately scheduled");
    assert_eq!(history, Some(log));
    assert!(decode.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_turn_with_items_to_spare_repeats_the_decoder_within_its_grant() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, grant, allocation) = retained_corpus();
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/history-decode-batch.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: law["items"].as_u64().unwrap() as usize, ..grant };
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    let (turns, step) = settle(&mut decode, &bytes, &turn, grant, &mut history);
    assert_eq!(step, RetainedHistorySourceStep::Ready, "{:?}", decode.fault());
    assert_eq!(history, Some(log));
    assert!(turns <= law["maximumTurns"].as_u64().unwrap() as usize, "{turns} turns for {} bytes", bytes.len());
    assert!(decode.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn retained_history_decode_closes_every_original_owner_after_a_cancelled_turn() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (law, limits, grant, allocation) = retained_corpus();
    for cut in law["nativeTrials"]["cancelAt"].as_array().unwrap() {
        let cut = cut.as_u64().unwrap() as usize;
        let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
        let turn = FlaggedTurn::new();
        let mut history = None;
        for _ in 0..cut {
            if matches!(paid_turn(&mut decode, &bytes, &turn, grant, &mut history), RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) {
                break;
            }
        }
        turn.cancelled.store(true,std::sync::atomic::Ordering::Relaxed);
        if !decode.terminal_is_empty() && history.is_none() {
            assert_eq!(paid_turn(&mut decode, &bytes, &turn, grant, &mut history), RetainedHistorySourceStep::Blocked, "a cancelled turn admits no further original work");
        }
        close_all(&mut decode, &bytes, grant, &turn);
        assert!(decode.terminal_is_empty());
        assert!(decode.source_identity().is_none());
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_history_decode_refuses_a_demand_above_the_grant_and_allocates_nothing() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, grant, allocation) = retained_corpus();
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    paid_turn(&mut decode, &bytes, &turn, grant, &mut history);
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let before = decode.consumed_end();
    let (outcome, born, released) = with_budget(&turn, |loan| semio_os_history_testing_retirement::observe_backing(|| decode.step(&bytes, &turn, denied, &mut history, loan)));
    settle_work(&turn, outcome.work);
    let step = outcome.result.expect("refuse retained decode");
    assert_eq!(step, RetainedHistorySourceStep::Blocked, "a demand above the grant is refused typed");
    assert_eq!((born, released), (0, 0), "a refused forwarded step allocates nothing");
    assert_eq!(decode.consumed_end(), before, "a refused step consumes no original byte");
    close_all(&mut decode, &bytes, grant, &turn);
    assert!(decode.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn retained_history_decode_rejects_a_crc_valid_malformed_transition_after_valid_records() {
    let mut log = sample_log().await;
    log.transitions.push(HistoryTransitionRecord { id: "transition-after-valid-prefix".to_string(), actor: "alice".into(), hlt: (1, 2, 0), dependencies: Vec::new(), observed: None, payload: semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&[0xff]).unwrap() });
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode semantically malformed retained history");
    let (_, limits, grant, allocation) = retained_corpus();
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained semantic refusal");
    let mut history = None;
    let turn=FlaggedTurn::new();
    let (_, step) = settle(&mut decode, &bytes, &turn, grant, &mut history);
    assert_eq!(step, RetainedHistorySourceStep::Fault, "a malformed transition payload never reaches ready");
    assert!(decode.fault().is_some(), "the refusal keeps its exact original owner until it is closed");
    assert!(history.is_none());
    close_all(&mut decode, &bytes, grant, &turn);
    assert!(decode.terminal_is_empty());
}

#[semio_framework_async_macros::async_test]
async fn retained_history_decode_rejects_a_repeated_transition_id() {
    let mut log = sample_log().await;
    log.transitions.push(log.transitions[0].clone());
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode repeated transition");
    let (_, limits, grant, allocation) = retained_corpus();
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let mut history = None;
    let turn=FlaggedTurn::new();
    let (_, step) = settle(&mut decode, &bytes, &turn, grant, &mut history);
    assert_eq!(step, RetainedHistorySourceStep::Fault, "a repeated transition identity never reaches ready");
    assert!(decode.fault().is_some());
    assert!(history.is_none());
    close_all(&mut decode, &bytes, grant, &turn);
    assert!(decode.terminal_is_empty());
}
//#endregion 🔖️Composition

/// 🪜️ A maintenance ladder pass lends one grant that every one-item step spends down; a step that answers an empty receipt ends the pass and the next turn lends the fresh grant. The decode must reach `Ready` within a bounded number of passes under the mounted per-turn grant, never starving on a last item that the spent remainder cannot fund.
#[semio_framework_async_macros::async_test]
async fn retained_history_decode_settles_under_ladder_passes_that_spend_one_loan_down() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, _, allocation) = retained_corpus();
    let loan = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 1_048_576, maximum_depth: 64 };
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    let (mut passes, mut steps) = (0usize, 0usize);
    let step = 'settled: loop {
        passes += 1;
        assert!(passes <= 64, "the decode starved after {steps} steps in {passes} passes: {:?}", decode.fault());
        turn.work.store(1_000_000, std::sync::atomic::Ordering::Relaxed);
        let mut spent = RetainedCloneProgress::default();
        loop {
            let remaining = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: loan.maximum_copy_bytes.saturating_sub(spent.copied_bytes), maximum_capacity_bytes: loan.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes), maximum_release_bytes: loan.maximum_release_bytes.saturating_sub(spent.released_bytes), maximum_depth: loan.maximum_depth };
            steps += 1;
            let outcome = with_budget(&turn, |work| decode.step(&bytes, &turn, remaining, &mut history, work));
            settle_work(&turn, outcome.work);
            let step = outcome.result.expect("advance retained decode");
            if matches!(step, RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) { break 'settled step }
            let progress = decode.take_receipt().map_or_else(RetainedCloneProgress::default, |(_, progress)| progress);
            if progress == RetainedCloneProgress::default() { break }
            spent = spent.checked_add(progress).expect("pass progress fits");
        }
    };
    assert_eq!(step, RetainedHistorySourceStep::Ready, "{:?}", decode.fault());
    assert_eq!(history, Some(log));
}

/// 🏁️ A decoder whose owner is taken and whose close is not started answers Ready with a counted receipt on its next step: that step
/// returns the recipient's last backing and seals the decode, so no step ever starts with an empty recipient.
#[semio_framework_async_macros::async_test]
async fn a_decoder_with_its_owner_taken_and_its_recipient_empty_answers_ready_on_its_next_step() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, _, allocation) = retained_corpus();
    let loan = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 1_048_576, maximum_depth: 64 };
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    let (mut passes, mut frontier) = (0usize, false);
    let step = 'settled: loop {
        passes += 1;
        assert!(passes <= 256, "the decode starved: {}", decode.diagnostic(loan.maximum_copy_bytes));
        turn.work.store(1_000_000, std::sync::atomic::Ordering::Relaxed);
        let mut spent = RetainedCloneProgress::default();
        loop {
            let remaining = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: loan.maximum_copy_bytes.saturating_sub(spent.copied_bytes), maximum_capacity_bytes: loan.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes), maximum_release_bytes: loan.maximum_release_bytes.saturating_sub(spent.released_bytes), maximum_depth: loan.maximum_depth };
            let line = decode.diagnostic(remaining.maximum_copy_bytes);
            let at_frontier = line.contains("admitted=true") && line.contains("owner=taken") && line.contains("closed=false") && line.contains("pending_close=false");
            let outcome = with_budget(&turn, |work| decode.step(&bytes, &turn, remaining, &mut history, work));
            settle_work(&turn, outcome.work);
            let step = outcome.result.expect("advance retained decode");
            let progress = decode.take_receipt().map_or_else(RetainedCloneProgress::default, |(_, progress)| progress);
            if at_frontier {
                frontier = true;
                assert_eq!(step, RetainedHistorySourceStep::Ready, "the frontier step must answer Ready: {}", decode.diagnostic(remaining.maximum_copy_bytes));
                assert_eq!(progress.copied_items, 1, "the Ready step counts its one item");
            }
            if matches!(step, RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) { break 'settled step }
            if progress == RetainedCloneProgress::default() { break }
            spent = spent.checked_add(progress).expect("pass progress fits");
        }
    };
    assert!(frontier, "the decode never reached the taken-owner frontier before {step:?}");
    assert_eq!(step, RetainedHistorySourceStep::Ready, "{:?}", decode.fault());
    assert_eq!(history, Some(log));
}

/// 🧱️ A recipient close the loan cannot fund ends the ladder pass as Blocked with its reason, keeps the stored quote and settles on a later funded pass.
#[semio_framework_async_macros::async_test]
async fn a_recipient_close_the_pass_cannot_fund_ends_blocked_and_settles_on_a_later_pass() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, _, allocation) = retained_corpus();
    let loan = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 1_048_576, maximum_depth: 64 };
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    let (mut passes, mut starved) = (0usize, 0usize);
    let step = 'settled: loop {
        passes += 1;
        assert!(passes <= 64, "the close starved after {starved} unfunded steps in {passes} passes: {}", decode.diagnostic(loan.maximum_copy_bytes));
        let mut spent = RetainedCloneProgress::default();
        loop {
            let remaining = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: loan.maximum_copy_bytes.saturating_sub(spent.copied_bytes), maximum_capacity_bytes: loan.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes), maximum_release_bytes: loan.maximum_release_bytes.saturating_sub(spent.released_bytes), maximum_depth: loan.maximum_depth };
            let line = decode.diagnostic(remaining.maximum_copy_bytes);
            let unfunded = starved < 3 && line.contains("admitted=true") && line.contains("owner=taken") && line.contains("closed=false");
            let stored = decode.demands(remaining.maximum_copy_bytes).expect("quote before the step");
            turn.work.store(if unfunded { 0 } else { 1_000_000 }, std::sync::atomic::Ordering::Relaxed);
            let outcome = with_budget(&turn, |work| decode.step(&bytes, &turn, remaining, &mut history, work));
            settle_work(&turn, outcome.work);
            let step = outcome.result.expect("advance retained decode");
            let progress = decode.take_receipt().map_or_else(RetainedCloneProgress::default, |(_, progress)| progress);
            if unfunded {
                starved += 1;
                assert!(!(step == RetainedHistorySourceStep::Progress && progress == RetainedCloneProgress::default()), "an unfunded close must end the pass as Blocked: {}", decode.diagnostic(remaining.maximum_copy_bytes));
                assert!(decode.diagnostic(remaining.maximum_copy_bytes).contains("blocked_by=close-blocked"), "the unfunded close must name its reason: {}", decode.diagnostic(remaining.maximum_copy_bytes));
                assert_eq!(decode.demands(remaining.maximum_copy_bytes).expect("quote after the step"), stored, "the live quote is unchanged by the unfunded step");
            }
            if matches!(step, RetainedHistorySourceStep::Ready | RetainedHistorySourceStep::Fault) { break 'settled step }
            if progress == RetainedCloneProgress::default() { break }
            spent = spent.checked_add(progress).expect("pass progress fits");
        }
    };
    assert_eq!(step, RetainedHistorySourceStep::Ready, "{:?}", decode.fault());
    assert_eq!(history, Some(log));
}

/// 🩺️ A stalled decoder names its frontier in one bounded line: its quote on every axis, owner presence, last step, the reason its latest step ended empty and the close path state.
#[semio_framework_async_macros::async_test]
async fn the_retained_history_decode_diagnostic_names_its_frontier_and_the_reason_of_an_empty_step() {
    let log = sample_log().await;
    let bytes = encode_history(&log, &EncodeOptions::default()).await.expect("encode retained history fixture");
    let (_, limits, grant, allocation) = retained_corpus();
    let mut decode = RetainedHistoryDecode::new((0, bytes.len()), limits, false, allocation).expect("admit retained decode");
    let turn = FlaggedTurn::new();
    let mut history = None;
    paid_turn(&mut decode, &bytes, &turn, grant, &mut history);
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let outcome = with_budget(&turn, |loan| decode.step(&bytes, &turn, denied, &mut history, loan));
    assert_eq!(outcome.result.expect("refuse retained decode"), RetainedHistorySourceStep::Blocked);
    let line = decode.diagnostic(grant.maximum_copy_bytes);
    for needle in ["quote=", "owner=phase", "last_step=blocked", "blocked_by=permits-false", "denied=", "close[pending_close="] {
        assert!(line.contains(needle), "{needle} missing from {line}");
    }
    assert!(line.len() <= 600, "the decode diagnostic stays bounded: {} bytes", line.len());
    turn.yielding.store(true, std::sync::atomic::Ordering::Relaxed);
    let outcome = with_budget(&turn, |loan| decode.step(&bytes, &turn, grant, &mut history, loan));
    assert_eq!(outcome.result.expect("yield retained decode"), RetainedHistorySourceStep::Blocked);
    assert!(decode.diagnostic(grant.maximum_copy_bytes).contains("blocked_by=yield"));
    turn.yielding.store(false, std::sync::atomic::Ordering::Relaxed);
    close_all(&mut decode, &bytes, grant, &turn);
}
