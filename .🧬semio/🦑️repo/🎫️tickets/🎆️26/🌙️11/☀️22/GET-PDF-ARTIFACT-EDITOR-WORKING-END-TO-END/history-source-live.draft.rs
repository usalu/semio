//! 🧪️ Draft native-progress module: a genuine Source hold forces optional batch fallback.
use super::{account, caller, close, measured, quantum};
use semio_framework_job::{OriginalJobDecodeOwner, OriginalJobFixtureCaller, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant as G, RetainedCloneProgress as P, ValueError};
use semio_framework_job_context_ledger::origin::OriginalReturnSourceInput as Input;
use semio_framework_job_return_budget::{OriginalReturnEscrowAmounts as A, OriginalReturnStockClaim,
    original_return_stock_claim_copy_bytes, original_return_stock_settlement_copy_bytes};

type Claim = OriginalReturnStockClaim<Input>;

fn free(cx: &StepContext<'_>) -> (G,u64) {
    cx.return_budget.as_ref().unwrap().get().remaining().unwrap()
}

fn hold_other_source_credit(
    caller:&mut OriginalJobFixtureCaller,
    decoder:&mut OriginalJobDecodeOwner,
    slot:&mut Box<Option<Claim>>,
    reserve:usize,
) -> A {
    let mut held=None;
    for _ in 0..64 {
        if held.is_some(){break}
        measured(caller,decoder,|cx|{
            let (available,_) = free(cx);
            let amount = available.maximum_copy_bytes.checked_sub(reserve).expect("fixture leaves Source credit for the single action");
            let wanted=A{items:1,copy_bytes:amount as u64,work:1,..Default::default()};
            let destination=slot.as_mut() as *mut Option<Claim> as usize;
            let extent=std::mem::size_of::<Option<Claim>>();
            let grant=cx.retained_grant();
            let turn=account(cx,|cx|cx.with_original_source_effect(grant,|cx,effect|->Result<Option<A>,ValueError>{
                if !effect.performed(1)?{return Ok(None)}
                let budget=cx.return_budget.as_mut().unwrap().get_mut();
                let Some(claim)=budget.claim_stock(destination,extent,1,wanted)? else{return Ok(None)};
                *slot.as_mut()=Some(claim);
                Ok(Some(wanted))
            }))?;
            let Some((result,performed))=turn else{return Ok(())};
            cx.consume_fuel(u64::try_from(performed).unwrap());
            if let Some(wanted)=result?{
                cx.consume_retained(P{copied_items:1,copied_bytes:original_return_stock_claim_copy_bytes::<Input>(),..Default::default()})?;
                held=Some(wanted);
            }
            Ok(())
        });
    }
    held.expect("the Source-qualified other owner must hold the real claim")
}

fn return_other_source_credit(
    caller:&mut OriginalJobFixtureCaller,
    decoder:&mut OriginalJobDecodeOwner,
    slot:&mut Box<Option<Claim>>,
    held:A,
) {
    let mut returned=false;
    for _ in 0..64 {
        if returned{break}
        measured(caller,decoder,|cx|{
            let grant=cx.retained_grant();
            let turn=account(cx,|cx|cx.with_original_source_effect(grant,|cx,effect|->Result<Option<usize>,ValueError>{
                if !effect.performed(1)?{return Ok(None)}
                let budget=cx.return_budget.as_mut().unwrap().get_mut();
                let local=budget.acknowledges_locally();
                let claim=slot.as_mut().as_mut().expect("stable original claim");
                let Some(mut witness)=budget.settle_stock(claim,A::default(),held)? else{return Ok(None)};
                budget.acknowledge_stock(claim,&mut witness)?;
                *slot.as_mut()=None;
                Ok(Some(original_return_stock_settlement_copy_bytes::<Input>(true,local)))
            }))?;
            let Some((result,performed))=turn else{return Ok(())};
            cx.consume_fuel(u64::try_from(performed).unwrap());
            if let Some(copy)=result?{
                cx.consume_retained(P{copied_items:1,copied_bytes:copy,..Default::default()})?;
                returned=true;
            }
            Ok(())
        });
    }
    assert!(returned && slot.is_none(),"the same Source claim must settle and acknowledge");
}

