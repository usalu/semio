//! 🧪️ Original ASCII spans charge their actual page lookup and examined bytes.
use super::*;
use semio_framework_value::{effect_fixture, RetainedCloneGrant};
use semio_framework_value_persistent::list::PagedList;

#[test]
fn ascii_prefix_turns_pay_lookup_and_preserve_unfunded_state() {
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 8 };
    for case in law["cases"].as_array().unwrap() {
        let bytes: Vec<u8> = case["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let mut pages = PagedList::<u8, 4096>::with_page_items(case["pageItems"].as_u64().unwrap() as usize);
        let mut other = PagedList::<u8, 4096>::with_page_items(case["pageItems"].as_u64().unwrap() as usize);
        for &byte in &bytes { pages.try_push(byte).unwrap(); other.try_push(byte).unwrap(); }
        let mut cursor = AsciiPrefixCursor::new(&pages).unwrap();
        if let Some((_, work)) = cursor.next_demand(&pages).unwrap() {
            let denied = effect_fixture::with_effect(grant, work - 1, &mut None, |effect| cursor.step(&pages, 256, effect));
            assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0); assert_eq!(cursor.position(), 0);
            let foreign = effect_fixture::with_effect(grant, work + 256, &mut None, |effect| cursor.step(&other, 256, effect));
            assert!(foreign.result.is_err()); assert_eq!(foreign.work, 0); assert_eq!(cursor.position(), 0);
            let first = effect_fixture::with_effect(grant, work, &mut None, |effect| cursor.step(&pages, 256, effect));
            assert_eq!(first.work, u128::from(work)); assert!(first.result.unwrap().is_some());
        }
        for _ in 0..100 {
            if cursor.finished() { break; }
            let (_, minimum) = cursor.next_demand(&pages).unwrap().unwrap();
            let turn = effect_fixture::with_effect(grant, minimum + 256, &mut None, |effect| cursor.step(&pages, 256, effect));
            let step = turn.result.unwrap().unwrap();
            assert!(turn.work >= u128::from(minimum));
            assert!(step.progress.fits(grant));
        }
        assert!(cursor.finished());
        assert_eq!(cursor.position(), case["accepted"].as_u64().unwrap() as usize, "{}", case["name"]);
        assert_eq!(cursor.stopped(), case["stopped"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn fallback_lookup_is_quoted_before_access() {
    use std::cell::Cell;
    struct Source { reads: Cell<usize>, bytes: [u8; 2] }
    impl JsonReadSource for Source {
        fn byte_len(&self) -> usize { self.bytes.len() }
        fn byte_work_demand(&self, _: usize) -> Result<u64, ValueError> { Ok(5) }
        fn byte_at(&self, index: usize) -> Option<u8> { self.reads.set(self.reads.get() + 1); self.bytes.get(index).copied() }
    }
    let source = Source { reads: Cell::new(0), bytes: [b'a', 0x80] };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut cursor = AsciiPrefixCursor::new(&source).unwrap();
    let (_, minimum) = cursor.next_demand(&source).unwrap().unwrap(); assert_eq!(minimum, 7);
    let denied = effect_fixture::with_effect(grant, 6, &mut None, |effect| cursor.step(&source, 256, effect));
    assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0); assert_eq!(source.reads.get(), 0);
    let first = effect_fixture::with_effect(grant, 7, &mut None, |effect| cursor.step(&source, 256, effect));
    assert_eq!(first.work, 7); assert_eq!(first.result.unwrap().unwrap().examined, 1); assert_eq!(source.reads.get(), 1);
    let second = effect_fixture::with_effect(grant, 7, &mut None, |effect| cursor.step(&source, 256, effect));
    assert_eq!(second.work, 7); assert_eq!(second.result.unwrap().unwrap().examined, 1); assert!(cursor.stopped()); assert_eq!(cursor.position(), 1);
}

#[test]
fn overdraft_does_not_start_a_scan_without_ordinary_work() {
    use std::cell::Cell;
    struct Source { reads: Cell<usize>, bytes: Vec<u8>, lookup: u64 }
    impl JsonReadSource for Source {
        fn byte_len(&self) -> usize { self.bytes.len() }
        fn byte_work_demand(&self, _: usize) -> Result<u64, ValueError> { Ok(self.lookup) }
        fn byte_at(&self, index: usize) -> Option<u8> { self.reads.set(self.reads.get() + 1); self.bytes.get(index).copied() }
    }
    let law: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let row = &law["overdraft"];
    let bytes = row["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let source = Source { reads: Cell::new(0), bytes, lookup: row["lookupWork"].as_u64().unwrap() };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut cursor = AsciiPrefixCursor::new(&source).unwrap();
    let (demand, minimum) = cursor.next_demand(&source).unwrap().unwrap();
    assert_eq!(minimum, row["exactLoan"].as_u64().unwrap());
    let under = row["underLoan"].as_u64().unwrap();
    let denied = effect_fixture::with_effect(grant, minimum + 32, &mut None, |effect| {
        let mut loan = effect.nested_within(grant, under).with_overdraft(minimum);
        assert!(loan.funds(demand, minimum).unwrap());
        let result = cursor.step(&source, 256, &mut loan);
        assert_eq!(loan.overdrawn(), 0);
        result
    });
    assert!(denied.result.unwrap().is_none()); assert_eq!(denied.work, 0);
    assert_eq!(cursor.position(), 0); assert_eq!(source.reads.get(), 0);
    let funded = effect_fixture::with_effect(grant, minimum + 32, &mut None, |effect| {
        let mut loan = effect.nested_within(grant, minimum).with_overdraft(minimum);
        cursor.step(&source, 256, &mut loan)
    });
    assert_eq!(funded.work, u128::from(minimum));
    assert_eq!(funded.result.unwrap().unwrap().examined, 1);
    assert_eq!(cursor.position(), 1); assert_eq!(source.reads.get(), 1);
}
