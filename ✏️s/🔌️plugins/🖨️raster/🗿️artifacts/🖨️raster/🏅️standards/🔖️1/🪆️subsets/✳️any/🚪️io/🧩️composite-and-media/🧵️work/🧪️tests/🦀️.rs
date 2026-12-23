//! 🧩️ Composite work preserves the prepared fixture through bounded work and cancellation.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../../🧵️prepare/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn stock()->RetainedCloneGrant{let f=fixture();let p=&f["stock"];RetainedCloneGrant{maximum_items:p["maximumItems"].as_u64().unwrap() as usize,maximum_copy_bytes:p["maximumCopyBytes"].as_u64().unwrap() as usize,maximum_capacity_bytes:p["maximumCapacityBytes"].as_u64().unwrap() as usize,maximum_release_bytes:p["maximumReleaseBytes"].as_u64().unwrap() as usize,maximum_depth:p["maximumDepth"].as_u64().unwrap() as usize}}
fn loan()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn document()->RasterSnapshot{let f=fixture();let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();let mut layer=semio_s_artifact_raster_raster_model::create_pixel_layer("Paint",2,1);if let RasterLayerNode::Pixel{id,image_key,..}=&mut layer{*id="paint".into();*image_key=Some("source".into());}document.layers.push(layer);document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas::centered(2,1);let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(2,1,serde_json::from_value(f["source"]["pixels"].clone()).unwrap());document.assets.insert("source".into(),semio_s_artifact_raster_raster_model::mint_raster_image_child("source",&image)).unwrap();document}
fn close(caller:&mut OriginalJobFixtureCaller,owner:&mut RasterCompositeWork){owner.cancel();for turn in 0..100_000{if owner.terminal_is_empty(){return}caller.turn(loan(),|cx|{let demand=owner.close_demands(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(32768,effect))?;Ok(())}).unwrap();assert!(turn<99_999);}panic!("composite fixture close did not settle")}
#[test]
fn original_composite_preserves_fixture_pixels_and_closes_every_cut(){
 let f=fixture();
 for cut in std::iter::once(None).chain(f["cancelAfterTurns"].as_array().unwrap().iter().map(|value|Some(value.as_u64().unwrap() as usize))){
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(999),Generation(17),stock(),||Some(1),u64::MAX,1<<24);
  let document=document();let before=document.clone();let mut owner=RasterCompositeWork::new(&document).unwrap();let mut turns=0;
  while !owner.output_ready()&&cut.is_none_or(|cut|turns<cut){
   let demand=owner.demands(32768).unwrap();
   caller.turn(loan(),|cx|{
    let (denied,work)=cx.with_original_effect(RetainedCloneGrant::default(),|_,effect|owner.advance(&document,32768,effect))?.unwrap();
    assert_eq!(denied.result.unwrap().progress(),Default::default());assert_eq!(work,0);assert_eq!(owner.demands(32768).unwrap(),demand);
    let grant=cx.retained_grant();let (turn,work)=cx.with_original_effect(grant,|_,effect|owner.advance(&document,32768,effect))?.unwrap();
    semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:turn.result,work:turn.work.max(work)})?;Ok(())
   }).unwrap();turns+=1;assert!(turns<100_000);
  }
  if cut.is_none(){
   let mut output=None;caller.turn(loan(),|cx|{let turn=owner.take_result(cx.retained_grant());let work=turn.work;let(result,progress)=turn.result.unwrap().unwrap();output=Some(result);semio_framework_job::receive_original_retained_work::<semio_framework_value::ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})?;Ok(())}).unwrap();
   let output=output.unwrap();assert_eq!(output.image.width,2);assert_eq!(output.image.height,1);assert_eq!(serde_json::to_value(&output.image.pixels).unwrap(),f["expected"]["pixels"]);
   let mut retired=semio_framework_value::retirement::controlled::ControlledRetirement::retain(output);
   while !retired.terminal_is_empty(){caller.turn(loan(),|cx|{let demand=retired.selected_demand(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|retired.step(32768,effect))?;Ok(())}).unwrap();}
  }
  close(&mut caller,&mut owner);assert_eq!(document,before);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(before);caller.retire(stock());
 }
}
#[test]
fn blocking_composite_admits_a_canvas_above_32_mib(){
 let f=fixture();let side=f["largeCanvas"]["side"].as_u64().unwrap() as u32;let color:Vec<u8>=serde_json::from_value(f["largeCanvas"]["rgba"].clone()).unwrap();
 let mut document=document();if let RasterLayerNode::Pixel{width,height,image_key,..}=&mut document.layers[0]{*width=Some(side);*height=Some(side);*image_key=Some("solid".into());}
 document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas::centered(side,side);
 let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1,1,color.clone());document.assets.insert("solid".into(),semio_s_artifact_raster_raster_model::mint_raster_image_child("solid",&image)).unwrap();
 assert!(side as usize*side as usize*4>1<<25);
 let output=raster_composite_image(&document).unwrap();assert_eq!((output.width,output.height),(side,side));assert!(output.frames[0].rgba8.chunks_exact(4).all(|pixel|pixel==color.as_slice()));
 semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}
