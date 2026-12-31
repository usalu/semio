//! 🧪️ Original PNG storage, each scanline byte and cancellation close share one genuine finite caller.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(711),Generation(1),RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096},||Some(1),u64::MAX,1_000_000)}
#[path="../../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkPoll};
/// 🪙️ Runs one closure inside one actual original effect of the caller's own turn; `None` means the Work quote was not admitted.
fn effected<R>(cx:&mut semio_framework_job::StepContext<'_>,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,semio_framework_job::OriginalTurnFailure>{let grant=cx.retained_grant();Ok(cx.with_original_effect(grant,|_,effect|run(effect))?)}
/// 🏁️ A suspended poll settles as a zero-progress outcome carrying its work.
fn outcome<E>(poll:RetainedWorkPoll<RetainedCloneStep,E>)->RetainedWorkOutcome<RetainedCloneStep,E>{match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}}}
fn close(work:&mut PngEncodeWork<RasterImage>,caller:&mut OriginalJobFixtureCaller){work.cancel();for _ in 0..10000{if work.terminal_is_empty(){return}caller.turn(grant(),|cx|{let _demand=work.close_demands(4096)?;let Some((poll,performed))=effected(cx,|effect|work.close_step(4096,effect))? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:outcome(poll).result,work:performed})?;Ok(())}).unwrap();}panic!("finite PNG close");}
fn image(case:&serde_json::Value)->RasterImage{let width=case["width"].as_u64().unwrap()as u32;let height=case["height"].as_u64().unwrap()as u32;RasterImage{width,height,pixels:if let Some(values)=case["rgba"].as_array(){values.iter().map(|v|v.as_u64().unwrap()as u8).collect()}else{(0..width as usize*height as usize*4).map(|i|(i*case["patternMultiplier"].as_u64().unwrap()as usize%256)as u8).collect()}}}
#[test]
fn original_png_neutral_output_matches_independent_png_decoder_and_every_denied_axis_is_neutral(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){let input=image(case);let expected=input.pixels.clone();let pointer=input.pixels.as_ptr();let mut work=PngEncodeWork::new(input,67_108_864).unwrap();assert_eq!(work.source().pixels.as_ptr(),pointer);let mut caller=caller();
 for _ in 0..10000{if work.output_ready(){break}let demand=work.demands(4096).unwrap();for axis in fixture["deniedAxes"].as_array().unwrap(){let mut g=grant();match axis.as_str().unwrap(){"items"=>g.maximum_items=0,"copy" if demand.copy_bytes>0=>g.maximum_copy_bytes=demand.copy_bytes-1,"capacity" if demand.capacity_bytes>0=>g.maximum_capacity_bytes=demand.capacity_bytes-1,"depth"=>g.maximum_depth=demand.depth-1,_=>continue}let turn=work.advance(4096,g);assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().progress(),Default::default());}
 caller.turn(grant(),|cx|{semio_framework_job::receive_original_retained_work(cx,work.advance(4096,cx.retained_grant()))?;Ok(())}).unwrap();}
 assert!(work.output_ready());let mut output=None;caller.turn(grant(),|cx|{let turn=work.take_output(cx.retained_grant());let cpu=turn.work;let result=turn.result.map(|value|{let(bytes,progress)=value.unwrap();output=Some(bytes);RetainedCloneStep::Progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:cpu})?;Ok(())}).unwrap();let bytes=output.unwrap();assert_eq!(bytes.len(),case["encodedBytes"].as_u64().unwrap()as usize);let mut decoder=png::Decoder::new(std::io::Cursor::new(&bytes)).read_info().unwrap();let mut pixels=vec![0;decoder.output_buffer_size()];let info=decoder.next_frame(&mut pixels).unwrap();assert_eq!(&pixels[..info.buffer_size()],expected);drop(decoder);close(&mut work,&mut caller);let mut data=std::mem::ManuallyDrop::new(Some(bytes));let mut retirement=RetainedCloneClose::default();for _ in 0..10000{if data.is_none()&&retirement.is_empty(){break}caller.turn(grant(),|cx|{let body=cx.retained_grant().maximum_copy_bytes;let Some((poll,performed))=effected(cx,|effect|if retirement.is_empty(){let turn=retirement.begin_granted(&mut data,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap()).map_err(Into::into),work:turn.work})}else{retirement.step_granted(body,effect)})? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:outcome(poll).result,work:performed})?;Ok(())}).unwrap();}assert!(data.is_none()&&retirement.is_empty());caller.retire(grant());}
}
#[test]
fn original_png_cancellation_in_every_reached_phase_keeps_output_private_until_funded_close(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for cut in fixture["cancelTurns"].as_array().unwrap(){let mut work=PngEncodeWork::new(image(&fixture["cases"][1]),67_108_864).unwrap();let mut caller=caller();for _ in 0..cut.as_u64().unwrap(){if work.output_ready(){break}caller.turn(grant(),|cx|{semio_framework_job::receive_original_retained_work(cx,work.advance(4096,cx.retained_grant()))?;Ok(())}).unwrap();}work.cancel();assert!(!work.output_ready());assert!(work.take_output(grant()).result.is_err());close(&mut work,&mut caller);caller.retire(grant());}}
fn close_uri(work:&mut semio_framework_pixels::png_encoding::RasterUriWork,caller:&mut OriginalJobFixtureCaller){work.cancel();for _ in 0..10000{if work.terminal_is_empty(){return}caller.turn(grant(),|cx|{let _=work.close_demands(4096)?;let Some((poll,performed))=effected(cx,|effect|work.close_step(4096,effect))? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:outcome(poll).result,work:performed})?;Ok(())}).unwrap();}panic!("finite raster URI close");}
#[test]
fn raster_uri_preserves_exact_source_and_matches_independent_decoders(){
 use base64::Engine;use std::sync::Arc;use semio_framework_pixels::{png_encoding::RasterUriWork,retirement::RasterLease};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for case in fixture["cases"].as_array().unwrap(){let original=Arc::new(image(case));let expected=original.pixels.clone();let pointer=original.pixels.as_ptr();let mut work=RasterUriWork::new(RasterLease(original.clone()),67_108_864,100_000_000).unwrap();let mut caller=caller();
 for _ in 0..100000{if work.output_ready(){break}assert_eq!(work.source().pixels.as_ptr(),pointer);caller.turn(grant(),|cx|{semio_framework_job::receive_original_retained_work(cx,work.advance(4096,cx.retained_grant()))?;Ok(())}).unwrap();}assert!(work.output_ready());let mut output=None;caller.turn(grant(),|cx|{let turn=work.take_output(cx.retained_grant());let result=turn.result.map(|value|{let(uri,progress)=value.unwrap();output=Some(uri);RetainedCloneStep::Progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())}).unwrap();let uri=output.unwrap();let payload=uri.bytes().strip_prefix(b"data:image/png;base64,").unwrap();let png=base64::engine::general_purpose::STANDARD.decode(payload).unwrap();let mut decoder=png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();let mut pixels=vec![0;decoder.output_buffer_size()];let info=decoder.next_frame(&mut pixels).unwrap();assert_eq!(&pixels[..info.buffer_size()],expected);drop(decoder);close_uri(&mut work,&mut caller);assert_eq!(Arc::strong_count(&original),1);retire(&mut caller,uri);caller.retire(grant());}
}
#[test]
fn raster_uri_cancellation_never_publishes_and_retires_the_lease(){use std::sync::Arc;use semio_framework_pixels::{png_encoding::RasterUriWork,retirement::RasterLease};let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for cut in [1,5,25]{let source=Arc::new(image(&fixture["cases"][1]));let mut work=RasterUriWork::new(RasterLease(source.clone()),67_108_864,100_000_000).unwrap();let mut caller=caller();for _ in 0..cut{if work.output_ready(){break}caller.turn(grant(),|cx|{semio_framework_job::receive_original_retained_work(cx,work.advance(4096,cx.retained_grant()))?;Ok(())}).unwrap();}work.cancel();assert!(work.take_output(grant()).result.is_err());close_uri(&mut work,&mut caller);assert_eq!(Arc::strong_count(&source),1);caller.retire(grant());}}
fn retire<T:semio_framework_value::retirement::RetireOwned>(caller:&mut OriginalJobFixtureCaller,value:T){let mut value=Some(value);let mut close=RetainedCloneClose::default();for _ in 0..10000{if value.is_none()&&close.is_empty(){return}caller.turn(grant(),|cx|{let _d=close.next_owner_demands::<T>(value.is_some(),&None,32768)?;let Some((poll,performed))=effected(cx,|effect|if close.is_empty(){let t=close.begin_granted(&mut value,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:t.result.map(|s|s.unwrap()).map_err(Into::into),work:t.work})}else{close.step_granted(32768,effect)})? else{return Ok(())};semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:outcome(poll).result,work:performed})?;Ok(())}).unwrap();}panic!("finite original codec retirement")}
#[test]
fn original_png_decode_failure_keeps_same_turn_allocations_in_its_physical_receipt(){
 use base64::Engine;use semio_framework_pixels::png_decoding::{PngDecodeJob,PngDecodeInput};use semio_framework_value::{ValueError,ValueRefusalKind};
 let law:serde_json::Value=serde_json::from_str(include_str!("⚠️receipts.json")).unwrap();let rgba:Vec<u8>=serde_json::from_value(law["rgba"].clone()).unwrap();let mut bytes=Vec::new();{let mut encoder=png::Encoder::new(&mut bytes,law["width"].as_u64().unwrap()as u32,law["height"].as_u64().unwrap()as u32);encoder.set_color(png::ColorType::Rgba);encoder.set_depth(png::BitDepth::Eight);let mut writer=encoder.write_header().unwrap();writer.write_image_data(&rgba).unwrap();writer.finish().unwrap();}*bytes.last_mut().unwrap()^=1;
 let filtered=base64::engine::general_purpose::STANDARD.decode(law["invalidRowFilterBase64"].as_str().unwrap()).unwrap();assert!(png::Decoder::new(std::io::Cursor::new(&filtered)).read_info().and_then(|mut reader|{let mut pixels=vec![0;reader.output_buffer_size()];reader.next_frame(&mut pixels)}).is_err());
 for(bytes,allocates_while_failing)in[(bytes,false),(filtered,true)]{for items in law["grantItems"].as_array().unwrap(){let items=items.as_u64().unwrap()as usize;let mut job=PngDecodeJob::new(PngDecodeInput{data:bytes.clone(),max_pixels:1,max_bytes:67108864,max_chunks:65536}).unwrap();let mut caller=caller();let mut failed=false;
 for _ in 0..10000{let result=caller.turn(RetainedCloneGrant{maximum_items:items,..grant()},|cx|{let(result,heap)=effected(cx,|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||job.advance(effect)))?.unwrap().0;let progress=job.last_turn_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));let result=result.map(|_|RetainedCloneStep::Progress(progress)).map_err(|_|{if allocates_while_failing&&items==law["singleTurnAllocationFailureGrant"].as_u64().unwrap()as usize{assert!(progress.retained_capacity_bytes>0);}ValueError::literal(ValueRefusalKind::InvalidValue,"independent PNG fixture is refused").with_retained_progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:u128::from(job.last_turn_work())})?;Ok(())});if let Err(error)=result{failed=true;retire(&mut caller,error);break;}}
 assert!(failed);assert!(effect::with_effect(Default::default(),1<<20,&mut None,|effect|job.advance(effect)).is_err());assert_eq!(job.last_turn_progress(),Default::default());assert_eq!(job.last_turn_work(),0);retire(&mut caller,job);caller.retire(grant());}}
}
#[test]
fn original_binary_source_failure_keeps_each_consumed_quartet_in_its_receipt(){
 use semio_framework_io_binary_source::{BinarySourceInput,BinarySourceJob};use semio_framework_value::{ValueError,ValueRefusalKind};use base64::Engine;
 let law:serde_json::Value=serde_json::from_str(include_str!("⚠️receipts.json")).unwrap();for source in law["binaryInvalidSources"].as_array().unwrap(){let source=source.as_str().unwrap();assert!(base64::engine::general_purpose::STANDARD.decode(source).is_err());let mut job=BinarySourceJob::new(BinarySourceInput{mime:"image/png",data:source,min_bytes:0,max_source_bytes:4096,max_bytes:4096,max_work:10000}).unwrap();let mut caller=caller();let mut failed=false;
 for _ in 0..1000{let result=caller.turn(grant(),|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||job.advance(source,cx.retained_grant()));let progress=job.last_turn_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));let result=result.map(|_|RetainedCloneStep::Progress(progress)).map_err(|_|ValueError::literal(ValueRefusalKind::InvalidValue,"independent base64 decoder refuses fixture").with_retained_progress(progress));semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:u128::from(job.last_turn_work())})?;Ok(())});if let Err(error)=result{failed=true;assert!(job.last_turn_work()>0);retire(&mut caller,error);break;}}
 assert!(failed);assert!(job.advance(source,Default::default()).is_err());assert_eq!(job.last_turn_progress(),Default::default());assert_eq!(job.last_turn_work(),0);retire(&mut caller,job);caller.retire(grant());}
}
#[test]
fn decoded_png_properties_preserve_original_color_and_depth_while_pixels_match_independent_png(){
 use semio_framework_pixels::png_decoding::{PngDecodeJob,PngDecodeInput};let law:serde_json::Value=serde_json::from_str(include_str!("🎨️properties.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){let color=match case["colorType"].as_u64().unwrap(){0=>png::ColorType::Grayscale,2=>png::ColorType::Rgb,3=>png::ColorType::Indexed,4=>png::ColorType::GrayscaleAlpha,_=>png::ColorType::Rgba};let depth=if case["bitDepth"]==16{png::BitDepth::Sixteen}else{png::BitDepth::Eight};let raw:Vec<u8>=serde_json::from_value(case["source"].clone()).unwrap();let expected:Vec<u8>=serde_json::from_value(case["rgba"].clone()).unwrap();let mut source=Vec::new();{let mut encoder=png::Encoder::new(&mut source,2,1);encoder.set_color(color);encoder.set_depth(depth);if let Some(palette)=case["palette"].as_array(){encoder.set_palette(palette.iter().map(|v|v.as_u64().unwrap()as u8).collect::<Vec<_>>());}let mut writer=encoder.write_header().unwrap();writer.write_image_data(&raw).unwrap();writer.finish().unwrap();}
 assert_eq!(image::load_from_memory(&source).unwrap().to_rgba8().into_raw(),expected);let reference=png::Decoder::new(std::io::Cursor::new(&source)).read_info().unwrap();assert_eq!(reference.info().color_type as u8,case["colorType"].as_u64().unwrap()as u8);assert_eq!(reference.info().bit_depth as u8,case["bitDepth"].as_u64().unwrap()as u8);drop(reference);let mut job=PngDecodeJob::new(PngDecodeInput{data:source,max_pixels:2,max_bytes:67108864,max_chunks:65536}).unwrap();assert!(job.decoded_properties().is_err());let mut caller=caller();for _ in 0..10000{let mut done=false;caller.turn(grant(),|cx|{let result=effected(cx,|effect|job.advance(effect))?.unwrap().0;let progress=job.last_turn_progress();let result=result.map(|(state,_)|{done=state.done;RetainedCloneStep::Progress(progress)}).map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"independent PNG properties fixture must decode").with_retained_progress(progress));semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:u128::from(job.last_turn_work())})?;Ok(())}).unwrap();if done{break}}
 let properties=job.decoded_properties().unwrap();assert_eq!([properties.width,properties.height],[2,1]);assert_eq!(properties.color_type,case["colorType"].as_u64().unwrap()as u8);assert_eq!(properties.bit_depth,case["bitDepth"].as_u64().unwrap()as u8);assert_eq!(job.result().unwrap().pixels,expected);retire(&mut caller,job);caller.retire(grant());}
}

