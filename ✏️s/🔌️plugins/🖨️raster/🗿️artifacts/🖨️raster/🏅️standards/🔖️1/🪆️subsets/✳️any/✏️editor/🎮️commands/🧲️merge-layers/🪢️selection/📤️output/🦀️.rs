use semio_framework_value::work::RetainedWorkLedger;
use semio_s_artifact_raster_raster_model::RasterBlendMode;
use super::{collection::CollectedNode,placement::Placement,MergeNotes};
use std::mem::size_of;

/// 📤️ An ordered output entry held until its owner has accepted it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OutputStep {Pending,Removed(usize),Skipped(usize),Done}

/// 📝️ Computes merge notices and streams removed and skipped entries from retained rows.
/// The enclosing owner must settle ledger receipts, meter steps, copy held entries before acknowledgement and retire this owner on cancellation or failure.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectionOutput {rows:Vec<CollectedNode>,parent:Option<usize>,between:bool,hidden:usize,cursor:usize,removed:usize,skipped:usize,first:usize,first_other:usize,next_other:usize,shared:u8,inherited:bool,possible_blend:bool,any_adjustment:bool,group:bool,held:u8,held_index:usize,phase:u8}

impl SelectionOutput {
 /// 🏁️ Takes inspected rows and their completed placement.
 pub fn new(rows:Vec<CollectedNode>,placement:Placement)->Self {Self{rows,parent:placement.parent,between:placement.between,hidden:placement.hidden,cursor:0,removed:0,skipped:0,first:usize::MAX,first_other:usize::MAX,next_other:usize::MAX,shared:0,inherited:true,possible_blend:false,any_adjustment:false,group:false,held:0,held_index:0,phase:0}}
 /// 📚️ Borrows the retained rows while copying held entries.
 pub fn rows(&self)->&[CollectedNode] {&self.rows}
 /// 📦️ Transfers the finished rows to another retained owner without copying.
 pub fn take_rows(&mut self,work:&mut RetainedWorkLedger)->Option<Vec<CollectedNode>> {if self.phase!=3 || !work.copy_bytes(0) {return None;}self.phase=4;Some(std::mem::take(&mut self.rows))}
 /// ✅️ Releases the current output entry after funded copying.
 pub fn acknowledge(&mut self)->bool {let held=self.held!=0;self.held=0;held}
 /// 🔢️ Returns the exact output vector lengths after the notice scan.
 pub fn counts(&self)->Option<(usize,usize)> {if self.phase<2 {None}else{Some((self.removed,self.skipped))}}
 /// 📝️ Borrows the completed notice flags.
 pub fn notes(&self)->Option<MergeNotes> {if self.phase<2 {None}else{Some(MergeNotes{between:self.between,blend:!self.inherited&&self.possible_blend,group:self.group,adjustment:self.any_adjustment&&self.first_other<self.first,hidden:self.hidden})}}
 /// 🎨️ Returns the blend preserved by an eligible merge.
 pub fn blend(&self)->Option<RasterBlendMode> {if self.phase<2 {None}else{Some(if self.inherited {if self.shared==1 {RasterBlendMode::Multiply}else{RasterBlendMode::Screen}}else{RasterBlendMode::Normal})}}
 fn scoped(&self,at:usize)->bool {self.parent.map_or(true,|parent|at>parent&&at<self.rows[parent].end)}
 fn wrapper(&self,at:usize)->bool {let row=self.rows[at];self.scoped(at)&&!row.inside&&row.holds}
 fn other(&self,at:usize)->bool {let row=self.rows[at];row.shown&&!row.group&&!row.inside}
 fn skipped(&self,at:usize)->bool {let row=self.rows[at];let parent_holds=row.parent.map_or(true,|parent|self.rows[parent].holds);self.scoped(at)&&!row.inside&&!row.holds&&parent_holds}
 /// ⏭️ Performs one paid scan or emits one held entry.
 pub fn step(&mut self,cancelled:bool,work:&mut RetainedWorkLedger)->Result<OutputStep,&'static str> {
  if cancelled {return Err("raster.merge-output-cancelled");}
  if self.held!=0 {return Ok(if self.held==1 {OutputStep::Removed(self.held_index)} else {OutputStep::Skipped(self.held_index)});}
  if self.phase>=3 {return Ok(OutputStep::Done);}
  if !work.copy_bytes(size_of::<CollectedNode>()) {return Ok(OutputStep::Pending);}
  match self.phase {
   0=>{
    if self.cursor==self.rows.len() {
     if self.first==usize::MAX {return Err("raster.merge-output-empty");}
     self.inherited&=(self.shared==1||self.shared==2)&&!self.between;self.phase=1;return Ok(OutputStep::Pending);
    }
    let at=self.cursor;let row=self.rows[at];let taken=row.root&&row.shown;
    if self.other(at)&&self.first_other==usize::MAX {self.first_other=at;}
    if taken {self.removed+=1;
     if self.first==usize::MAX {self.first=at;self.shared=row.blend;}
     self.inherited&=row.parent==self.parent&&row.blend==self.shared&&!row.clipping&&!row.adjustment;
     self.any_adjustment|=row.adjustment;
    }
    else if self.skipped(at) {self.skipped+=1;}
    if (taken||self.wrapper(at))&&row.blend!=0&&self.first_other<at {self.possible_blend=true;}
    self.cursor+=1;
   },
   1=>{
    if self.cursor==0 {self.phase=2;return Ok(OutputStep::Pending);}
    self.cursor-=1;let at=self.cursor;let row=self.rows[at];
    if self.other(at) {self.next_other=at;}
    if self.wrapper(at)&&!row.neutral&&self.next_other<row.end {self.group=true;}
   },
   2=>{
    if self.cursor==self.rows.len() {self.phase=3;return Ok(OutputStep::Done);}
    let at=self.cursor;let row=self.rows[at];self.cursor+=1;
    if row.root&&row.shown {self.held=1;self.held_index=at;return Ok(OutputStep::Removed(at));}
    if self.skipped(at) {self.held=2;self.held_index=at;return Ok(OutputStep::Skipped(at));}
   },
   _=>return Err("raster.merge-output-phase"),
  }
  Ok(OutputStep::Pending)
 }
}
