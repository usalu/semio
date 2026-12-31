//! 🎟️ The public media custody path returns its claimed queue through the original Source.
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use semio_plugin_decl_media::{ArtifactDownloadOutput,ArtifactOutputChunks,OriginalDownloadCustody};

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
            let chunks=ArtifactOutputChunks::new(8192);chunks.push(vec![1,2,3]).unwrap();chunks.push(vec![4,5]).unwrap();chunks.seal().unwrap();
            let output=ArtifactDownloadOutput::new("geometry.ifc","application/ifc",None,chunks).unwrap();
            release=ArtifactOutputChunks::original_birth_demands(8192).unwrap().capacity_bytes+5+output.filename.capacity()+output.mime_type.capacity();*actual=Some(release);
            semio_framework_value::RetainedWorkOutcome{result:Ok((output,RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<ArtifactDownloadOutput>(),retained_capacity_bytes:release,..Default::default()})),work:1}
        })).unwrap(){break}
    }
    assert!(download.is_some()&&!admission.settling()&&!admission.is_failed()&&release>3,"native birth did not settle on its original Source");
    for _ in 0..128{if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|cx.take_original_scope_stock(slot.as_mut().unwrap(),release)).unwrap(){break}}
    assert!(slot.as_ref().unwrap().has_resident_claim());
    let mut custody=None;for _ in 0..128{if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|OriginalDownloadCustody::admit(&mut download,&mut loan,&mut custody,cx)).unwrap(){break}}assert!(custody.is_some());
    for _ in 0..128{if caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|custody.as_mut().unwrap().attach_claim(&mut slot,release,cx)).unwrap(){break}}
    assert!(slot.is_none()&&custody.as_ref().unwrap().has_claim());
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
    custody.as_mut().unwrap().begin_close();for _ in 0..65536{if custody.as_ref().unwrap().terminal_is_empty(){break}caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|{let owner=custody.as_mut().unwrap();if owner.has_claim(){if !owner.claim_returned_to_scope(){owner.return_claim_to_source(cx)?;return Ok(())}if !wrong_serial_checked{let serial=cx.original_receiving_scope_serial().unwrap();assert_eq!(cx.with_original_retirement(|cx|cx.refund_original_receiving_scope(serial.wrapping_add(wrong_serial_delta))).is_err(),wrong_serial_refused);assert_eq!(cx.original_receiving_scope_serial(),Some(serial));wrong_serial_checked=true;return Ok(())}owner.retire_reserved_download(cx)?;return Ok(())}owner.close_step(cx)?;Ok(())}).unwrap();}
    assert!(wrong_serial_checked);
    assert!(custody.as_ref().unwrap().terminal_is_empty());drop(custody);
    for _ in 0..65536{if admission.terminal_is_empty(){break}caller.refreshed_turn_with_decoder(stock,&mut decoder,|cx|cx.with_original_retirement(|cx|admission.close_step(cx))).unwrap();}assert!(admission.terminal_is_empty());
    for _ in 0..65536{if decoder.terminal_is_empty(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}assert!(decoder.terminal_is_empty());caller.retire(stock);
}
