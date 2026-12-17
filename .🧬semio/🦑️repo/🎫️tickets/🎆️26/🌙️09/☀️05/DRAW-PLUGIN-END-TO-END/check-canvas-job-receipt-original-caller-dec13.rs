use semio_framework_job_context::{Generation, OperationId, OriginalRetainedReceipt, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use std::panic::{AssertUnwindSafe, catch_unwind};

const STOCK:RetainedCloneGrant=RetainedCloneGrant{
    maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128,
};
const RECEIPT:RetainedCloneProgress=RetainedCloneProgress{copied_items:1,copied_bytes:42,retained_capacity_bytes:0,released_bytes:0};

fn caller()->OriginalJobFixtureCaller{
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
    caller.retain_dispatch().unwrap();
    caller.birth_returns(STOCK);
    caller
}

#[test]
fn original_receipt_crosses_unwind_and_settles_once_on_the_real_source(){
    let mut caller=caller();
    let mut owner:Option<OriginalRetainedReceipt>=None;
    let before=catch_unwind(AssertUnwindSafe(||{
        let _=caller.turn(STOCK,|cx|->Result<(),semio_framework_job_context::OriginalTurnFailure>{
            assert!(cx.reserve_original_retained_receipt(&mut owner,STOCK)?);
            let input=std::hint::black_box([42u8;42]);
            let mut retained=[0u8;42];
            retained.copy_from_slice(&input);
            assert_eq!(std::hint::black_box(retained[41]),42);
            owner.as_mut().unwrap().record(RECEIPT)?;
            panic!("after renderer returned receipt");
        });
    }));
    assert!(before.is_err());
    let after=catch_unwind(AssertUnwindSafe(||{
        let _=caller.turn(STOCK,|cx|->Result<(),semio_framework_job_context::OriginalTurnFailure>{
            let received=cx.retained_progress();
            let source=cx.original_return_budget().unwrap().get().snapshot().spent;
            assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap())?);
            assert_eq!(cx.retained_progress(),received.checked_add(RECEIPT)?);
            assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,source.checked_add(RECEIPT)?);
            panic!("after paired ledger commit");
        });
    }));
    assert!(after.is_err());
    caller.turn(STOCK,|cx|{
        let received=cx.retained_progress();
        let source=cx.original_return_budget().unwrap().get().snapshot().spent;
        assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap())?);
        assert_eq!(cx.retained_progress(),received);
        assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,source);
        assert!(cx.close_original_retained_receipt(&mut owner)?);
        Ok(())
    }).unwrap();
    assert!(owner.is_none());
    caller.retire(STOCK);
}

#[test]
fn original_receipt_keeps_cancelled_unfilled_slot_until_paid_close(){
    let mut caller=caller();
    let mut owner=None;
    caller.turn(STOCK,|cx|Ok(cx.reserve_original_retained_receipt(&mut owner,STOCK)?)).unwrap();
    assert!(owner.is_some());
    caller.cancel().cancel_now();
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
    let closed=caller.turn(denied,|cx|cx.with_original_retirement(|cx|Ok(cx.close_original_retained_receipt(&mut owner)?))).unwrap();
    assert!(!closed&&owner.is_some());
    let closed=caller.turn(STOCK,|cx|cx.with_original_retirement(|cx|Ok(cx.close_original_retained_receipt(&mut owner)?))).unwrap();
    assert!(closed&&owner.is_none());
    caller.retire(STOCK);
}

thread_local! { static TICK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
fn observed_now()->Option<u64>{Some(TICK.with(std::cell::Cell::get))}

#[test]
fn recorded_receipt_settles_after_cancel_and_expired_deadline_under_retirement(){
    TICK.with(|tick|tick.set(0));
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,observed_now,2000,1<<22);
    caller.retain_dispatch().unwrap();
    caller.birth_returns(STOCK);
    let mut owner=None;
    caller.turn(STOCK,|cx|{
        assert!(cx.reserve_original_retained_receipt(&mut owner,STOCK)?);
        owner.as_mut().unwrap().record(RECEIPT)?;
        Ok(())
    }).unwrap();
    caller.cancel().cancel_now();
    TICK.with(|tick|tick.set(10_000));
    caller.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        let received=cx.retained_progress();
        let source=cx.original_return_budget().unwrap().get().snapshot().spent;
        assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap())?);
        assert_eq!(cx.retained_progress(),received.checked_add(RECEIPT)?);
        assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,source.checked_add(RECEIPT)?);
        assert!(cx.close_original_retained_receipt(&mut owner)?);
        Ok(())
    })).unwrap();
    assert!(owner.is_none());
    TICK.with(|tick|tick.set(0));
    caller.retire(STOCK);
}
