//! 🎟️ Exercises the actual written actor return and its final fresh metadata payment.

extern crate self as semio_framework_job;

pub use semio_framework_job_context::{
    Generation, OperationId, OriginalCallerReturnPlace, OriginalSourceBinding, OriginalTurnFailure,
    StepContext,
};
pub use semio_framework_job_testing_caller::OriginalJobFixtureCaller;

#[path = "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/📦️return/🦀️.rs"]
mod actor_return;

use actor_return::OriginalActorReturnSlot;
use semio_framework_value::RetainedCloneGrant;

fn assert_phase(slot: &OriginalActorReturnSlot<u64>, phase: &str) {
    let row = include_str!("actor-return-phases.csv").lines().skip(1)
        .find(|row| row.split(',').next() == Some(phase)).unwrap();
    let mut fields = row.split(',').skip(1);
    assert_eq!(slot.return_is_pending(), fields.next() == Some("1"));
    assert_eq!(slot.donor_is_referenced(), fields.next() == Some("1"));
    assert!(fields.next().is_none());
}

#[test]
fn written_return_redeems_prepaid_witnesses_before_its_fresh_payment() {
    let stock = RetainedCloneGrant {
        maximum_items: 100_000,
        maximum_copy_bytes: 1 << 24,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 24,
        maximum_depth: 128,
    };
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(1686), Generation(1), stock, || Some(1), 1_000_000, 100_000,
    );
    let mut born = false;
    for _ in 0..32 {
        caller.turn(OriginalJobFixtureCaller::table_birth(), |cx| {
            cx.bind_original_source_epoch(1)?;
            born = cx.admit_original_return_origin()?;
            Ok(())
        }).unwrap();
        if born { break; }
    }
    assert!(born);

    let mut slot = Box::new(OriginalActorReturnSlot::<u64>::empty());
    assert_phase(&slot, "idle");
    let mut donor = Box::new(None);
    let mut acquired = false;
    for epoch in 2..40 {
        caller.refreshed_turn(stock, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally();
            slot.lend_step(&mut donor, &mut acquired, cx).map(|_| ())
        }).unwrap();
        if acquired { break; }
    }
    assert!(acquired);
    assert_phase(&slot, "borrowed");
    assert!(slot.donor_is_referenced());
    assert!(!slot.return_is_pending());
    *donor = Some(19);
    slot.return_owner(&mut donor).unwrap();
    assert_phase(&slot, "written");
    assert!(slot.return_is_pending());

    let withheld = RetainedCloneGrant { maximum_items: 0, ..stock };
    let mut prepaid_items = 0;
    let mut settled_without_fresh = false;
    for epoch in 40..56 {
        caller.refreshed_turn(stock, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally();
            cx.with_retained_loan(withheld, |cx| {
                let before = cx.retained_progress();
                let reserved_before = cx.reserved_return_progress();
                settled_without_fresh = slot.settle_step(cx)?;
                let after = cx.retained_progress();
                let reserved = cx.reserved_return_progress();
                let items = reserved.copied_items - reserved_before.copied_items;
                assert_eq!(after.copied_items - before.copied_items, items);
                assert_eq!(after.copied_bytes - before.copied_bytes, reserved.copied_bytes - reserved_before.copied_bytes);
                assert_eq!(after.retained_capacity_bytes, before.retained_capacity_bytes);
                assert_eq!(after.released_bytes, before.released_bytes);
                prepaid_items += items;
                Ok(())
            })
        }).unwrap();
        assert_eq!(slot.peek(), Some(&19));
        if settled_without_fresh { break; }
    }
    assert!(prepaid_items > 0, "prepaid witnesses are redeemed with no fresh item grant");

    if !settled_without_fresh { caller.refreshed_turn(stock, |cx| {
        cx.bind_original_source_epoch(56)?;
        cx.acknowledge_return_rows_locally();
        assert!(slot.settle_step(cx)?);
        Ok(())
    }).unwrap(); }
    assert_eq!(slot.peek(), Some(&19));
    assert_phase(&slot, "settled");
    assert!(!slot.return_is_pending());
    assert!(!slot.donor_is_referenced());

    acquired = false;
    for epoch in 57..80 {
        caller.refreshed_turn(stock, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally();
            slot.lend_step(&mut donor, &mut acquired, cx).map(|_| ())
        }).unwrap();
        if acquired { break; }
    }
    assert!(acquired);
    assert_eq!(donor.take(), Some(19));
    slot.return_owner(&mut donor).unwrap();
    assert!(slot.return_is_pending());
    let mut empty_settled = false;
    for epoch in 80..96 {
        caller.refreshed_turn(stock, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally();
            cx.with_retained_loan(withheld, |cx| {
                let before = cx.retained_progress();
                let reserved = cx.reserved_return_progress();
                empty_settled = slot.settle_step(cx)?;
                let after = cx.retained_progress();
                let paid = cx.reserved_return_progress();
                assert_eq!(after.copied_items - before.copied_items, paid.copied_items - reserved.copied_items);
                assert_eq!(after.copied_bytes - before.copied_bytes, paid.copied_bytes - reserved.copied_bytes);
                Ok(())
            })
        }).unwrap();
        if empty_settled { break; }
    }
    caller.cancel().cancel_now();
    for epoch in 96..160 {
        if slot.terminal_is_empty() { break; }
        caller.refreshed_turn(stock, |cx| {
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally();
            cx.with_original_retirement(|cx| slot.settle_step(cx)).map(|_| ())
        }).unwrap();
    }
    assert!(slot.terminal_is_empty());
    caller.retire(stock);
    assert!(settled_without_fresh, "written return must settle using its prepaid Source authority");
    assert!(empty_settled, "empty written return must settle using its prepaid Source authority");
}

#[test]
fn partial_lend_cancellation_settles_without_dangling_donor() {
    let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
    for items in [1, 2, 3, 4, 8] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1700 + items as u64), Generation(1), stock, || Some(1), 1_000_000, 100_000);
        let mut born = false;
        for _ in 0..32 {
            caller.turn(OriginalJobFixtureCaller::table_birth(), |cx| { cx.bind_original_source_epoch(1)?; born = cx.admit_original_return_origin()?; Ok(()) }).unwrap();
            if born { break; }
        }
        assert!(born);
        let mut slot = Box::new(OriginalActorReturnSlot::<u64>::empty());
        let mut donor = Box::new(None);
        let mut acquired = false;
        caller.refreshed_turn(RetainedCloneGrant { maximum_items: items, ..stock }, |cx| {
            cx.bind_original_source_epoch(2)?;
            cx.acknowledge_return_rows_locally();
            slot.lend_step(&mut donor, &mut acquired, cx).map(|_| ())
        }).unwrap();
        assert!(!acquired);
        assert!(!slot.return_is_pending());
        caller.cancel().cancel_now();
        for epoch in 3..100 {
            if slot.terminal_is_empty() { break; }
            caller.refreshed_turn(stock, |cx| {
                cx.bind_original_source_epoch(epoch)?;
                cx.acknowledge_return_rows_locally();
                cx.with_original_retirement(|cx| slot.settle_step(cx)).map(|_| ())
            }).unwrap();
        }
        assert!(slot.terminal_is_empty());
        assert!(!slot.donor_is_referenced());
        caller.retire(stock);
    }
}
