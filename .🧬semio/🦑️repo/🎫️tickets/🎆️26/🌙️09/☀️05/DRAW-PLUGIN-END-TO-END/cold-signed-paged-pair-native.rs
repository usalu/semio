#[test]
fn cold_signed_paged_pair_verifies_original_commitments_and_retires() {
 use crate::cold_signed_pages::SignedPagedPair;
 use semio_framework::kernel::{ActorInstanceLifetime,ColdDocumentPairHeader,ColdDocumentPairPage,ColdDocumentPairFrontier,COLD_PAIR_PAGE_MAXIMUM_BYTES};
 use semio_framework_value::{ByteReadSource,RetainedCloneGrant};
 let pack:Vec<u8>=(0..1_200_003usize).map(|i|((i.wrapping_mul(37)+11)%251) as u8).collect();
 let spr:Vec<u8>=(0..70_001usize).map(|i|((i.wrapping_mul(19)+7)%251) as u8).collect();
 let mut input=pack.clone();input.extend_from_slice(&spr);
 let pack_hash=semio_framework_hash::Sha256::digest(&pack);let spr_hash=semio_framework_hash::Sha256::digest(&spr);let combined=semio_framework_hash::Sha256::digest(&input);
 let oracle:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var("COLD_AUTHORITY_ORACLE").unwrap()).unwrap()).unwrap();
 let hex=|bytes:[u8;32]|bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
 assert_eq!(hex(pack_hash),oracle["large_pack"].as_str().unwrap());assert_eq!(hex(spr_hash),oracle["large_spr"].as_str().unwrap());assert_eq!(hex(combined),oracle["large_pair"].as_str().unwrap());
 let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
 let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:pack_hash,spr_sha256:spr_hash,aggregate_sha256:combined,pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:input.len().div_ceil(COLD_PAIR_PAGE_MAXIMUM_BYTES) as u32};
 for mode in 0..6 {
  let mut held=header.clone();if mode==3{held.pack_sha256[0]^=1}if mode==4{held.spr_sha256[0]^=1}if mode==5{held.aggregate_sha256[0]^=1}
  let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=fixture::OriginalFixtureCaller::admit().unwrap();
  caller.host_turn(|cx|{let denied=RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(SignedPagedPair::new(&held,cx)?.is_none());Ok(())})}).unwrap();
  let mut owner=caller.host_turn(|cx|SignedPagedPair::new(&held,cx)).unwrap().unwrap();let mut first=true;
  loop {
   if owner.verified()||owner.refused(){break}
   if mode==1&&owner.accepted()>1_100_000 {assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.cancel(cx))).unwrap());break}
   let index=owner.page_index();let start=index as usize*COLD_PAIR_PAGE_MAXIMUM_BYTES;let end=(start+COLD_PAIR_PAGE_MAXIMUM_BYTES).min(input.len());
   let mut bytes=input[start..end].to_vec();if mode==2&&index==2{bytes[17]^=1}
   let page=ColdDocumentPairPage{header:held.clone(),page_index:index,bytes};
   if first {
    foreign.host_turn(|cx|{assert!(owner.step(&held,&page,cx).is_err());Ok(())}).unwrap();
    let mut wrong=page.clone();wrong.header.transfer_generation+=1;
    caller.host_turn(|cx|{assert!(owner.step(&held,&wrong,cx).is_err());Ok(())}).unwrap();
    let mut swapped=held.clone();swapped.baseline_frontier.document_id="other".into();let mut swapped_page=page.clone();swapped_page.header=swapped.clone();caller.host_turn(|cx|{assert!(owner.step(&swapped,&swapped_page,cx).is_err());Ok(())}).unwrap();
    caller.host_turn(|cx|{let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!owner.step(&held,&page,cx)?);Ok(())})}).unwrap();
    assert_eq!(owner.accepted(),0);
    for _ in 0..50 {if owner.accepted()>0{break}caller.host_turn(|cx|{let narrow=RetainedCloneGrant{maximum_copy_bytes:1024,..cx.retained_grant()};cx.with_retained_loan(narrow,|cx|{owner.step(&held,&page,cx)?;Ok(())})}).unwrap();}
    assert!(owner.accepted()>0,"bounded work must make progress under a narrow copy grant");first=false;
   }
   for _ in 0..10000 {
    if owner.page_index()!=index||owner.verified()||owner.refused(){break}
    caller.host_turn(|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(&held,&page,cx));assert!(heap.requested_bytes<=4096,"cold ingress performed a larger allocation");result?;Ok(())}).unwrap();
   }
   assert!(owner.page_index()!=index||owner.verified()||owner.refused());
  }
  assert_eq!(owner.verified(),mode==0);assert_eq!(owner.refused(),mode>=2);
  let mut admitted_pages=None;
  if mode==0 {
   caller.host_turn(|cx|{let pages=owner.pages(cx).unwrap();assert_eq!(pages.pack.byte_len(),pack.len());assert_eq!(pages.spr.byte_len(),spr.len());
    let mut buf=[0u8;4096];let mut at=0;while at<pack.len(){let n=pages.pack.read_bytes(at,&mut buf);assert!(n>0);assert_eq!(&buf[..n],&pack[at..at+n]);at+=n;}
    let mut at=0;while at<spr.len(){let n=pages.spr.read_bytes(at,&mut buf);assert!(n>0);assert_eq!(&buf[..n],&spr[at..at+n]);at+=n;}Ok(())
   }).unwrap();
   let mut frame=crate::cold_paged_frame::ColdPagedFrame::new(pack.len(),spr.len()).unwrap();
   for _ in 0..10000 {if caller.host_turn(|cx|{let pages=owner.pages(cx).unwrap();frame.hash_step(&pages.pack,&pages.spr,cx)}).unwrap(){break}}
   let framed=caller.host_turn(|cx|Ok(frame.digest(cx).unwrap())).unwrap();assert_eq!(hex(framed),oracle["large_archive"].as_str().unwrap());
   use semio_os_channel_archive_ingress::{PagedDocumentArchiveIngress,DocumentArchiveIngressSeal,DocumentArchiveIngressLimits};
   let mut receiver=PagedDocumentArchiveIngress::new(DocumentArchiveIngressSeal{bytes:frame.len(),sha256:framed},DocumentArchiveIngressLimits{archive_bytes:frame.len(),pack_bytes:pack.len(),spr_bytes:spr.len()}).unwrap();
   for _ in 0..20000 {if receiver.ready(){break}let offset=receiver.accepted();let count=(frame.len()-offset).min(4096);
    caller.host_turn(|cx|{let pages=owner.pages(cx).unwrap();let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<_,semio_framework_value::ValueError>{
     if !effect.performed(count as u64)?{return Err(semio_framework_value::ValueError::invariant("signed frame lacks copy work"))}
     let mut scratch=[0u8;4096];let n=frame.read_at(&pages.pack,&pages.spr,offset,&mut scratch[..count])?;if n!=count{return Err(semio_framework_value::ValueError::invariant("signed frame frontier changed"))}
     Ok(if n==0{receiver.finish(effect)}else{receiver.step(offset,&scratch[..n],effect)})
    })? else{return Ok(())};cx.consume_work(work);cx.consume_retained(result?.result.expect("signed paged replay"))?;Ok(())}).unwrap();
   }
   assert!(receiver.ready());caller.host_turn(|cx|{let grant=cx.retained_grant();let(result,work)=cx.with_original_source_effect(grant,|_,effect|receiver.take_verified(effect))?.unwrap();cx.consume_work(work);let(parent,progress)=result?.unwrap();cx.consume_retained(progress)?;admitted_pages=Some(parent.into_pages());Ok(())}).unwrap();
   assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|frame.close(cx))).unwrap());drop(receiver);
  } else {caller.host_turn(|cx|{assert!(owner.pages(cx).is_none());Ok(())}).unwrap();}
  caller.host_turn(|cx|{let denied=RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(owner.take(cx)?.is_none());Ok(())}))}).unwrap();
  let pages=caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.take(cx))).unwrap().unwrap();
  let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(pages);let mut turns=0;
  while !retire.terminal_is_empty(){turns+=1;assert!(turns<100_000);caller.host_turn(|cx|cx.with_original_retirement(|cx|{
   let grant=RetainedCloneGrant{maximum_copy_bytes:32768,maximum_release_bytes:1_048_576,..cx.retained_grant()};
   cx.with_retained_loan(grant,|cx|{let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retire.step(32768,effect))? else{return Ok(())};cx.consume_work(work);
    if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{let progress=result.result?.progress();assert!(progress.released_bytes<=1_048_576);cx.consume_retained(progress)?}Ok(())
   })
  })).unwrap();}
  if let Some(admitted)=admitted_pages {let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(admitted);let mut turns=0;
   while !close.terminal_is_empty(){turns+=1;assert!(turns<100_000);caller.host_turn(|cx|cx.with_original_retirement(|cx|{
    let grant=RetainedCloneGrant{maximum_copy_bytes:32768,maximum_release_bytes:1_048_576,..cx.retained_grant()};
    cx.with_retained_loan(grant,|cx|{let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|close.step(32768,effect))? else{return Ok(())};cx.consume_work(work);
     if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{let progress=result.result?.progress();assert!(progress.released_bytes<=1_048_576);cx.consume_retained(progress)?}Ok(())
    })
   })).unwrap();}
  }
  drop(owner);foreign.retire_host().unwrap();caller.retire_host().unwrap();
 }
}
