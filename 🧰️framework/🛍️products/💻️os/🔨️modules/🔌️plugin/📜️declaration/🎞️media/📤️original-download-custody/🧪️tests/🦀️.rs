//! 🧪️ Native failure custody remains original through denial and paid retirement.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

#[test]
fn denied_native_failure_retirement_preserves_the_original_owner() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(fixture["denied"],"preserve");assert_eq!(fixture["funded"],"retire");assert_eq!(fixture["result"],"failure");
    let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<19,maximum_depth:4096};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(10399),Generation(1),stock,||Some(0),u64::MAX,1_000_000);
    let mut chunks=None;
    while chunks.is_none(){caller.turn(stock,|cx|crate::ArtifactOutputChunks::original_birth_admit(8192,&mut chunks,cx)).unwrap();}
    while !caller.turn(stock,|cx|chunks.as_ref().unwrap().seal_original(cx)).unwrap(){}
    let mut download=Some(ArtifactDownloadOutput::new("geometry.ifc","application/x-step",None,chunks.take().unwrap()).unwrap());
    let mut source=None;while source.is_none(){caller.turn(stock,|cx|cx.original_source_parent()?.admit_loan(&mut source,cx)).unwrap();}
    let mut custody=None;assert!(caller.turn(stock,|cx|OriginalDownloadCustody::admit(&mut download,&mut source,&mut custody,cx)).unwrap());
    let mut custody=custody.unwrap();
    assert!(caller.turn(stock,|cx|Ok(custody.prepare_claimed_page(cx).is_err())).unwrap());
    assert!(custody.physical.page.is_none()&&custody.physical.page_retirement.is_none());
    let original=custody.physical.download.as_ref().unwrap().original().unwrap().filename.as_ptr();
    assert!(caller.turn(stock,|cx|Ok(custody.admit_native_physical(cx).is_err())).unwrap());
    assert!(custody.native_physical.is_none()&&custody.native_identity.is_none());
    assert_eq!(custody.physical.download.as_ref().unwrap().original().unwrap().filename.as_ptr(),original);
    assert!(caller.turn(stock,|cx|Ok(custody.advance_claimed_payload(cx).is_err())).unwrap());
    assert!(custody.physical.payload.is_none()&&custody.physical.payload_cursor==0);
    static RETURNS:semio_framework_job::OriginalJobPageReturnRegistry<1>=semio_framework_job::OriginalJobPageReturnRegistry::new();
    let mut reservation=None;
    for _ in 0..64{
        if caller.turn(stock,|cx|{
            let work=cx.original_source_parent()?.loan_admission_work_demand()?+1;
            cx.with_original_work_loan(work,cx.original_absolute_deadline_us(),|cx|RETURNS.reserve(&mut reservation,cx))
        }).unwrap(){break}
    }
    let mut reservation=reservation.expect("original registry reservation");
    let source_identity=caller.turn(stock,|cx|Ok(cx.original_source_parent()?.source_identity()?)).unwrap();
    let mut supplied=None;
    assert!(caller.turn(stock,|cx|Ok(custody.supply_claimed_payload(&RETURNS,&mut reservation,&mut supplied,cx).is_err())).unwrap());
    assert!(supplied.is_none()&&reservation.ready()&&RETURNS.retains_source(source_identity));
    drop(reservation);
    for _ in 0..65536{
        if !RETURNS.retains_source(source_identity){break}
        caller.turn(stock,|cx|RETURNS.close_returned_step(cx)).unwrap();
    }
    assert!(!RETURNS.retains_source(source_identity));

    custody.physical.native_failure=Some(NativeCloseFailure::from(ValueError::invariant("fixture native failure")));custody.physical.native_failed=true;
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
    assert!(!caller.turn(denied,|cx|custody.retire_native_failure(cx)).unwrap());
    assert!(custody.physical.native_failure.is_some()&&custody.physical.native_failure_retirement.is_none());
    for _ in 0..65536{if caller.turn(stock,|cx|custody.retire_native_failure(cx)).unwrap(){break}}
    assert!(custody.physical.native_failure.is_none()&&custody.physical.native_failure_retirement.is_none()&&custody.physical.native_failed);
    custody.physical.native_failed=false;custody.begin_close();
    for _ in 0..65536{if custody.terminal_is_empty(){break}caller.turn(stock,|cx|custody.close_step(cx)).unwrap();}
    assert!(custody.terminal_is_empty());drop(custody);caller.retire(stock);
}

