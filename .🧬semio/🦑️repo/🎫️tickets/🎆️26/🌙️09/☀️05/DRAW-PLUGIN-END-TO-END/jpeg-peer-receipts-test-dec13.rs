#[test]
fn initialization_without_reserved_backing_refuses_before_mutation(){
 let mut owner=ControlledRetirement::new(job()).unwrap_or_else(|_|panic!("owner"));let j=owner.original_mut().unwrap();j.phase="initialize";let before=j.progress();let mut marker=None;let t=effect::with_effect(grant(0),1000,&mut marker,|e|j.advance_one(e));assert!(t.result.is_err());assert!(t.reconciled);assert_eq!(t.work,0);assert_eq!(t.progress.copied_items,0);assert_eq!(marker,None);assert_eq!(j.progress(),before);retire(&mut owner);
}
#[test]
fn late_entropy_failure_returns_receipt_then_retires(){
 let input=JpegDecodeInput{data:include_bytes!("ORACLE_JPEG").to_vec(),max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let mut found=false;
 for _ in 0..10000{let j=owner.original_mut().unwrap();assert!(!j.progress().done);let quote=j.next_work_demand();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:j.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};
  if j.phase=="entropy"&&j.blocks>0&&j.at+1<j.input.data.len(){j.input.data[j.at]=255;j.input.data[j.at+1]=217;j.bit_count=0;let at=j.at;let mut marker=None;let t=effect::with_effect(g,quote,&mut marker,|e|j.advance_one(e));assert!(t.result.is_err());assert!(t.reconciled);assert!(j.at>at);assert_eq!(t.progress.copied_items,1);assert_eq!(t.progress.copied_bytes,256);assert_eq!(t.progress.retained_capacity_bytes,0);assert_eq!(t.actual,None);assert_eq!(t.work,quote as u128);assert_eq!(marker,None);found=true;break}
  let t=effect::with_effect(g,quote,&mut None,|e|j.advance_one(e));assert!(t.result.is_ok());assert!(t.reconciled);
 }assert!(found);retire(&mut owner);
}
