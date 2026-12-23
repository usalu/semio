//! 💓️ A command turn always moves or says what it waits for.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

#[test]
fn presence_construction_failure_is_taken_before_paid_retirement() {
    use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionStatus,OriginalJobDecodeOwner,admit_original_construction};
    use semio_framework_value::{RetainedWorkOutcome,ValueError,ValueRefusalKind};
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1691),Generation(1),stock,||Some(1),u64::MAX,1_000_000);
    caller.admit_return_table();
    let mut decoder=OriginalJobDecodeOwner::empty();
    for _ in 0..16{if caller.turn(stock,|cx|decoder.admit_step(cx)).unwrap(){break}}
    assert!(decoder.source_loan_admitted());
    let mut construction=OriginalConstructionAdmission::default();let mut output=None::<()>;
    caller.turn_with_decoder(stock,&mut decoder,|cx|{assert_eq!(admit_original_construction(cx,&mut output,&mut construction,OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|panic!("binding only"))?,OriginalConstructionStatus::Pending);Ok(())}).unwrap();
    for _ in 0..16{
        if caller.turn_with_decoder(stock,&mut decoder,|cx|Ok(admit_original_construction(cx,&mut output,&mut construction,OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"presence fixture failure")),work:1})?==OriginalConstructionStatus::Failed)).unwrap(){break}
    }
    assert!(construction.failure_untaken());
    let cursor=CommandPageCursor{owner:1,generation:1,command_index:0,command_count:1,instance:1,seq:1,kind:28,page_index:0,page_count:1,item_count:1,metadata:0};
    let mut owner=Some(CommandIngressOwner::Presence{cursor,publication_generation:1,pending_page:None,exchange:None,exchange_close:None,construction,construction_failure:None,construction_failure_close:None,closing:false,terminal:false,terminal_fault:None});
    for _ in 0..16{if matches!(owner,Some(CommandIngressOwner::Presence{construction_failure:Some(_),..})){break}caller.turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|retire_command_ingress(&mut owner,cx))).unwrap();}
    let Some(CommandIngressOwner::Presence{construction_failure:Some(failure),..})=owner.as_ref()else{panic!("construction cause must remain resident")};
    assert_eq!(failure.refusal().kind,ValueRefusalKind::InvalidValue);
    for _ in 0..256{if owner.is_none(){break}caller.turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|retire_command_ingress(&mut owner,cx))).unwrap();}
    assert!(owner.is_none());
    for _ in 0..256{if decoder.terminal_is_empty(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())})).unwrap();}
    assert!(decoder.terminal_is_empty());caller.retire(stock);
}

#[test]
fn pending_close_never_readmits_a_presence_page() {
    let cursor=CommandPageCursor{owner:1,generation:1,command_index:0,command_count:1,instance:1,seq:1,kind:28,page_index:0,page_count:1,item_count:1,metadata:0};
    assert!(presence_readmission_allowed(&CommandIngressStatus::Idle));
    assert!(!presence_readmission_allowed(&CommandIngressStatus::CommandPending(cursor)));
}

