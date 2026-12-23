//! 🗺️ Retained row and image bindings for one captured scene plan.
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{ValueError,retained_clone::RetainedCloneProgress};
use semio_s_artifact_draw_drawing_scene::{identity::SceneIdentity,preparation::{DocumentSceneContent,DocumentScenePlan}};
use super::scene_json_source::RasterText;

#[derive(semio_framework_value::RetireOwned)]
struct Row{node:usize,asset:Option<usize>}

/// 🔗️ An index owned by the exact scene and captured raster roster it describes.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct SceneBindings{
 instance:u32,base:u64,generation:u64,revision0:u64,revision1:u64,revision2:u64,revision3:u64,job:u64,
 plan:usize,nodes:usize,node_count:usize,plan_assets:usize,asset_count:usize,rasters:usize,raster_count:usize,
 rows:Vec<Row>,roster:usize,node:usize,asset:usize,byte:usize,raster:usize,checking:bool,assets_only:bool,done:bool,
}
fn revision(id:SceneIdentity)->[u64;4]{std::array::from_fn(|i|u64::from_le_bytes(id.revision[i*8..i*8+8].try_into().unwrap()))}
fn invalid(message:&'static str)->OriginalTurnFailure{ValueError::invariant(message).into()}
impl SceneBindings{
 pub(super) fn new(id:SceneIdentity,job:u64,plan:&DocumentScenePlan,assets:&[RasterText],assets_only:bool)->Self{
  let [revision0,revision1,revision2,revision3]=revision(id);
  Self{instance:id.instance,base:id.base,generation:id.generation,revision0,revision1,revision2,revision3,job,plan:std::ptr::from_ref(plan) as usize,nodes:plan.nodes.as_ptr() as usize,node_count:plan.nodes.len(),plan_assets:plan.assets.as_ptr() as usize,asset_count:plan.assets.len(),rasters:assets.as_ptr() as usize,raster_count:assets.len(),rows:Vec::new(),roster:0,node:0,asset:0,byte:0,raster:0,checking:false,assets_only,done:false}
 }
 pub(super) fn matches(&self,id:SceneIdentity,job:u64,plan:&DocumentScenePlan,assets:&[RasterText])->bool{
  id.instance!=0&&job!=0&&self.instance==id.instance&&self.base==id.base&&self.generation==id.generation&&[self.revision0,self.revision1,self.revision2,self.revision3]==revision(id)&&self.job==job&&self.plan==std::ptr::from_ref(plan) as usize&&self.nodes==plan.nodes.as_ptr() as usize&&self.node_count==plan.nodes.len()&&self.plan_assets==plan.assets.as_ptr() as usize&&self.asset_count==plan.assets.len()&&self.rasters==assets.as_ptr() as usize&&self.raster_count==assets.len()
 }
 pub(super) fn ready(&self,id:SceneIdentity,job:u64,plan:&DocumentScenePlan,assets:&[RasterText])->bool{self.done&&self.matches(id,job,plan,assets)}
 pub(super) fn row_count(&self)->usize{if self.done{self.rows.len()}else{0}}
 pub(super) fn row(&self,index:usize)->Option<(usize,Option<usize>)>{if !self.done{return None}self.rows.get(index).map(|row|(row.node,row.asset))}
 pub(super) fn advance(&mut self,id:SceneIdentity,job:u64,plan:&DocumentScenePlan,assets:&[RasterText],cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.matches(id,job,plan,assets){return Err(invalid("drawing.scene-bindings-stale"))}
  if self.done{return Ok(())}
  if assets.len()>plan.assets.len(){return Err(invalid("drawing.scene-bindings-asset-count"))}
  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0{return Ok(())}
  let grant=cx.retained_grant();
  if grant.maximum_items==0||grant.maximum_depth==0{return Ok(())}
  if !self.assets_only&&self.rows.capacity()<plan.nodes.len(){
   let capacity=plan.nodes.len().checked_mul(std::mem::size_of::<Row>()).ok_or_else(||invalid("drawing.scene-bindings-capacity"))?;
   if grant.maximum_capacity_bytes<capacity{return Ok(())}
   let result=self.rows.try_reserve_exact(plan.nodes.len());let actual=self.rows.capacity()*std::mem::size_of::<Row>();
   cx.consume_retained(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:actual,..Default::default()})?;cx.consume_fuel(1);
   if result.is_err(){return Err(invalid("drawing.scene-bindings-allocation"))}return Ok(())
  }
  let word=std::mem::size_of::<usize>();
  let bytes=if self.roster<assets.len(){word}else if self.assets_only||self.node==plan.nodes.len(){std::mem::size_of::<bool>()}else if self.checking{std::mem::size_of::<Row>()+4*word+std::mem::size_of::<bool>()}else{match &plan.nodes[self.node].content{
   DocumentSceneContent::Group{..}=>word,
   DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..}=>std::mem::size_of::<Row>()+word,
   DocumentSceneContent::Image{asset,..}=>{let candidate=plan.assets.get(self.asset).ok_or_else(||invalid("drawing.scene-bindings-missing-image"))?;let left=asset.as_bytes();let right=candidate.id.as_bytes();if left.len()!=right.len(){2*word}else if self.byte==left.len(){std::mem::size_of::<Row>()+3*word+std::mem::size_of::<bool>()}else if left[self.byte]==right[self.byte]{word}else{2*word}},
   DocumentSceneContent::Text{..}|DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..}=>return Err(invalid("drawing.scene-bindings-unresolved-node")),
  }};
  if grant.maximum_copy_bytes<bytes{return Ok(())}
  let copied;
  if self.roster<assets.len(){
   if assets[self.roster].index>=plan.assets.len()||self.roster>0&&assets[self.roster-1].index>=assets[self.roster].index{return Err(invalid("drawing.scene-bindings-asset-order"))}
   self.roster+=1;copied=std::mem::size_of::<usize>();
  }else if self.assets_only||self.node==plan.nodes.len(){self.done=true;copied=std::mem::size_of::<bool>();
  }else if self.checking{
   let raster=assets.get(self.raster).ok_or_else(||invalid("drawing.scene-bindings-missing-raster"))?;
   if raster.index>self.asset{return Err(invalid("drawing.scene-bindings-missing-raster"))}
   if raster.index==self.asset{self.rows.push(Row{node:self.node,asset:Some(self.asset)});self.node+=1;self.asset=0;self.byte=0;self.raster=0;self.checking=false}else{self.raster+=1}
   copied=std::mem::size_of::<Row>()+4*std::mem::size_of::<usize>()+std::mem::size_of::<bool>();
  }else{match &plan.nodes[self.node].content{
   DocumentSceneContent::Group{..}=>{self.node+=1;copied=std::mem::size_of::<usize>()},
   DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..}=>{self.rows.push(Row{node:self.node,asset:None});self.node+=1;copied=std::mem::size_of::<Row>()+std::mem::size_of::<usize>();},
   DocumentSceneContent::Image{asset,..}=>{
    let candidate=plan.assets.get(self.asset).ok_or_else(||invalid("drawing.scene-bindings-missing-image"))?;
    let left=asset.as_bytes();let right=candidate.id.as_bytes();
    if left.len()!=right.len(){self.asset+=1;self.byte=0;copied=2*std::mem::size_of::<usize>()}
    else if self.byte==left.len(){if plan.nodes[self.node].visible{self.checking=true;self.raster=0}else{self.rows.push(Row{node:self.node,asset:Some(self.asset)});self.node+=1;self.asset=0;self.byte=0}copied=std::mem::size_of::<Row>()+3*std::mem::size_of::<usize>()+std::mem::size_of::<bool>()}
    else if left[self.byte]==right[self.byte]{self.byte+=1;copied=std::mem::size_of::<usize>()}
    else{self.asset+=1;self.byte=0;copied=2*std::mem::size_of::<usize>()}
   },
   DocumentSceneContent::Text{..}|DocumentSceneContent::Boolean{..}|DocumentSceneContent::Trace{..}=>return Err(invalid("drawing.scene-bindings-unresolved-node")),
  }}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})?;cx.consume_fuel(1);Ok(())
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::{retained_clone::RetainedCloneGrant,retirement::controlled::ControlledRetirement};
 use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
 use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
 fn node(content:DocumentSceneContent)->DocumentSceneNode{DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:String::new(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:String::new(),visible:true,content}}
 #[test]
 fn filters_groups_and_binds_the_original_plan(){
  let id=SceneIdentity{instance:1,base:2,generation:3,revision:[4;32]};
  let plan=DocumentScenePlan{assets:Vec::new(),nodes:vec![node(DocumentSceneContent::Group{children:Vec::new(),isolation:false}),node(DocumentSceneContent::Path{segments:Vec::new(),fill_rule:FillRule::Nonzero,fill:None,stroke:None})]};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(731),Generation(1),RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096},||Some(1),u64::MAX,1_000_000);
  let mut binding=SceneBindings::new(id,9,&plan,&[],false);
  let denied=RetainedCloneGrant{maximum_items:0,..grant()};caller.turn(denied,|cx|binding.advance(id,9,&plan,&[],cx)).unwrap();assert_eq!(binding.row_count(),0);
  for _ in 0..10{if binding.ready(id,9,&plan,&[]){break}caller.turn(grant(),|cx|binding.advance(id,9,&plan,&[],cx)).unwrap()}
  assert!(binding.ready(id,9,&plan,&[]));assert_eq!(binding.row_count(),1);assert_eq!(binding.row(0),Some((1,None)));assert!(!binding.matches(SceneIdentity{generation:4,..id},9,&plan,&[]));
  let mut close=ControlledRetirement::retain(binding);for _ in 0..10000{if close.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=close.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|close.step(4096,effect))?;Ok(())}).unwrap()}assert!(close.terminal_is_empty());
  let image_plan=DocumentScenePlan{assets:Vec::new(),nodes:vec![node(DocumentSceneContent::Image{asset:"missing".into(),width:1.0,height:1.0,crop:None})]};
  let mut assets_only=SceneBindings::new(id,9,&image_plan,&[],true);caller.turn(grant(),|cx|assets_only.advance(id,9,&image_plan,&[],cx)).unwrap();
  assert!(assets_only.ready(id,9,&image_plan,&[]));assert_eq!(assets_only.row_count(),0);assert_eq!(assets_only.rows.capacity(),0);
  let mut close=ControlledRetirement::retain(assets_only);for _ in 0..10000{if close.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=close.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|close.step(4096,effect))?;Ok(())}).unwrap()}assert!(close.terminal_is_empty());
  let mut missing=SceneBindings::new(id,9,&image_plan,&[],false);assert!(caller.turn(grant(),|cx|missing.advance(id,9,&image_plan,&[],cx)).is_ok());assert!(caller.turn(grant(),|cx|missing.advance(id,9,&image_plan,&[],cx)).is_err());
  let mut close=ControlledRetirement::retain(missing);for _ in 0..10000{if close.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=close.next_demand(4096)?;let _=semio_framework_job::close_original_source_effect_step(cx,demand,|effect|close.step(4096,effect))?;Ok(())}).unwrap()}assert!(close.terminal_is_empty());caller.retire(grant());
 }
}