struct NativeQuoteFixture { pending: bool }
impl semio_framework_job::OriginalNativeRetirement for NativeQuoteFixture {
    fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.pending{return Ok(true)}
        let demand=RetirementDemand{copy_bytes:7,depth:1,..Default::default()};
        if !cx.retained_work_can_enter(demand)||!cx.charge_work_unit(){return Ok(false)}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:7,..Default::default()})?;
        self.pending=false;Ok(true)
    }
    fn terminal_is_empty(&self)->bool{!self.pending}
}
#[test]
fn native_quote_borrows_the_actual_owned_recipient_without_transferring_it(){
    let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<19,maximum_depth:4096};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(10400),Generation(1),stock,||Some(0),u64::MAX,1_000_000);
    let mut source=None;
    while source.is_none(){caller.turn(stock,|cx|cx.original_source_parent()?.admit_loan(&mut source,cx)).unwrap();}
    let mut input=Some(NativeQuoteFixture{pending:true});let mut lease=None;
    for _ in 0..65536{if caller.turn(stock,|cx|cx.admit_original_native(&mut input,&mut lease)).unwrap(){break}}
    assert!(input.is_none());
    let mut lease=lease.expect("actual native recipient");
    let identity=lease.recipient_identity();
    let mut foreign=OriginalJobFixtureCaller::admit(OperationId(10401),Generation(1),stock,||Some(0),u64::MAX,1_000_000);
    let mut foreign_source=None;
    while foreign_source.is_none(){foreign.turn(stock,|cx|cx.original_source_parent()?.admit_loan(&mut foreign_source,cx)).unwrap();}
    assert!(foreign_source.as_ref().unwrap().native_recipient_retirement_demand::<NativeQuoteFixture>(identity,|_|Ok(Default::default())).is_err());
    for _ in 0..65536{
        if foreign_source.as_ref().unwrap().terminal_is_empty(){break}
        foreign.turn(stock,|cx|{foreign_source.as_mut().unwrap().close_step(cx.original_source_parent()?,cx)?;Ok(())}).unwrap();
    }
    assert!(foreign_source.as_ref().unwrap().terminal_is_empty());drop(foreign_source);foreign.retire(stock);
    assert_eq!(lease.inspect_native(|owner|semio_framework_value::RetirementDemand{copy_bytes:if owner.pending{7}else{0},depth:1,..Default::default()}).unwrap().unwrap().copy_bytes,7);
    assert!(caller.turn(stock,|cx|lease.with_native(cx,|owner,_|{assert!(owner.pending);Ok(())})).unwrap());
    drop(lease);
    for _ in 0..65536{
        let quote=source.as_ref().unwrap().native_recipient_retirement_demand::<NativeQuoteFixture>(identity,|owner|Ok(RetirementDemand{copy_bytes:if owner.pending{7}else{0},depth:usize::from(owner.pending),..Default::default()})).unwrap();
        assert!(quote.is_some(),"an uncontended Source projects its actual pending close");
        if caller.turn(stock,|cx|cx.close_original_native_recipient_step(identity)).unwrap(){break}
    }
    assert!(caller.turn(stock,|cx|Ok(cx.original_native_recipient_closed(identity)?.is_some())).unwrap());
    for _ in 0..65536{
        if source.as_ref().unwrap().terminal_is_empty(){break}
        caller.turn(stock,|cx|{source.as_mut().unwrap().close_step(cx.original_source_parent()?,cx)?;Ok(())}).unwrap();
    }
    assert!(source.as_ref().unwrap().terminal_is_empty());drop(source);
    caller.retire(stock);
}

