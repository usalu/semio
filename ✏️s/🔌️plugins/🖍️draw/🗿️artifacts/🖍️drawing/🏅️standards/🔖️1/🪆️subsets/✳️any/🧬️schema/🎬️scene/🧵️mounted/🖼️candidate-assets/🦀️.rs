//! 🖼️ Candidate assets are encoded in plan order and stay private until every owner closes.
use super::*;
use super::candidate_raster::CandidateRaster;

pub(super) struct CandidateAssets{
 identity:SceneIdentity,job:u64,plan:usize,png:usize,uri:usize,next:usize,values:Vec<RasterText>,child:Option<CandidateRaster>,retirement:Option<ControlledRetirement<Vec<RasterText>>>,closing:bool,
}
impl CandidateAssets{
 pub(super) fn new(identity:SceneIdentity,job:u64,plan:&DocumentScenePlan,png:usize,uri:usize)->Self{Self{identity,job,plan:std::ptr::from_ref(plan) as usize,png,uri,next:0,values:Vec::new(),child:None,retirement:None,closing:false}}
 fn matches(&self,identity:SceneIdentity,job:u64,plan:&DocumentScenePlan)->bool{self.identity.matches(identity)&&self.job==job&&self.plan==std::ptr::from_ref(plan) as usize}
 pub(super) fn ready(&self,identity:SceneIdentity,job:u64,plan:&DocumentScenePlan)->bool{self.matches(identity,job,plan)&&!self.closing&&self.next==plan.assets.len()&&self.child.is_none()}
 pub(super) fn advance(&mut self,identity:SceneIdentity,job:u64,plan:&DocumentScenePlan,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.matches(identity,job,plan)||self.closing{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-assets-stale").into())}
  if cx.should_yield()||cx.fuel_remaining()==0{return Ok(())}
  if self.values.capacity()<plan.assets.len(){
   let capacity=plan.assets.len().checked_mul(std::mem::size_of::<RasterText>()).ok_or_else(||ValueError::invariant("drawing.candidate-assets-extent"))?;let grant=cx.retained_grant();
   if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_capacity_bytes<capacity{return Ok(())}
   let reserved=self.values.try_reserve_exact(plan.assets.len());let actual=self.values.capacity()*std::mem::size_of::<RasterText>();cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:actual,..Default::default()})?;cx.consume_fuel(1);if reserved.is_err(){return Err(ValueError::invariant("drawing.candidate-assets-allocation").into())}return Ok(())
  }
  let Some(asset)=plan.assets.get(self.next)else{return Ok(())};
  if self.child.is_none(){if cx.fuel_remaining()<2{return Ok(())}let grant=cx.retained_grant();let Some((child,progress))=CandidateRaster::admit(identity,job,self.next,asset,self.png,self.uri,grant)else{return Ok(())};self.child=Some(child);cx.consume_retained(progress)?;cx.consume_fuel(2);return Ok(())}
  let child=self.child.as_mut().unwrap();
  if !child.ready(identity,job,self.next,asset){return child.advance(identity,job,self.next,asset,cx)}
  let grant=cx.retained_grant();let extra=std::mem::size_of::<RasterText>()+std::mem::size_of::<Option<CandidateRaster>>();if cx.fuel_remaining()<3||grant.maximum_items<3||grant.maximum_copy_bytes<extra||grant.maximum_depth==0{return Ok(())}
  let child_grant=RetainedCloneGrant{maximum_items:grant.maximum_items-2,maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant};let Some((uri,mut progress))=child.take(identity,job,self.next,asset,child_grant)else{return Ok(())};
  self.values.push(RasterText{index:self.next,uri});self.next+=1;self.child=None;progress.copied_items+=2;progress.copied_bytes+=extra;cx.consume_retained(progress)?;cx.consume_fuel(3);Ok(())
 }
 pub(super) fn take(&mut self,identity:SceneIdentity,job:u64,plan:&DocumentScenePlan,grant:RetainedCloneGrant)->Option<(Vec<RasterText>,RetainedCloneProgress)>{let bytes=std::mem::size_of::<Vec<RasterText>>();if !self.ready(identity,job,plan)||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return None}Some((std::mem::take(&mut self.values),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
 pub(super) fn cancel(&mut self){self.closing=true;if let Some(child)=&mut self.child{child.cancel()}}
 pub(super) fn terminal_is_empty(&self)->bool{self.child.as_ref().is_none_or(CandidateRaster::terminal_is_empty)&&self.values.capacity()==0&&self.retirement.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}
 pub(super) fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(child)=&self.child{if !child.terminal_is_empty(){return child.close_demand(body)}}if let Some(owner)=&self.retirement{if !owner.terminal_is_empty(){return owner.next_demand(body)}}Ok(RetirementDemand{depth:1,..Default::default()})}
 pub(super) fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PluginLifecycleFailure>{
  if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-assets-close-intent").into())}
  if let Some(child)=&mut self.child{if !child.terminal_is_empty(){return child.close_step(body,effect)}plugin_pay_unit(effect)?;self.child=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if let Some(owner)=&mut self.retirement{if !owner.terminal_is_empty(){return plugin_settle_poll(owner.step(body,effect))}plugin_pay_unit(effect)?;self.retirement=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  if self.values.capacity()!=0{plugin_pay_unit(effect)?;self.retirement=Some(ControlledRetirement::retain(std::mem::take(&mut self.values)));return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_pixels::RasterImage;
 use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
 use semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
 fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096},||Some(1),u64::MAX,1_000_000)}
 fn fixture()->(SceneIdentity,DocumentScenePlan){let data:serde_json::Value=serde_json::from_str(include_str!("../../🖼️asset/🧪️tests/🔣️.json")).unwrap();let pixels:Vec<u8>=serde_json::from_value(data["original"].clone()).unwrap();let image=RasterImage{width:data["width"].as_u64().unwrap() as u32,height:data["height"].as_u64().unwrap() as u32,pixels};let asset=RasterSceneAsset{id:data["id"].as_str().unwrap().into(),image:paged_raster_fixture(image)};let identity=SceneIdentity{instance:data["instance"].as_u64().unwrap() as u32,base:data["base"].as_u64().unwrap(),generation:data["generation"].as_u64().unwrap(),revision:[data["revisionByte"].as_u64().unwrap() as u8;32]};(identity,DocumentScenePlan{assets:vec![asset],nodes:Vec::new()})}
 fn close(stage:&mut CandidateAssets,caller:&mut OriginalJobFixtureCaller){stage.cancel();for _ in 0..10000{if stage.terminal_is_empty(){return}caller.turn(grant(),|cx|{let demand=stage.close_demand(4096)?;let loan=cx.retained_grant();original_lifecycle_effect_step(cx,loan,demand,|_,effect|{let step=stage.close_step(4096,effect)?;Ok((PluginLifecycleStep::retained(step,stage.terminal_is_empty()),stage.terminal_is_empty()))}).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}panic!("candidate assets did not retire")}
 #[test]
 fn candidate_assets_match_the_shared_pixel_and_png_oracle(){
  let(identity,plan)=fixture();let mut caller=caller();let mut stage=CandidateAssets::new(identity,9,&plan,67_108_864,89_478_488);assert!(!stage.ready(identity,9,&plan));
  for _ in 0..10000{if stage.ready(identity,9,&plan){break}caller.turn(grant(),|cx|stage.advance(identity,9,&plan,cx)).unwrap()}assert!(stage.ready(identity,9,&plan));let denied=RetainedCloneGrant{maximum_items:0,..grant()};assert!(stage.take(identity,9,&plan,denied).is_none());assert!(!stage.ready(SceneIdentity{generation:identity.generation+1,..identity},9,&plan));
  let mut output=None;caller.turn(grant(),|cx|{let(value,progress)=stage.take(identity,9,&plan,cx.retained_grant()).unwrap();output=Some(value);cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(())}).unwrap();assert!(stage.terminal_is_empty());let values=output.unwrap();assert_eq!(values.len(),1);assert_eq!(values[0].index,0);
  let expected = b"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAAEElEQVR4AQEFAPr/AP8AAP8FAAH/+lyI0QAAAABJRU5ErkJggg==";
  use semio_framework_value::paged::Utf8Text;
  let uri = &values[0].uri;
  let actual = (0..uri.text_chunk_count()).flat_map(|index| uri.text_chunk(index).unwrap().bytes());
  assert!(actual.eq(expected.iter().copied()));
  let mut retired=ControlledRetirement::retain(values);for _ in 0..10000{if retired.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=retired.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|retired.step(4096,effect))?;Ok(())}).unwrap()}assert!(retired.terminal_is_empty());caller.retire(grant());
 }
 #[test]
 fn candidate_assets_cancel_and_reject_same_id_replacement(){
  let(identity,mut plan)=fixture();let mut caller=caller();let mut stage=CandidateAssets::new(identity,9,&plan,67_108_864,89_478_488);for _ in 0..3{caller.turn(grant(),|cx|stage.advance(identity,9,&plan,cx)).unwrap()}let replacement=RasterImage{width:1,height:1,pixels:vec![0,0,255,255]};plan.assets[0].image=paged_raster_fixture(replacement);assert!(caller.turn(grant(),|cx|stage.advance(identity,9,&plan,cx)).is_err());close(&mut stage,&mut caller);caller.retire(grant());
 }
}