#[test]
fn paged_png_accepts_owned_raster_without_copy_and_retires_on_cancel() {
 use semio_framework_pixels::png_encoding::PagedPngEncodeWork;
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️owned-paged.json")).unwrap();
 let pixels: Vec<u8> = fixture["rgba"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
 let width = fixture["width"].as_u64().unwrap() as u32;
 let height = fixture["height"].as_u64().unwrap() as u32;
 for cut in fixture["cancelTurns"].as_array().unwrap() {
  let input = RasterImage { width, height, pixels: pixels.clone() };
  let pointer = input.pixels.as_ptr();
  let mut work = PagedPngEncodeWork::new(input, 67_108_864).ok().unwrap();
  assert_eq!(work.source_owner().pixels.as_ptr(), pointer);
  let mut caller = caller();
  for _ in 0..cut.as_u64().unwrap() {
   if work.output_ready() { break; }
   caller.turn(grant(), |cx| {
    let Some((result, performed)) = effected(cx, |effect| work.advance(32, effect))? else { return Ok(()) };
    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
    Ok(())
   }).unwrap();
  }
  work.cancel();
  assert!(!work.output_ready());
  assert!(work.take_output(grant()).result.is_err());
  for _ in 0..10000 {
   if work.terminal_is_empty() { break; }
   caller.turn(grant(), |cx| {
    let demand = work.close_demands(4096)?;
    let _ = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| work.close_step(4096, effect))?;
    Ok(())
   }).unwrap();
  }
  assert!(work.terminal_is_empty());
  caller.retire(grant());
 }
 let input = RasterImage { width, height, pixels: pixels.clone() };
 let pointer = input.pixels.as_ptr();
 let mut work = PagedPngEncodeWork::new(input, 67_108_864).ok().unwrap();
 let mut caller = caller();
 let denied = RetainedCloneGrant { maximum_items: 0, ..grant() };
 caller.turn(denied, |cx| {
  if let Some((result, performed)) = effected(cx, |effect| work.advance(1, effect))? {
   assert_eq!(performed, 0);
   assert_eq!(result.unwrap().progress(), Default::default());
  }
  Ok(())
 }).unwrap();
 assert_eq!(work.source_owner().pixels.as_ptr(), pointer);
 assert!(!work.output_ready());
 for _ in 0..10000 {
  if work.output_ready() { break; }
  assert_eq!(work.source_owner().pixels.as_ptr(), pointer);
  caller.turn(grant(), |cx| {
   let Some((result, performed)) = effected(cx, |effect| work.advance(1, effect))? else { return Ok(()) };
   semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
   Ok(())
  }).unwrap();
 }
 assert!(work.output_ready());
 let mut output = None;
 caller.turn(grant(), |cx| {
  let turn = work.take_output(cx.retained_grant());
  let result = turn.result.map(|value| { let (bytes, progress) = value.unwrap(); output = Some(bytes); RetainedCloneStep::Progress(progress) });
  semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: turn.work })?;
  Ok(())
 }).unwrap();
 let output = output.unwrap();
 let encoded: Vec<u8> = (0..output.len()).map(|index| *output.retained_bytes().get(index).unwrap()).collect();
 assert_eq!(encoded.len(), fixture["encodedBytes"].as_u64().unwrap() as usize);
 let mut decoder = png::Decoder::new(std::io::Cursor::new(encoded)).read_info().unwrap();
 let mut actual = vec![0; decoder.output_buffer_size()];
 let info = decoder.next_frame(&mut actual).unwrap();
 assert_eq!(&actual[..info.buffer_size()], pixels);
 drop(decoder);
 work.cancel();
 for _ in 0..10000 {
  if work.terminal_is_empty() { break; }
  caller.turn(grant(), |cx| { let demand = work.close_demands(4096)?; let _ = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| work.close_step(4096, effect))?; Ok(()) }).unwrap();
 }
 assert!(work.terminal_is_empty());
 retire(&mut caller, output);
 caller.retire(grant());
}

