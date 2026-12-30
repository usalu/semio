use semio_framework_value::work::RetainedWorkLedger;
use semio_s_artifact_raster_raster_model::{layer_blend_mode,layer_clipping,layer_opacity,layer_visible,RasterBlendMode,RasterLayerNode};
use super::{collection::CollectedNode,layer_at};
use std::mem::size_of;

fn locked(node:&RasterLayerNode)->bool {match node {RasterLayerNode::Pixel{locked,..}|RasterLayerNode::Group{locked,..}|RasterLayerNode::Adjustment{locked,..}=>*locked}}

/// 🔎️ Checks visibility, structural locks and clipping without replacing the collected owner.
/// The enclosing owner must settle ledger receipts, meter each step, and retire this owner on cancellation or refusal.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionInspection {rows:Vec<CollectedNode>,bases:[usize;33],parents:[usize;33],cursor:usize,taken:usize,only_group:bool,phase:u8}

impl SelectionInspection {
 /// 🏁️ Takes the completed collection; the source document must remain identical and immutable.
 pub fn new(rows:Vec<CollectedNode>)->Self {Self{rows,bases:[usize::MAX;33],parents:[usize::MAX;33],cursor:0,taken:0,only_group:false,phase:0}}
 /// 👁️ Borrows output only after the inspection succeeds.
 pub fn rows(&self)->Option<&[CollectedNode]> {if self.phase==4 {Some(&self.rows)} else {None}}
 /// 📦️ Transfers the inspected rows to another retained owner without copying.
 pub fn take_rows(&mut self,work:&mut RetainedWorkLedger)->Option<Vec<CollectedNode>> {if self.phase!=4 || !work.copy_bytes(0) {return None;}self.phase=5;Some(std::mem::take(&mut self.rows))}
 /// ⏭️ Inspects one node per funded step, returning the original refusal ordering.
 pub fn step(&mut self,layers:&[RasterLayerNode],cancelled:bool,work:&mut RetainedWorkLedger)->Result<bool,&'static str> {
  if cancelled {return Err("raster.merge-inspection-cancelled");}
  if self.phase>=4 {return Ok(self.phase==4);}
  if !work.copy_bytes(size_of::<CollectedNode>()) {return Ok(false);}
  match self.phase {
   0=>{
    if self.cursor==self.rows.len() {self.phase=1;return Ok(false);}
    let at=self.cursor;let mut reverse=[0usize;33];let mut len=0;let mut next=Some(at);
    while let Some(index)=next {
     if len==33 || index>=self.rows.len() {return Err("raster.merge-inspection-index");}
     let row=&self.rows[index];reverse[len]=row.child;len+=1;
     if row.parent.is_some_and(|parent|parent>=index) {return Err("raster.merge-inspection-index");}
     next=row.parent;
    }
    reverse[..len].reverse();let node=layer_at(layers,&reverse[..len]).ok_or("raster.merge-source-path-changed")?;
    let depth=len-1;let parent=self.rows[at].parent;let scope=parent.unwrap_or(usize::MAX);
    if self.parents[depth]!=scope {self.parents[depth]=scope;self.bases[depth]=usize::MAX;}
    let previous=self.bases[depth];let base=if layer_clipping(node)&&previous!=usize::MAX {previous}else{at};
    if base==at {self.bases[depth]=at;}
    let parent_shown=parent.map_or(true,|index|self.rows[index].shown);
    let parent_inside=parent.is_some_and(|index|self.rows[index].inside);
    let parent_locked=parent.is_some_and(|index|self.rows[index].locked);
    let own_visible=layer_visible(node);let shown=parent_shown&&(base==at||self.rows[base].own_visible)&&own_visible;
    let own_locked=locked(node);let taken=self.rows[at].root&&shown;
    let mode=layer_blend_mode(node);let blend=match mode {RasterBlendMode::Normal=>0,RasterBlendMode::Multiply=>1,RasterBlendMode::Screen=>2,_=>3};
    let masked=match node {RasterLayerNode::Pixel{mask,..}|RasterLayerNode::Group{mask,..}=>mask.as_ref().is_some_and(|mask|mask.enabled),RasterLayerNode::Adjustment{..}=>false};
    if taken {self.taken+=1;self.only_group=matches!(node,RasterLayerNode::Group{..});}
    let row=&mut self.rows[at];row.base=base;row.group=matches!(node,RasterLayerNode::Group{..});row.clipping=layer_clipping(node);row.adjustment=matches!(node,RasterLayerNode::Adjustment{..});row.neutral=!masked&&layer_opacity(node)>=1.0&&mode==RasterBlendMode::Normal;row.blend=blend;row.own_visible=own_visible;row.shown=shown;row.inside=parent_inside||taken;row.holds=taken;row.locked=parent_locked||own_locked;row.subtree_locked=own_locked;
    self.cursor+=1;
   },
   1=>{
    if self.cursor==0 {
     if self.taken==0 || self.taken==1&&!self.only_group {return Err("raster.merge-needs-two");}
     self.phase=2;return Ok(false);
    }
    self.cursor-=1;let row=self.rows[self.cursor];
    if let Some(parent)=row.parent {self.rows[parent].subtree_locked|=row.subtree_locked;self.rows[parent].holds|=row.holds;}
   },
   2=>{
    if self.cursor==self.rows.len() {self.phase=3;self.cursor=0;return Ok(false);}
    let row=self.rows[self.cursor];
    if row.root&&row.shown&&(row.locked||row.subtree_locked) {return Err("raster-layer-locked");}
    self.cursor+=1;
   },
   3=>{
    if self.cursor==self.rows.len() {self.phase=4;return Ok(true);}
    let row=self.rows[self.cursor];
    if row.shown&&row.base!=self.cursor&&row.inside!=self.rows[row.base].inside {return Err("raster.merge-clipping-split");}
    self.cursor+=1;
   },
   _=>return Err("raster.merge-inspection-phase"),
  }
  Ok(false)
 }
}
