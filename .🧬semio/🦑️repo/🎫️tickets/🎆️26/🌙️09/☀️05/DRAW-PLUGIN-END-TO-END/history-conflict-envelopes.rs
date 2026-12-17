//! ⚔️ Borrows quarantined envelopes from one immutable verified History conflict.
use store::os_spr::HistoryConflict;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError,ValueRefusalKind};
pub enum Step<'a>{Blocked,Envelope{index:usize,bytes:&'a[u8],progress:RetainedCloneProgress},Complete}
pub struct ConflictEnvelopes<'a>{conflict:&'a HistoryConflict,index:usize,cancelled:bool}
impl<'a>ConflictEnvelopes<'a>{
 /// 🌱️ Binds one exact conflict and bounds its envelope count.
 pub fn new(conflict:&'a HistoryConflict,maximum:usize)->Result<Self,ValueError>{if conflict.envelopes.len()>maximum||conflict.kind>1||(conflict.kind!=0&&!conflict.envelopes.is_empty()){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid quarantined History conflict"))}Ok(Self{conflict,index:0,cancelled:false})}
 /// ▶️ Pays for one borrowed envelope or a sticky cancellation.
 pub fn step(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Step<'a>,ValueError>{if self.cancelled{return Err(ValueError::literal(ValueRefusalKind::Canceled,"History conflict traversal cancelled"))}let g=effect.grant();let bytes=std::mem::size_of::<Step<'_>>()+std::mem::size_of::<usize>();if g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes||!effect.performed(1)?{return Ok(Step::Blocked)}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cancelled{self.cancelled=true;return Err(ValueError::literal(ValueRefusalKind::Canceled,"History conflict traversal cancelled").with_retained_progress(progress))}let Some(bytes)=self.conflict.envelopes.get(self.index)else{return Ok(Step::Complete)};let index=self.index;self.index+=1;Ok(Step::Envelope{index,bytes,progress})}
}
