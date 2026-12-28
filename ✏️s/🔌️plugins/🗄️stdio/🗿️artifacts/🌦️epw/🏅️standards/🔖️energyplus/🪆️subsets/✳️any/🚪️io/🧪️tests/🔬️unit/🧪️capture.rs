//! 🧪️ Canonical capture preserves every row through denied grants and cancellation.
use super::{decode_epw, encode_epw, REAL_FIXTURE};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
use semio_s_artifact_stdio_epw_snapshot::standards::energyplus::subsets::any::io::natural::{EpwPagedCapture, EpwWriterPosition, EPW_CAPTURE_MAX_BYTES};

struct Work;
impl OriginalWorkRecipient for Work {
    type Context<'turn, 'source> = () where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
    fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, _: u64, _: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(true)) }
    fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
}
fn effect<R>(grant: RetainedCloneGrant, work: u64, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
    let mut authority = OriginalWorkAuthority::new(Work);
    authority.with_loan(&mut (), |loan| {
        let mut loan = loan.reborrow();
        let mut work_source = OriginalWork::empty();
        work_source.recipient = Some(&mut loan);
        let mut action = None;
        assert_eq!(work_source.prepare_for_action(work, &mut action).unwrap(), Some(true));
        let mut receipt = None;
        work_source.issue_performed_for_action(action, &mut receipt).unwrap();
        let mut actual = None;
        let output = run(&mut RetainedAllocationEffect::new(grant, work, &mut actual, receipt.as_mut().unwrap()));
        let performed = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
        work_source.claim_performed_for_action(action, &mut receipt).unwrap();
        if performed == 0 { work_source.cancel_for_action(&mut action).unwrap(); }
        else {
            let mut partial = None;
            assert!(work_source.settle_partial_for_action_into(action, &mut partial).unwrap());
            assert!(partial.take().unwrap().source_refusal().is_none());
            let mut proof = None;
            assert!(work_source.commit_for_action(performed, action, &mut proof).unwrap());
            work_source.finish_for_action(&mut proof, &mut action).unwrap();
        }
        output
    }).unwrap()
}
fn grant(quote: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: quote.copy_bytes, maximum_capacity_bytes: quote.capacity_bytes, maximum_release_bytes: quote.release_bytes, maximum_depth: quote.depth }
}
fn complete(poll: semio_framework_value::OriginalRetirementPoll) -> RetainedCloneStep {
    match poll { RetainedWorkPoll::Complete(turn) => turn.result.unwrap(), RetainedWorkPoll::Pending { .. } => panic!("capture turn is pending") }
}

#[test]
fn paged_capture_refuses_short_grants_and_closes_at_each_fixture_cut() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/capture.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/semantic-retention.json")).unwrap();
    assert_eq!(EPW_CAPTURE_MAX_BYTES, law["maximumBytes"].as_u64().unwrap() as usize);
    let mut lines = fixture["headers"].as_array().unwrap().iter().map(|line| line.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let records = fixture["records"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|field| field.as_str().unwrap()).collect::<Vec<_>>().join(",")).collect::<Vec<_>>();
    for _ in 0..=law["extraRecordCopies"].as_u64().unwrap() { lines.extend(records.iter().cloned()); }
    let expected = lines.join("\r\n") + "\r\n";
    let snapshot = decode_epw(&expected).unwrap();
    for body in law["copyBudgets"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize) {
        for cut in law["cancelAfterTurns"].as_array().unwrap().iter().map(|v| Some(v.as_u64().unwrap())).chain([None]) {
            let mut position = EpwWriterPosition::new(&snapshot);
            let quote = EpwPagedCapture::admission_demand();
            let (capture, _) = effect(grant(quote), 1, |e| EpwPagedCapture::admit(&snapshot, &mut position, e).unwrap().unwrap());
            let mut capture = std::pin::pin!(capture);
            for index in 0..200_000 {
                if cut == Some(index) || capture.output().is_some() { break; }
                let (quote, work) = capture.next_demand(body).unwrap();
                for axis in 0..5 {
                    let mut short = grant(quote);
                    match axis {
                        0 => short.maximum_items = 0,
                        1 if quote.copy_bytes > 0 => short.maximum_copy_bytes -= 1,
                        2 if quote.capacity_bytes > 0 => short.maximum_capacity_bytes -= 1,
                        3 if quote.release_bytes > 0 => short.maximum_release_bytes -= 1,
                        4 if quote.depth > 0 => short.maximum_depth -= 1,
                        _ => continue,
                    }
                    let denied = effect(short, work, |e| complete(capture.as_mut().advance(body, e)));
                    assert_eq!(denied.progress(), Default::default());
                    assert_eq!(capture.next_demand(body).unwrap(), (quote, work));
                }
                assert!(!capture.requires_original_birth());
                assert!(!capture.requires_original_control());
                effect(grant(quote), work, |e| complete(capture.as_mut().advance(body, e)));
            }
            if cut.is_none() { assert_eq!(capture.output().unwrap().to_string(), expected); }
            let close = EpwPagedCapture::begin_close_demand();
            effect(grant(close), 1, |e| capture.as_mut().begin_close(e).unwrap().unwrap());
            for _ in 0..200_000 {
                if capture.terminal_is_empty() { break; }
                let (quote, work) = capture.close_demand(body).unwrap();
                let denied = effect(RetainedCloneGrant::default(), work, |e| complete(capture.as_mut().close_step(body, e)));
                assert_eq!(denied.progress(), Default::default());
                assert_eq!(capture.close_demand(body).unwrap(), (quote, work));
                assert!(!capture.requires_original_birth());
                assert!(!capture.requires_original_control());
                effect(grant(quote), work, |e| complete(capture.as_mut().close_step(body, e)));
            }
            assert!(capture.terminal_is_empty());
        }
    }
}

