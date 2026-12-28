//! 🧪️ Shared JPEG vectors and independent decoder witnesses retain all original native owners.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use crate::retirement::tests::{drain,observed};
use semio_framework_io_base64::base64_standard_decode;
#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;
type Turn=(Result<(JpegDecodeProgress,RetainedCloneProgress),JpegDecodeError>,(usize,usize));
/// 🪢️ One funded decoder turn inside one actual original effect, heap-observed around the decoder action only.
fn advance(decoder:&mut JpegDecodeJob,grant:RetainedCloneGrant)->Turn{effect::with_effect(grant,1<<40,&mut None,|effect|observed(||decoder.advance(effect)))}
fn take(decoder:&mut JpegDecodeJob,grant:RetainedCloneGrant)->(Result<Option<(RasterImage,RetainedCloneProgress)>,JpegDecodeError>,(usize,usize)){effect::with_effect(grant,1<<40,&mut None,|effect|observed(||decoder.take_result(effect)))}
fn fixture()->serde_json::Value{serde_json::from_str(crate::text("📸️jpeg/📥️decode/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn request(row:&serde_json::Value)->JpegDecodeInput{JpegDecodeInput{data:base64_standard_decode(row["base64"].as_str().unwrap()).unwrap(),max_pixels:16777216,max_bytes:67108864,max_segments:65536,max_working_bytes:536870912}}
fn job(input:JpegDecodeInput)->JpegDecodeJob{JpegDecodeJob::new(input).unwrap_or_else(|(error,_)|panic!("JPEG fixture refused: {error}"))}
fn grant(job:&JpegDecodeJob)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:job.next_copy_byte_demand(),maximum_capacity_bytes:job.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1}}
#[test]
fn jpeg_decode_neutral_samples_match_independent_decoder_and_exact_allocator(){
 let fixture=fixture();let mut laws=0;
 for row in fixture["cases"].as_array().unwrap(){let input=request(row);let source_bytes=input.data.capacity();let pointer=input.data.as_ptr();let reference=image::load_from_memory_with_format(&input.data,image::ImageFormat::Jpeg).unwrap().into_rgba8();let mut decoder=job(input);let mut born=0;
  for _ in 0..1000000{let funded=grant(&decoder);let before=decoder.progress();for axis in 0..4{let mut denied=funded;let demand=match axis{0=>{denied.maximum_items=0;1},1=>{denied.maximum_copy_bytes=funded.maximum_copy_bytes.saturating_sub(1);funded.maximum_copy_bytes},2=>{denied.maximum_capacity_bytes=funded.maximum_capacity_bytes.saturating_sub(1);funded.maximum_capacity_bytes},_=>{denied.maximum_depth=0;1}};if demand==0{continue;}let(result,physical)=advance(&mut decoder,denied);let result=result.unwrap();assert_eq!(physical,(0,0));assert_eq!(result,(before,RetainedCloneProgress::default()));assert_eq!(decoder.source().as_ptr(),pointer);}
   let(result,physical)=advance(&mut decoder,funded);let result=result.unwrap();assert!(result.1.fits(funded));assert_eq!(physical,(result.1.retained_capacity_bytes,0));born+=physical.0;if result.0.done{break;}}
  let image=decoder.result().unwrap();assert_eq!((image.width,image.height),(row["width"].as_u64().unwrap()as u32,row["height"].as_u64().unwrap()as u32));let tolerance=row["oracleTolerance"].as_u64().unwrap()as u8;for (actual,expected)in image.pixels.iter().zip(reference.as_raw()){assert!(actual.abs_diff(*expected)<=tolerance,"{} JPEG oracle difference {}",row["name"],actual.abs_diff(*expected));}
  let funded=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<RasterImage>(),maximum_depth:1,..Default::default()};let (denied,physical)=take(&mut decoder,RetainedCloneGrant{maximum_copy_bytes:size_of::<RasterImage>()-1,..funded});let denied=denied.unwrap();assert!(denied.is_none());assert_eq!(physical,(0,0));let output=take(&mut decoder,funded).0.unwrap().unwrap().0;let(a,r)=drain(decoder);let(a2,r2)=drain(output);assert_eq!(source_bytes+born+a+a2,r+r2);laws+=1;
 }
}
#[test]
fn jpeg_decode_cancelled_and_refused_originals_close_under_actual_grants(){
 let fixture=fixture();let row=&fixture["cases"][0];let mut laws=0;
 for stop in fixture["interruptions"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as usize){let input=request(row);let original=input.data.capacity();let pointer=input.data.as_ptr();let mut decoder=job(input);let mut born=0;for _ in 0..stop{let funded=grant(&decoder);let(result,physical)=advance(&mut decoder,funded);result.unwrap();born+=physical.0;}let(_,physical)=observed(||decoder.cancel());assert_eq!(physical,(0,0));assert_eq!(decoder.source().as_ptr(),pointer);assert!(matches!(decoder.result(),Err(JpegDecodeError::Cancelled)));let(a,r)=drain(decoder);assert_eq!(original+born+a,r);laws+=1;}
 let mut input=request(row);input.max_pixels=0;let pointer=input.data.as_ptr();let bytes=input.data.capacity();let(result,physical)=observed(||JpegDecodeJob::new(input));assert_eq!(physical,(0,0));let (error,original)=match result{Err(value)=>value,Ok(_)=>panic!("invalid original admitted")};assert_eq!(error,invalid("Invalid JPEG input contract"));assert_eq!(original.data.as_ptr(),pointer);let(a,r)=drain(original);assert_eq!(bytes+a,r);
}
#[test]
fn jpeg_decode_records_the_real_work_of_every_action_and_stops_at_its_authority(){
 let fixture=fixture();
 for row in fixture["cases"].as_array().unwrap(){
  let input=request(row);let bytes=input.data.len()as u64;let mut decoder=job(input);let mut recorded=0u128;let mut actions=0usize;
  for _ in 0..1000000{let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:decoder.next_copy_byte_demand().max(32)*4096,maximum_capacity_bytes:decoder.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};
   let(result,performed)=effect::with_effect(funded,1<<40,&mut None,|effect|{let result=decoder.advance(effect);(result,effect.performed_work())});let(progress,receipt)=result.unwrap();recorded+=performed;actions+=receipt.copied_items;assert_eq!(recorded,u128::from(progress.work));if progress.done{break;}}
  let pixels=u64::from(row["width"].as_u64().unwrap())*row["height"].as_u64().unwrap();
  assert!(recorded>=u128::from(bytes+pixels),"{} recorded {recorded} for {bytes} bytes and {pixels} pixels",row["name"]);assert!(recorded>actions as u128,"{} work must exceed one unit per action",row["name"]);
  let(idle,_)=effect::with_effect(RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:0,maximum_depth:1},0,&mut None,|effect|{let mut fresh=job(request(row));(fresh.advance(effect).map(|(progress,receipt)|(progress.work,receipt.copied_items)),())});assert_eq!(idle,Ok((0,0)),"no action runs without original work authority");
 }
}

