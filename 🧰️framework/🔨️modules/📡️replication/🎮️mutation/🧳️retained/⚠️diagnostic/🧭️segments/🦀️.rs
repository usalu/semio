//! 🧭️ Selects one original diagnostic message segment per bounded turn.
use super::parts::{RetainedDiagnosticPart,RetainedDiagnosticSpec};

/// 🧩️ Identifies a borrowed fragment without copying or retaining its source.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MessageSegment{Text(&'static str),Slot(usize),ListRow(usize),ListCount,TotalCount,Separator}

/// 🧭️ Holds the finite part and list-row frontier of one message.
pub struct MessageSegments{spec:RetainedDiagnosticSpec,list_len:usize,part:usize,row:usize,separator:bool}
impl MessageSegments{
 /// 🌱️ Binds a declaration and the exact original list cardinality.
 pub fn new(spec:RetainedDiagnosticSpec,list_len:usize)->Self{Self{spec,list_len,part:0,row:0,separator:false}}
 /// 👁️ Selects the current segment; a completed frontier has no segment.
 pub fn current(&self)->Option<MessageSegment>{
  let parts=self.spec.parts()?;let mut part=self.part;while let Some(fragment)=parts.get(part){match *fragment{
   RetainedDiagnosticPart::Text(text)=>return Some(MessageSegment::Text(text)),
   RetainedDiagnosticPart::Target(slot)|RetainedDiagnosticPart::Detail(slot)=>return Some(MessageSegment::Slot(slot)),
   RetainedDiagnosticPart::ListCount=>return Some(MessageSegment::ListCount),
   RetainedDiagnosticPart::TotalCount=>return Some(MessageSegment::TotalCount),
   RetainedDiagnosticPart::ListJoined if self.list_len==0=>part+=1,
   RetainedDiagnosticPart::ListJoined=>return Some(if self.separator{MessageSegment::Separator}else{MessageSegment::ListRow(self.row)}),
  }}None
 }
 /// ⏭️ Advances past exactly the selected segment without traversing list contents.
 pub fn advance(&mut self)->Option<bool>{
  let parts=self.spec.parts()?;while matches!(parts.get(self.part),Some(RetainedDiagnosticPart::ListJoined))&&self.list_len==0{self.part+=1}
  let Some(fragment)=parts.get(self.part)else{return Some(true)};
  if matches!(fragment,RetainedDiagnosticPart::ListJoined){if self.separator{self.separator=false}else{self.row+=1;if self.row==self.list_len{self.part+=1;self.row=0}else{self.separator=true}}}else{self.part+=1}
  Some(self.current().is_none())
 }
}
