//! 🖼️ Candidate assets are encoded in plan order and stay private until every owner closes.
use super::*;
use semio_s_artifact_draw_drawing_scene_canvas_output::candidate_raster::CandidateRaster;

fn reserve_values<F>(values:&mut Vec<RasterText>,count:usize,effect:&mut RetainedAllocationEffect<'_>,reserve:F)->Result<RetainedCloneStep,ValueError> where F:FnOnce(&mut Vec<RasterText>,usize)->Result<(),std::collections::TryReserveError>{
 if effect.actual().is_some()||values.capacity()!=0{return Err(ValueError::invariant("drawing.candidate-assets-allocation-marker"))}if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*effect.actual()=Some(0);let reserved=reserve(values,count);let actual=values.capacity().checked_mul(std::mem::size_of::<RasterText>()).ok_or_else(||ValueError::invariant("drawing.candidate-assets-extent"))?;*effect.actual()=Some(actual);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Vec<RasterText>>(),retained_capacity_bytes:actual,..Default::default()};if reserved.is_err(){return Err(ValueError::invariant("drawing.candidate-assets-allocation"))}if actual>effect.grant().maximum_capacity_bytes{return Err(ValueError::invariant("drawing.candidate-assets-allocation-exceeded").with_retained_progress(progress))}Ok(RetainedCloneStep::Progress(progress))
}

