#[path="EFFECT_PATH"] mod effect;
use crate::{FAIL,SIZE};
use std::sync::atomic::Ordering;
fn job()->JpegDecodeJob { let input=JpegDecodeInput{data:vec![255,216,255,217],max_pixels:1,max_bytes:4,max_segments:1,max_working_bytes:256}; let mut job=JpegDecodeJob::new(input).unwrap();job.phase="allocate";job.width=1;job.height=1;job }
fn grant()->semio_framework_value::RetainedCloneGrant {semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4,maximum_release_bytes:0,maximum_depth:1}}
#[test]
fn allocation_marker_and_failures() {
 let mut j=job(); let mut marker=None;
 let g=grant();
 let t=effect::with_effect(semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:3,..g},100,&mut marker,|e|j.advance_output_allocation(e));assert!(t.result.is_ok());assert_eq!(t.progress.copied_items,0);assert_eq!(marker,None);assert_eq!(j.phase,"allocate");
 let mut occupied=Some(9);let t=effect::with_effect(g,100,&mut occupied,|e|j.advance_output_allocation(e));assert_eq!(t.progress.copied_items,0);assert_eq!(occupied,Some(9));
 SIZE.store(0,Ordering::SeqCst);
 let t=effect::with_effect(g,100,&mut marker,|e|j.advance_output_allocation(e));assert!(t.result.is_ok());assert_eq!(t.actual,Some(4));assert_eq!(marker,Some(4));assert_eq!(SIZE.load(Ordering::SeqCst),4);assert_eq!(t.progress.retained_capacity_bytes,4);assert_eq!(t.work,1);assert_eq!(j.image.pixels.capacity(),4);assert_eq!(j.phase,"initialize");
 let mut failed=job();let mut marker=None;
 let t=effect::with_effect(g,100,&mut marker,|e|{FAIL.store(true,Ordering::SeqCst);failed.advance_output_allocation(e)});assert!(t.result.is_err());assert_eq!(t.actual,Some(0));assert_eq!(marker,Some(0));assert_eq!(t.progress.retained_capacity_bytes,0);assert_eq!(t.work,1);assert_eq!(failed.image.pixels.capacity(),0);assert_eq!(failed.phase,"allocate");
}

#[test]
fn ordinary_advance_uses_paid_output_turn() {
 let mut j=job();let mut marker=None;let (_,receipt)=effect::with_effect(grant(),100,&mut marker,|e|j.advance(e)).unwrap();assert_eq!(marker,Some(4));assert_eq!(receipt.retained_capacity_bytes,4);assert_eq!(j.phase,"initialize");
}

#[test]
fn direct_prepare_rejects_invalid_original_owner() {
 let g=grant();
 for (width,height) in [(0,1),(1,0),(0,0)] {let mut image=RasterImage::default();let mut marker=None;let result=effect::with_effect(g,100,&mut marker,|e|image.prepare(width,height,e));assert!(result.is_err());assert_eq!(marker,None);assert_eq!((image.width,image.height,image.pixels.capacity()),(0,0,0));}
 let mut image=RasterImage::default();let mut marker=None;let result=effect::with_effect(semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:3,..g},100,&mut marker,|e|image.prepare(1,1,e));assert!(result.is_err());assert_eq!(marker,None);assert_eq!(image.pixels.capacity(),0);
 let mut image=RasterImage::default();let mut occupied=Some(17);let result=effect::with_effect(g,100,&mut occupied,|e|image.prepare(1,1,e));assert!(result.is_err());assert_eq!(occupied,Some(17));assert_eq!(image.pixels.capacity(),0);
 let mut image=RasterImage{width:7,height:9,pixels:Vec::with_capacity(8)};let pointer=image.pixels.as_ptr();let capacity=image.pixels.capacity();let mut marker=None;let result=effect::with_effect(g,100,&mut marker,|e|image.prepare(1,1,e));assert!(result.is_err());assert_eq!(marker,None);assert_eq!((image.width,image.height,image.pixels.as_ptr(),image.pixels.capacity()),(7,9,pointer,capacity));
 image.pixels.push(91);let result=effect::with_effect(g,100,&mut marker,|e|image.prepare(1,1,e));assert!(result.is_err());assert_eq!(marker,None);assert_eq!(image.pixels,[91]);assert_eq!(image.pixels.as_ptr(),pointer);
}

#[test]
fn baseline_color_matches_sharp_and_retires() {
 use semio_framework_value::{retirement::{RetireOwned,controlled::ControlledRetirement},RetainedCloneGrant};
 fn retire<T:RetireOwned>(owner:&mut ControlledRetirement<T>){let mut turns=0;while !owner.terminal_is_empty(){let d=owner.next_demand(1<<20).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes.max(1<<20),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:1<<20,maximum_depth:d.depth};effect::with_effect(g,1<<20,&mut None,|e|{let _=owner.step(1<<20,e);});turns+=1;assert!(turns<100000)} }
 let bytes=include_bytes!("ORACLE_JPEG").to_vec();let expected=include_bytes!("ORACLE_RGBA");let input=JpegDecodeInput{data:bytes,max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let mut allocated=false;
 for _ in 0..10000 {let j=owner.original_mut().unwrap();if j.progress().done{break}let cap=j.next_capacity_byte_demand();let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:cap,maximum_release_bytes:0,maximum_depth:j.next_depth_demand()};let mut marker=None;let (_,r)=effect::with_effect(g,4096,&mut marker,|e|j.advance(e)).unwrap();assert!(r.fits(g));if marker==Some(512){assert_eq!(r.retained_capacity_bytes,512);allocated=true} }
 let j=owner.original_mut().unwrap();assert!(j.progress().done);let image=j.result().unwrap();assert_eq!((image.width,image.height),(16,8));assert_eq!(image.pixels.len(),expected.len());let delta=image.pixels.iter().zip(expected).map(|(a,b)|a.abs_diff(*b)).max().unwrap();println!("Sharp maximum channel delta {delta}");assert!(delta<=3);assert!(allocated);
 let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};let (image,_)=effect::with_effect(g,4096,&mut None,|e|j.take_result(e)).unwrap().unwrap();let mut image=ControlledRetirement::new(image).unwrap_or_else(|_|panic!("image owner"));retire(&mut image);retire(&mut owner);
}
