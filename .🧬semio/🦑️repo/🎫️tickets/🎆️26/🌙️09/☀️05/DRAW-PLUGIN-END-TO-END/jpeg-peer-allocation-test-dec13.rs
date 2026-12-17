#[path="EFFECT_PATH"] mod effect;
use crate::{FAIL_SIZE,SEEN_SIZE};
use std::sync::atomic::Ordering;
use semio_framework_value::{retirement::{RetireOwned,controlled::ControlledRetirement},RetainedCloneGrant};
fn job()->JpegDecodeJob {let input=JpegDecodeInput{data:vec![255,216,255,217],max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut j=JpegDecodeJob::new(input).unwrap();j.phase="allocate";j.width=1;j.height=1;j.component_count=1;j.components[0].cols=1;j.components[0].rows=1;j}
fn grant(cap:usize)->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:cap,maximum_release_bytes:0,maximum_depth:1}}
fn retire<T:RetireOwned>(owner:&mut ControlledRetirement<T>){let mut turns=0;while !owner.terminal_is_empty(){let d=owner.next_demand(1<<20).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes.max(1<<20),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:1<<20,maximum_depth:d.depth};effect::with_effect(g,1<<20,&mut None,|e|{let _=owner.step(1<<20,e);});turns+=1;assert!(turns<100000)}}
#[test]
fn each_allocation_is_quoted_marked_and_refusable(){
 let mut owner=ControlledRetirement::new(job()).unwrap_or_else(|_|panic!("owner"));
 for (index,size) in [(0,256),(1,64),(2,4)] {
  let j=owner.original_mut().unwrap();assert_eq!(j.allocate_at,index.min(2));assert_eq!(j.next_capacity_byte_demand(),size);let mut marker=None;
  let t=effect::with_effect(grant(size-1),100,&mut marker,|e|j.advance_allocation(e));assert!(t.result.is_ok());assert_eq!(t.progress.copied_items,0);assert_eq!(marker,None);
  let mut occupied=Some(7);let t=effect::with_effect(grant(size),100,&mut occupied,|e|j.advance_allocation(e));assert_eq!(t.progress.copied_items,0);assert_eq!(occupied,Some(7));
  SEEN_SIZE.store(0,Ordering::SeqCst);let t=effect::with_effect(grant(size),100,&mut marker,|e|j.advance_allocation(e));assert!(t.result.is_ok());assert_eq!(t.actual,Some(size));assert_eq!(marker,Some(size));assert_eq!(t.progress.retained_capacity_bytes,size);assert_eq!(t.work,1);assert_eq!(SEEN_SIZE.load(Ordering::SeqCst),size);
 }
 assert_eq!(owner.original().unwrap().phase,"initialize");retire(&mut owner);
}
#[test]
fn every_owner_returns_failed_attempt(){
 for (index,size) in [(0,256),(1,64),(2,4)] {let mut j=job();j.allocate_at=index;let mut marker=None;let t=effect::with_effect(grant(size),100,&mut marker,|e|{FAIL_SIZE.store(size,Ordering::SeqCst);j.advance_allocation(e)});assert!(t.result.is_err());assert_eq!(t.actual,Some(0));assert_eq!(marker,Some(0));assert_eq!(t.progress.retained_capacity_bytes,0);assert_eq!(t.work,1);assert_eq!(j.allocate_at,index);assert_eq!(j.phase,"allocate");}
}
#[test]
fn ordinary_advance_respects_turns_and_decodes_sharp(){
 let bytes=include_bytes!("ORACLE_JPEG").to_vec();let expected=include_bytes!("ORACLE_RGBA");let input=JpegDecodeInput{data:bytes,max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let mut allocations=0;let mut workspace=0;assert_eq!(owner.original().unwrap().workspace_extent_demand(),None);
 for _ in 0..10000 {let j=owner.original_mut().unwrap();if j.progress().done{break}let cap=j.next_capacity_byte_demand();let output=j.phase=="allocate"&&j.allocate_at>=j.component_count*2;let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:cap,maximum_release_bytes:0,maximum_depth:1};let mut marker=None;let (_,r)=effect::with_effect(g,1<<20,&mut marker,|e|j.advance(e)).unwrap();assert!(r.fits(g));if let Some(bytes)=marker{assert_eq!(r.copied_items,1);assert_eq!(r.retained_capacity_bytes,bytes);if !output{workspace+=bytes}allocations+=1}}
 let j=owner.original_mut().unwrap();assert!(j.progress().done);let image=j.result().unwrap();assert_eq!((image.width,image.height),(16,8));let delta=image.pixels.iter().zip(expected).map(|(a,b)|a.abs_diff(*b)).max().unwrap();println!("Sharp maximum channel delta {delta}, allocations {allocations}");assert!(delta<=3);assert_eq!(image.pixels.len(),expected.len());assert_eq!(allocations,7);assert_eq!(j.workspace_extent_demand(),Some((16,8,workspace)));println!("quoted workspace {workspace}");
 let (image,_)=effect::with_effect(grant(0),4096,&mut None,|e|j.take_result(e)).unwrap().unwrap();let mut image=ControlledRetirement::new(image).unwrap_or_else(|_|panic!("image owner"));retire(&mut image);retire(&mut owner);
}

#[test]
fn invalid_and_occupied_owners_are_preserved(){
 for index in 0..3{let mut j=job();j.allocate_at=index;if index==0{j.components[0].coefficients=Vec::with_capacity(1)}else if index==1{j.components[0].samples=Vec::with_capacity(1)}else{j.image.pixels=Vec::with_capacity(1)}let mut marker=None;let t=effect::with_effect(grant(1024),100,&mut marker,|e|j.advance_allocation(e));assert!(t.result.is_err());assert_eq!(marker,None);assert_eq!(t.work,0);assert_eq!(j.allocate_at,index);}
 let mut j=job();j.components[0].cols=0;let mut marker=None;let t=effect::with_effect(grant(1024),100,&mut marker,|e|j.advance_allocation(e));assert!(t.result.is_err());assert_eq!(marker,None);assert_eq!(t.work,0);
}
