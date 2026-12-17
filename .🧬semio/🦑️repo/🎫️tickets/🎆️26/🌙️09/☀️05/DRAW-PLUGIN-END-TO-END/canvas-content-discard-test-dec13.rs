#[test]
fn content_discard_preserves_both_prior_and_later_requests() {
 let mut requests=CanvasRasterRequests::new(4,1<<20);requests.collect("canvas","first","{{SMALL}}").unwrap();let key=requests.collect("canvas","bad","data:application/octet-stream;base64,AA==").unwrap();requests.collect("canvas","last","{{SMALL}}").unwrap();let mut child=FrameCanvasRasterConversion::new(requests,42);let mut target=input();
 for _ in 0..100000 {let mut marker=None;match effect::with_effect(grant(),1<<40,&mut marker,|e|child.step(&mut target,e)){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Fault(_,_)=>break,_=>panic!("expected content fault")}}
 assert_eq!(target.raster_producers.len(),1);assert_eq!(child.failure_kind(),Some(CanvasRasterFailureKind::Content));assert_eq!(child.failed_content_key(),Some(key.as_str()));assert!(!child.discarding_content());assert!(child.begin_discard_content());assert!(child.discarding_content());assert_eq!(child.failed_content_key(),None);
 for _ in 0..100000 {if !child.discarding_content(){break}let d=child.next_demand(&target,1<<20).unwrap().unwrap();let w=child.next_turn_work(1<<20).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let mut marker=None;let step=effect::with_effect(g,w,&mut marker,|e|child.discard_content_step(e));assert!(matches!(step,FrameCanvasRasterStep::Pending(_)));}assert!(!child.discarding_content());assert_eq!(child.failure_kind(),None);assert_eq!(target.raster_producers.len(),1);
 for _ in 0..100000 {let mut marker=None;match effect::with_effect(grant(),1<<40,&mut marker,|e|child.step(&mut target,e)){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Complete=>break,_=>panic!("resume failed")}}assert!(child.terminal_is_empty());assert_eq!(target.raster_producers.len(),2);close_input(&mut target);
}
#[test]
fn normal_close_supersedes_active_discard(){
 let mut requests=CanvasRasterRequests::new(2,1<<20);requests.collect("canvas","bad","data:application/octet-stream;base64,AA==").unwrap();requests.collect("canvas","last","{{SMALL}}").unwrap();let mut child=FrameCanvasRasterConversion::new(requests,42);let mut target=input();
 for _ in 0..10000 {let mut marker=None;match effect::with_effect(grant(),1<<40,&mut marker,|e|child.step(&mut target,e)){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Fault(_,_)=>break,_=>panic!("expected content fault")}}
 assert!(child.begin_discard_content());let mut marker=None;assert!(matches!(effect::with_effect(grant(),1<<40,&mut marker,|e|child.discard_content_step(e)),FrameCanvasRasterStep::Pending(_)));child.begin_close();close(&mut child);assert!(child.terminal_is_empty());assert_eq!(target.raster_producers.len(),0);close_input(&mut target);
}
#[test]
fn held_jpeg_admission_is_infrastructure_not_content(){
 let mut c=child("data:image/jpeg;base64,AAAA");let mut i=input();for _ in 0..10000{let mut marker=None;match effect::with_effect(grant(),1<<40,&mut marker,|e|c.step(&mut i,e)){FrameCanvasRasterStep::Pending(_)=>{},FrameCanvasRasterStep::Fault(_,_)=>break,_=>panic!("expected refusal")}}assert_eq!(c.failure_kind(),Some(CanvasRasterFailureKind::Infrastructure));assert_eq!(c.failed_content_key(),None);assert!(!c.begin_discard_content());close(&mut c);close_input(&mut i);
}
