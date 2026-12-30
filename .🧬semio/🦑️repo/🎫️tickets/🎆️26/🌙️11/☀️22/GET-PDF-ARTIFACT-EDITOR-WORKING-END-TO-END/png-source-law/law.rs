use semio_framework_job::{close_original_effect_step,Generation,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetireOwned,retirement::controlled::ControlledRetirement};
use semio_framework_pixels::png_decoding::{PngDecodeError,PngDecodeJob,PngDecodeLimits};

#[derive(Clone,Copy,PartialEq,Eq)]
enum RasterDecodeMime{Png,Jpeg}
const RASTER_DATA_URI_BYTE_CAPACITY:usize=2*1024*1024;
#[path="../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📨️raster-data.rs"] mod raster_data;
use raster_data::{RasterData,RasterDataCursor,RasterEncodedBytes};

fn fixture()->std::path::PathBuf{let dir=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));let parent=dir.parent().unwrap();let generated=if parent.file_name().and_then(|x|x.to_str())==Some("🗑️generated"){parent.to_path_buf()}else{parent.join("🗑️generated")};generated.join("adam7-37x33.png")}
fn now()->Option<u64>{Some(1000)}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:20_000_000,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<29,maximum_depth:4096}}
fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(8401),Generation(1),stock(),now,1500,1<<30)}
fn effect<R>(caller:&mut OriginalJobFixtureCaller,grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(R,RetainedCloneProgress),OriginalTurnFailure>)->Option<R>{
 caller.turn(grant,|cx|{
  let actual_grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(actual_grant,|_,effect|run(effect))? else{return Ok(None)};
  cx.consume_fuel(u64::try_from(work).unwrap());
  let(value,progress)=result?;
  cx.consume_retained(progress)?;
  Ok(Some(value))
 }).unwrap()
}
fn make_cursor(caller:&mut OriginalJobFixtureCaller,data:&RasterData<'_>)->RasterDataCursor{
 let bytes=std::mem::size_of::<Option<RasterDataCursor>>();let d=semio_framework_value::RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
 effect(caller,stock(),|e|{assert!(e.funds(d,1)?);assert!(e.performed(1)?);let cursor=RasterDataCursor::new(RasterDecodeMime::Png,data)?;Ok((cursor,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}).unwrap()
}
fn close<T:RetireOwned>(owner:T,cx:&mut StepContext<'_>){
 let mut owner=ControlledRetirement::new(owner).unwrap_or_else(|_|panic!("owner cannot retire"));
 for _ in 0..65536{
  if owner.terminal_is_empty(){return}
  let demand=owner.selected_demand(1<<20).unwrap();
  let granted=cx.retained_grant();let step=close_original_effect_step(cx,demand,|effect|owner.step(1<<20,effect)).unwrap();
  assert!(step.progress().fits(granted));
 }
 panic!("owner close did not finish")
}
fn stage(caller:&mut OriginalJobFixtureCaller,uri:&str)->(RasterDataCursor,RasterEncodedBytes){
 let data=RasterData::Inline(uri);
 let mut cursor=make_cursor(caller,&data);
 let mut denials=0;
 for _ in 0..100_000{
  if cursor.is_complete(){break}
  let(demand,work)=cursor.next_demand().unwrap();
  if demand.copy_bytes>0{
   let denied=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes-1,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:0,maximum_depth:demand.depth};
   let before=cursor.next_demand().unwrap();
   let progress=effect(caller,denied,|e|{let p=cursor.advance(RasterDecodeMime::Png,&data,e)?;Ok((p,p))}).unwrap();
   assert_eq!(progress,RetainedCloneProgress::default());assert_eq!(cursor.next_demand().unwrap(),before);denials+=1;
  }
  if demand.capacity_bytes>0{
   let denied=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes-1,maximum_release_bytes:0,maximum_depth:demand.depth.max(1)};
   let before=cursor.next_demand().unwrap();let p=effect(caller,denied,|e|{let p=cursor.advance(RasterDecodeMime::Png,&data,e)?;Ok((p,p))}).unwrap();assert_eq!(p,RetainedCloneProgress::default());assert_eq!(cursor.next_demand().unwrap(),before);denials+=1;
  }
  let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:0,maximum_depth:demand.depth.max(1)};
  let progress=effect(caller,grant,|e|{let p=cursor.advance(RasterDecodeMime::Png,&data,e)?;Ok((p,p))}).unwrap();
  assert!(progress.fits(grant));assert!(work>0);
 }
 assert!(cursor.is_complete());assert!(denials>0);
 let grant=stock();
 let pages=effect(caller,grant,|e|{let(pages,p)=cursor.take(e)?.unwrap();Ok((pages,p))}).unwrap();
 (cursor,pages)
}
#[test]
fn paid_png_pages_move_and_cancel_under_original_source(){
 let bytes=std::fs::read(fixture()).unwrap();
 let uri=format!("data:image/png;base64,{}",semio_framework_io_base64::base64_standard_encode(&bytes));
 let mut caller=caller();caller.audit_heap();let(cursor,pages)=stage(&mut caller,&uri);
 assert!(pages.iter().eq(bytes.iter().copied()));
 let pointer=pages.retained_bytes().contiguous_at(0).unwrap().as_ptr();
 let mut original=ControlledRetirement::retain(pages);
 let limits=PngDecodeLimits{max_pixels:2048,max_bytes:RASTER_DATA_URI_BYTE_CAPACITY,max_chunks:65536};
 let d=PngDecodeJob::<RasterEncodedBytes>::paged_birth_demand();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
 let short=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant};
 let denied=effect(&mut caller,short,|e|{let result=PngDecodeJob::admit_paged(&mut original,limits,e).unwrap();Ok((result,RetainedCloneProgress::default()))}).unwrap();
 assert!(denied.is_none());assert!(original.original_is_untouched());assert_eq!(original.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(),pointer);
 let mut decoder=effect(&mut caller,grant,|e|{let(job,p)=PngDecodeJob::admit_paged(&mut original,limits,e).unwrap().unwrap();Ok((job,p))}).unwrap();
 assert!(original.terminal_is_empty());assert_eq!(decoder.paged_source().retained_bytes().contiguous_at(0).unwrap().as_ptr(),pointer);
 assert!(matches!(decoder.result(),Err(PngDecodeError::Incomplete)));
 caller.cancel().cancel_now();decoder.cancel();assert!(matches!(decoder.result(),Err(PngDecodeError::Cancelled)));
 caller.fund_fuel(1<<20);
 caller.retirement_turn(stock(),|cx|{close((cursor,original,decoder),cx);Ok(())}).unwrap();
 caller.retire(stock());
}
#[test]
fn cancellation_keeps_unfinished_cursor_private(){
 let bytes=std::fs::read(fixture()).unwrap();
 let uri=format!("data:image/png;base64,{}",semio_framework_io_base64::base64_standard_encode(&bytes));
 let data=RasterData::Inline(&uri);let mut caller=caller();caller.audit_heap();let mut cursor=make_cursor(&mut caller,&data);
 let(demand,_)=cursor.next_demand().unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:0,maximum_depth:demand.depth};
 effect(&mut caller,grant,|e|{let p=cursor.advance(RasterDecodeMime::Png,&data,e)?;Ok(((),p))}).unwrap();
 assert!(!cursor.is_complete());caller.cancel().cancel_now();assert!(!cursor.is_complete());
 caller.fund_fuel(1<<20);caller.retirement_turn(stock(),|cx|{close(cursor,cx);Ok(())}).unwrap();caller.retire(stock());
}

#[test]
fn wrong_mime_is_refused_under_original_source_and_closed(){
 let uri="data:image/gif;base64,AAAA";let data=RasterData::Inline(uri);let mut caller=caller();caller.audit_heap();let mut cursor=make_cursor(&mut caller,&data);
 let(demand,_)=cursor.next_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:0,maximum_depth:demand.depth};
 let refused=effect(&mut caller,grant,|e|{let rejected=cursor.advance(RasterDecodeMime::Png,&data,e).is_err();Ok((rejected,RetainedCloneProgress::default()))}).unwrap();
 assert!(refused);assert!(!cursor.is_complete());caller.fund_fuel(1<<20);caller.retirement_turn(stock(),|cx|{close(cursor,cx);Ok(())}).unwrap();caller.retire(stock());
}
