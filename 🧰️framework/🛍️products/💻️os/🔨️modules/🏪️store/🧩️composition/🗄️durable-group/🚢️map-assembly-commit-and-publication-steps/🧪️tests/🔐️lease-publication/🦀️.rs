    use super::*;
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand};
    use semio_framework_value::native_decoding::*;

    struct Work;
    impl OriginalWorkRecipient for Work {
        type Context<'turn, 'source> = u64 where 'source: 'turn;
        fn source_turn<'turn, 'source>(&self, _: &u64) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
        fn validate_context<'turn, 'source>(&self, _: &u64) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
        fn admits<'reply, 'turn, 'source>(&mut self, budget: &mut u64, quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn { quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= *budget))) }
        fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
        fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    }
    struct Physical;
    impl OriginalConstructionRecipient for Physical {
        type Context<'turn, 'source> = usize where 'source: 'turn;
        fn source_turn<'turn, 'source>(&self, _: &usize) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
        fn validate_context<'turn, 'source>(&self, _: &usize) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
        fn grant<'reply, 'turn, 'source>(&mut self, copy: &mut usize, reply: OriginalConstructionGrant<'reply>) -> OriginalConstructionGrantComplete<'reply> where 'source: 'turn {
            let d = reply.demand();
            reply.complete(Ok(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes.min(*copy), maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }))
        }
        fn accept<'reply, 'turn, 'source>(&mut self, _: &mut usize, reply: OriginalConstructionAccept<'reply>) -> OriginalConstructionAcceptComplete<'reply> where 'source: 'turn {
            assert!(reply.progress().fits(reply.grant()));
            assert_eq!(reply.actual(), None);
            reply.complete(Ok(()))
        }
        fn submitted<'turn, 'source>(&self, _: &usize) -> RetainedCloneProgress where 'source: 'turn { Default::default() }
    }

    #[test]
    fn original_absence_abort_requires_finite_work_and_physical_stock() {
        use DurableOwnedThreeStoreCommitPhaseV1::*;
        let owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
        let view = owner.view();
        let mut owner = Some(owner);
        let mut phase = Journal;
        let mut settling = false;
        let mut frame = NativeReceivingEffect::<ValueError>::default();
        let demand = RetirementDemand { copy_bytes: size_of::<DurableOwnedThreeStoreCommitPhaseV1>() + 2 * size_of::<bool>() + size_of::<u8>(), depth: 1, ..Default::default() };
        let mut observer = |_| true;
        let mut native = NativeDecodeControl::new(0, &mut observer);
        let mut work = OriginalWorkAuthority::new(Work);
        let mut physical = OriginalConstructionAuthority::new(Physical);
        for (budget, copy) in [(0, demand.copy_bytes), (2, 0), (2, demand.copy_bytes)] {
            let mut available = budget;
            let mut copy = copy;
            let poll = work.with_loan(&mut available, |work| native.with_work_recipient(work, |native| physical.with_loan(&mut copy, |physical| native.with_construction_recipient(physical, |native| native.receive_effect(demand, 2, &mut frame, |_, effect| {
                let result = abort_journal_visibility_step(&mut owner, &mut phase, &mut settling, effect);
                RetainedWorkOutcome { result, work: effect.performed_work() }
            })))?)).unwrap().unwrap();
            let NativeReceivingEffectPoll::Complete(turn) = poll else { panic!("the original fixed abort must settle") };
            let progress = turn.result.unwrap().progress();
            if budget == 0 || copy == 0 {
                assert_eq!(turn.work, 0);
                assert_eq!(progress, Default::default());
                assert_eq!(phase, Journal);
                assert!(view.pending());
            } else {
                assert_eq!(turn.work, 2);
                assert_eq!(progress.copied_bytes, demand.copy_bytes);
                assert_eq!(phase, AbortingValue);
                assert!(!view.pending() && !view.committed());
            }
        }
    }

    #[test]
    fn invalid_journal_receipt_retires_original_backings_under_same_source() {
        let mut receipt = Some(DurableOwnedGroupJournalReceiptV1 { anchor_sha256: "a".repeat(64), decision_sha256: "b".repeat(64), transaction_id: 7, segment_index: 3 });
        let expected = receipt.as_ref().unwrap().anchor_sha256.capacity() + receipt.as_ref().unwrap().decision_sha256.capacity();
        let pointers = (receipt.as_ref().unwrap().anchor_sha256.as_ptr(), receipt.as_ref().unwrap().decision_sha256.as_ptr());
        let mut owner = None;
        let mut invalid = true;
        let mut frame = NativeReceivingEffect::<ValueError>::default();
        let mut observer = |_| true;
        let mut native = NativeDecodeControl::new(0, &mut observer);
        let mut work = OriginalWorkAuthority::new(Work);
        let mut physical = OriginalConstructionAuthority::new(Physical);
        let mut released = 0;
        for _ in 0..8 {
            if !invalid { break; }
            let demand = invalid_receipt_retirement_demand(&receipt, &owner).unwrap();
            for (budget, copy) in [(0, demand.copy_bytes), (1, 0), (1, demand.copy_bytes)] {
                let mut available = budget;
                let mut copy = copy;
                let poll = work.with_loan(&mut available, |work| native.with_work_recipient(work, |native| physical.with_loan(&mut copy, |physical| native.with_construction_recipient(physical, |native| native.receive_effect(demand, 1, &mut frame, |_, effect| {
                    let result = retire_invalid_receipt_step(&mut receipt, &mut owner, &mut invalid, effect);
                    RetainedWorkOutcome { result, work: effect.performed_work() }
                })))?)).unwrap().unwrap();
                let NativeReceivingEffectPoll::Complete(turn) = poll else { panic!("the original fixed receipt retirement turn must settle") };
                let progress = turn.result.unwrap().progress();
                if budget == 0 || copy == 0 {
                    assert_eq!(turn.work, 0);
                    assert_eq!(progress, Default::default());
                    if let Some(original) = receipt.as_ref() { assert_eq!((original.anchor_sha256.as_ptr(), original.decision_sha256.as_ptr()), pointers); }
                } else {
                    assert_eq!(turn.work, 1);
                    assert_eq!(progress.copied_bytes, demand.copy_bytes);
                    assert_eq!(progress.released_bytes, demand.release_bytes);
                    released += progress.released_bytes;
                }
            }
        }
        assert!(!invalid && owner.is_none() && receipt.is_none());
        assert_eq!(released, expected);
    }

    #[test]
    fn original_journal_visibility_commit_requires_exact_receipt_and_finite_work() {
        use DurableOwnedThreeStoreCommitPhaseV1::*;
        let receipt = DurableOwnedGroupJournalReceiptV1 { anchor_sha256: "a".repeat(64), decision_sha256: "b".repeat(64), transaction_id: 7, segment_index: 3 };
        let wrong_anchor = "c".repeat(64);
        let owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
        let view = owner.view();
        let mut owner = Some(owner);
        let mut phase = Journal;
        let mut settling = false;
        let mut invalid = false;
        let mut frame = NativeReceivingEffect::<ValueError>::default();
        let demand = RetirementDemand { copy_bytes: size_of::<DurableOwnedThreeStoreCommitPhaseV1>() + 2 * size_of::<bool>() + size_of::<u8>(), depth: 1, ..Default::default() };
        let mut observer = |_| true;
        let mut native = NativeDecodeControl::new(0, &mut observer);
        let mut work = OriginalWorkAuthority::new(Work);
        let mut physical = OriginalConstructionAuthority::new(Physical);
        for (budget, copy, valid) in [(0, demand.copy_bytes, true), (3, 0, true), (3, demand.copy_bytes, false), (3, demand.copy_bytes, true)] {
            let mut available = budget;
            let mut copy = copy;
            let anchor = if valid { receipt.anchor_sha256.as_str() } else { wrong_anchor.as_str() };
            let poll = work.with_loan(&mut available, |work| native.with_work_recipient(work, |native| physical.with_loan(&mut copy, |physical| native.with_construction_recipient(physical, |native| native.receive_effect(demand, 3, &mut frame, |_, effect| {
                let result = commit_journal_visibility_step(Some(&receipt), &receipt.decision_sha256, Some(anchor), &mut owner, &mut phase, &mut settling, &mut invalid, effect);
                RetainedWorkOutcome { result, work: effect.performed_work() }
            })))?)).unwrap().unwrap();
            let NativeReceivingEffectPoll::Complete(turn) = poll else { panic!("the original fixed transition must settle") };
            if budget == 0 || copy == 0 {
                assert_eq!(turn.work, 0);
                assert_eq!(turn.result.unwrap().progress(), Default::default());
                assert_eq!(phase, Journal);
                assert!(view.pending());
            } else if !valid {
                assert_eq!(turn.work, 2);
                assert_eq!(turn.result.unwrap().progress().copied_bytes, 2 * size_of::<bool>());
                assert!(invalid);
                assert_eq!(phase, Journal);
                assert!(view.pending());
                settling = false;
                invalid = false;
            } else {
                assert_eq!(turn.work, 3);
                assert_eq!(turn.result.unwrap().progress().copied_bytes, demand.copy_bytes);
                assert_eq!(phase, PublishingParentLease);
                assert!(view.committed());
            }
        }
    }

    #[test]
    fn original_lease_publications_require_and_receipt_finite_work() {
        use DurableOwnedThreeStoreCommitPhaseV1::*;
        let cases = [(PublishingParentLease, PublishingDrawingLease), (PublishingDrawingLease, PublishingValueLease), (PublishingValueLease, AdoptingParent)];
        let mut observer = |_| true;
        let mut native = NativeDecodeControl::new(0, &mut observer);
        let mut work = OriginalWorkAuthority::new(Work);
        let mut physical = OriginalConstructionAuthority::new(Physical);
        for (index, (initial, next)) in cases.into_iter().enumerate() {
            let registry = semio_os_store_read::SnapshotReadLeaseRegistry::new();
            let generation = index as u64 + 1;
            let revision = [generation as u8; 32];
            let mut phase = initial;
            let mut settling = false;
            let mut frame = NativeReceivingEffect::<ValueError>::default();
            let demand = RetirementDemand { copy_bytes: std::mem::size_of_val(&phase), depth: 1, ..Default::default() };
            for (budget, copy) in [(0, demand.copy_bytes), (2, 0), (2, demand.copy_bytes)] {
                let mut available = budget;
                let mut copy = copy;
                let poll = work.with_loan(&mut available, |work| native.with_work_recipient(work, |native| physical.with_loan(&mut copy, |physical| native.with_construction_recipient(physical, |native| native.receive_effect(demand, 2, &mut frame, |_, effect| {
                    let result = publish_lease_step(&registry, generation, revision, &mut phase, next, &mut settling, effect);
                    RetainedWorkOutcome { result, work: effect.performed_work() }
                })))?)).unwrap().unwrap();
                if budget == 0 || copy == 0 {
                    let NativeReceivingEffectPoll::Complete(turn) = poll else { panic!("the denied original loan must settle its unused grant") };
                    assert_eq!(turn.work, 0);
                    assert_eq!(turn.result.unwrap().progress(), Default::default());
                    assert_eq!(phase, initial);
                    assert!(!registry.authority_matches(generation, revision));
                    assert!(!settling);
                } else {
                    let NativeReceivingEffectPoll::Complete(turn) = poll else { panic!("funded publication must settle") };
                    assert_eq!(turn.work, 2);
                    let progress = turn.result.unwrap().progress();
                    assert_eq!(progress.copied_items, 1);
                    assert_eq!(progress.copied_bytes, demand.copy_bytes);
                    assert_eq!(phase, next);
                    assert!(settling);
                    assert!(registry.authority_matches(generation, revision));
                }
            }
        }
    }