#[test]
fn paged_png_refusal_returns_the_exact_unmodified_owned_raster() {
 use semio_framework_pixels::png_encoding::PagedPngEncodeWork;
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️owned-paged.json")).unwrap();
 let pixels: Vec<u8> = fixture["rgba"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
 for (data, maximum) in [(pixels[..pixels.len() - 1].to_vec(), 67_108_864), (pixels.clone(), fixture["encodedBytes"].as_u64().unwrap() as usize - 1)] {
  let input = RasterImage { width: 2, height: 1, pixels: data };
  let pointer = input.pixels.as_ptr();
  let length = input.pixels.len();
  match PagedPngEncodeWork::new(input, maximum) {
   Ok(_) => panic!("invalid raster or output bound must be refused"),
   Err((_, returned)) => { assert_eq!(returned.pixels.as_ptr(), pointer); assert_eq!(returned.pixels.len(), length); }
  }
 }
}

#[test]
fn paged_png_batched_output_matches_single_byte_and_independent_decoder() {
 use semio_framework_pixels::png_encoding::PagedPngEncodeWork;
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️owned-paged.json")).unwrap();
 let law = &fixture["batch"];
 let width = law["width"].as_u64().unwrap() as u32;
 let height = law["height"].as_u64().unwrap() as u32;
 let multiplier = law["patternMultiplier"].as_u64().unwrap() as usize;
 let pixels: Vec<u8> = (0..width as usize * height as usize * 4).map(|index| (index * multiplier % 256) as u8).collect();
 let mut reference = None;
 for body in law["bodies"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize) {
  let input = RasterImage { width, height, pixels: pixels.clone() };
  let pointer = input.pixels.as_ptr();
  let mut work = PagedPngEncodeWork::new(input, 67_108_864).ok().unwrap();
  let mut caller = caller();
  let mut largest = 0;
  for _ in 0..20000 {
   if work.output_ready() { break; }
   assert_eq!(work.source_owner().pixels.as_ptr(), pointer);
   caller.turn(grant(), |cx| {
    let allowed = cx.retained_grant();
    let Some((result, performed)) = effected(cx, |effect| work.advance(body, effect))? else { return Ok(()) };
    let result = result.map(|step| {
     let progress = step.progress();
     assert!(progress.fits(allowed));
     assert!(progress.copied_items <= body.min(law["maximumActions"].as_u64().unwrap() as usize));
     largest = largest.max(progress.copied_items);
     step
    });
    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
    Ok(())
   }).unwrap();
  }
  assert!(work.output_ready());
  if body > 1 { assert!(largest > 1, "the funded body must batch actual actions"); }
  let mut output = None;
  caller.turn(grant(), |cx| {
   let turn = work.take_output(cx.retained_grant());
   let result = turn.result.map(|value| { let (bytes, progress) = value.unwrap(); output = Some(bytes); RetainedCloneStep::Progress(progress) });
   semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: turn.work })?;
   Ok(())
  }).unwrap();
  let output = output.unwrap();
  let encoded: Vec<u8> = (0..output.len()).map(|index| *output.retained_bytes().get(index).unwrap()).collect();
  assert_eq!(encoded.len(), law["encodedBytes"].as_u64().unwrap() as usize);
  if let Some(expected) = &reference { assert_eq!(&encoded, expected); } else { reference = Some(encoded.clone()); }
  let mut decoder = png::Decoder::new(std::io::Cursor::new(encoded)).read_info().unwrap();
  let mut actual = vec![0; decoder.output_buffer_size()];
  let info = decoder.next_frame(&mut actual).unwrap();
  assert_eq!(&actual[..info.buffer_size()], pixels);
  drop(decoder);
  work.cancel();
  for _ in 0..10000 {
   if work.terminal_is_empty() { break; }
   caller.turn(grant(), |cx| { let demand = work.close_demands(4096)?; let _ = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| work.close_step(4096, effect))?; Ok(()) }).unwrap();
  }
  assert!(work.terminal_is_empty());
  retire(&mut caller, output);
  caller.retire(grant());
 }
}