#[test]
fn jpeg_decode_funds_before_progress_and_preserves_refusal_receipt(){
 let fixture=fixture();for row in fixture["workBoundaries"].as_array().unwrap(){
  let data=row["source"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as u8).collect::<Vec<_>>();
  assert!(image::load_from_memory_with_format(&data,image::ImageFormat::Jpeg).is_err());
  let mut decoder=job(JpegDecodeInput{data,max_pixels:64,max_bytes:1024,max_segments:8,max_working_bytes:4096});while decoder.phase=="birth"{let funded=grant(&decoder);effect::with_effect(funded,64,&mut None,|effect|decoder.advance(effect)).unwrap();}let before=decoder.progress();
  let grant=RetainedCloneGrant{maximum_items:row["items"].as_u64().unwrap()as usize,maximum_copy_bytes:1024,maximum_capacity_bytes:4096,maximum_depth:1,..Default::default()};
  let mut actual=None;let(result,performed)=effect::with_effect(grant,row["work"].as_u64().unwrap(),&mut actual,|effect|{let result=decoder.advance(effect);(result,effect.performed_work())});
  assert_eq!(result.is_err(),row["expectError"].as_bool().unwrap());assert_eq!(decoder.last_turn_progress().copied_items,row["expectItems"].as_u64().unwrap()as usize);
  if performed==0{assert_eq!(decoder.progress(),before);assert_eq!(actual,None);}else{assert_eq!(performed,u128::from(decoder.progress().work-before.work));}
 }
}

