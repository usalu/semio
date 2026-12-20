//! 📏️ Incremental byte sizing for original diagnostic message parts.
use super::parts::{RetainedDiagnosticPart,RetainedDiagnosticSpec};

/// 📏️ Retains one bounded sizing frontier without copying the original list or its text.
pub struct MessageSize{spec:RetainedDiagnosticSpec,list_len:usize,total:usize,part:usize,row:usize,bytes:usize,base_bytes:usize,max_part_bytes:usize,list_message:bool}
impl MessageSize{
 /// 🌱️ Binds the exact declaration and list cardinality for the sizing pass.
 pub fn new(spec:RetainedDiagnosticSpec,list_len:usize,total:usize)->Self{let list_message=spec.parts().is_some_and(|parts|parts.iter().any(|part|matches!(part,RetainedDiagnosticPart::ListCount|RetainedDiagnosticPart::TotalCount|RetainedDiagnosticPart::ListJoined)));Self{spec,list_len,total,part:0,row:0,bytes:0,base_bytes:0,max_part_bytes:0,list_message}}
 /// 👁️ Reports the current fragment so callers can quote its source work.
 pub fn current_part(&self)->Option<RetainedDiagnosticPart>{self.spec.parts()?.get(self.part).copied()}
 /// ✅️ Borrows the final byte count only after every part and list row was visited.
 pub fn result(&self)->Option<usize>{(self.part==self.spec.parts()?.len()).then_some(self.bytes)}
 /// 📐️ Bounds the complete inline message or each independent input of a list.
 pub fn bounded_bytes(&self)->usize{if self.list_message{self.max_part_bytes}else{self.base_bytes()}}
 /// 📊️ Counts the message bytes outside joined rows.
 pub fn base_bytes(&self)->usize{self.base_bytes}
 /// ⏭️ Inspects at most one fragment or one list row, returning None on an invalid source or overflow.
 pub fn advance(&mut self,mut slot_len:impl FnMut(usize)->Option<usize>,mut row_len:impl FnMut(usize)->Option<usize>)->Option<bool>{
  let parts=self.spec.parts()?;let Some(part)=parts.get(self.part)else{return Some(true)};
  let (bytes,finished)=match *part{
   RetainedDiagnosticPart::Text(text)=>(text.len(),true),
   RetainedDiagnosticPart::Target(slot)|RetainedDiagnosticPart::Detail(slot)=>(slot_len(slot)?,true),
   RetainedDiagnosticPart::ListCount=>(digits(self.list_len),true),
   RetainedDiagnosticPart::TotalCount=>(digits(self.total),true),
   RetainedDiagnosticPart::ListJoined=>{if self.row==self.list_len{(0,true)}else{let bytes=row_len(self.row)?.checked_add(if self.row==0{0}else{2})?;(bytes,self.row+1==self.list_len)}}
  };
  let total=self.bytes.checked_add(bytes)?;
  if !matches!(part,RetainedDiagnosticPart::ListJoined){
   self.base_bytes=self.base_bytes.checked_add(bytes)?;
   self.max_part_bytes=self.max_part_bytes.max(bytes);
  }
  self.bytes=total;if finished{self.part+=1;self.row=0}else{self.row+=1}Some(self.part==parts.len())
 }
}
fn digits(value:usize)->usize{if value==0{1}else{value.ilog10()as usize+1}}