pub(super) struct CandidateAssets{
 identity:SceneIdentity,job:u64,plan:PublicationPlanBinding,png:usize,uri:usize,next:usize,node:usize,byte:usize,duplicate:usize,baseline_at:usize,baseline_end:usize,matched:bool,values:Vec<RasterText>,child:Option<CandidateRaster>,retirement:Option<ControlledRetirement<Vec<RasterText>>>,closing:bool,taken:bool,
}
impl CandidateAssets{
 pub(super) fn new(identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>,png:usize,uri:usize)->Self{Self{identity,job,plan:plan.binding(),png,uri,next:0,node:0,byte:0,duplicate:0,baseline_at:0,baseline_end:usize::MAX,matched:false,values:Vec::new(),child:None,retirement:None,closing:false,taken:false}}
 fn matches(&self,identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>)->bool{self.identity.matches(identity)&&self.job==job&&self.plan==plan.binding()}
 pub(super) fn ready(&self,identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>)->bool{self.matches(identity,job,plan)&&!self.closing&&!self.taken&&self.next==plan.assets.len()&&self.child.is_none()}
 pub(super) fn advance(&mut self,identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{self.advance_reusing(identity,job,plan,None,cx)}
 pub(super) fn advance_reusing(&mut self,identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>,baseline:Option<(&DocumentScenePlan,&[RasterText])>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.matches(identity,job,plan)||self.closing||self.taken{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.candidate-assets-stale").into())}
  if cx.should_yield()||cx.fuel_remaining()==0{return Ok(())}
  if self.values.capacity()<plan.assets.len(){
   let capacity=plan.assets.len().checked_mul(std::mem::size_of::<RasterText>()).ok_or_else(||ValueError::invariant("drawing.candidate-assets-extent"))?;let copied=std::mem::size_of::<Vec<RasterText>>();let demand=RetirementDemand{copy_bytes:copied,capacity_bytes:capacity,depth:1,..Default::default()};
   if !cx.admit_work_step(demand)?{return Ok(())}let grant=cx.retained_grant();
   let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|reserve_values(&mut self.values,plan.assets.len(),effect,|values,count|values.try_reserve_exact(count)))? else{return Ok(())};
   semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result,work})?;return Ok(())
  }
  let Some(asset)=plan.assets.get(self.next)else{return Ok(())};
  if self.child.is_none(){
   let copied=4*std::mem::size_of::<usize>()+std::mem::size_of::<bool>();let grant=cx.retained_grant();
   if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copied{return Ok(())}
   if !self.matched {
    if let Some(node)=plan.nodes.get(self.node){
     if let (true,semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent::Image{asset:reference,..})=(node.visible,&node.content){
      let left=asset.id.as_bytes();let right=reference.as_bytes();
      if left.len()!=right.len(){self.node+=1;self.byte=0}else if self.byte==left.len(){self.matched=true;self.byte=0}else if left[self.byte]==right[self.byte]{self.byte+=1}else{self.node+=1;self.byte=0}
     }else if node.visible&&node.content.pattern_assets().into_iter().flatten().any(|key|key.eq_str(&asset.id)){self.matched=true;self.byte=0}else{self.node+=1;self.byte=0}
    }else{self.next+=1;self.node=0;self.byte=0}
   }else if self.duplicate<self.next{
    let left=asset.id.as_bytes();let right=plan.assets[self.duplicate].id.as_bytes();
    if left.len()!=right.len(){self.duplicate+=1;self.byte=0}else if self.byte==left.len(){self.next+=1;self.node=0;self.byte=0;self.duplicate=0;self.matched=false}else if left[self.byte]==right[self.byte]{self.byte+=1}else{self.duplicate+=1;self.byte=0}
   }else if let Some((base,texts))=baseline.filter(|(_,texts)|self.baseline_at<self.baseline_end.min(texts.len())){
    let end=self.baseline_end.min(texts.len());let middle=self.baseline_at+(end-self.baseline_at)/2;let previous=&texts[middle];let old=base.assets.get(self.next);
    if previous.index==self.next&&previous.uri.is_some()&&old.is_some_and(|old|old.id==asset.id&&std::sync::Arc::ptr_eq(&old.image,&asset.image)){
     let bytes=std::mem::size_of::<RasterText>()+6*std::mem::size_of::<usize>()+std::mem::size_of::<bool>();
     if grant.maximum_copy_bytes<bytes||grant.maximum_items==0{return Ok(())}
     self.values.push(RasterText{index:self.next,uri:None,baseline:Some(middle)});self.next+=1;self.node=0;self.byte=0;self.duplicate=0;self.baseline_at=0;self.baseline_end=usize::MAX;self.matched=false;
     cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(())
    }
    if previous.index<self.next{self.baseline_at=middle+1}else{self.baseline_end=middle}
   }else{
    if cx.fuel_remaining()<2{return Ok(())}let Some((child,progress))=CandidateRaster::admit(identity,job,self.next,asset,self.png,self.uri,grant)else{return Ok(())};self.child=Some(child);cx.consume_retained(progress)?;cx.consume_fuel(2);return Ok(())
   }
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;cx.consume_fuel(1);return Ok(())
  }
  let child=self.child.as_mut().unwrap();
  if !child.ready(identity,job,self.next,asset){return child.advance(identity,job,self.next,asset,cx)}
  let grant=cx.retained_grant();let extra=std::mem::size_of::<RasterText>()+std::mem::size_of::<Option<CandidateRaster>>()+6*std::mem::size_of::<usize>()+std::mem::size_of::<bool>();if cx.fuel_remaining()<3||grant.maximum_items<3||grant.maximum_copy_bytes<extra||grant.maximum_depth==0{return Ok(())}
  let child_grant=RetainedCloneGrant{maximum_items:grant.maximum_items-2,maximum_copy_bytes:grant.maximum_copy_bytes-extra,..grant};let Some((uri,mut progress))=child.take(identity,job,self.next,asset,child_grant)else{return Ok(())};
  self.values.push(RasterText{index:self.next,uri:Some(uri),baseline:None});self.next+=1;self.node=0;self.byte=0;self.duplicate=0;self.baseline_at=0;self.baseline_end=usize::MAX;self.matched=false;self.child=None;progress.copied_items+=2;progress.copied_bytes+=extra;cx.consume_retained(progress)?;cx.consume_fuel(3);Ok(())
 }
 pub(super) fn take(&mut self,identity:SceneIdentity,job:u64,plan:PublicationPlan<'_>,grant:RetainedCloneGrant)->Option<(Vec<RasterText>,RetainedCloneProgress)>{let bytes=std::mem::size_of::<Vec<RasterText>>()+std::mem::size_of::<bool>();if !self.ready(identity,job,plan)||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return None}self.taken=true;Some((std::mem::take(&mut self.values),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))}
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
 use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneNode,DocumentSceneContent};
 fn image_node(id:&str)->DocumentSceneNode{DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:id.into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:String::new(),visible:true,content:DocumentSceneContent::Image{asset:id.into(),width:1.0,height:1.0,crop:None}}}
 use semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
 fn caller()->OriginalJobFixtureCaller{OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096},||Some(1),u64::MAX,1_000_000)}
 fn fixture()->(SceneIdentity,DocumentScenePlan){let data:serde_json::Value=serde_json::from_str(include_str!("../../🖼️asset/🧪️tests/🔣️.json")).unwrap();let pixels:Vec<u8>=serde_json::from_value(data["original"].clone()).unwrap();let image=RasterImage{width:data["width"].as_u64().unwrap() as u32,height:data["height"].as_u64().unwrap() as u32,pixels};let asset=RasterSceneAsset{picture:None,id:data["id"].as_str().unwrap().into(),image:paged_raster_fixture(image)};let identity=SceneIdentity{instance:data["instance"].as_u64().unwrap() as u32,base:data["base"].as_u64().unwrap(),generation:data["generation"].as_u64().unwrap(),revision:[data["revisionByte"].as_u64().unwrap() as u8;32]};(identity,DocumentScenePlan{nodes:vec![image_node(&asset.id)],assets:vec![asset]})}
 fn close(stage:&mut CandidateAssets,caller:&mut OriginalJobFixtureCaller){stage.cancel();for _ in 0..10000{if stage.terminal_is_empty(){return}caller.turn(grant(),|cx|{let demand=stage.close_demand(4096)?;let loan=cx.retained_grant();original_lifecycle_effect_step(cx,loan,demand,|_,effect|{let step=stage.close_step(4096,effect)?;Ok((PluginLifecycleStep::retained(step,stage.terminal_is_empty()),stage.terminal_is_empty()))}).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}panic!("candidate assets did not retire")}
 #[test]
 fn oversized_allocation_retains_its_physical_receipt(){
  use semio_s_artifact_draw_drawing_scene::preparation::testkit::effect_turn;
  let mut values=Vec::new();let allowance=std::mem::size_of::<RasterText>();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<Vec<RasterText>>(),maximum_capacity_bytes:allowance,maximum_depth:1,..Default::default()};
  let(result,actual)=effect_turn(loan,|effect|{let result=reserve_values(&mut values,1,effect,|values,count|values.try_reserve_exact(count*2));(result,*effect.actual())});let error=result.err().expect("over-allocation must be refused");let retained=values.capacity()*allowance;assert!(retained>allowance);assert_eq!(actual,Some(retained));assert_eq!(error.retained_progress().retained_capacity_bytes,retained);
  let mut owner=ControlledRetirement::retain(values);for _ in 0..10000{if owner.terminal_is_empty(){break}effect_turn(grant(),|effect|{let _=owner.step(4096,effect);});}assert!(owner.terminal_is_empty());
 }
 #[test]
 fn candidate_assets_match_the_shared_pixel_and_png_oracle(){
  let(identity,plan)=fixture();let mut caller=caller();let mut stage=CandidateAssets::new(identity,9,(&plan).into(),67_108_864,89_478_488);assert!(!stage.ready(identity,9,(&plan).into()));
  for _ in 0..10000{if stage.ready(identity,9,(&plan).into()){break}caller.turn(grant(),|cx|stage.advance(identity,9,(&plan).into(),cx)).unwrap()}assert!(stage.ready(identity,9,(&plan).into()));let denied=RetainedCloneGrant{maximum_items:0,..grant()};assert!(stage.take(identity,9,(&plan).into(),denied).is_none());let short=RetainedCloneGrant{maximum_copy_bytes:std::mem::size_of::<Vec<RasterText>>(),..grant()};assert!(stage.take(identity,9,(&plan).into(),short).is_none());assert!(stage.ready(identity,9,(&plan).into()));assert!(!stage.ready(SceneIdentity{generation:identity.generation+1,..identity},9,(&plan).into()));
  let mut output=None;caller.turn(grant(),|cx|{let(value,progress)=stage.take(identity,9,(&plan).into(),cx.retained_grant()).unwrap();output=Some(value);cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(())}).unwrap();assert!(stage.terminal_is_empty());assert!(!stage.ready(identity,9,(&plan).into()));assert!(stage.take(identity,9,(&plan).into(),grant()).is_none());let values=output.unwrap();assert_eq!(values.len(),1);assert_eq!(values[0].index,0);
  let expected = b"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAAEElEQVR4AQEFAPr/AP8AAP8FAAH/+lyI0QAAAABJRU5ErkJggg==";
  let uri = values[0].uri.as_ref().unwrap();
  let actual = uri.bytes().iter();
  assert!(actual.eq(expected.iter().copied()));
  let mut retired=ControlledRetirement::retain(values);for _ in 0..10000{if retired.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=retired.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|retired.step(4096,effect))?;Ok(())}).unwrap()}assert!(retired.terminal_is_empty());caller.retire(grant());
 }
 #[test]
 fn candidate_assets_cancel_and_reject_same_id_replacement(){
  let(identity,mut plan)=fixture();let mut caller=caller();let mut stage=CandidateAssets::new(identity,9,(&plan).into(),67_108_864,89_478_488);for _ in 0..10000{if stage.child.is_some(){break}caller.turn(grant(),|cx|stage.advance(identity,9,(&plan).into(),cx)).unwrap()}assert!(stage.child.is_some());let replacement=RasterImage{width:1,height:1,pixels:vec![0,0,255,255]};plan.assets[0].image=paged_raster_fixture(replacement);assert!(caller.turn(grant(),|cx|stage.advance(identity,9,(&plan).into(),cx)).is_err());close(&mut stage,&mut caller);caller.retire(grant());
 }
 #[test]
 fn candidate_assets_select_the_neutral_references(){
  let corpus:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️references.json")).unwrap();
  for case in corpus["cases"].as_array().unwrap(){
   let(identity,mut plan)=fixture();let image=plan.assets[0].image.clone();
   plan.assets=case["assets"].as_array().unwrap().iter().map(|id|RasterSceneAsset{picture:None,id:id.as_str().unwrap().into(),image:image.clone()}).collect();
   plan.nodes=case["references"].as_array().unwrap().iter().map(|reference|{let mut node=image_node(reference["asset"].as_str().unwrap());node.visible=reference["visible"].as_bool().unwrap();node}).collect();
   let mut caller=caller();let mut stage=CandidateAssets::new(identity,9,(&plan).into(),67_108_864,89_478_488);
   for _ in 0..100000{if stage.ready(identity,9,(&plan).into()){break}caller.turn(grant(),|cx|stage.advance(identity,9,(&plan).into(),cx)).unwrap()}
   assert!(stage.ready(identity,9,(&plan).into()));let mut output=None;caller.turn(grant(),|cx|{let(values,progress)=stage.take(identity,9,(&plan).into(),cx.retained_grant()).unwrap();output=Some(values);cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(())}).unwrap();let values=output.unwrap();
   let expected:Vec<usize>=serde_json::from_value(case["indices"].clone()).unwrap();assert_eq!(values.iter().map(|value|value.index).collect::<Vec<_>>(),expected,"{}",case["name"]);
   let mut binding=super::super::scene_bindings::SceneBindings::new(identity,9,(&plan).into(),&values,false);for _ in 0..100000{if binding.ready(identity,9,(&plan).into(),&values){break}caller.turn(grant(),|cx|binding.advance(identity,9,(&plan).into(),&values,cx)).unwrap()}assert!(binding.ready(identity,9,(&plan).into(),&values));
   for(index,node)in plan.nodes.iter().enumerate(){let DocumentSceneContent::Image{asset,..}=&node.content else{unreachable!()};let first=plan.assets.iter().position(|candidate|candidate.id.as_str()==asset.as_str()).unwrap();assert_eq!(binding.row(index),Some((index,Some(first))))}
   {use semio_framework_pack_json::{JsonWriteNode,JsonWriteSource};let frame=super::super::scene_json_source::SceneFrame::new(1.0,1.0);let source=super::super::scene_json_source::SceneJsonSource::new((&plan).into(),&values,&binding,Some(&frame),false).unwrap();for(index,node)in plan.nodes.iter().enumerate(){let DocumentSceneContent::Image{asset,..}=&node.content else{unreachable!()};assert!(matches!(source.node_at_path(&[index+1,7,0]).unwrap(),JsonWriteNode::String(id) if id==asset.as_str()));}}
   let mut bindings=ControlledRetirement::retain(binding);for _ in 0..10000{if bindings.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=bindings.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|bindings.step(4096,effect))?;Ok(())}).unwrap()}assert!(bindings.terminal_is_empty());
   let mut owner=ControlledRetirement::retain(values);for _ in 0..10000{if owner.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=owner.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|owner.step(4096,effect))?;Ok(())}).unwrap()}assert!(owner.terminal_is_empty());caller.retire(grant());
  }
 }

 #[test]
 fn reveal_builds_a_new_roster_for_the_new_generation(){
  let(identity,mut plan)=fixture();plan.nodes[0].visible=false;let mut caller=caller();let mut hidden=CandidateAssets::new(identity,9,(&plan).into(),67_108_864,89_478_488);
  for _ in 0..10000{if hidden.ready(identity,9,(&plan).into()){break}caller.turn(grant(),|cx|hidden.advance(identity,9,(&plan).into(),cx)).unwrap()}assert!(hidden.ready(identity,9,(&plan).into()));assert!(!hidden.ready(SceneIdentity{generation:identity.generation+1,..identity},9,(&plan).into()));
  let mut old=None;caller.turn(grant(),|cx|{let(value,progress)=hidden.take(identity,9,(&plan).into(),cx.retained_grant()).unwrap();old=Some(value);cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(())}).unwrap();let old=old.unwrap();assert!(old.is_empty());let mut retired=ControlledRetirement::retain(old);for _ in 0..10000{if retired.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=retired.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|retired.step(4096,effect))?;Ok(())}).unwrap()}assert!(retired.terminal_is_empty());
  plan.nodes[0].visible=true;let next=SceneIdentity{generation:identity.generation+1,..identity};let mut shown=CandidateAssets::new(next,10,(&plan).into(),67_108_864,89_478_488);for _ in 0..10000{if shown.ready(next,10,(&plan).into()){break}caller.turn(grant(),|cx|shown.advance(next,10,(&plan).into(),cx)).unwrap()}assert!(shown.ready(next,10,(&plan).into()));let mut fresh=None;caller.turn(grant(),|cx|{let(value,progress)=shown.take(next,10,(&plan).into(),cx.retained_grant()).unwrap();fresh=Some(value);cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(())}).unwrap();let values=fresh.unwrap();assert_eq!(values.len(),1);assert_eq!(values[0].index,0);let mut retired=ControlledRetirement::retain(values);for _ in 0..10000{if retired.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=retired.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|retired.step(4096,effect))?;Ok(())}).unwrap()}assert!(retired.terminal_is_empty());caller.retire(grant());
 }

}
