#[test]
fn cold_paged_archive_ingress_duplicate_cancel_and_retire() {
 use semio_os_channel_archive_ingress::{PagedDocumentArchiveIngress,DocumentArchiveIngressLimits,DocumentArchiveIngressSeal,DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES};
 use semio_framework_value::{ByteReadSource,RetainedCloneGrant};
 fn varint(out:&mut Vec<u8>,mut value:usize){while value>=128{out.push((value as u8&127)|128);value>>=7}out.push(value as u8)}
 let pack:Vec<u8>=(0..1_200_003usize).map(|i|((i.wrapping_mul(37)+11)%251) as u8).collect();
 let spr:Vec<u8>=(0..70_001usize).map(|i|((i.wrapping_mul(19)+7)%251) as u8).collect();
 let mut wire=vec![1];varint(&mut wire,pack.len());wire.extend_from_slice(&pack);varint(&mut wire,spr.len());wire.extend_from_slice(&spr);wire.push(0);
 let digest=semio_framework_hash::Sha256::digest(&wire);
 let oracle:serde_json::Value=serde_json::from_slice(&std::fs::read(std::env::var("COLD_AUTHORITY_ORACLE").unwrap()).unwrap()).unwrap();
 let actual=digest.iter().map(|b|format!("{b:02x}")).collect::<String>();assert_eq!(actual,oracle["large_archive"].as_str().unwrap());
 let seal=DocumentArchiveIngressSeal{bytes:wire.len(),sha256:digest};
 let limits=DocumentArchiveIngressLimits{archive_bytes:wire.len(),pack_bytes:pack.len(),spr_bytes:spr.len()};
 let mut source=PagedDocumentArchiveIngress::new(seal,limits).unwrap();
 let mut duplicate=PagedDocumentArchiveIngress::new(seal,limits).unwrap();
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
 for (index,cursor) in [&mut source,&mut duplicate].into_iter().enumerate() {
  for _ in 0..20000 {
   if cursor.ready(){break}
   if index==1 && cursor.accepted()>=1_100_000 {cursor.cancel();break}
   let offset=cursor.accepted();let end=(offset+DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES).min(wire.len());
   caller.host_turn(|cx|{let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_source_effect(grant,|_,effect|if offset==wire.len(){cursor.finish(effect)}else{cursor.step(offset,&wire[offset..end],effect)})? else{return Ok(())};
    cx.consume_work(work);cx.consume_retained(turn.result.expect("valid paged ingress"))?;Ok(())}).unwrap();
  }
  assert_eq!(cursor.ready(),index==0);assert!(cursor.accepted()>1_048_576);
 }
 let mut owners=Vec::new();
 caller.host_turn(|cx|{let grant=cx.retained_grant();let(result,work)=cx.with_original_source_effect(grant,|_,effect|source.take_verified(effect))?.unwrap();cx.consume_work(work);let(parent,progress)=result?.unwrap();cx.consume_retained(progress)?;owners.push(parent.into_pages());Ok(())}).unwrap();
 caller.host_turn(|cx|{let grant=cx.retained_grant();let(result,work)=cx.with_original_source_effect(grant,|_,effect|duplicate.take_unverified(effect))?.unwrap();cx.consume_work(work);let(pages,progress)=result?.unwrap();cx.consume_retained(progress)?;owners.push(pages);Ok(())}).unwrap();
 assert_eq!(owners.len(),2);
 for (index,pages) in owners.iter().enumerate() {
  let pack_len=pages.pack.byte_len();let spr_len=pages.spr.byte_len();
  if index==0 {assert_eq!(pack_len,pack.len());assert_eq!(spr_len,spr.len());} else {assert!(pack_len>1_048_576&&pack_len<pack.len());assert_eq!(spr_len,0);}
  let mut scratch=[0u8;4096];let mut offset=0;
  while offset<pack_len{let n=pages.pack.read_bytes(offset,&mut scratch);assert!(n>0);assert_eq!(&scratch[..n],&pack[offset..offset+n]);offset+=n;}
  let mut offset=0;while offset<spr_len{let n=pages.spr.read_bytes(offset,&mut scratch);assert!(n>0);assert_eq!(&scratch[..n],&spr[offset..offset+n]);offset+=n;}
 }
 {
  let source_pages=&owners[0];let mut frame=crate::cold_paged_frame::ColdPagedFrame::new(pack.len(),spr.len()).unwrap();
  let mut foreign=fixture::OriginalFixtureCaller::admit().unwrap();
  let mut cancelled=crate::cold_paged_frame::ColdPagedFrame::new(pack.len(),spr.len()).unwrap();
  assert!(!caller.host_turn(|cx|cancelled.hash_step(&source_pages.pack,&source_pages.spr,cx)).unwrap());
  assert!(!caller.host_turn(|cx|cancelled.hash_step(&source_pages.pack,&source_pages.spr,cx)).unwrap());
  foreign.host_turn(|cx|{assert!(cancelled.close(cx).is_err());Ok(())}).unwrap();
  caller.host_turn(|cx|{let denied=RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!cancelled.close(cx)?);Ok(())}))}).unwrap();
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|cancelled.close(cx))).unwrap());
  caller.host_turn(|cx|{assert!(cancelled.hash_step(&source_pages.pack,&source_pages.spr,cx).is_err());Ok(())}).unwrap();

  caller.host_turn(|cx|{let denied=RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!frame.hash_step(&source_pages.pack,&source_pages.spr,cx)?);Ok(())})}).unwrap();
  assert!(!caller.host_turn(|cx|frame.hash_step(&source_pages.pack,&source_pages.spr,cx)).unwrap());
  foreign.host_turn(|cx|{assert!(frame.hash_step(&source_pages.pack,&source_pages.spr,cx).is_err());Ok(())}).unwrap();
  for _ in 0..10000 {if caller.host_turn(|cx|frame.hash_step(&source_pages.pack,&source_pages.spr,cx)).unwrap(){break}}
  caller.host_turn(|cx|{assert_eq!(frame.digest(cx),Some(digest));Ok(())}).unwrap();
  assert_eq!(frame.len(),wire.len());
  let mut receiver=PagedDocumentArchiveIngress::new(seal,limits).unwrap();
  for _ in 0..20000 {if receiver.ready(){break}let offset=receiver.accepted();let count=(frame.len()-offset).min(4096);
   caller.host_turn(|cx|{let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<_,semio_framework_value::ValueError>{
    if !effect.performed(count as u64)? {return Err(semio_framework_value::ValueError::invariant("frame copy did not receive work"))}
    let mut scratch=[0u8;4096];let actual=frame.read_at(&source_pages.pack,&source_pages.spr,offset,&mut scratch[..count])?;
    if actual!=count{return Err(semio_framework_value::ValueError::invariant("frame copy changed frontier"))}
    Ok(if count==0{receiver.finish(effect)}else{receiver.step(offset,&scratch[..count],effect)})
   })? else{return Ok(())};cx.consume_work(work);cx.consume_retained(result?.result.expect("bounded frame ingress"))?;Ok(())}).unwrap();
  }
  assert!(receiver.ready());let mut third=None;
  caller.host_turn(|cx|{let grant=cx.retained_grant();let(result,work)=cx.with_original_source_effect(grant,|_,effect|receiver.take_verified(effect))?.unwrap();cx.consume_work(work);let(parent,progress)=result?.unwrap();cx.consume_retained(progress)?;third=Some(parent.into_pages());Ok(())}).unwrap();
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|frame.close(cx))).unwrap());
  caller.host_turn(|cx|{assert!(frame.digest(cx).is_none());assert!(frame.hash_step(&source_pages.pack,&source_pages.spr,cx).is_err());Ok(())}).unwrap();
  foreign.retire_host().unwrap();drop(receiver);owners.push(third.unwrap());
 }
 for pages in owners {
  let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(pages);let mut turns=0;
  while !retired.terminal_is_empty() {turns+=1;assert!(turns<100_000);
   caller.host_turn(|cx|cx.with_original_retirement(|cx|{
    let grant=RetainedCloneGrant{maximum_copy_bytes:32768,maximum_release_bytes:1_048_576,..cx.retained_grant()};
    cx.with_retained_loan(grant,|cx|{let grant=cx.retained_grant();let Some((turn,work))=cx.with_original_effect(grant,|_,effect|retired.step(32768,effect))? else{return Ok(())};cx.consume_work(work);
     if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn {let progress=result.result?.progress();assert!(progress.released_bytes<=1_048_576);cx.consume_retained(progress)?}Ok(())
    })
   })).unwrap();
  }
 }
 drop(source);drop(duplicate);caller.retire_host().unwrap();
}
