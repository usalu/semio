//! 🗺️ Builds a funded, candidate-stamped map of visible scene records and their exact raster owners.
use semio_s_artifact_draw_drawing_scene::{asset::PreparedRasterUri,identity::SceneIdentity,preparation::{DocumentScenePlan,DocumentSceneContent}};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError,ValueRefusalKind,retirement::RetireOwned};
fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"drawing.viewer.scene-binding-invalid")}
/// 🧷 Each projected node names its original plan ordinal and optional exact asset ordinal.
#[derive(Clone,Copy)]
pub struct SceneBinding{pub node:usize,pub asset:Option<usize>}
semio_framework_value::artifact_retire_leaf!(SceneBinding);
/// 🧮 One byte comparison or one record transfer is performed per funded turn.
pub struct SceneBindings{source:SceneIdentity,build:u64,plan:usize,rows:Vec<SceneBinding>,node:usize,asset:usize,byte:usize,scanning:bool,done:bool,taken:bool}
impl SceneBindings{
 /// 🎟️ Moves an already-funded empty table with enough capacity for the entire plan.
 pub fn admit(source:SceneIdentity,build:u64,plan:&DocumentScenePlan,rows:Vec<SceneBinding>,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),Vec<SceneBinding>>{
  let bytes=std::mem::size_of::<Self>();
  if !source.matches(source)||build==0||!rows.is_empty()||rows.capacity()<plan.nodes.len()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err(rows)}
  Ok((Self{source,build,plan:std::ptr::from_ref(plan) as usize,rows,node:0,asset:0,byte:0,scanning:false,done:false,taken:false},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
 fn valid(&self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,images:&[PreparedRasterUri])->bool{
  self.source.matches(source)&&self.build==build&&self.plan==std::ptr::from_ref(plan) as usize&&images.len()==plan.assets.len()
 }
 /// ▶️ Holds the same scene and URI table through every action and refuses stale ownership.
 pub fn step(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,images:&[PreparedRasterUri],grant:RetainedCloneGrant)->RetainedWorkOutcome{
  if self.taken||self.done||!self.valid(source,build,plan,images){return RetainedWorkOutcome{result:Err(fault()),work:0}}
  let bytes=std::mem::size_of::<SceneBinding>()+3*std::mem::size_of::<usize>()+2*std::mem::size_of::<bool>();
  if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  if self.node==plan.nodes.len(){self.done=true;return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}}
  let node=&plan.nodes[self.node];
  if self.scanning{
   let DocumentSceneContent::Image{asset:id,..}=&node.content else{return RetainedWorkOutcome{result:Err(fault()),work:0}};
   let Some(asset)=plan.assets.get(self.asset)else{return RetainedWorkOutcome{result:Err(fault()),work:0}};
   if asset.id.len()!=id.len()||self.byte<id.len()&&asset.id.as_bytes()[self.byte]!=id.as_bytes()[self.byte]{self.asset+=1;self.byte=0}
   else if self.byte<id.len(){self.byte+=1}
   else if !images[self.asset].matches_asset(source,self.asset,asset){return RetainedWorkOutcome{result:Err(fault()),work:0}}
   else{self.rows.push(SceneBinding{node:self.node,asset:Some(self.asset)});self.node+=1;self.asset=0;self.byte=0;self.scanning=false}
  }else{
   match &node.content{
    DocumentSceneContent::Group{..}=>self.node+=1,
    DocumentSceneContent::Image{..}=>self.scanning=true,
    DocumentSceneContent::Path{..}|DocumentSceneContent::Glyphs{..}=>{self.rows.push(SceneBinding{node:self.node,asset:None});self.node+=1},
    _=>return RetainedWorkOutcome{result:Err(fault()),work:0},
   }
  }
  RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})),work:1}
 }
 pub fn ready(&self)->bool{self.done}
 /// 📤️ The map remains private until every original node and image was validated.
 pub fn take(&mut self,source:SceneIdentity,build:u64,plan:&DocumentScenePlan,images:&[PreparedRasterUri],grant:RetainedCloneGrant)->Option<(Vec<SceneBinding>,RetainedCloneProgress)>{
  let bytes=2*std::mem::size_of::<Vec<SceneBinding>>();
  if !self.done||!self.valid(source,build,plan,images)||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return None}
  self.done=false;self.taken=true;Some((std::mem::take(&mut self.rows),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
}
impl RetireOwned for SceneBindings{
 type RetirementCursor=<Vec<SceneBinding> as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{self.rows.retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
