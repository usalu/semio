//! 📐 Progressive viewer framing over candidate-painted geometry.
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent;
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
/// 🧮 Visits at most one node or one group per paid step.
pub struct FramingWork{index:usize,group:usize,eligible:bool,bounds:Option<[f64;4]>,done:bool}
impl FramingWork{
 pub fn new(document:&DrawingSnapshot)->Self{Self{index:0,group:0,eligible:true,bounds:document.artboard.as_ref().filter(|a|a.width>0.0&&a.height>0.0).map(|a|[0.0,0.0,a.width,a.height]),done:false}}
 pub fn done(&self)->bool{self.done}
 pub fn result(&self)->Option<[f64;4]>{self.done.then_some(self.bounds.unwrap_or([0.0,0.0,1024.0,1024.0]))}
 pub fn step(&mut self,scene:&PreparedScene,grant:RetainedCloneGrant)->RetainedCloneProgress{
  let bytes=std::mem::size_of::<Self>();if self.done||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Default::default()}
  let Some(node)=scene.plan.nodes.get(self.index)else{self.done=true;return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}};
  if !node.visible||!(node.opacity>0.0){self.index+=1;self.group=0;self.eligible=true;return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
  if let Some(group)=node.groups.get(self.group){self.eligible&=group.opacity>0.0;self.group+=1;return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}
  if self.eligible{if let Some(mut b)=scene.geometry.get(self.index).and_then(|g|g.geometry_bounds){
   b[2]=b[0]+(b[2]-b[0]);b[3]=b[1]+(b[3]-b[1]);
   let stroke=match &node.content{DocumentSceneContent::Path{stroke,..}|DocumentSceneContent::Glyphs{stroke,..}=>stroke.as_ref(),_=>None};let radius=stroke.map_or(0.0,|s|s.width*0.5);let dx=radius*node.transform[0].hypot(node.transform[2]);let dy=radius*node.transform[1].hypot(node.transform[3]);b=[b[0]-dx,b[1]-dy,b[2]+dx,b[3]+dy];
   self.bounds=Some(self.bounds.map_or(b,|a|[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])]));
  }}
  self.index+=1;self.group=0;self.eligible=true;RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}
 }
}
