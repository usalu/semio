use super::*;
use semio_framework_2d_compute::Engine as _;
use semio_framework_value::retained_clone::{
    OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink,
};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, ValueError};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
struct Work;
impl OriginalWorkRecipient for Work {
    type Context<'turn, 'source>
        = ()
    where
        'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &()) -> Result<(), ValueError>
    where
        'source: 'turn,
    {
        Ok(())
    }
    fn source_turn<'turn, 'source>(&self, _: &()) -> Option<OriginalSourceTurnIdentity>
    where
        'source: 'turn,
    {
        None
    }
    fn admits<'reply, 'turn, 'source>(&mut self, _: &mut (), q: OriginalWorkQuote<'reply>, _: u64, _: u64) -> OriginalWorkQuoteComplete<'reply>
    where
        'source: 'turn,
    {
        q.complete(Ok(true))
    }
    fn settle_partial<'reply, 'turn, 'source>(&mut self, c: &mut (), q: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply>
    where
        'source: 'turn,
    {
        q.complete(self.validate_context(c))
    }
    fn recover_partial<'reply, 'turn, 'source>(&mut self, c: &mut (), q: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply>
    where
        'source: 'turn,
    {
        q.complete(self.validate_context(c))
    }
}
fn turn<T>(grant: RetainedCloneGrant, maximum: u64, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> (T, u128) {
    let mut authority = OriginalWorkAuthority::new(Work);
    let result = authority
        .with_loan(&mut (), |loan| {
            let mut loan = loan.reborrow();
            let mut work = OriginalWork::empty();
            work.recipient = Some(&mut loan);
            let (mut action, mut proof, mut receipt, mut actual) = (None, None, None, None);
            assert_eq!(work.prepare_for_action(maximum, &mut action).unwrap(), Some(true));
            work.issue_performed_for_action(action, &mut receipt).unwrap();
            let result = {
                let mut effect = RetainedAllocationEffect::new(grant, maximum, &mut actual, receipt.as_mut().unwrap());
                operation(&mut effect)
            };
            let paid = OriginalWorkSink::observed_work(receipt.as_ref().unwrap());
            work.claim_performed_for_action(action, &mut receipt).unwrap();
            if paid == 0 {
                work.cancel_for_action(&mut action).unwrap()
            } else {
                let mut partial = None;
                work.settle_partial_for_action_into(action, &mut partial).unwrap();
                assert_eq!(partial.take().unwrap().total(), paid);
                work.commit_for_action(paid, action, &mut proof).unwrap();
                work.finish_for_action(&mut proof, &mut action).unwrap()
            }
            assert!(actual.unwrap_or(0) <= grant.maximum_capacity_bytes);
            (result, paid)
        })
        .unwrap();
    assert!(!authority.has_live_actions());
    result
}
#[test]
fn rectangle_pack_obeys_paid_turn_and_matches_wire_and_key() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1024, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    for law in fixture.as_array().unwrap() {
        let a = law["rect"].as_array().unwrap();
        let mut owner = RectanglePack::new(a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap(), a[3].as_f64().unwrap());
        let (denied, work) = turn(grant, 0, |effect| owner.step(effect));
        assert!(!denied.unwrap().0);
        assert_eq!(work, 0);
        assert!(owner.bytes().is_none());
        let short = RetainedCloneGrant { maximum_copy_bytes: RectanglePack::demand().copy_bytes - 1, ..grant };
        let (denied, work) = turn(short, 1, |effect| owner.step(effect));
        assert!(!denied.unwrap().0);
        assert_eq!(work, 0);
        assert!(owner.bytes().is_none());
        let (complete, work) = turn(grant, 1, |effect| owner.step(effect));
        let (finished, receipt) = complete.unwrap();
        assert!(finished && receipt.fits(grant));
        assert_eq!(work, 1);
        let bytes = owner.bytes().unwrap();
        assert_eq!(bytes, law["pack"].as_str().unwrap().as_bytes());
        assert_eq!(owner.key().unwrap(), semio_framework_2d_compute::EngineCache::engine_key(DrawingEngine::ENGINE_ID, bytes));
        let (denied, work) = turn(grant, 0, |effect| owner.close(effect));
        assert!(!denied.unwrap().0);
        assert_eq!(work, 0);
        assert!(owner.bytes().is_some());
        let (closed, work) = turn(grant, 1, |effect| owner.close(effect));
        let (finished, receipt) = closed.unwrap();
        assert!(finished && receipt.fits(grant));
        assert_eq!(work, 1);
        assert!(owner.bytes().is_none());
    }
}

#[test]
fn rectangle_payload_transfer_requires_original_work() {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1024, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut owner = RectanglePack::new(0.0, 0.0, 10.0, 20.0);
    assert!(turn(grant, 1, |effect| owner.step(effect)).0.unwrap().0);
    let mut output = None;
    let (denied, work) = turn(grant, 0, |effect| owner.take_payload(&mut output, effect));
    assert!(!denied.unwrap().0);
    assert_eq!(work, 0);
    assert!(output.is_none());
    assert!(owner.bytes().is_some());
    let (taken, work) = turn(grant, 1, |effect| owner.take_payload(&mut output, effect));
    let (done, receipt) = taken.unwrap();
    assert!(done && receipt.fits(grant));
    assert_eq!(work, 1);
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage;
    type Payload = ([u8; 512], usize);
    let shared_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 };
    let mut shared: Option<SharedOriginalStorage<Payload>> = None;
    let (denied, work) = turn(shared_grant, 0, |effect| SharedOriginalStorage::admit_from(&mut output, &mut shared, effect));
    denied.result.unwrap();
    assert_eq!(work, 0);
    assert!(output.is_some() && shared.is_none());
    let mut heap = (0, 0);
    let (admitted, work) = turn(shared_grant, 4, |effect| {
        let (result, observed) = observe(|| SharedOriginalStorage::admit_from(&mut output, &mut shared, effect));
        heap = observed;
        result
    });
    let progress = admitted.result.unwrap().progress();
    assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
    assert_eq!(work, 4);
    assert!(output.is_none() && shared.is_some());
    let mut elected = None;
    let (election, work) = turn(shared_grant, 4, |effect| shared.as_mut().unwrap().elect_native_into(&mut elected, effect));
    election.result.unwrap();
    assert!(work > 0);
    assert!(shared.as_ref().unwrap().terminal_is_empty());
    drop(shared.take());
    let (returned, work) = turn(shared_grant, 4, |effect| {
        let (result, observed) = observe(|| elected.as_mut().unwrap().take_value_step(&mut output, effect));
        heap = observed;
        result
    });
    let progress = returned.result.unwrap().expect("funded original payload handback");
    assert_eq!(heap, (progress.retained_capacity_bytes, progress.released_bytes));
    assert_eq!(work, 4);
    assert!(elected.as_ref().unwrap().terminal_is_empty());
    drop(elected.take());
    let (bytes, len) = output.take().unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(&bytes[..len], law[0]["pack"].as_str().unwrap().as_bytes());
    assert!(owner.bytes().is_none());
}