#[derive(semio_framework_value::RetireOwned)]
struct FaultingPagedPngRaster { pixels: Vec<u8> }
impl semio_framework_pixels::png_encoding::PagedPngRasterSource for FaultingPagedPngRaster {
 fn width(&self) -> u32 { 2 }
 fn height(&self) -> u32 { 1 }
 fn byte_len(&self) -> usize { self.pixels.len() }
 fn byte_at(&self, index: usize) -> Option<u8> { if index == 2 { None } else { self.pixels.get(index).copied() } }
 fn byte_depth(&self, _index: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
}

#[test]
fn paged_png_batch_preserves_prior_physical_receipts_on_source_failure() {
 use semio_framework_pixels::png_encoding::PagedPngEncodeWork;
 let mut work = PagedPngEncodeWork::new(FaultingPagedPngRaster { pixels: vec![1; 8] }, 1024).ok().unwrap();
 let mut caller = caller();
 let mut refused = false;
 for _ in 0..1000 {
  let result = caller.turn(grant(), |cx| {
   let Some((result, performed)) = effected(cx, |effect| work.advance(256, effect))? else { return Ok(()) };
   if let Err(error) = &result {
    assert!(error.retained_progress().copied_items > 0, "prior output actions remain in the failure receipt");
    assert!(error.retained_progress().copied_bytes > 0);
   }
   semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
   Ok(())
  });
  if result.is_err() { refused = true; break; }
 }
 assert!(refused);
 assert!(!work.output_ready());
 work.cancel();
 for _ in 0..10000 {
  if work.terminal_is_empty() { break; }
  caller.turn(grant(), |cx| { let demand = work.close_demands(4096)?; let _ = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| work.close_step(4096, effect))?; Ok(()) }).unwrap();
 }
 assert!(work.terminal_is_empty());
 caller.retire(grant());
}
