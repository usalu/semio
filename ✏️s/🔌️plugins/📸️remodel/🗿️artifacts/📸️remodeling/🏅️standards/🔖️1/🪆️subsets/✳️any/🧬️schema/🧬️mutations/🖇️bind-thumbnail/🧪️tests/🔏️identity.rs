use super::*;

mod retirement_effect {
    use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
    use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, ValueError};

    struct Producer;
    impl OriginalWorkRecipient for Producer {
        type Context<'turn, 'source> = () where 'source: 'turn;
        fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
        fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { None }
        fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source: 'turn {
            quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= 1 << 20)))
        }
        fn settle_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
        fn recover_partial<'reply, 'turn, 'source>(&mut self, _: &mut (), check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source: 'turn { check.complete(Ok(())) }
    }

    pub fn run<T, E>(grant: RetainedCloneGrant, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<T, E>) -> RetainedWorkPoll<T, E> {
        run_limited(grant, 1 << 20, operation)
    }

    pub fn run_limited<T, E>(grant: RetainedCloneGrant, limit: u64, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<T, E>) -> RetainedWorkPoll<T, E> {
        let mut authority = OriginalWorkAuthority::new(Producer);
        authority.with_loan(&mut (), |loan| {
            let mut loan = loan.reborrow();
            let mut work = OriginalWork::empty();
            work.recipient = Some(&mut loan);
            let mut action = None;
            let mut proof = None;
            assert_eq!(work.prepare_for_action(1 << 20, &mut action).unwrap(), Some(true));
            let mut receipt = None;
            work.issue_performed_for_action(action, &mut receipt).unwrap();
            let mut actual = None;
            let output = {
                let mut effect = RetainedAllocationEffect::new(grant, limit, &mut actual, receipt.as_mut().unwrap());
                operation(&mut effect)
            };
            let performed = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
            work.claim_performed_for_action(action, &mut receipt).unwrap();
            if performed == 0 { work.cancel_for_action(&mut action).unwrap(); }
            else {
                let mut partial = None;
                assert!(work.settle_partial_for_action_into(action, &mut partial).unwrap());
                assert_eq!(partial.take().unwrap().total(), performed);
                assert!(work.commit_for_action(performed, action, &mut proof).unwrap());
                work.finish_for_action(&mut proof, &mut action).unwrap();
            }
            output
        }).unwrap()
    }
}

