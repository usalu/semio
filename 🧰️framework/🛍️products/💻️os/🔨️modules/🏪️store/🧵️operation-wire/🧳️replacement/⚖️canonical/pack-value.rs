//! 📘 Verifies an original replacement against its exact Pack Value document or record body.
use super::{header,size_of};
use semio_framework_dsl_record::native_encoding::FieldProjectionSource;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_os_pack::record::{BorrowedPackDocumentCursor,BorrowedProjectedPackCursor};

enum Cursor{Document(BorrowedPackDocumentCursor),Raw(BorrowedProjectedPackCursor)}
pub(super) struct PackValueComparison{cursor:Cursor,offset:usize}

impl PackValueComparison{
 pub(super) fn new(maximum:usize)->Self{Self{cursor:Cursor::Document(BorrowedPackDocumentCursor::with_maximum_file_len(maximum)),offset:0}}
 pub(super) fn new_raw()->Self{Self{cursor:Cursor::Raw(BorrowedProjectedPackCursor::default()),offset:0}}
 pub(super) fn birth_demand()->RetirementDemand{RetirementDemand{capacity_bytes:size_of::<Self>(),copy_bytes:size_of::<Self>()+size_of::<Option<Box<Self>>>(),depth:1,..Default::default()}}
 pub(super) fn demands(&self)->Result<RetirementDemand,ValueError>{
  let (copy,capacity,depth)=match &self.cursor{
   Cursor::Document(cursor)=>(cursor.next_copy_byte_demand()?,cursor.next_capacity_byte_demand()?,cursor.next_depth_demand()?),
   Cursor::Raw(cursor)=>(cursor.next_minimum_copy_bytes(),cursor.next_capacity_byte_demand()?,cursor.next_advance_depth_demand()?),
  };
  Ok(RetirementDemand{copy_bytes:copy+1+size_of::<usize>(),capacity_bytes:capacity,depth,..Default::default()})
 }
 pub(super) fn advance(&mut self,source:&dyn FieldProjectionSource,wire:&[u8],effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{
  let mut byte=[0];
  let (complete,written,mut progress)=match &mut self.cursor{
   Cursor::Document(cursor)=>{let step=cursor.advance(source,semio_os_pack::pack_rt::wire_value_spec(),&mut byte,effect).map_err(|failure|failure.reason)?;(step.complete,step.written_bytes,step.progress)},
   Cursor::Raw(cursor)=>{let step=cursor.advance_intrinsic(source,1,&mut byte,effect).map_err(|failure|failure.reason)?;(step.complete,step.written_bytes,step.progress)},
  };
  let end=self.offset+written;
  if written!=0{progress.copied_bytes+=written+size_of::<usize>();}
  if wire.get(self.offset..end)!=Some(&byte[..written])||complete&&end!=wire.len(){
   return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"replacement input differs from its admitted canonical Pack Value").with_retained_progress(progress));
  }
  self.offset=end;
  Ok((complete,progress))
 }
 pub(super) fn close_demands(&self)->Result<RetirementDemand,ValueError>{
  if self.terminal_is_empty(){return Ok(RetirementDemand{release_bytes:size_of::<Self>(),..header::<Option<Box<Self>>>()})}
  match &self.cursor{Cursor::Document(cursor)=>cursor.retirement_demands(),Cursor::Raw(cursor)=>cursor.retirement_demands()}
 }
 pub(super) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  match &mut self.cursor{Cursor::Document(cursor)=>cursor.close(effect).map(|step|step.progress).map_err(|failure|failure.reason),Cursor::Raw(cursor)=>cursor.close(effect).map(|step|step.progress).map_err(|failure|failure.reason)}
 }
 pub(super) fn terminal_is_empty(&self)->bool{match &self.cursor{Cursor::Document(cursor)=>cursor.terminal_is_empty(),Cursor::Raw(cursor)=>cursor.terminal_is_empty()}}
}