fn drive_one_or_batch(cx:&mut StepContext<'_>, batch:G, inner:G, action_count:&mut usize, used_batch:&mut bool)->Result<bool,OriginalTurnFailure>{
    let before=free(cx);
    let funded=cx.optional_native_receiving_funded(batch,2)?;
    assert_eq!(free(cx),before,"the optional preflight must not claim Source stock");
    let mut out=None;
    let opened=if funded {
        *used_batch=true;
        account(cx,|cx|cx.with_native_receiving_adaptive_exact_work(&mut out,(batch,4097),2,|native,_,units|{
            let child=units.saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK).min(4096);
            if child<8{return Ok(())}
            if let Some(result)=native.with_effect(inner,child,|_,effect|->Result<(),ValueError>{
                for _ in 0..8{if !effect.performed(1)?{return Err(ValueError::invariant("batch action was not funded"))}*action_count+=1}
                Ok(())
            })?{result?}
            Ok(())
        }))?
    } else {
        let quote=semio_framework_value::invocation_extent(inner,1)?;
        account(cx,|cx|cx.with_native_receiving_exact(&mut out,quote,|native,_|{
            if let Some(result)=native.with_effect(inner,1,|_,effect|->Result<(),ValueError>{
                if !effect.performed(1)?{return Err(ValueError::invariant("fallback action was not funded"))}
                *action_count+=1;Ok(())
            })?{result?}
            Ok(())
        }))?
    };
    if opened {
        let issued=cx.receiving_issued_grant().expect("opened Source scope");
        cx.consume_receiving_retained(issued,cx.receiving_child_progress())?;
        let outcome=out.take().expect("Source outcome");
        assert!(!outcome.is_refused() && outcome.call.is_ok());
        account(cx,|_|drop(outcome));
    }
    Ok(opened)
}

#[test]
fn original_source_free_credit_selects_fallback_then_paid_batch(){
    let mut caller=caller();
    caller.bind_source_epoch(1);
    caller.retain_dispatch().unwrap();
    let mut decoder=caller.admitted_decoder();
    caller.birth_returns(quantum());
    let inner=G{maximum_items:1,maximum_copy_bytes:1,maximum_depth:1,..Default::default()};
    let batch_inner=G{maximum_copy_bytes:4096,..inner};
    let batch=semio_framework_value::invocation_extent(batch_inner,4096).unwrap().0;
    let (_,head_copy,_)=semio_framework_job::original_receiving_scope_headroom();
    let claim_copy=original_return_stock_claim_copy_bytes::<Input>();
    let settle_copy=original_return_stock_settlement_copy_bytes::<Input>(true,true);
    let reserve=head_copy+claim_copy+settle_copy+768;
    assert!(reserve<head_copy+batch.maximum_copy_bytes,"fixture needs a strict single-action/batch gap");
    let mut slot:Box<Option<Claim>>=Box::new(None);
    let held=hold_other_source_credit(&mut caller,&mut decoder,&mut slot,reserve);
    let mut fallback=0;let mut selected_batch=false;let mut source=None;
    for _ in 0..64 {
        if fallback>0{break}
        measured(&mut caller,&mut decoder,|cx|{
            source=Some(cx.original_source_turn_identity());
            let (available,_) = free(cx);
            let (total,_) = cx.return_budget.as_ref().unwrap().get().total_stock()?;
            let one=semio_framework_value::invocation_extent(inner,1)?.0;
            assert!(total.maximum_copy_bytes>=batch.maximum_copy_bytes+head_copy,"total Source stock must cover the batch");
            assert!(available.maximum_copy_bytes>=one.maximum_copy_bytes+head_copy,"currently free Source stock must cover one action");
            assert!(available.maximum_copy_bytes<batch.maximum_copy_bytes+head_copy,"the held claim must make only the batch unaffordable");
            assert!(!cx.optional_native_receiving_funded(batch,2)?);
            drive_one_or_batch(cx,batch,inner,&mut fallback,&mut selected_batch)?;
            Ok(())
        });
    }
    assert_eq!(fallback,1);assert!(!selected_batch);
    return_other_source_credit(&mut caller,&mut decoder,&mut slot,held);
    let mut batched=0;let mut selected=false;
    for _ in 0..64 {
        if batched>=8{break}
        measured(&mut caller,&mut decoder,|cx|{
            assert_eq!(Some(cx.original_source_turn_identity()),source);
            assert!(cx.optional_native_receiving_funded(batch,2)?);
            drive_one_or_batch(cx,batch,batch_inner,&mut batched,&mut selected)?;
            Ok(())
        });
    }
    assert!(selected);assert_eq!(batched,8);
    drop(slot);
    close(caller,decoder);
}
