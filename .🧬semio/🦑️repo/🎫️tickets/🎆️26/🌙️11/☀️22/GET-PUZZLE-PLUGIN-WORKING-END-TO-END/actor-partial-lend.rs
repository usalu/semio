//! 🎟️ Tests whether the reactor's settle-before-lend ordering can undo a partial loan.

#[path = "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/📦️return/🦀️.rs"]
mod actor_return;

use actor_return::OriginalActorReturnSlot;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
use semio_framework_value::RetainedCloneGrant;

fn clock()->Option<u64>{Some(1)}

#[test]
fn settle_before_every_partial_lend_restarts_its_preparation() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let small=RetainedCloneGrant{maximum_items:2,..stock};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1684),Generation(1),stock,clock,1_000_000,1_000_000);
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    let mut slot=Box::new(OriginalActorReturnSlot::<u64>::empty());let mut donor=Box::new(None);let mut acquired=false;
    for epoch in 2..80{caller.refreshed_turn(small,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally();if slot.settle_step(cx)?{slot.lend_step(&mut donor,&mut acquired,cx)?;}Ok(())}).unwrap();if acquired{break}}
    let repeated_without_lend=!acquired;
    if acquired{slot.return_owner(&mut donor).unwrap();}
    caller.cancel().cancel_now();
    for epoch in 80..160{if slot.terminal_is_empty(){break}caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally();cx.with_original_retirement(|cx|slot.settle_step(cx)).map(|_|())}).unwrap();}
    assert!(slot.terminal_is_empty());drop(slot);caller.retire(stock);
    assert!(repeated_without_lend,"small-grant settle/lend unexpectedly completed");
}

#[test]
fn partial_lend_survives_when_settlement_is_not_restarted() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let small=RetainedCloneGrant{maximum_items:2,..stock};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1683),Generation(1),stock,clock,1_000_000,1_000_000);
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    let mut slot=Box::new(OriginalActorReturnSlot::<u64>::empty());
    let mut donor=Box::new(None);let mut acquired=false;
    for epoch in 2..80{caller.refreshed_turn(small,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally();slot.lend_step(&mut donor,&mut acquired,cx).map(|_|())}).unwrap();if acquired{break}}
    assert!(acquired,"the same pinned donor must finish a partial lend across turns");
    *donor=Some(7);slot.return_owner(&mut donor).unwrap();
    let mut settled=false;
    for epoch in 80..160{caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally();settled=slot.settle_step(cx)?;Ok(())}).unwrap();if settled{break}}
    assert!(settled);acquired=false;
    for epoch in 160..240{caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally();slot.lend_step(&mut donor,&mut acquired,cx).map(|_|())}).unwrap();if acquired{break}}
    assert!(acquired);assert_eq!(donor.take(),Some(7));slot.return_owner(&mut donor).unwrap();
    caller.cancel().cancel_now();
    for epoch in 240..320{if slot.terminal_is_empty(){break}caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally();cx.with_original_retirement(|cx|slot.settle_step(cx)).map(|_|())}).unwrap();}
    assert!(slot.terminal_is_empty());drop(slot);caller.retire(stock);
}
