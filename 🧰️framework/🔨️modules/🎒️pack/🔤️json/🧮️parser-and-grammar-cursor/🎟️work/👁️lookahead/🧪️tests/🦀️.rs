//! 🧪️ Original lookahead observes one source byte only after its complete grant.
use super::*;
use std::cell::Cell;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll, ValueError};

struct Source<'a> { bytes: &'a [u8], reads: Cell<usize>, lookup: u64 }
impl JsonReadSource for Source<'_> {
    fn byte_len(&self) -> usize { self.bytes.len() }
    fn byte_at(&self, index: usize) -> Option<u8> { self.reads.set(self.reads.get() + 1); self.bytes.get(index).copied() }
    fn byte_work_demand(&self, _: usize) -> Result<u64, ValueError> { Ok(self.lookup) }
}
fn turn(frontier: &mut PaidLookahead, source: &Source<'_>, offset: usize, work: u64) -> RetainedWorkOutcome<Option<LookaheadStep>> {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut result = None;
    effects.run(grant, work, |effect| {
        let step = frontier.peek(source, offset, effect); let spent = step.work; result = Some(step);
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: spent })
    });
    assert_ne!(effects.take_admitted(), Some(false)); result.unwrap()
}

#[test]
fn paid_peek_denial_identity_and_cached_delimiter() {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let lookup = law["lookupWork"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let text = case["input"].as_str().unwrap(); let offset = case["offset"].as_u64().unwrap() as usize;
        let source = Source { bytes: text.as_bytes(), reads: Cell::new(0), lookup };
        let other = Source { bytes: text.as_bytes(), reads: Cell::new(0), lookup };
        let mut frontier = PaidLookahead::new(&source, offset).unwrap();
        let (_, work) = frontier.next_demand(&source, offset).unwrap().unwrap();
        assert_eq!(source.reads.get(), 0);
        if work > 1 { for _ in 0..2 { let denied = turn(&mut frontier, &source, offset, work - 1); assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0); assert_eq!(source.reads.get(), 0); assert!(!frontier.ready()); } }
        assert!(turn(&mut frontier, &other, offset, work).result.is_err()); assert_eq!(other.reads.get(), 0);
        assert!(turn(&mut frontier, &source, offset + 1, work).result.is_err()); assert_eq!(source.reads.get(), 0);
        let step = turn(&mut frontier, &source, offset, work); assert_eq!(step.work, u128::from(work));
        let step = step.result.unwrap().unwrap(); assert_eq!(step.progress.copied_items, 1); assert_eq!(step.progress.copied_bytes, std::mem::size_of::<Phase>()); assert_eq!(step.byte, case["value"].as_u64().map(|value| value as u8));
        assert_eq!(step.container(), case["container"].as_bool().unwrap()); assert_eq!(source.reads.get(), usize::from(!text.is_empty()));
        let cached = turn(&mut frontier, &source, offset, work); assert_eq!(cached.work, 0); assert_eq!(cached.result.unwrap().unwrap().byte, step.byte); assert_eq!(source.reads.get(), usize::from(!text.is_empty()));
        assert!(turn(&mut frontier, &other, offset, work).result.is_err()); assert!(turn(&mut frontier, &source, offset + 1, work).result.is_err());
        assert_eq!(source.reads.get(), usize::from(!text.is_empty())); assert_eq!(other.reads.get(), 0);
    }
}

#[test]
fn no_overdraft_can_observe_source_before_full_finite_work() {
    let source = Source { bytes: b"{}", reads: Cell::new(0), lookup: 5 };
    let mut frontier = PaidLookahead::new(&source, 0).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut result = None;
    effects.run(grant, 5, |effect| {
        let mut inner = effect.reborrow(grant, 5).unwrap().with_overdraft(6);
        let step = frontier.peek(&source, 0, &mut inner); let work = step.work; result = Some(step);
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
    });
    assert_ne!(effects.take_admitted(), Some(false)); let step = result.unwrap(); assert_eq!(step.work, 0); assert!(step.result.unwrap().is_none()); assert_eq!(source.reads.get(), 0); assert!(!frontier.ready());
}

#[test]
fn invalid_zero_work_quote_cannot_read_a_byte() {
    let source = Source { bytes: b"{}", reads: Cell::new(0), lookup: 0 };
    let frontier = PaidLookahead::new(&source, 0).unwrap();
    assert!(frontier.next_demand(&source, 0).is_err()); assert_eq!(source.reads.get(), 0);
}