#[test]
fn jpeg_decode_refusal_reports_retained_capacity(){
 let fixture=fixture();let mut input=request(&fixture["cases"][0]);input.data.pop();let original=input.data.capacity();let mut decoder=job(input);let mut born=0;let mut refused=false;
 for _ in 0..10000{let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<29,maximum_depth:1,..Default::default()};let mut actual=None;let(result,physical)=effect::with_effect(grant,1<<40,&mut actual,|effect|observed(||decoder.advance(effect)));let receipt=decoder.last_turn_progress();assert_eq!(physical,(receipt.retained_capacity_bytes,0));born+=physical.0;if let Some(bytes)=actual{assert_eq!(bytes,receipt.retained_capacity_bytes);}if result.is_err(){refused=true;break;}}
 assert!(refused);assert!(born>0);let(allocated,released)=drain(decoder);assert_eq!(original+born+allocated,released);
}

#[test]
fn paged_original_jpeg_preserves_donor_and_matches_independent_decoder(){
 use semio_framework_value::{paged::PagedBytes,retirement::controlled::ControlledRetirement};
 let fixture=fixture();let mut input=request(&fixture["cases"][0]);let mut comment=vec![255,254,16,0];comment.resize(4098,0);drop(input.data.splice(2..2,comment));let reference=image::load_from_memory_with_format(&input.data,image::ImageFormat::Jpeg).unwrap().into_rgba8();
 let mut source=ControlledRetirement::new(PagedBytes::<{64*1024*1024}>::try_from_slice(&input.data).unwrap()).ok().unwrap();
 let limits=JpegPagedLimits{max_pixels:input.max_pixels,max_bytes:input.max_bytes,max_segments:input.max_segments,max_working_bytes:input.max_working_bytes};
 let d=JpegDecodeJob::paged_birth_demand();let mut denied=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};denied.maximum_items=0;
 assert!(effect::with_effect(denied,100000,&mut None,|e|JpegDecodeJob::admit_paged(&mut source,limits,e)).unwrap().is_none());assert!(source.original_is_untouched());
 let allowed=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth.max(source.original().unwrap().byte_read_depth(0).unwrap()),..Default::default()};let(mut decoder,_)=effect::with_effect(allowed,64,&mut None,|e|JpegDecodeJob::admit_paged(&mut source,limits,e)).unwrap().unwrap();
 for _ in 0..256{if decoder.phase=="markers"{break}assert!(matches!(decoder.phase,"signature"|"birth"));let mut funded=grant(&decoder);funded.maximum_depth=decoder.next_depth_demand();assert!(decoder.next_work_unit_demand()<=64);let (before,receipt)=effect::with_effect(funded,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(funded));assert!(before.work>0);}assert_eq!(decoder.phase,"markers");
 while decoder.progress().phase=="markers"&&decoder.next_work_unit_demand()>32{let mut funded=grant(&decoder);funded.maximum_depth=decoder.next_depth_demand();let (_,receipt)=effect::with_effect(funded,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(funded));}
 let marker_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32,maximum_depth:1,..Default::default()};
 let (header,_)=effect::with_effect(marker_grant,64,&mut None,|e|decoder.advance(e)).unwrap();assert_eq!(header.phase,"skip");let mut skips=0;while decoder.phase=="skip"{let before=decoder.progress().bytes;let (next,receipt)=effect::with_effect(marker_grant,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(marker_grant));assert!(next.bytes>before&&next.bytes-before<=32);skips+=1;assert!(skips<=128);}assert_eq!(skips,128);
 for _ in 0..1000000{let mut funded=grant(&decoder);funded.maximum_depth=decoder.next_depth_demand();let before=decoder.progress();assert!(decoder.next_work_unit_demand()<=64,"JPEG action exceeds interactive work");let (next,receipt)=effect::with_effect(funded,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(funded));assert_ne!(next,before,"funded JPEG made no progress");if next.done{break}}
 let funded=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<crate::PagedRaster>(),maximum_depth:1,..Default::default()};let (actual,_)=effect::with_effect(funded,100,&mut None,|e|decoder.take_paged_result(e)).unwrap().unwrap();assert_eq!((actual.width,actual.height),(reference.width(),reference.height()));let tolerance=fixture["cases"][0]["oracleTolerance"].as_u64().unwrap()as u8;for(a,b)in actual.samples.iter().flat_map(|p|p.iter()).zip(reference.as_raw()){assert!(a.abs_diff(*b)<=tolerance)}
 drain(decoder);drain(actual);
}

