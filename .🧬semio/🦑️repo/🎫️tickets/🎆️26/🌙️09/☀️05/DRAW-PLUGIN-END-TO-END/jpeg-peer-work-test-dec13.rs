#[test]
fn underfunded_marker_does_not_mutate_and_malformed_receipt_is_locked(){
 let bytes=include_bytes!("ORACLE_JPEG").to_vec();let input=JpegDecodeInput{data:bytes,max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut j=JpegDecodeJob::new(input).unwrap();let before=j.progress();let quote=j.next_work_demand();let mut marker=None;let g=grant(0);let t=effect::with_effect(g,quote-1,&mut marker,|e|j.advance_one(e));assert!(t.result.is_ok());assert_eq!(t.work,0);assert_eq!(j.progress(),before);assert_eq!(marker,None);
 j.input.data[2]=0;let t=effect::with_effect(g,quote,&mut marker,|e|j.advance_one(e));assert!(t.result.is_err());assert!(!t.reconciled);assert_eq!(t.actual,None);assert_eq!(t.work,quote as u128);assert_eq!(marker,None);
}

#[test]
fn every_baseline_phase_defers_below_its_work_quote(){
 let input=JpegDecodeInput{data:include_bytes!("ORACLE_JPEG").to_vec(),max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let mut phases=std::collections::BTreeSet::new();
 for _ in 0..10000 {let j=owner.original_mut().unwrap();if j.progress().done{break}let before=j.progress();let quote=j.next_work_demand();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:j.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};let mut marker=None;let t=effect::with_effect(g,quote-1,&mut marker,|e|j.advance_one(e));assert!(t.result.is_ok());assert_eq!(t.work,0);assert_eq!(j.progress(),before);assert_eq!(marker,None);phases.insert(before.phase);let t=effect::with_effect(g,quote,&mut marker,|e|j.advance_one(e));assert!(t.result.is_ok());assert!(t.reconciled);assert_eq!(t.progress.copied_items,1);}
 assert!(owner.original().unwrap().progress().done);for phase in ["markers","tables","allocate","initialize","entropy","transform","pixels"]{assert!(phases.contains(phase),"missing {phase}")}retire(&mut owner);
}

#[test]
fn long_valid_jpeg_entropy_quote_is_independent_of_trailing_metadata(){
 let mut bytes=include_bytes!("ORACLE_JPEG").to_vec();let eoi=bytes.split_off(bytes.len()-2);for _ in 0..4{bytes.extend_from_slice(&[255,225,255,255]);bytes.extend(std::iter::repeat_n(0,65533));}bytes.extend(eoi);let input=JpegDecodeInput{data:bytes,max_pixels:1000,max_bytes:300000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let mut found=false;let mut max_consumed=0;
 for _ in 0..10000{let j=owner.original_mut().unwrap();if j.progress().done{break}let before=j.progress();let quote=j.next_work_demand();if before.phase=="entropy" && j.input.data.len()-j.at>200000 && j.unit<j.units {assert_eq!(quote,1024);found=true}let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:j.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};let t=effect::with_effect(g,quote,&mut None,|e|j.advance_one(e));assert!(t.result.is_ok());assert!(t.reconciled);if before.phase=="entropy"{max_consumed=max_consumed.max(j.progress().bytes.saturating_sub(before.bytes));} }
 assert!(found);let j=owner.original_mut().unwrap();assert!(j.progress().done);let expected=include_bytes!("ORACLE_RGBA");let actual=&j.result().unwrap().pixels;assert_eq!(actual.len(),expected.len());let delta=actual.iter().zip(expected).map(|(a,b)|a.abs_diff(*b)).max().unwrap();assert!(delta<=3);println!("long JPEG max entropy bytes {max_consumed}, Sharp delta {delta}");let (image,_)=effect::with_effect(grant(0),4096,&mut None,|e|j.take_result(e)).unwrap().unwrap();let mut image=ControlledRetirement::new(image).unwrap_or_else(|_|panic!("owner"));retire(&mut image);retire(&mut owner);
}
#[test]
fn entropy_terminal_and_restart_quotes_are_distinct(){let mut j=job();j.phase="entropy";j.unit=1;j.units=1;assert_eq!(j.next_work_demand(),1);j.unit=0;j.scan_component=0;j.sub_block=0;j.restart_interval=2;j.restart_units=2;assert_eq!(j.next_work_demand(),2);}
