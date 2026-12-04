
#[cfg(test)] mod deletion_law {
 use super::*;
 fn check(s:&ArrayOverlapSweep, node:Option<usize>, low:Option<u32>, high:Option<u32>)->u32 {
  let Some(i)=node else{return 0};let n=&s.nodes[i];let key=n.bounds[1];
  assert!(low.is_none_or(|v|v<key)&&high.is_none_or(|v|key<v));
  let l=check(s,n.left,low,Some(key));let r=check(s,n.right,Some(key),high);
  assert!((l as i32-r as i32).abs()<=1);assert_eq!(n.height,1+l.max(r));n.height
 }
 #[test] fn randomized_expiry_preserves_avl_after_each_completed_edit(){
  let mut s=ArrayOverlapSweep::default();let mut seed=171u32;
  for i in 0..500 {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let first=(seed>>16)%300;
   seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let last=first+(seed>>16)%50;
   let b=[first,i*2,last,i*2];loop{match s.record_step(b,1).1{OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(d)=>{s.reserve(d).unwrap();},OverlapRecordStatus::Inserted=>break,_=>panic!("record")}}
  }
  let mut two=0;let mut turns=0;
  loop { if let Some(j)=&s.removal_job {if j.active && j.phase==1 && s.nodes[j.item].left.is_some() && s.nodes[j.item].right.is_some(){two+=1}}
   let (w,status)=s.advance(1); assert!(w<=1); turns+=1;assert!(turns<10_000_000);
   if s.removal_job.is_none() && s.active_job.is_none(){check(&s,s.active,None,None);}
   if status==OverlapStatus::Clear {break} assert_eq!(status,OverlapStatus::Pending);
  }
  assert!(two>0,"two-child removal was not exercised");
 }

 #[test] fn every_cut_releases_only_funded_buffers() {
  for cut in 0..500 {let mut s=ArrayOverlapSweep::default();for i in 0..32 {let b=[i%9,i*2,i%9+3,i*2];loop{match s.record_step(b,1).1{OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(d)=>{s.reserve(d).unwrap();},OverlapRecordStatus::Inserted=>break,_=>panic!("record")}}}
   for _ in 0..cut {if s.advance(1).1!=OverlapStatus::Pending{break}}
   while s.next_release_bytes()!=0 {let bytes=s.next_release_bytes();assert!(s.next_release_copy_bytes()>0);assert_eq!(s.release_storage(bytes-1),0);assert_eq!(s.next_release_bytes(),bytes);assert_eq!(s.release_storage(bytes),bytes);}
   assert_eq!(s.next_release_copy_bytes(),0);
  }
 }
}

#[cfg(test)] mod footprint_law {
 use super::*;
 fn nodes(s:&ArrayOverlapSweep)->Vec<([u32;4],Option<usize>,Option<usize>,u32)> {s.nodes.iter().map(|n|(n.bounds,n.left,n.right,n.height)).collect()}
 fn writes<T:PartialEq>(before:&[T],after:&[T])->usize {before.iter().zip(after).filter(|(a,b)|a!=b).count()+before.len().abs_diff(after.len())}
 #[test] fn one_step_never_exceeds_dynamic_copy_bound(){
  let mut s=ArrayOverlapSweep::default();let mut seed=187u32;let mut mxn=0;let mut mxh=0;
  for i in 0..300 {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let first=(seed>>16)%200;
   seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);let b=[first,i*2,first+(seed>>16)%30,i*2];
   loop {let n=nodes(&s);let h=s.expires.clone();let (work,status)=s.record_step(b,1);assert!(work<=1);
    mxn=mxn.max(writes(&n,&nodes(&s)));mxh=mxh.max(writes(&h,&s.expires));assert!(mxn<=8&&mxh<=2);
    match status {OverlapRecordStatus::Progress=>{},OverlapRecordStatus::NeedStorage(d)=>{s.reserve(d).unwrap();},OverlapRecordStatus::Inserted=>break,_=>panic!("record")}
   }
  }
  loop {let n=nodes(&s);let h=s.expires.clone();let (work,status)=s.advance(1);assert!(work<=1);
   mxn=mxn.max(writes(&n,&nodes(&s)));mxh=mxh.max(writes(&h,&s.expires));assert!(mxn<=8&&mxh<=2);
   if status==OverlapStatus::Clear{break} assert_eq!(status,OverlapStatus::Pending);
  }
  assert!(ArrayOverlapSweep::transition_copy_bound()>=mxn*std::mem::size_of::<Node>()+mxh*std::mem::size_of::<Reverse<(u32,usize)>>());
  println!("max distinct node writes {} heap writes {}",mxn,mxh);
 }
}