#[test]
fn closing_custody_transfer_preserves_denial_and_runs_after_deadline() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CLOCK: AtomicU64 = AtomicU64::new(0);
    fn clock() -> Option<u64> { Some(CLOCK.load(Ordering::SeqCst)) }
    CLOCK.store(0, Ordering::SeqCst);
    let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<19,maximum_depth:4096};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(10402),Generation(1),stock,clock,100,1_000_000);
    let mut chunks=None;
    while chunks.is_none(){caller.turn(stock,|cx|crate::ArtifactOutputChunks::original_birth_admit(8192,&mut chunks,cx)).unwrap();}
    while !caller.turn(stock,|cx|chunks.as_ref().unwrap().seal_original(cx)).unwrap(){}
    let mut download=Some(ArtifactDownloadOutput::new("geometry.step","application/step",None,chunks.take().unwrap()).unwrap());
    let mut source=None;while source.is_none(){caller.turn(stock,|cx|cx.original_source_parent()?.admit_loan(&mut source,cx)).unwrap();}
    let mut held=None;
    assert!(caller.turn(stock,|cx|OriginalDownloadCustody::admit(&mut download,&mut source,&mut held,cx)).unwrap());
    let name=held.as_ref().unwrap().physical.download.as_ref().unwrap().original().unwrap().filename.as_ptr();
    held.as_mut().unwrap().begin_close();caller.cancel().cancel_now();CLOCK.store(100,Ordering::SeqCst);
    let mut output=None;let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
    assert!(!caller.turn(denied,|cx|cx.with_original_retirement(|cx|OriginalDownloadCustody::transfer(&mut held,&mut output,cx))).unwrap());
    assert!(output.is_none());assert_eq!(held.as_ref().unwrap().physical.download.as_ref().unwrap().original().unwrap().filename.as_ptr(),name);
    assert!(caller.turn(stock,|cx|cx.with_original_retirement(|cx|OriginalDownloadCustody::transfer(&mut held,&mut output,cx))).unwrap());
    assert!(held.is_none());assert_eq!(output.as_ref().unwrap().physical.download.as_ref().unwrap().original().unwrap().filename.as_ptr(),name);
    CLOCK.store(0,Ordering::SeqCst);let mut owner=output.take().unwrap();
    for _ in 0..65536{if owner.terminal_is_empty(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|owner.close_step(cx))).unwrap();}
    assert!(owner.terminal_is_empty());drop(owner);caller.retire(stock);
}

#[test]
fn claimed_page_ack_retries_the_exact_range_and_advances_once(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️page-ack.json")).unwrap();
    let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<19,maximum_depth:4096};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(10412),Generation(1),stock,||Some(0),u64::MAX,1_000_000);
    let mut physical=OriginalDownloadPhysical::empty();physical.page_ack=Some((0,3));
    assert!(caller.turn(stock,|cx|Ok(physical.acknowledge_page_step(1,3,cx).is_err())).unwrap());
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};assert!(!caller.turn(denied,|cx|physical.acknowledge_page_step(0,3,cx)).unwrap());
    assert_eq!(physical.page_ack,Some((0,3)));assert_eq!(physical.page_index,0);
    assert!(caller.turn(stock,|cx|physical.acknowledge_page_step(0,3,cx)).unwrap());
    assert_eq!(physical.page_offset,fixture["nextOffset"].as_u64().unwrap());assert_eq!(physical.page_index,1);assert!(physical.page_ack.is_none());
    assert!(caller.turn(stock,|cx|Ok(physical.acknowledge_page_step(0,3,cx).is_err())).unwrap());
    assert!(physical.terminal_is_empty());caller.retire(stock);
}

