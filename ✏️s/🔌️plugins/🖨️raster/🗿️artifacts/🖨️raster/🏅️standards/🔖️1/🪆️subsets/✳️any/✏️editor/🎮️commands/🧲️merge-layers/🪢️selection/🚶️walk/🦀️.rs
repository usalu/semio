use semio_s_artifact_raster_raster_model::RasterLayerNode;

/// 🚶️ One bounded tree-walk transition.
#[derive(Debug,PartialEq,Eq)]
pub enum WalkStep { Node, Continue, Done }

/// 🧭️ A resumable preorder walk that retains indices but borrows no document data.
#[derive(semio_framework_value::RetireOwned)]
pub struct MergeWalk { path:[usize;33], depth:usize, pending:bool, done:bool }

impl Default for MergeWalk {
 fn default()->Self { Self { path:[0;33], depth:0, pending:false, done:false } }
}

impl MergeWalk {
 /// 📍️ The current node's path, available after a node step.
 pub fn path(&self)->&[usize] { &self.path[..=self.depth] }
 /// ⏭️ Advances one node, descent or ascent without allocating.
 pub fn step(&mut self,root:&[RasterLayerNode])->Result<WalkStep,&'static str> {
  if self.done { return Ok(WalkStep::Done); }
  let mut siblings=root;
  for index in &self.path[..self.depth] {
   siblings=match siblings.get(*index) { Some(RasterLayerNode::Group{children,..})=>children, _=>return Err("raster.merge-source-path-changed") };
  }
  if self.pending {
   self.pending=false;
   match siblings.get(self.path[self.depth]) {
    Some(RasterLayerNode::Group{children,..}) if !children.is_empty()=>{
     if self.depth==32 {return Err("raster.merge-depth-budget");}
     self.depth+=1;self.path[self.depth]=0;
    },
    Some(_)=>self.path[self.depth]+=1,
    None=>return Err("raster.merge-source-path-changed"),
   }
   return Ok(WalkStep::Continue);
  }
  if self.path[self.depth]>=siblings.len() {
   if self.depth==0 {self.done=true;return Ok(WalkStep::Done);}
   self.depth-=1;self.path[self.depth]+=1;
   return Ok(WalkStep::Continue);
  }
  self.pending=true;Ok(WalkStep::Node)
 }
}
