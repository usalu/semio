#[test]
fn app_and_com_skips_use_bounded_header_work_and_preserve_progress(){
 let mut bytes=include_bytes!("ORACLE_JPEG").to_vec();let eoi=bytes.split_off(bytes.len()-2);for marker in [225,254,238,224]{bytes.extend_from_slice(&[255,marker,255,255]);bytes.extend(std::iter::repeat_n(0,65533));}bytes.extend(eoi);
 let input=JpegDecodeInput{data:bytes,max_pixels:1000,max_bytes:300000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let mut skips=0;
 for _ in 0..10000 {let j=owner.original_mut().unwrap();if j.progress().done{break}let at=j.at;let is_big=j.phase=="markers"&&j.input.data.get(at)==Some(&255)&&j.input.data.get(at+2)==Some(&255)&&j.input.data.get(at+3)==Some(&255)&&j.input.data.get(at+1).is_some_and(|m|matches!(*m,224..=239|254));let quote=j.next_work_demand();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:j.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};if is_big{assert!(quote<=10);let before=j.progress();let t=effect::with_effect(g,quote-1,&mut None,|e|j.advance_one(e));assert!(t.result.is_ok());assert_eq!(j.progress(),before)}
 let t=effect::with_effect(g,quote,&mut None,|e|j.advance_one(e));assert!(t.result.is_ok());assert!(t.reconciled);if is_big{assert_eq!(j.at-at,65537);assert!(t.work<=10);assert_eq!(j.progress().bytes,j.at);skips+=1}}
 let j=owner.original_mut().unwrap();assert!(j.progress().done);assert_eq!(skips,4);let expected=include_bytes!("ORACLE_RGBA");assert_eq!(&j.result().unwrap().pixels[..],&expected[..]);let (image,_)=effect::with_effect(grant(0),4096,&mut None,|e|j.take_result(e)).unwrap().unwrap();let mut image=ControlledRetirement::new(image).unwrap_or_else(|_|panic!("owner"));retire(&mut image);retire(&mut owner);
}
#[test]
fn truncated_app_extent_is_reconciled_without_skipping(){
 let input=JpegDecodeInput{data:vec![255,216,255,225,255,255,0,0],max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut owner=ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_|panic!("owner"));let j=owner.original_mut().unwrap();let q=j.next_work_demand();assert!(q<=10);let t=effect::with_effect(grant(0),q,&mut None,|e|j.advance_one(e));assert!(t.result.is_err());assert!(t.reconciled);assert_eq!(t.progress.copied_bytes,32);assert_eq!(j.at,6);assert!(j.at<j.input.data.len());retire(&mut owner);
}

#[test]
fn actual_jfif_adobe_and_comment_header_work(){
 let mut bytes=vec![255,216,255,224,0,16];bytes.extend_from_slice(b"JFIF\0");bytes.extend_from_slice(&[0;9]);bytes.extend_from_slice(&[255,238,0,14]);bytes.extend_from_slice(b"Adobe");bytes.extend_from_slice(&[0,0,0,0,0,0,1]);bytes.extend_from_slice(&[255,254,0,2,255,217]);let input=JpegDecodeInput{data:bytes,max_pixels:1000,max_bytes:10000,max_segments:1000,max_working_bytes:100000};let mut j=JpegDecodeJob::new(input).unwrap();assert_eq!(j.step().unwrap(),9);assert!(j.jfif);assert_eq!(j.step().unwrap(),10);assert_eq!(j.adobe,1);assert_eq!(j.step().unwrap(),4);
}
