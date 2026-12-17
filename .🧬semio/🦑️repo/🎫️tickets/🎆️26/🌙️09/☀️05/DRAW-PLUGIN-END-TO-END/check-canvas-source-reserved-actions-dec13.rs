use semio_framework_job_context::{Generation, OperationId, OriginalSourceRetirementReserve, OriginalTurnFailure, RetainedCloneGrant, RetainedCloneProgress};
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

fn admit(job:&mut OriginalJobFixtureCaller,slot:&mut Option<OriginalSourceRetirementReserve>) {
    for _ in 0..32 {
        if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(slot,FLOOR,WORK)).unwrap() {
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
    assert!(!job.turn(denied,|cx|cx.reserve_original_source_retirement(&mut slot,FLOOR,WORK)).unwrap());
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
    assert!(foreign.turn(STOCK,|cx|Ok(cx.reserve_original_source_retirement(&mut slot,FLOOR,WORK).is_err())).unwrap());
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
        assert!(cx.reserve_original_source_retirement(&mut slot,STOCK,WORK).is_err());
        let after=cx.original_return_budget().unwrap().get().snapshot();
        assert_eq!(before.held_copy_bytes,after.held_copy_bytes);
        assert_eq!(before.claims,after.claims);
        assert_eq!(before.spent,after.spent);
        Ok(())
    }).unwrap();
    assert!(slot.is_none());
    job.retire(STOCK);
}

#[test]
fn original_reserve_pays_real_child_retirement_before_cancelling_the_source() {
    use semio_framework_job_context::{InteractiveJobCloseStep,RetainedCloneStep};
    let mut job=caller();
    let mut slot=None;
    admit(&mut job,&mut slot);
    let mut child=job.turn(STOCK,|cx|{
        assert!(cx.charge_retained_item(32,32,0)?);
        Ok(Some(Box::new([42u8;32])))
    }).unwrap();
    let quote=RetainedCloneGrant {
        maximum_items:1, maximum_copy_bytes:1<<16, maximum_release_bytes:32, maximum_depth:1,
        ..Default::default()
    };
    job.turn(STOCK,|cx|{
        let free=cx.retained_grant().maximum_copy_bytes;
        assert!(cx.charge_retained_item(free-(1<<13),0,0)?);
        let fresh_work=cx.fuel_remaining();
        assert!(fresh_work>1);
        assert!(cx.charge_work_units(fresh_work-1));
        Ok(())
    }).unwrap();
    assert!(!job.cancel().is_cancelled_now());
    let closed=job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        assert!(cx.retained_grant().maximum_copy_bytes<quote.maximum_copy_bytes);
        assert!(cx.fuel_remaining()<2);
        let source_before=cx.original_return_budget().unwrap().get().snapshot();
        let observer_before=cx.retained_progress();
        let result=cx.retire_from_original_source_reserve(&mut slot,quote,2,|effect|{
            assert_eq!(effect.grant(),quote);
            assert!(effect.performed(2)?);
            assert_eq!(child.take().unwrap()[31],42);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items:1,copied_bytes:32,released_bytes:32,..Default::default()
            }))
        })?;
        let InteractiveJobCloseStep::Pending { progress }=result else { panic!("expected receipt turn") };
        assert_eq!(progress.released_bytes,32);
        let source_after=cx.original_return_budget().unwrap().get().snapshot();
        assert_eq!(source_after.spent,source_before.spent.checked_add(progress)?);
        assert_eq!(source_after.work,source_before.work+3);
        assert_eq!(source_after.held_copy_bytes+progress.copied_bytes,source_before.held_copy_bytes);
        assert_eq!(cx.retained_progress(),observer_before.checked_add(progress)?);
        println!("PAID_RETIREMENT_BALANCE {} {} {} {} {} {}",
            source_before.held_copy_bytes,source_after.held_copy_bytes,
            source_before.spent.copied_bytes,source_after.spent.copied_bytes,
            source_before.work,source_after.work);
        Ok(result)
    })).unwrap();
    assert!(matches!(closed,InteractiveJobCloseStep::Pending{..}));
    assert!(child.is_none()&&!job.cancel().is_cancelled_now());
    job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        assert!(matches!(cx.retire_from_original_source_reserve(&mut slot,quote,2,|_|panic!("closed twice"))?,
            InteractiveJobCloseStep::Complete{..}));
        assert_eq!(cx.original_return_budget().unwrap().get().snapshot().held_copy_bytes,0);
        Ok(())
    })).unwrap();
    assert!(slot.is_none()&&!job.cancel().is_cancelled_now());
    job.retire(STOCK);
}

