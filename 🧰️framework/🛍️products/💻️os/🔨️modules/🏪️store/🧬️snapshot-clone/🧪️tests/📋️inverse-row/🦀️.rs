//! 🧪️ Single-row inverse transfer preserves the original and pays every frontier.
use super::*;
use crate::effect_fixture::{invoked, prime};
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[test]
fn one_inverse_row_moves_once_from_paged_owner_to_vector() {
    prime();
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📋️inverse-row/🔣️.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let value = case["value"].as_u64().unwrap() as u8;
        let mut paged = PagedList::<u8, {usize::MAX}>::from(vec![value]);
        let mut row = None;
        let mut output = None;
        let mut seen = Vec::new();
        for _ in 0..16 {
            let (demand, work) = inverse_row_demand(&paged, &row, &output).unwrap();
            if work == 0 { break; }
            seen.push(if !paged.is_empty() { "pop" } else if row.is_some() { "vector" } else { "release" });
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let ((turn, heap), actual) = semio_framework_value::testing::with_effect(grant, work-1, &mut None, |effect| observe(|| inverse_row_step(&mut paged, &mut row, &mut output, effect)));
            assert_eq!(turn.result.unwrap().progress(), Default::default());
            assert_eq!((turn.work, actual), (0,0));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0,0));
            let mut denied = Vec::new();
            denied.push(RetainedCloneGrant { maximum_items: 0, ..grant });
            if demand.copy_bytes > 0 { denied.push(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes-1, ..grant }); }
            if demand.capacity_bytes > 0 { denied.push(RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes-1, ..grant }); }
            if demand.release_bytes > 0 { denied.push(RetainedCloneGrant { maximum_release_bytes: demand.release_bytes-1, ..grant }); }
            if demand.depth > 0 { denied.push(RetainedCloneGrant { maximum_depth: demand.depth-1, ..grant }); }
            for grant in denied {
                let (turn, heap) = observe(|| invoked(grant, |effect| inverse_row_step(&mut paged, &mut row, &mut output, effect)));
                assert_eq!(turn.result.unwrap().progress(), Default::default());
                assert_eq!(turn.work, 0);
                assert_eq!((heap.requested_bytes, heap.released_bytes), (0,0));
            }
            let (turn, heap) = observe(|| invoked(grant, |effect| inverse_row_step(&mut paged, &mut row, &mut output, effect)));
            let progress = turn.result.unwrap().progress();
            assert!(progress.fits(grant));
            assert_eq!(turn.work, u128::from(work));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        }
        seen.push("complete");
        assert_eq!(seen.first(), Some(&"pop"));
        assert_eq!(seen.get(1), Some(&"vector"));
        assert_eq!(seen.last(), Some(&"complete"));
        assert!(seen[2..seen.len()-1].iter().all(|phase| *phase == "release"));
        assert!(paged.terminal_is_empty());
        assert!(row.is_none());
        assert_eq!(output, Some(vec![value]));
    }
}

#[test]
fn one_inverse_row_rejects_missing_or_duplicated_original_custody() {
    let empty = PagedList::<u8, {usize::MAX}>::default();
    assert!(inverse_row_demand(&empty, &None, &None).is_err());
    let two = PagedList::<u8, {usize::MAX}>::from(vec![1,2]);
    assert!(inverse_row_demand(&two, &None, &None).is_err());
    let one = PagedList::<u8, {usize::MAX}>::from(vec![1]);
    assert!(inverse_row_demand(&one, &Some(2), &None).is_err());
    assert!(inverse_row_demand(&empty, &Some(1), &Some(vec![2])).is_err());
}