#[test]
fn paged_capture_enforces_exact_limit_and_transfers_only_complete_pages() {
    use semio_framework_value::{ErasedSnapshotRetirement, ValueRefusalKind, retirement::controlled::ControlledRetirement};
    for extra in [0, 1] {
        let mut snapshot = decode_epw(REAL_FIXTURE).unwrap();
        let fixed_bytes = encode_epw(&snapshot).len() - snapshot.location.city.len();
        snapshot.location.city = "x".repeat(EPW_CAPTURE_MAX_BYTES + extra - fixed_bytes);
        let mut position = EpwWriterPosition::new(&snapshot);
        let (capture, _) = effect(grant(EpwPagedCapture::admission_demand()), 1, |e| EpwPagedCapture::admit(&snapshot, &mut position, e).unwrap().unwrap());
        let mut capture = std::pin::pin!(capture);
        let mut rejected = false;
        for _ in 0..200_000 {
            if capture.output().is_some() { break; }
            let (quote, work) = match capture.next_demand(4096) {
                Ok(quote) => quote,
                Err(error) => { assert_eq!(error.kind, ValueRefusalKind::OwnershipLimit); rejected = true; break; }
            };
            effect(grant(quote), work, |e| complete(capture.as_mut().advance(4096, e)));
        }
        assert_eq!(rejected, extra == 1);
        let mut transferred = if extra == 0 {
            let output = capture.output().unwrap();
            assert_eq!(output.len(), EPW_CAPTURE_MAX_BYTES);
            let (text, _) = effect(grant(EpwPagedCapture::take_demand()), 1, |e| capture.as_mut().take(e).unwrap().unwrap());
            assert!(capture.output().is_none());
            Some(ControlledRetirement::retain(text))
        } else {
            assert!(capture.output().is_none());
            None
        };
        effect(grant(EpwPagedCapture::begin_close_demand()), 1, |e| capture.as_mut().begin_close(e).unwrap().unwrap());
        for _ in 0..200_000 {
            if capture.terminal_is_empty() { break; }
            let (quote, work) = capture.close_demand(4096).unwrap();
            assert!(!capture.requires_original_birth());
            assert!(!capture.requires_original_control());
            effect(grant(quote), work, |e| complete(capture.as_mut().close_step(4096, e)));
        }
        assert!(capture.terminal_is_empty());
        if let Some(output) = transferred.as_mut() {
            for _ in 0..200_000 {
                if output.terminal_is_empty() { break; }
                let quote = output.next_demand(4096).unwrap();
                let work = output.next_computational_work(4096).unwrap();
                assert!(!output.requires_original_birth());
                assert!(!output.requires_original_control());
                effect(grant(quote), work, |e| complete(output.step(4096, e)));
            }
            assert!(output.terminal_is_empty());
        }
    }
}

#[test]
fn paged_capture_refuses_a_partially_consumed_writer() {
    let snapshot = decode_epw(REAL_FIXTURE).unwrap();
    let mut position = EpwWriterPosition::new(&snapshot);
    position.complete_token(&snapshot).unwrap();
    let denied = effect(grant(EpwPagedCapture::admission_demand()), 1, |e| {
        matches!(EpwPagedCapture::admit(&snapshot, &mut position, e), Err(error) if error.kind == semio_framework_value::ValueRefusalKind::InvariantViolated)
    });
    assert!(denied);
}