#[test]
fn claimed_original_queue_is_borrowed_acknowledged_and_closed_on_its_source(){
    use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,admit_original_construction_settled};
    use semio_framework_job::original_return_source::{OriginalSourceStockSlot,OriginalSourceStockSlotBirth};
    let law:serde_json::Value=serde_json::from_str(include_str!("scope-refund.json")).unwrap();
    let wrong_serial_delta = law["cases"][0]["serialDelta"].as_u64().unwrap();
    let wrong_serial_refused = law["cases"][0]["refused"].as_bool().unwrap();
    assert_eq!(law["cases"][1]["serialDelta"], 0);
    assert_eq!(law["cases"][1]["refused"], false);
    let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<19,maximum_depth:4096};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(10413),Generation(1),stock,||Some(0),u64::MAX,1_000_000);
    let mut decoder=caller.admitted_decoder();
    assert!(caller.turn_with_decoder(stock,&mut decoder,|cx|{let mut outcome=None;let ran=cx.with_native_receiving(&mut outcome,|_,_|Ok(()))?;cx.settle_receiving_scope()?;Ok(ran)}).unwrap());
    let mut birth=OriginalSourceStockSlotBirth::default();let mut slot:Option<OriginalSourceStockSlot>=None;
    for _ in 0..128{if slot.is_some(){break}caller.turn(stock,|cx|{let Some((turn,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|birth.advance(&mut slot,effect))? else{return Ok(())};cx.consume_work(work);cx.consume_retained(turn?.progress())?;Ok(())}).unwrap();}
    assert!(slot.is_some()&&birth.terminal_is_empty());
    let mut loan=None;for _ in 0..128{if loan.is_some(){break}caller.turn(stock,|cx|cx.original_source_parent()?.admit_loan(&mut loan,cx)).unwrap();}assert!(loan.is_some());
    let mut admission=OriginalConstructionAdmission::default();let mut download=None;let mut release=0usize;
    let demand=OriginalConstructionDemand{items:1,copy_bytes:std::mem::size_of::<ArtifactDownloadOutput>(),capacity_bytes:16384,release_bytes:16384,depth:4};
    for _ in 0..128{
        if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut download,demand,1,|_,actual|{
            let chunks=crate::ArtifactOutputChunks::new(8192);chunks.push(vec![1,2,3]).unwrap();chunks.push(vec![4,5]).unwrap();chunks.seal().unwrap();
            let output=ArtifactDownloadOutput::new("geometry.ifc","application/ifc",None,chunks).unwrap();
            let state=output.chunks.inner.state.try_lock().unwrap();
            let queue=state.chunks.table_capacity_bytes()+state.chunks.pages().iter().map(|page|page.capacity()*std::mem::size_of::<Option<Vec<u8>>>()+page.iter().flatten().map(Vec::capacity).sum::<usize>()).sum::<usize>();
            release=semio_framework_value::shared_retirement_allocation_bytes::<crate::ArtifactOutputChunksInner>()+queue+output.filename.capacity()+output.mime_type.capacity();drop(state);*actual=Some(release);
            semio_framework_value::RetainedWorkOutcome{result:Ok((output,RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<ArtifactDownloadOutput>(),retained_capacity_bytes:release,..Default::default()})),work:1}
        })).unwrap(){break}
    }
    assert!(download.is_some()&&!admission.settling()&&!admission.is_failed()&&release>3,"native birth did not settle on its original Source");
    for _ in 0..128{if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|cx.take_original_scope_stock(slot.as_mut().unwrap(),release)).unwrap(){break}}
    assert!(slot.as_ref().unwrap().has_resident_claim());
    let mut custody=None;for _ in 0..128{if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|OriginalDownloadCustody::admit(&mut download,&mut loan,&mut custody,cx)).unwrap(){break}}assert!(custody.is_some());
    for _ in 0..128{if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().attach_claim(&mut slot,release,cx)).unwrap(){break}}
    assert!(slot.is_none()&&custody.as_ref().unwrap().has_claim());
    let exclusive=caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().with_physical(cx,|physical,_|{let queue=&physical.download.as_ref().and_then(ControlledRetirement::original).unwrap().chunks;Ok(std::sync::Arc::strong_count(&queue.inner)==1&&std::sync::Arc::weak_count(&queue.inner)==0)})).unwrap();assert_eq!(exclusive,Some(true));
    let mut read=None;for _ in 0..128{read=caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().read_claimed_page(0,cx)).unwrap();if read.is_some(){break}}
    let (_,bytes,closed)=read.expect("claimed first page");assert_eq!(bytes.as_deref(),Some(&[1,2,3][..]));assert!(!closed);drop(bytes);
    assert!(caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|Ok(custody.as_mut().unwrap().acknowledge_claimed_page(0,2,cx).is_err())).unwrap());
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..stock};
    assert!(!caller.refreshed_turn_with_decoder(denied,&mut decoder,|cx|custody.as_mut().unwrap().acknowledge_claimed_page(0,3,cx)).unwrap());
    assert!(caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().acknowledge_claimed_page(0,3,cx)).unwrap());
    assert!(caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().acknowledge_claimed_page(0,3,cx)).unwrap());
    for (operation,generation) in [(10414,1),(10413,2)] {
        let mut foreign=OriginalJobFixtureCaller::admit(OperationId(operation),Generation(generation),stock,||Some(0),u64::MAX,1_000_000);
        assert!(foreign.turn(stock,|cx|Ok(custody.as_mut().unwrap().acknowledge_claimed_page(0,3,cx).is_err())).unwrap());
        foreign.retire(stock);
    }
    let mut second=None;for _ in 0..128{second=caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().read_claimed_page(3,cx)).unwrap();if second.is_some(){break}}
    assert!(matches!(second,Some((3,Some(ref bytes),false)) if bytes==&[4,5]));drop(second);
    assert!(caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().acknowledge_claimed_page(0,3,cx)).unwrap());
    let repeat=caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().read_claimed_page(3,cx)).unwrap();assert!(matches!(repeat,Some((3,Some(ref bytes),false)) if bytes==&[4,5]));drop(repeat);
    assert!(caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().acknowledge_claimed_page(3,2,cx)).unwrap());
    assert!(caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|Ok(custody.as_mut().unwrap().acknowledge_claimed_page(0,3,cx).is_err())).unwrap());
    let mut end=None;for _ in 0..128{end=caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().read_claimed_page(5,cx)).unwrap();if end.is_some(){break}}assert!(matches!(end,Some((5,None,true))));
    let mut wrong_serial_checked=false;
    custody.as_mut().unwrap().begin_close();for _ in 0..65536{if custody.as_ref().unwrap().terminal_is_empty(){break}caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|{let owner=custody.as_mut().unwrap();if owner.has_claim(){if owner.return_claim_to_source(cx)?{if !wrong_serial_checked{let serial=owner.scope_claim_serial.unwrap();assert_eq!(cx.with_original_retirement(|cx|cx.refund_original_receiving_scope(serial.wrapping_add(wrong_serial_delta))).is_err(),wrong_serial_refused);assert_eq!(cx.original_receiving_scope_serial(),Some(serial));wrong_serial_checked=true;}owner.retire_reserved_download(cx)?;}return Ok(())}owner.close_step(cx)?;Ok(())}).unwrap();}
    assert!(wrong_serial_checked);
    assert!(custody.as_ref().unwrap().terminal_is_empty());drop(custody);
    for _ in 0..65536{if admission.terminal_is_empty(){break}caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|admission.close_step(cx))).unwrap();}assert!(admission.terminal_is_empty());
    for _ in 0..65536{if decoder.terminal_is_empty(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}assert!(decoder.terminal_is_empty());caller.retire(stock);
}
