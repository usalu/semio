include!("../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📥️import/📎️attachment/📋️copy/🦀️.rs");

#[cfg(test)]
#[path = "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📥️import/⏱️progress/🦀️.rs"]
mod idle_progress_test;

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure, StepContext};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 27, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
    const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 4096, maximum_capacity_bytes: 16384, maximum_release_bytes: 16384, maximum_depth: 4096 };

    fn caller(id: u64) -> OriginalJobFixtureCaller {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(id), Generation(1), STOCK, semio_framework_job::default_now_us, u64::MAX, 1 << 30);
        caller.retain_dispatch().unwrap();
        caller.audit_heap();
        caller
    }

    fn advance<const N: usize>(cx: &mut StepContext<'_>, copy: &mut AttachmentCopy, source: &semio_framework_value::paged::PagedBytes<N>) -> Result<RetainedCloneStep, OriginalTurnFailure> {
        let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.advance(source, effect))? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        let mismatch = turn.work != work;
        let result = semio_framework_job::receive_original_retained_work(cx, turn)?;
        if mismatch { return Err(ValueError::invariant("PDF attachment output work receipt differs").into()); }
        Ok(result)
    }

    fn close(caller: &mut OriginalJobFixtureCaller, copy: &mut AttachmentCopy) {
        caller.retirement_turn(TURN, |cx| {
            let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.begin_close(effect))? else { return Ok(()); };
            let mismatch = turn.work != work;
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            if mismatch { return Err(ValueError::invariant("PDF output close-begin work differs").into()); }
            Ok(())
        }).unwrap();
        for _ in 0..10000 {
            if copy.terminal_is_empty() { break; }
            caller.retirement_turn(TURN, |cx| {
                let Some((poll, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.close_step(4096, effect))? else { return Ok(()); };
                match poll {
                    RetainedWorkPoll::Complete(turn) => { let mismatch = turn.work != work; semio_framework_job::receive_original_retained_work(cx, turn)?; if mismatch { return Err(ValueError::invariant("PDF output close work receipt differs").into()); } },
                    RetainedWorkPoll::Pending { work: pending } => { if pending != work { return Err(ValueError::invariant("PDF output pending work differs").into()); } cx.consume_work(work); },
                }
                Ok(())
            }).unwrap();
        }
        assert!(copy.terminal_is_empty());
    }

    #[test]
    fn stalled_turns_are_funded_and_cancellation_preserves_the_frontier() {
        use super::idle_progress_test::IdleTracker;
        let bytes = size_of::<IdleTracker<u8>>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        for cancel in [false, true] {
            let mut caller = caller(if cancel { 901 } else { 900 });
            let mut tracker = IdleTracker::<u8>::default();
            let denied = RetainedCloneGrant { maximum_copy_bytes: bytes - 1, ..TURN };
            caller.turn(denied, |cx| { assert!(!cx.retained_work_can_enter(demand)); Ok(()) }).unwrap();
            assert!(!tracker.is_tracking());
            for _ in 0..64 {
                caller.turn(TURN, |cx| {
                    assert!(cx.retained_work_can_enter(demand));
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    cx.consume_fuel(1);
                    assert!(!tracker.idle(1));
                    Ok(())
                }).unwrap();
            }
            if cancel {
                let before = tracker;
                caller.cancel().cancel_now();
                caller.retirement_turn(TURN, |_cx| { assert_eq!(tracker, before); Ok(()) }).unwrap();
            } else {
                caller.turn(TURN, |cx| {
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                    cx.consume_fuel(1);
                    assert!(tracker.idle(1));
                    Ok(())
                }).unwrap();
            }
            assert!(!std::mem::needs_drop::<IdleTracker<u8>>());
            caller.retire(STOCK);
        }
    }

    #[test]
    fn output_owner_can_move_with_the_decoder() {
        fn requires_send<T: Send>() {}
        requires_send::<AttachmentCopy>();
    }

    #[test]
    fn shallow_source_depth_is_quoted_in_its_original_effect() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(b"x").unwrap();
        let mut caller = caller(150);
        let mut copy = AttachmentCopy::new(4096);
        for _ in 0..2 { caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap(); }
        let quote_turn = copy.next_demand_bound().unwrap();
        let shallow = RetainedCloneGrant { maximum_depth: 1, ..TURN };
        caller.turn(shallow, |cx| advance(cx, &mut copy, &source)).unwrap();
        let actual = copy.demand(&source).unwrap();
        let quote = copy.next_demand_bound().unwrap();
        let copied = copy.copied_bytes();
        close(&mut caller, &mut copy);
        caller.retire(STOCK);
        assert_eq!(quote_turn.depth, 1);
        assert_eq!(quote.depth, actual.depth);
        assert_eq!(copied, 0);
    }

    #[test]
    fn deep_source_is_quoted_before_a_matching_depth_grant() {
        let source = semio_framework_value::paged::PagedBytes::<16384>::try_from_slice(&vec![7; 9000]).unwrap();
        let mut caller = caller(151);
        let mut copy = AttachmentCopy::new(16384);
        for _ in 0..2 { caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap(); }
        let before_quote = copy.next_demand_bound().unwrap();
        let shallow = RetainedCloneGrant { maximum_depth: 1, ..TURN };
        caller.turn(shallow, |cx| advance(cx, &mut copy, &source)).unwrap();
        let exact = copy.demand(&source).unwrap();
        let quote = copy.next_demand_bound().unwrap();
        caller.turn(shallow, |cx| advance(cx, &mut copy, &source)).unwrap();
        let denied_without_copy = copy.copied_bytes() == 0;
        let matching = RetainedCloneGrant { maximum_depth: exact.depth, ..TURN };
        caller.turn(matching, |cx| advance(cx, &mut copy, &source)).unwrap();
        let copied = copy.copied_bytes();
        close(&mut caller, &mut copy);
        caller.retire(STOCK);
        assert_eq!(before_quote.depth, 1);
        assert!(exact.depth > 1);
        assert_eq!(quote.depth, exact.depth);
        assert!(denied_without_copy && copied > 0 && copied <= 256);
    }

    #[test]
    fn original_source_copy_is_bounded_exact_and_closes_at_each_cut() {
        let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let seed: Vec<u8> = law["seed"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let expected = seed.repeat(law["repetitions"].as_u64().unwrap() as usize);
        let maximum = law["maximumBytes"].as_u64().unwrap() as usize;
        for cut in law["cuts"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).chain(std::iter::once(usize::MAX)) {
            let original = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(&expected).unwrap();
            let mut caller = caller(100 + cut.min(100) as u64);
            let mut copy = AttachmentCopy::new(maximum);
            for _ in 0..cut.min(10000) {
                let bound = copy.next_demand_bound().unwrap();
                let exact = copy.demand(&original).unwrap();
                if copy.source.is_none() || copy.output.is_none() || copy.depth.is_some() || copy.completed().is_some() {
                    assert!(bound.copy_bytes >= exact.copy_bytes && bound.capacity_bytes >= exact.capacity_bytes && bound.depth >= exact.depth);
                } else {
                    assert_eq!(bound.depth, 1);
                    assert!(bound.copy_bytes >= size_of::<Option<usize>>());
                }
                if copy.completed().is_some() { break; }
                let before = copy.copied_bytes();
                caller.turn(TURN, |cx| advance(cx, &mut copy, &original)).unwrap();
                assert!(copy.copied_bytes() >= before && copy.copied_bytes() <= expected.len());
            }
            if cut == usize::MAX { assert_eq!(copy.completed(), Some(expected.as_slice())); }
            close(&mut caller, &mut copy);
            caller.retire(STOCK);
        }
    }

    #[test]
    fn refuses_changed_owner_and_limited_allocation_without_losing_state() {
        let first = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(&[1, 2, 3]).unwrap();
        let other = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(&[1, 2, 3]).unwrap();
        let mut owner = caller(200);
        let mut copy = AttachmentCopy::new(4);
        owner.turn(TURN, |cx| advance(cx, &mut copy, &first)).unwrap();
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..TURN };
        owner.turn(denied, |cx| advance(cx, &mut copy, &first)).unwrap();
        assert!(copy.output.is_none());
        assert!(owner.turn(TURN, |cx| advance(cx, &mut copy, &other)).is_err());
        let mut other_caller = caller(201);
        assert!(other_caller.turn(TURN, |cx| advance(cx, &mut copy, &first)).is_err());
        other_caller.retire(STOCK);
        close(&mut owner, &mut copy);
        owner.retire(STOCK);
    }

    #[test]
    fn complete_output_transfers_only_after_a_funded_turn() {
        let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let expected = law["pdfBody"].as_str().unwrap().as_bytes().to_vec();
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(&expected).unwrap();
        let mut caller = caller(300);
        let mut copy = AttachmentCopy::new(4096);
        for _ in 0..1000 {
            if copy.completed().is_some() { break; }
            caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap();
        }
        assert_eq!(copy.completed(), Some(expected.as_slice()));
        caller.turn(TURN, |cx| { assert!(matches!(advance(cx, &mut copy, &source)?, RetainedCloneStep::Complete(_))); Ok(()) }).unwrap();
        let mut receiver = None;
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..TURN };
        caller.turn(denied, |cx| {
            if let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.take(&mut receiver, effect))? {
                let mismatch = turn.work != work;
                semio_framework_job::receive_original_retained_work(cx, turn)?;
                if mismatch { return Err(ValueError::invariant("PDF output take work differs").into()); }
            }
            Ok(())
        }).unwrap();
        assert!(receiver.is_none());
        caller.turn(TURN, |cx| {
            let (turn, work) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.take(&mut receiver, effect))?.expect("funded output take");
            let mismatch = turn.work != work;
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            if mismatch { return Err(ValueError::invariant("PDF output take work differs").into()); }
            Ok(())
        }).unwrap();
        assert_eq!(receiver.as_deref(), Some(expected.as_slice()));
        close(&mut caller, &mut copy);
        let mut retirement = RetainedCloneClose::default();
        for _ in 0..10000 {
            if receiver.is_none() && retirement.is_empty() { break; }
            caller.turn(TURN, |cx| {
                let Some((poll, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
                    if !retirement.is_empty() { return retirement.step_granted(4096, effect); }
                    let turn = retirement.begin_granted(&mut receiver, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into), work: turn.work })
                })? else { return Ok(()); };
                match poll {
                    RetainedWorkPoll::Complete(turn) => { let mismatch = turn.work != work; semio_framework_job::receive_original_retained_work(cx, turn)?; if mismatch { return Err(ValueError::invariant("PDF output retirement work differs").into()); } },
                    RetainedWorkPoll::Pending { work: pending } => { if pending != work { return Err(ValueError::invariant("PDF output pending retirement differs").into()); } cx.consume_work(work); },
                }
                Ok(())
            }).unwrap();
        }
        assert!(receiver.is_none() && retirement.is_empty());
        caller.retire(STOCK);
    }


    #[test]
    fn original_cancellation_retires_partial_output() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(&vec![7; 1200]).unwrap();
        for cut in [0, 1, 2, 3, 4] {
            let mut caller = caller(400 + cut as u64);
            let mut copy = AttachmentCopy::new(4096);
            for _ in 0..cut { caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap(); }
            assert!(copy.completed().is_none());
            caller.cancel().cancel_now();
            close(&mut caller, &mut copy);
            caller.retire(STOCK);
        }
    }


    #[test]
    fn original_output_limit_accepts_boundary_and_refuses_one_byte_over() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(b"{}").unwrap();
        for (maximum, accepted) in [(2, true), (1, false)] {
            let mut caller = caller(500 + maximum as u64);
            let mut copy = AttachmentCopy::new(maximum);
            let first = caller.turn(TURN, |cx| advance(cx, &mut copy, &source));
            assert_eq!(first.is_ok(), accepted);
            if accepted {
                for _ in 0..1000 {
                    if copy.completed().is_some() { break; }
                    caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap();
                }
                assert_eq!(copy.completed(), Some(b"{}".as_slice()));
            } else {
                assert!(copy.output.is_none() && copy.source.is_none());
            }
            close(&mut caller, &mut copy);
            caller.retire(STOCK);
        }
    }


    #[test]
    fn incomplete_output_cannot_be_transferred() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(b"{} ").unwrap();
        let mut caller = caller(600);
        let mut copy = AttachmentCopy::new(4096);
        caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap();
        let mut receiver = None;
        assert!(caller.turn(TURN, |cx| {
            let (turn, _) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.take(&mut receiver, effect))?.expect("original Source effect");
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            Ok(())
        }).is_err());
        assert!(receiver.is_none());
        close(&mut caller, &mut copy);
        caller.retire(STOCK);
    }


    #[test]
    fn insufficient_copy_grant_does_not_consume_a_source_byte() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(b"{} ").unwrap();
        let mut caller = caller(700);
        let mut copy = AttachmentCopy::new(4096);
        for _ in 0..2 { caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap(); }
        assert_eq!(copy.output.as_ref().unwrap().len(), 0);
        let denied = RetainedCloneGrant { maximum_copy_bytes: size_of::<usize>(), ..TURN };
        caller.turn(denied, |cx| advance(cx, &mut copy, &source)).unwrap();
        assert_eq!(copy.output.as_ref().unwrap().len(), 0);
        for _ in 0..1000 {
            if copy.completed().is_some() { break; }
            caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap();
        }
        assert_eq!(copy.completed(), Some(b"{} ".as_slice()));
        close(&mut caller, &mut copy);
        caller.retire(STOCK);
    }


    #[test]
    fn denied_release_keeps_partial_output_until_retirement_is_funded() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(&vec![9; 1200]).unwrap();
        let mut caller = caller(800);
        let mut copy = AttachmentCopy::new(4096);
        for _ in 0..4 { caller.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap(); }
        caller.retirement_turn(TURN, |cx| {
            let (turn, work) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.begin_close(effect))?.expect("close Source effect");
            let mismatch = turn.work != work;
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            if mismatch { return Err(ValueError::invariant("PDF output close-begin work differs").into()); }
            Ok(())
        }).unwrap();
        let denied = RetainedCloneGrant { maximum_release_bytes: 0, ..TURN };
        for _ in 0..8 {
            caller.retirement_turn(denied, |cx| {
                let Some((poll, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.close_step(4096, effect))? else { return Ok(()); };
                match poll {
                    RetainedWorkPoll::Complete(turn) => { let mismatch = turn.work != work; semio_framework_job::receive_original_retained_work(cx, turn)?; if mismatch { return Err(ValueError::invariant("PDF output close work differs").into()); } },
                    RetainedWorkPoll::Pending { work: pending } => { if pending != work { return Err(ValueError::invariant("PDF output close pending work differs").into()); } cx.consume_work(work); },
                }
                Ok(())
            }).unwrap();
        }
        assert!(!copy.terminal_is_empty());
        close(&mut caller, &mut copy);
        caller.retire(STOCK);
    }


    #[test]
    fn completed_output_cannot_transfer_to_another_source_issuer() {
        let source = semio_framework_value::paged::PagedBytes::<4096>::try_from_slice(b"{}").unwrap();
        let mut owner = caller(900);
        let mut copy = AttachmentCopy::new(4096);
        for _ in 0..1000 {
            if copy.completed().is_some() { break; }
            owner.turn(TURN, |cx| advance(cx, &mut copy, &source)).unwrap();
        }
        assert_eq!(copy.completed(), Some(b"{}".as_slice()));
        let mut other = caller(901);
        let mut receiver = None;
        assert!(other.turn(TURN, |cx| {
            let (turn, _) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| copy.take(&mut receiver, effect))?.expect("original Source effect");
            semio_framework_job::receive_original_retained_work(cx, turn)?;
            Ok(())
        }).is_err());
        assert!(receiver.is_none());
        assert_eq!(copy.completed(), Some(b"{}".as_slice()));
        other.retire(STOCK);
        close(&mut owner, &mut copy);
        owner.retire(STOCK);
    }

}
