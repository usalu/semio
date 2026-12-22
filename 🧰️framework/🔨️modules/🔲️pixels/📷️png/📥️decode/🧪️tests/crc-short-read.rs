//! 🧪️ A failing borrowed source retains its exact checksum prefix and funded failure receipt.
use super::*;
use semio_framework_value::{retirement::controlled::ControlledRetirement,RetainedCloneGrant,RetainedWorkPoll};
#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"] mod effect;
#[derive(semio_framework_value::RetireOwned)]
struct BrokenSource { bytes:[u8;33], missing:usize }
impl ByteReadSource for BrokenSource {
 fn byte_len(&self)->usize{self.bytes.len()}
 fn byte_at(&self,index:usize)->Option<u8>{if index==self.missing{None}else{self.bytes.get(index).copied()}}
}
#[test]
fn crc_block_preserves_short_read_prefix_and_failure_receipt(){
 let mut bytes=[0u8;33];bytes[..8].copy_from_slice(&[137,80,78,71,13,10,26,10]);bytes[8..12].copy_from_slice(&13u32.to_be_bytes());bytes[12..16].copy_from_slice(b"IHDR");
 let limits=PngDecodeLimits{max_pixels:100,max_bytes:100,max_chunks:10};let mut job=PngDecodeJob::from_source(BrokenSource{bytes,missing:18},limits);
 job.phase="chunks";
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32+size_of::<Chunk>(),maximum_depth:1,..Default::default()};let before=job.progress();
 let denied=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant};let result=effect::with_effect(denied,64,&mut None,|effect|job.advance_while(effect,&mut||true).unwrap());assert_eq!(result,(before,Default::default()));
 let mut refused=false;for _ in 0..100{let (result,performed)=effect::with_effect(grant,64,&mut None,|effect|{let result=job.advance_while(effect,&mut||true);(result,effect.performed_work())});match result{Ok((_,receipt))=>assert!(receipt.fits(grant)),Err(PngDecodeError::Invalid("Truncated PNG chunk"))=>{assert_eq!(job.last_turn_work() as u128,performed);assert_eq!(job.progress().bytes,18);assert_eq!((job.last_turn_progress().copied_items,job.last_turn_progress().copied_bytes),(1,grant.maximum_copy_bytes));refused=true;break},Err(error)=>panic!("unexpected PNG refusal: {error}")}}assert!(refused);
 let mut owner=ControlledRetirement::retain(job);for _ in 0..10000{if owner.terminal_is_empty(){break}let body=65536;let demand=owner.next_demand(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let turn=effect::with_effect(grant,1<<20,&mut None,|effect|owner.step(grant.maximum_copy_bytes,effect));let RetainedWorkPoll::Complete(turn)=turn else{panic!("short-read close remained pending")};turn.result.unwrap();}assert!(owner.terminal_is_empty());
}

#[test]
fn rgba_row_batches_funded_pixels_without_changing_bytes(){
 let limits=PngDecodeLimits{max_pixels:64,max_bytes:1024,max_chunks:1};
 let mut job=PngDecodeJob::from_source(Vec::<u8>::new(),limits);
 job.phase="pixels";job.header=Some(Ihdr{width:64,height:1,bit_depth:8,color_type:6,interlace:0});job.pass=1;job.pass_width=64;job.pass_height=1;job.row_bytes=256;job.stride=256;job.row_at=Some(256);job.total_pixels=64;
 job.current=(0..256).map(|i|i as u8).collect();job.previous=vec![0;256];job.output=RasterImage::new(64,1);
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:288,maximum_depth:1,..Default::default()};
 let ((progress,receipt),work)=effect::with_effect(grant,64,&mut None,|effect|{let result=job.advance_while(effect,&mut||true).unwrap();(result,effect.performed_work())});
 let bytes=job.output.pixels.clone();let mut owner=ControlledRetirement::retain(job);
 for _ in 0..10000{if owner.terminal_is_empty(){break}let body=65536;let demand=owner.next_demand(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let turn=effect::with_effect(grant,1<<20,&mut None,|effect|owner.step(grant.maximum_copy_bytes,effect));let RetainedWorkPoll::Complete(turn)=turn else{panic!("row close remained pending")};turn.result.unwrap();}assert!(owner.terminal_is_empty());
 assert_eq!(progress.pixels,64);assert_eq!(work,64);assert_eq!(receipt.copied_items,1);assert!(receipt.copied_bytes<=grant.maximum_copy_bytes);assert_eq!(bytes,(0..256).map(|i|i as u8).collect::<Vec<_>>());
}

#[test]
fn rgba_row_respects_partial_funding_and_cancellation(){
 let limits=PngDecodeLimits{max_pixels:64,max_bytes:1024,max_chunks:1};let mut job=PngDecodeJob::from_source(Vec::<u8>::new(),limits);
 job.phase="pixels";job.header=Some(Ihdr{width:64,height:1,bit_depth:8,color_type:6,interlace:0});job.pass=1;job.pass_width=64;job.pass_height=1;job.row_bytes=256;job.stride=256;job.row_at=Some(256);job.total_pixels=64;job.current=(0..256).map(|i|i as u8).collect();job.previous=vec![0;256];job.output=RasterImage::new(64,1);
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:288,maximum_depth:1,..Default::default()};let before=job.progress();
 for denied in [RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_copy_bytes:31,..grant},RetainedCloneGrant{maximum_depth:0,..grant}]{let result=effect::with_effect(denied,64,&mut None,|effect|job.advance_while(effect,&mut||true).unwrap());assert_eq!(result,(before,Default::default()));}
 let result=effect::with_effect(grant,0,&mut None,|effect|job.advance_while(effect,&mut||true).unwrap());assert_eq!(result,(before,Default::default()));
 let mut checks=0;let ((progress,receipt),work)=effect::with_effect(grant,64,&mut None,|effect|{let result=job.advance_while(effect,&mut||{checks+=1;checks<=7}).unwrap();(result,effect.performed_work())});
 assert_eq!((progress.pixels,work,receipt.copied_items,receipt.copied_bytes),(7,7,1,60));assert_eq!(&job.output.pixels[..28],&job.current[..28]);assert!(job.output.pixels[28..].iter().all(|byte|*byte==0));
 let scalar=RetainedCloneGrant{maximum_copy_bytes:32,..grant};let(progress,receipt)=effect::with_effect(scalar,1,&mut None,|effect|job.advance_while(effect,&mut||true).unwrap());assert_eq!((progress.pixels,receipt.copied_items,receipt.copied_bytes),(8,1,32));
 job.cancel();assert!(matches!(effect::with_effect(grant,64,&mut None,|effect|job.advance_while(effect,&mut||true)),Err(PngDecodeError::Cancelled)));assert_eq!(job.progress().pixels,8);
 let mut owner=ControlledRetirement::retain(job);for _ in 0..10000{if owner.terminal_is_empty(){break}let body=65536;let demand=owner.next_demand(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let turn=effect::with_effect(grant,1<<20,&mut None,|effect|owner.step(grant.maximum_copy_bytes,effect));let RetainedWorkPoll::Complete(turn)=turn else{panic!("row close remained pending")};turn.result.unwrap();}assert!(owner.terminal_is_empty());
}
