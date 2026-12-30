use semio_framework_value::work::RetainedWorkLedger;
use super::collection::CollectedNode;
use std::mem::size_of;

/// 📍️ The indexed parent and insertion point of the replacement layer.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Placement {pub parent:Option<usize>,pub insert:usize,pub between:bool,pub hidden:usize}

/// 🧭️ Computes placement over an inspected owner; its caller must fund and retire this owner.
/// The result must be copied into the next owner before transferring the rows.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionPlacement {rows:Vec<CollectedNode>,cursor:usize,first:usize,last:usize,common:Option<usize>,left:Option<usize>,right:Option<usize>,branch:usize,position:usize,below:usize,hidden:usize,between:bool,aligning:bool,phase:u8}

impl SelectionPlacement {
 /// 🏁️ Takes rows only after selection inspection succeeds.
 pub fn new(rows:Vec<CollectedNode>)->Self {Self{rows,cursor:0,first:usize::MAX,last:usize::MAX,common:None,left:None,right:None,branch:0,position:0,below:0,hidden:0,between:false,aligning:false,phase:0}}
 /// 👁️ Borrows the completed indexed rows.
 pub fn rows(&self)->Option<&[CollectedNode]> {if self.phase==4 {Some(&self.rows)} else {None}}
 /// 🎯️ Borrows the completed placement summary.
 pub fn result(&self)->Option<Placement> {if self.phase==4 {Some(Placement{parent:self.common,insert:self.position-self.below,between:self.between,hidden:self.hidden})} else {None}}
 /// 📦️ Transfers the inspected rows to another retained owner without copying.
 pub fn take_rows(&mut self,work:&mut RetainedWorkLedger)->Option<Vec<CollectedNode>> {if self.phase!=4 || !work.copy_bytes(0) {return None;}self.phase=5;Some(std::mem::take(&mut self.rows))}
 /// ⏭️ Performs one paid scan or one bounded parent-chain transition.
 pub fn step(&mut self,cancelled:bool,work:&mut RetainedWorkLedger)->Result<bool,&'static str> {
  if cancelled {return Err("raster.merge-placement-cancelled");}
  if self.phase>=4 {return Ok(self.phase==4);}
  if !work.copy_bytes(size_of::<CollectedNode>()) {return Ok(false);}
  match self.phase {
   0=>{
    if self.cursor==self.rows.len() {if self.first==usize::MAX{return Err("raster.merge-placement-empty");}self.cursor=0;self.phase=1;return Ok(false);}
    let row=self.rows[self.cursor];
    if row.root {if row.shown {if self.first==usize::MAX {self.first=self.cursor;self.common=row.parent;}self.last=self.cursor;} else {self.hidden+=1;}}
    self.cursor+=1;
   },
   1=>{
    if self.aligning {
     if self.left==self.right {self.common=self.left;self.aligning=false;self.cursor+=1;}
     else {
      let left_depth=self.left.map_or(-1,|i|i16::from(self.rows[i].depth));let right_depth=self.right.map_or(-1,|i|i16::from(self.rows[i].depth));
      if left_depth>=right_depth {self.left=self.left.and_then(|i|self.rows[i].parent);}
      if right_depth>=left_depth {self.right=self.right.and_then(|i|self.rows[i].parent);}
     }
    } else if self.cursor==self.rows.len() {self.branch=self.last;self.phase=2;}
    else if self.rows[self.cursor].root&&self.rows[self.cursor].shown {self.left=self.common;self.right=self.rows[self.cursor].parent;self.aligning=true;}
    else {self.cursor+=1;}
   },
   2=>{
    if self.rows[self.branch].parent==self.common {
     self.position=self.rows[self.branch].child.checked_add(usize::from(self.branch!=self.last)).ok_or("raster.merge-placement-overflow")?;self.cursor=0;self.phase=3;
    } else {self.branch=self.rows[self.branch].parent.ok_or("raster.merge-placement-parent")?;}
   },
   3=>{
    if self.cursor==self.rows.len() {if self.below>self.position{return Err("raster.merge-placement-range");}self.phase=4;return Ok(true);}
    let row=self.rows[self.cursor];
    if row.root&&row.shown&&row.parent==self.common&&row.child<self.position {self.below+=1;}
    if self.cursor>self.first&&self.cursor<self.last&&row.shown&&!row.group&&!row.inside {self.between=true;}
    self.cursor+=1;
   },
   _=>return Err("raster.merge-placement-phase"),
  }
  Ok(false)
 }
}