#[test]
fn paid_identity_classification_matches_neutral_vectors_and_refuses_unfunded_work() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️identity.json")).unwrap();
    let (demand, units) = thumbnail_identity_demand();
    assert_eq!(units, fixture["workUnits"].as_u64().unwrap());
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    for case in fixture["cases"].as_array().unwrap() {
        let proposed: ThumbnailBinding = serde_json::from_value(case["proposed"].clone()).unwrap();
        let existing: Option<ThumbnailBinding> = serde_json::from_value(case["existing"].clone()).unwrap();
        let source = case["currentSource"].as_str();
        let denied = retirement_effect::run(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, |effect| {
            let result = classify_thumbnail_identity_with_effect(source, existing.as_ref(), &proposed, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(denied) = denied else { panic!("classification pending") };
        assert!(denied.result.unwrap().is_none());
        assert_eq!(denied.work, 0);
        let work_denied = retirement_effect::run_limited(grant, units - 1, |effect| {
            let result = classify_thumbnail_identity_with_effect(source, existing.as_ref(), &proposed, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(work_denied) = work_denied else { panic!("classification pending") };
        assert!(work_denied.result.unwrap().is_none());
        assert_eq!(work_denied.work, 0);
        let actual = retirement_effect::run_limited(grant, units, |effect| {
            let result = classify_thumbnail_identity_with_effect(source, existing.as_ref(), &proposed, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(actual) = actual else { panic!("classification pending") };
        let (plan, receipt) = actual.result.unwrap().expect("funded decision");
        let name = match plan { ThumbnailIdentityPlan::Insert => "insert", ThumbnailIdentityPlan::Unchanged => "unchanged", ThumbnailIdentityPlan::Conflict => "conflict", ThumbnailIdentityPlan::Stale => "stale", ThumbnailIdentityPlan::Invalid => "invalid" };
        assert_eq!(name, case["expected"].as_str().unwrap(), "{}", case["id"]);
        assert_eq!(actual.work, u128::from(units));
        assert_eq!(receipt.copied_bytes, demand.copy_bytes);
        assert_eq!(receipt.retained_capacity_bytes, 0);
    }
}

#[test]
fn paid_asset_source_selection_preserves_original_content_identity() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_framework_value::retained_clone::ordered_map::RetainedOrderedMapLookup;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, RemodelingAssetStore};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️asset-source.json")).unwrap();
    let entries = fixture["assets"].as_array().unwrap().iter().map(|row| {
        let asset = row["asset"].as_str().unwrap();
        let content = row["source"].as_str().unwrap();
        (asset.to_owned(), committed_remodeling_asset_handle(asset, content))
    }).collect();
    let assets = RemodelingAssetStore::from_sorted_entries(entries).unwrap();
    let (demand, units) = thumbnail_asset_source_demand();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
    for case in fixture["cases"].as_array().unwrap() {
        let ordinal = case["ordinal"].as_u64().unwrap() as usize;
        let outcome = if case["found"].as_bool().unwrap() { RetainedOrderedMapLookup::Found(ordinal) } else { RetainedOrderedMapLookup::Missing(ordinal) };
        let denied = retirement_effect::run_limited(grant, 0, |effect| {
            let result = super::asset_source::source_for_outcome(&assets, outcome, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(denied) = denied else { panic!("source selection pending") };
        assert!(denied.result.unwrap().is_none());
        assert_eq!(denied.work, 0);
        let actual = retirement_effect::run_limited(grant, units, |effect| {
            let result = super::asset_source::source_for_outcome(&assets, outcome, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let RetainedWorkPoll::Complete(actual) = actual else { panic!("source selection pending") };
        let (source, progress) = actual.result.unwrap().expect("funded selection");
        assert_eq!(source, case["source"].as_str());
        assert_eq!(actual.work, u128::from(units));
        assert_eq!(progress.copied_bytes, demand.copy_bytes);
    }
}

#[test]
fn canonical_key_birth_funds_allocation_and_returns_cancelled_input() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_framework_value_clone_source_testing::FixtureSource;
    use semio_framework_value_testing_allocator::observe_retirement_allocations;
    let source = "source-a";
    let (demand, work) = thumbnail_key_birth_demand(source).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let mut admission = None;
    let denied = retirement_effect::run_limited(RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant }, work, |effect| {
        let result = birth_thumbnail_key_into(source, &mut admission, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    });
    let RetainedWorkPoll::Complete(denied) = denied else { panic!("key denial pending") };
    assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0); assert!(admission.is_none());
    let (actual, heap) = observe_retirement_allocations(|| retirement_effect::run_limited(grant, work, |effect| {
        let result = birth_thumbnail_key_into(source, &mut admission, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }));
    let RetainedWorkPoll::Complete(actual) = actual else { panic!("key birth pending") };
    let progress = actual.result.unwrap().expect("funded key birth");
    assert_eq!(actual.work, u128::from(work)); assert_eq!(heap, (progress.retained_capacity_bytes, 0));
    let mut admission = admission.take().unwrap();
    let mut returned = None;
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    for _ in 0..10 {
        if admission.terminal_is_empty() { break; }
        let work = admission.return_work_demand().unwrap();
        let turn = retirement_effect::run_limited(grant, work, |effect| RetainedWorkPoll::Complete(admission.return_inputs(&mut returned, effect)));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("key cancellation pending") };
        turn.result.unwrap();
    }
    assert!(admission.terminal_is_empty());
    let (key, ()) = returned.take().expect("key returned under paid custody");
    assert_eq!(key, thumbnail_binding_key(source, THUMBNAIL_RECIPE).unwrap());
    drop(FixtureSource::from_owner(key));
}