#[test]
fn original_reserved_retirement_posts_partial_failure_and_resumes_with_work() {
    use semio_framework_job_context::{InteractiveJobCloseStep,RetainedCloneStep};
    let mut job=caller();
    let mut slot=None;
    admit(&mut job,&mut slot);
    let mut child=job.turn(STOCK,|cx|{
        assert!(cx.charge_retained_item(64,64,0)?);
        Ok([Some(Box::new([1u8;32])),Some(Box::new([2u8;32]))])
    }).unwrap();
    let quote=RetainedCloneGrant {
        maximum_items:1, maximum_copy_bytes:128, maximum_release_bytes:32, maximum_depth:1,
        ..Default::default()
    };
    let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:32,released_bytes:32,..Default::default()};
    job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        let before=cx.retained_progress();
        let failed=cx.retire_from_original_source_reserve(&mut slot,quote,1,|effect|{
            assert!(effect.performed(1)?);
            drop(child[0].take().unwrap());
            Err(semio_framework_value::ValueError::invariant("fixture retirement failed after releasing first child")
                .with_retained_progress(receipt))
        }).unwrap_err();
        assert_eq!(failed.retained_progress().released_bytes,32);
        let after=cx.retained_progress();
        assert_eq!(after.released_bytes-before.released_bytes,32);
        cx.with_original_work_loan(0,u64::MAX,|cx|{
            let result=cx.retire_from_original_source_reserve(&mut slot,quote,1,|_|panic!("retired without work"))?;
            assert!(matches!(result,InteractiveJobCloseStep::Pending{progress} if progress==Default::default()));
            Ok(())
        })?;
        assert_eq!(cx.retained_progress(),after);
        Ok(())
    })).unwrap();
    job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        let result=cx.retire_from_original_source_reserve(&mut slot,quote,1,|effect|{
            assert!(effect.performed(1)?);
            assert_eq!(child[1].take().unwrap()[0],2);
            Ok(RetainedCloneStep::Complete(receipt))
        })?;
        assert!(matches!(result,InteractiveJobCloseStep::Pending{progress} if progress.released_bytes==32));
        Ok(())
    })).unwrap();
    job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        let result=cx.retire_from_original_source_reserve(&mut slot,quote,1,|_|panic!("closed twice"))?;
        assert!(matches!(result,InteractiveJobCloseStep::Complete{..}));
        Ok(())
    })).unwrap();
    assert!(child.iter().all(Option::is_none)&&slot.is_none());
    job.retire(STOCK);
}

#[test]
fn original_retirement_hold_follows_a_funded_same_source_handoff() {
    use semio_framework_job_context::{InteractiveJobCloseStep,RetainedCloneStep};
    let mut job=caller();
    let mut other=caller();
    let mut source=None;
    let mut destination=None;
    admit(&mut job,&mut source);
    let limited=RetainedCloneGrant { maximum_copy_bytes:0,..STOCK };
    let before=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();
    assert!(other.turn(STOCK,|cx|Ok(cx.transfer_original_source_retirement(&mut source,&mut destination).is_err())).unwrap());
    assert!(!job.turn(limited,|cx|cx.transfer_original_source_retirement(&mut source,&mut destination)).unwrap());
    assert!(source.is_some()&&destination.is_none());
    job.turn(STOCK,|cx|{
        let local=cx.retained_progress();
        assert!(cx.transfer_original_source_retirement(&mut source,&mut destination)?);
        let after=cx.original_return_budget().unwrap().get().snapshot();
        assert_eq!(before.held_copy_bytes,after.held_copy_bytes);
        assert_eq!(before.held_fuel,after.held_fuel);
        assert_eq!(before.claims,after.claims);
        assert!(cx.retained_progress().copied_bytes>local.copied_bytes);
        assert_eq!(after.work,before.work+1);
        Ok(())
    }).unwrap();
    assert!(source.is_none()&&destination.is_some());
    let quote=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:64, maximum_depth:1,..Default::default() };
    job.retirement_turn(STOCK,|cx|{
        let result=cx.retire_from_original_source_reserve(&mut destination,quote,2,|effect|{
            assert!(effect.performed(1)?);
            Ok(RetainedCloneStep::Complete(Default::default()))
        })?;
        assert!(matches!(result,InteractiveJobCloseStep::Pending{progress} if progress.copied_bytes>0));
        Ok(())
    }).unwrap();
    job.retirement_turn(STOCK,|cx|{
        let result=cx.retire_from_original_source_reserve(&mut destination,quote,2,|_|panic!("repeated retirement"))?;
        assert!(matches!(result,InteractiveJobCloseStep::Complete{..}));
        assert_eq!(cx.original_return_budget().unwrap().get().snapshot().held_copy_bytes,0);
        Ok(())
    }).unwrap();
    assert!(destination.is_none()&&!job.cancel().is_cancelled_now());
    other.retire(STOCK);
    job.retire(STOCK);
}
