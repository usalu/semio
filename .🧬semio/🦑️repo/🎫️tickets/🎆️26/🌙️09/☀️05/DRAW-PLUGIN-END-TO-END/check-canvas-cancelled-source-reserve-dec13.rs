use semio_framework_job_context::{Generation, OperationId, OriginalCancelledSourceReserve, OriginalTurnFailure, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;

const STOCK:RetainedCloneGrant=RetainedCloneGrant {
    maximum_items:65536, maximum_copy_bytes:1<<24, maximum_capacity_bytes:1<<24,
    maximum_release_bytes:1<<24, maximum_depth:128,
};
const FLOOR:RetainedCloneGrant=RetainedCloneGrant {
    maximum_items:64, maximum_copy_bytes:1<<20, maximum_capacity_bytes:0,
    maximum_release_bytes:4096, maximum_depth:4,
};
const WORK:u64=128;

fn caller()->OriginalJobFixtureCaller {
    let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
    job.retain_dispatch().unwrap();
    job.birth_returns(STOCK);
    job
}

fn admit(job:&mut OriginalJobFixtureCaller,slot:&mut Option<OriginalCancelledSourceReserve>) {
    for _ in 0..32 {
        if job.turn(STOCK,|cx|cx.reserve_cancelled_source_retirement(slot,FLOOR,WORK)).unwrap() {
            return;
        }
    }
    panic!("retirement reserve never admitted");
}

#[test]
fn cancelled_source_holds_exact_stock_until_original_retirement() {
    let mut job=caller();
    let mut foreign=caller();
    let mut slot=None;
    let denied=RetainedCloneGrant { maximum_copy_bytes:0,..STOCK };
    let before=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();
    assert!(!job.turn(denied,|cx|cx.reserve_cancelled_source_retirement(&mut slot,FLOOR,WORK)).unwrap());
    assert!(slot.is_none());
    admit(&mut job,&mut slot);
    let funded=job.turn(STOCK,|cx|{
        let budget=cx.original_return_budget().unwrap().get();
        let held=budget.snapshot();
        assert_eq!(held.held_items,before.held_items+FLOOR.maximum_items+1);
        assert!(held.held_copy_bytes>before.held_copy_bytes+FLOOR.maximum_copy_bytes);
        assert_eq!(held.held_release_bytes,before.held_release_bytes+FLOOR.maximum_release_bytes);
        assert_eq!(held.held_fuel,before.held_fuel+WORK+1);
        let free=cx.retained_grant().maximum_copy_bytes;
        assert!(cx.charge_retained_item(free-(1<<16),0,0)?);
        assert!(!cx.charge_retained_item(FLOOR.maximum_copy_bytes,0,0)?);
        Ok(held)
    }).unwrap();
    assert!(foreign.turn(STOCK,|cx|Ok(cx.reserve_cancelled_source_retirement(&mut slot,FLOOR,WORK).is_err())).unwrap());
    assert!(!job.turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.release_cancelled_source_retirement(&mut slot))).unwrap());

    job.cancel().cancel_now();
    assert!(!job.turn(STOCK,|cx|cx.release_cancelled_source_retirement(&mut slot)).unwrap());
    let mut moved=slot.take();
    assert!(job.turn(STOCK,|cx|cx.with_original_retirement(|cx|Ok(cx.release_cancelled_source_retirement(&mut moved).is_err()))).unwrap());
    slot=moved;
    job.turn(denied,|cx|cx.with_original_retirement(|cx|{
        let before=cx.original_return_budget().unwrap().get().snapshot();
        let observed=cx.retained_progress();
        assert!(cx.release_cancelled_source_retirement(&mut slot)?);
        let after=cx.original_return_budget().unwrap().get().snapshot();
        let control=funded.held_copy_bytes-FLOOR.maximum_copy_bytes;
        let posted=RetainedCloneProgress { copied_items:1,copied_bytes:control,..Default::default() };
        assert_eq!(after.spent,before.spent.checked_add(posted)?);
        assert_eq!(after.work,before.work+1);
        assert_eq!(after.held_items,0);
        assert_eq!(after.held_copy_bytes,0);
        assert_eq!(after.held_release_bytes,0);
        assert_eq!(after.held_fuel,0);
        assert_eq!(cx.retained_progress(),observed.checked_add(posted)?);
        println!("CANCEL_RESERVE_BALANCE {} {} {} {} {} {} {} {}",
            before.granted.maximum_copy_bytes, before.spent.copied_bytes, before.held_copy_bytes,
            after.spent.copied_bytes, after.held_copy_bytes, before.work, before.held_fuel, after.work);

        assert!(cx.release_cancelled_source_retirement(&mut slot)?);
        assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,after.spent);
        Ok(())
    })).unwrap();
    job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        assert!(cx.charge_retirement_retained_item(FLOOR.maximum_copy_bytes,0,FLOOR.maximum_release_bytes)?);
        Ok(())
    })).unwrap();
    assert!(slot.is_none());
    foreign.retire(STOCK);
    job.retire(STOCK);
}

#[test]
fn lifetime_misfit_refuses_without_minting_a_row() {
    let mut job=caller();
    let mut slot=None;
    job.turn(STOCK,|cx|->Result<(),OriginalTurnFailure>{
        let before=cx.original_return_budget().unwrap().get().snapshot();
        assert!(cx.reserve_cancelled_source_retirement(&mut slot,STOCK,WORK).is_err());
        let after=cx.original_return_budget().unwrap().get().snapshot();
        assert_eq!(before.held_copy_bytes,after.held_copy_bytes);
        assert_eq!(before.claims,after.claims);
        assert_eq!(before.spent,after.spent);
        Ok(())
    }).unwrap();
    assert!(slot.is_none());
    job.retire(STOCK);
}