#[test]
fn presence_owners_close_after_paid_page_and_fault_release() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1690),Generation(1),stock,||Some(1),1_000_000,1_000_000);
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    let cursor=CommandPageCursor{owner:1,generation:1,command_index:0,command_count:1,instance:1,seq:1,kind:28,page_index:0,page_count:1,item_count:1,metadata:0};
    let page=FixedCommandPage::try_copy_from(b"neutral").unwrap();
    let fault=vec![7,8,9];let fault_address=fault.as_ptr();
    let mut pending=Some(CommandIngressOwner::Presence{cursor:cursor.clone(),publication_generation:1,pending_page:Some((cursor.clone(),page)),exchange:None,exchange_close:None,construction:Default::default(),construction_failure:None,construction_failure_close:None,closing:false,terminal:false,terminal_fault:Some(fault)});
    let mut presence=Some(CommandIngressOwner::Presence{cursor,publication_generation:1,pending_page:None,exchange:None,exchange_close:None,construction:Default::default(),construction_failure:None,construction_failure_close:None,closing:false,terminal:true,terminal_fault:Some(vec![1,2,3])});
    caller.cancel().cancel_now();
    caller.refreshed_turn(RetainedCloneGrant{maximum_release_bytes:0,..stock},|cx|{cx.bind_original_source_epoch(2)?;cx.acknowledge_return_rows_locally()?;cx.with_original_retirement(|cx|{retire_command_ingress(&mut pending,cx)?;retire_command_ingress(&mut presence,cx)})}).unwrap();
    assert!(pending.is_some()&&presence.is_some());
    for epoch in 3..80{
        if pending.is_none()&&presence.is_none(){break}
        if let Some(CommandIngressOwner::ClosingPresencePage{fault:Some(fault),..})=pending.as_ref(){assert_eq!(fault.as_ptr(),fault_address)}
        caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;cx.with_original_retirement(|cx|{retire_command_ingress(&mut pending,cx)?;retire_command_ingress(&mut presence,cx)})}).unwrap();
    }
    let closed=pending.is_none()&&presence.is_none();drop(pending);drop(presence);caller.retire(stock);
    assert!(closed,"presence page and terminal fault require paid retirement");
}

#[test]
fn actor_close_retires_partial_ingress_on_the_original_source() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1689),Generation(1),stock,||Some(1),1_000_000,1_000_000);
    let state=std::pin::pin!(ReactorTurnState::new());
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    caller.refreshed_turn(RetainedCloneGrant{maximum_items:2,..stock},|cx|{cx.bind_original_source_epoch(2)?;cx.acknowledge_return_rows_locally()?;let mut loan=state.as_ref().checkout(COMMAND_INGRESS_LIVE_SLOT)?;assert!(!loan.lend(cx)?);Ok(())}).unwrap();
    assert!(!state.as_ref().terminal_is_empty());caller.cancel().cancel_now();
    let mut closed=false;
    for epoch in 3..80{
        caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;closed=cx.with_original_retirement(|cx|close_all_command_ingress_step(state.as_ref(),cx))?;Ok(())}).unwrap();
        if closed{break}
    }
    assert!(closed&&state.as_ref().terminal_is_empty());caller.retire(stock);
}

#[test]
fn withdrawn_empty_page_keeps_the_partial_ingress_loan_until_close() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let small=RetainedCloneGrant{maximum_items:2,..stock};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1688),Generation(1),stock,||Some(1),1_000_000,1_000_000);
    let state=std::pin::pin!(ReactorTurnState::new());
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    caller.refreshed_turn(small,|cx|{cx.bind_original_source_epoch(2)?;cx.acknowledge_return_rows_locally()?;let mut loan=state.as_ref().checkout(COMMAND_INGRESS_LIVE_SLOT)?;assert!(!resume_lane(state.as_ref(),&mut loan,true,cx,|_,_|panic!("empty lane"))?);Ok(())}).unwrap();
    assert!(!state.as_ref().terminal_is_empty());
    for epoch in 3..10{
        caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;let mut loan=state.as_ref().checkout(COMMAND_INGRESS_LIVE_SLOT)?;assert!(!resume_lane(state.as_ref(),&mut loan,false,cx,|_,_|panic!("empty lane"))?);Ok(())}).unwrap();
    }
    assert!(!state.as_ref().terminal_is_empty());caller.cancel().cancel_now();
    for epoch in 10..90{
        if state.as_ref().terminal_is_empty(){break}
        caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;cx.with_original_retirement(|cx|state.as_ref().settle(COMMAND_INGRESS_LIVE_SLOT,cx)).map(|_|())}).unwrap();
    }
    assert!(state.as_ref().terminal_is_empty());caller.retire(stock);
}