#[test] fn paged_jpeg_invalid_signature_retains_original_after_funded_admission(){
 use semio_framework_value::{paged::PagedBytes,retirement::controlled::ControlledRetirement};let original=PagedBytes::<{64*1024*1024}>::try_from_slice(&[0,1,2,3]).unwrap();let mut donor=ControlledRetirement::new(original).ok().unwrap();let demand=JpegDecodeJob::paged_birth_demand();let funded=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth,..Default::default()};let limits=JpegPagedLimits{max_pixels:4,max_bytes:64,max_segments:8,max_working_bytes:256};let(mut job,_)=effect::with_effect(funded,64,&mut None,|e|JpegDecodeJob::admit_paged(&mut donor,limits,e)).unwrap().unwrap();assert!(donor.terminal_is_empty());let turn=grant(&job);assert!(matches!(effect::with_effect(turn,64,&mut None,|e|job.advance(e)),Err(JpegDecodeError::Invalid(_))));let(allocated,released)=drain(job);assert!(released>allocated,"refused decoder must retain and retire its original pages");
}

#[test] fn paged_progressive_jpeg_decodes_one_byte_pages_under_64_work(){
 use semio_framework_value::{PagedList,paged::PagedBytes,retirement::controlled::ControlledRetirement};let fixture=fixture();let row=fixture["cases"].as_array().unwrap().iter().find(|row|row["name"]=="color-progressive").unwrap();let input=request(row);let reference=image::load_from_memory_with_format(&input.data,image::ImageFormat::Jpeg).unwrap().into_rgba8();let mut list=PagedList::<u8,{64*1024*1024}>::with_page_items(1);for &byte in &input.data{list.try_push(byte).unwrap()}let pages=PagedBytes::from_retained_bytes(list);let depth=pages.byte_read_depth(0).unwrap();let mut donor=ControlledRetirement::new(pages).ok().unwrap();let limits=JpegPagedLimits{max_pixels:input.max_pixels,max_bytes:input.max_bytes,max_segments:input.max_segments,max_working_bytes:input.max_working_bytes};let demand=JpegDecodeJob::paged_birth_demand();let funded=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth.max(depth),..Default::default()};let(mut decoder,_)=effect::with_effect(funded,64,&mut None,|e|JpegDecodeJob::admit_paged(&mut donor,limits,e)).unwrap().unwrap();for _ in 0..1000000{if decoder.progress().done{break}let mut funded=grant(&decoder);funded.maximum_depth=decoder.next_depth_demand();assert!(decoder.next_work_unit_demand()<=64);let before=decoder.progress();let(after,receipt)=effect::with_effect(funded,64,&mut None,|e|decoder.advance(e)).unwrap();assert!(receipt.fits(funded));assert_ne!(after,before,"funded JPEG made no progress");}assert!(decoder.progress().done);let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:size_of::<crate::PagedRaster>(),maximum_depth:1,..Default::default()};let(image,_)=effect::with_effect(grant,64,&mut None,|e|decoder.take_paged_result(e)).unwrap().unwrap();assert_eq!(image.samples.len()*4,reference.as_raw().len());let tolerance=row["oracleTolerance"].as_u64().unwrap() as u8;for(actual,expected)in image.samples.iter().flat_map(|p|p.iter()).zip(reference.as_raw()){assert!(actual.abs_diff(*expected)<=tolerance)}drain(decoder);drain(image);
}

