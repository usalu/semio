//! 🧭️ Incremental view admission before optional meshopt conversion.
use super::{stored_range,StoredRangeError};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument,GltfJson};
const EXT:&str="EXT_meshopt_compression";
/// 🧾️ Exact scalar decision; stored ranges do not transfer the underlying bytes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ViewAdmissionStep { Pending, InvalidView, OverLimit, Missing, Empty, Bounds, Meshopt, Stored{buffer:usize,start:usize,end:usize} }
/// 🔎️ Scans one extension member per step under a caller-owned source.
#[derive(Default)]
pub struct ViewAdmission { member:usize,result:Option<ViewAdmissionStep> }
impl ViewAdmission {
 /// ⏭️ Admits one view without copying bytes or performing decompression.
 pub fn step(&mut self,document:&GltfDocument,buffers:&[Vec<u8>],index:usize,maximum:usize)->ViewAdmissionStep{
  if let Some(result)=self.result{return result}let Some(view)=document.buffer_views.get(index)else{return self.finish(ViewAdmissionStep::InvalidView)};if view.byte_length>maximum{return self.finish(ViewAdmissionStep::OverLimit)}
  if let Some(GltfJson::Object(members))=&view.extensions{if let Some((name,_))=members.get(self.member){self.member+=1;if name==EXT{return self.finish(ViewAdmissionStep::Meshopt)}return ViewAdmissionStep::Pending}}
  let result=match stored_range(buffers,view.buffer,view.byte_offset,view.byte_length){Ok(range)=>ViewAdmissionStep::Stored{buffer:view.buffer,start:range.start,end:range.end},Err(StoredRangeError::Missing)=>ViewAdmissionStep::Missing,Err(StoredRangeError::Empty)=>ViewAdmissionStep::Empty,Err(StoredRangeError::Bounds)=>ViewAdmissionStep::Bounds};self.finish(result)
 }
 fn finish(&mut self,result:ViewAdmissionStep)->ViewAdmissionStep{self.result=Some(result);result}
}