#[test]
fn pinned_ingress_lane_resumes_partial_lend_with_one_source() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let small=RetainedCloneGrant{maximum_items:2,..stock};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1687),Generation(1),stock,||Some(1),1_000_000,1_000_000);
    let state=std::pin::pin!(ReactorTurnState::new());
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    let mut acquired=false;
    for epoch in 2..80 {
        caller.refreshed_turn(small,|cx|{
            cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;
            let mut loan=state.as_ref().checkout(COMMAND_INGRESS_LIVE_SLOT)?;
            acquired=loan.lend(cx)?;Ok(())
        }).unwrap();
        if acquired{break}
    }
    caller.cancel().cancel_now();
    for epoch in 80..160 {
        if state.as_ref().terminal_is_empty(){break}
        caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;cx.with_original_retirement(|cx|state.as_ref().settle(COMMAND_INGRESS_LIVE_SLOT,cx)).map(|_|())}).unwrap();
    }
    assert!(state.as_ref().terminal_is_empty());caller.retire(stock);
    assert!(acquired,"the same pinned donor must finish lending across Source turns");
}

#[test]
fn empty_ingress_eventually_lends_under_a_small_same_source_grant() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let small=RetainedCloneGrant{maximum_items:2,..stock};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1685),Generation(1),stock,||Some(1),1_000_000,1_000_000);
    let state=std::pin::pin!(ReactorTurnState::new());
    let mut born=false;
    for _ in 0..32 {
        caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();
        if born{break}
    }
    assert!(born);
    assert!(state.as_ref().terminal_is_empty());
    let mut acquired=false;
    for epoch in 2..80 {
        caller.refreshed_turn(small,|cx|{
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally()?;
            let mut loan=state.as_ref().checkout(COMMAND_INGRESS_LIVE_SLOT)?;
            acquired=resume_lane(state.as_ref(),&mut loan,true,cx,|_,_|panic!("empty lane has no Source owner"))?;
            Ok(())
        }).unwrap();
        if acquired{break}
    }
    caller.cancel().cancel_now();
    for epoch in 80..160 {
        if state.as_ref().terminal_is_empty(){break}
        caller.refreshed_turn(stock,|cx|{
            cx.bind_original_source_epoch(epoch)?;
            cx.acknowledge_return_rows_locally()?;
            cx.with_original_retirement(|cx|state.as_ref().settle(COMMAND_INGRESS_LIVE_SLOT,cx)).map(|_|())
        }).unwrap();
    }
    assert!(state.as_ref().terminal_is_empty());
    caller.retire(stock);
    assert!(acquired,"the same Source must eventually acquire the empty command ingress lane");
}

#[test]
fn pageless_turns_never_cancel_a_partial_ingress_lend() {
    let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
    let small=RetainedCloneGrant{maximum_items:2,..stock};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(1686),Generation(1),stock,||Some(1),1_000_000,1_000_000);
    let state=std::pin::pin!(ReactorTurnState::new());
    let mut born=false;
    for _ in 0..32{caller.turn(OriginalJobFixtureCaller::table_birth(),|cx|{cx.bind_original_source_epoch(1)?;born=cx.admit_original_return_origin()?;Ok(())}).unwrap();if born{break}}
    assert!(born);
    let mut acquired=false;
    for epoch in 2..160 {
        let page=epoch%2==0;
        caller.refreshed_turn(small,|cx|{
            cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;
            let mut loan=state.as_ref().checkout(COMMAND_INGRESS_LIVE_SLOT)?;
            acquired=resume_lane(state.as_ref(),&mut loan,page,cx,|_,_|panic!("empty lane has no Source owner"))?;Ok(())
        }).unwrap();
        if acquired{break}
    }
    caller.cancel().cancel_now();
    for epoch in 160..240 {
        if state.as_ref().terminal_is_empty(){break}
        caller.refreshed_turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;cx.acknowledge_return_rows_locally()?;cx.with_original_retirement(|cx|state.as_ref().settle(COMMAND_INGRESS_LIVE_SLOT,cx)).map(|_|())}).unwrap();
    }
    assert!(state.as_ref().terminal_is_empty());caller.retire(stock);
    assert!(acquired,"pageless turns must keep the partial lend instead of restarting it");
}
