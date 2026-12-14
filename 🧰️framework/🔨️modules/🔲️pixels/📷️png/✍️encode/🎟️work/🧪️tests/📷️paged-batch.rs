//! 🧪️ Batched paged PNG keeps the original source and settles each funded turn.
use super::*;
use semio_framework_pixels::{png_encoding::PagedPngEncodeWork,retirement::RasterLease};
use std::sync::Arc;

#[test]
fn paged_png_batches_and_matches_independent_decoder(){
 let original=Arc::new(RasterImage{width:64,height:32,pixels:(0..64*32*4).map(|i|(i*37%256)as u8).collect()});
 let mut work=PagedPngEncodeWork::new(RasterLease(original.clone()),67_108_864).ok().unwrap();let mut caller=caller();let mut borrowed_span=false;let mut turns=0;
 while !work.output_ready()&&turns<2000{turns+=1;caller.turn(grant(),|cx|{let Some((result,performed))=effected(cx,|effect|work.advance(32,effect))? else{return Ok(())};let result=result.map(|step|{let progress=step.progress();
  if progress.copied_items == 32 && progress.copied_bytes == 64 + 2 * std::mem::size_of::<usize>() {
   borrowed_span = true;
  }
  step});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:performed})?;Ok(())}).unwrap()}
 assert!(work.output_ready());assert!(borrowed_span);assert!(turns<2000);let mut output=None;
 caller.turn(grant(),|cx|{let turn=work.take_output(cx.retained_grant());let result=turn.result.map(|value|{let(bytes,progress)=value.unwrap();output=Some(bytes);RetainedCloneStep::Progress(progress)});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:turn.work})?;Ok(())}).unwrap();
 let output=output.unwrap();let bytes:Vec<u8>=(0..output.len()).map(|i|*output.retained_bytes().get(i).unwrap()).collect();let mut decoder=png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();let mut decoded=vec![0;decoder.output_buffer_size()];let info=decoder.next_frame(&mut decoded).unwrap();assert_eq!(&decoded[..info.buffer_size()],original.pixels);drop(decoder);
 work.cancel();for _ in 0..10000{if work.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=work.close_demands(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|work.close_step(4096,effect))?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());retire(&mut caller,output);caller.retire(grant());
}

#[test]
fn paged_png_batch_obeys_single_item_grants_and_cancels(){
 let original=Arc::new(RasterImage{width:8,height:2,pixels:vec![127;64]});let mut work=PagedPngEncodeWork::new(RasterLease(original),67_108_864).ok().unwrap();let mut caller=caller();let limited=RetainedCloneGrant{maximum_items:1,..grant()};let mut bytes=0;
 for _ in 0..100{if work.output_ready(){break}caller.turn(limited,|cx|{let Some((result,performed))=effected(cx,|effect|work.advance(256,effect))? else{return Ok(())};let result=result.map(|step|{assert!(step.progress().copied_items<=1);bytes+=step.progress().copied_items;step});semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work:performed})?;Ok(())}).unwrap()}
 assert!(bytes>0);work.cancel();assert!(!work.output_ready());assert!(work.take_output(grant()).result.is_err());
 for _ in 0..10000{if work.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=work.close_demands(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|work.close_step(4096,effect))?;Ok(())}).unwrap()}assert!(work.terminal_is_empty());caller.retire(grant());
}