/// ⚖️ Decoding 1, 6 and 12 megapixels takes a handful of turns under the grant a browser turn lends
/// (4,096 actions, 256 KiB of copy). A turn that allocates ends at the next allocation and is not counted. The input is a flat grayscale baseline stream built here.
#[test] fn jpeg_turns_stay_few_under_the_browser_turn_grant(){
    fn flat(width:u16,height:u16)->Vec<u8>{
        let segment=|out:&mut Vec<u8>,marker:u8,body:&[u8]|{out.extend([255,marker]);out.extend((body.len()as u16+2).to_be_bytes());out.extend(body);};
        let mut out=vec![255,216];
        let mut quant=vec![0];quant.extend([1;64]);segment(&mut out,219,&quant);
        let mut frame=vec![8];frame.extend(height.to_be_bytes());frame.extend(width.to_be_bytes());frame.extend([1,1,17,0]);segment(&mut out,192,&frame);
        for class in [0,16]{let mut table=vec![class,1];table.extend([0;15]);table.push(0);segment(&mut out,196,&table);}
        segment(&mut out,218,&[1,1,0,0,63,0]);
        let bits=(usize::from(width).div_ceil(8))*(usize::from(height).div_ceil(8))*2;
        out.extend(std::iter::repeat_n(0,bits/8));
        if bits%8!=0{out.push(255>>(bits%8));}
        out.extend([255,217]);out
    }
    for(width,height,most)in [(1000u16,1000u16,4u32),(3000,2000,12),(4000,3000,24)]{
        let mut decoder=job(JpegDecodeInput{data:flat(width,height),max_pixels:1<<26,max_bytes:1<<26,max_segments:64,max_working_bytes:1<<29});
        let mut turns=0;
        for _ in 0..10000{
            let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<18,maximum_capacity_bytes:decoder.next_capacity_byte_demand(),maximum_release_bytes:0,maximum_depth:1};
            let(progress,receipt)=effect::with_effect(funded,1<<30,&mut None,|effect|decoder.advance(effect)).unwrap();
            if receipt.retained_capacity_bytes==0{turns+=1;assert!(turns<=most,"{width}x{height} takes more than {most} turns");}
            if progress.done{break}
        }
        assert!(decoder.progress().done);
        drain(decoder);
    }
}

/// ⏱️ A turn whose time is over performs one action and yields; the next turn continues.
#[test] fn jpeg_turn_stops_when_its_time_is_over(){
    let fixture=fixture();let mut decoder=job(request(&fixture["cases"][0]));
    for _ in 0..1000000{
        let funded=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<29,maximum_release_bytes:0,maximum_depth:1};
        let result=effect::with_effect(funded,1<<20,&mut None,|effect|decoder.advance_while(effect,&mut||false));
        assert!(decoder.last_turn_progress().copied_items<=1);
        if result.unwrap().0.done{break}
    }
    assert!(decoder.progress().done);drain(decoder);
}

#[path="🎞️bands/🦀️.rs"]
mod bands;
