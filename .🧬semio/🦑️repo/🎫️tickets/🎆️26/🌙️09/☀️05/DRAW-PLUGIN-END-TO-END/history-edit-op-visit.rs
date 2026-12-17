//! 🧭️ Visits one verified History edit's forward and inverse payloads without copying.
use store::os_spr::HistoryEdit;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError,ValueRefusalKind};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub enum Direction{Forward,Inverse}
pub enum Step<'a>{Blocked,Payload{direction:Direction,index:usize,bytes:&'a[u8],progress:RetainedCloneProgress},Complete}
pub struct EditOperations<'a>{edit:&'a HistoryEdit,offset:usize,cancelled:bool}
impl<'a>EditOperations<'a>{
 /// 🌱️ Binds to the exact immutable edit retained by a verified History owner.
 pub fn new(edit:&'a HistoryEdit,maximum:usize)->Result<Self,ValueError>{if edit.ops.len().checked_add(edit.inverse.len()).is_none_or(|n|n>maximum){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"history operation count exceeds bound"))}Ok(Self{edit,offset:0,cancelled:false})}
 /// ▶️ Borrows one operation after original work and copy admission; cancellation stays sticky.
 pub fn step(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Step<'a>,ValueError>{if self.cancelled{return Err(ValueError::literal(ValueRefusalKind::Canceled,"history operation traversal cancelled"))}let g=effect.grant();let bytes=std::mem::size_of::<Step<'_>>()+std::mem::size_of::<usize>();if g.maximum_items==0||g.maximum_depth==0||g.maximum_copy_bytes<bytes||!effect.performed(1)?{return Ok(Step::Blocked)}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cancelled{self.cancelled=true;return Err(ValueError::literal(ValueRefusalKind::Canceled,"history operation traversal cancelled").with_retained_progress(progress))}let n=self.edit.ops.len();let (direction,index,payload)=if self.offset<n{(Direction::Forward,self.offset,&self.edit.ops[self.offset])}else{let index=self.offset-n;if index>=self.edit.inverse.len(){return Ok(Step::Complete)}(Direction::Inverse,index,&self.edit.inverse[index])};let bytes=payload.binary.as_deref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"history operation has no binary authority").with_retained_progress(progress))?;self.offset+=1;Ok(Step::Payload{direction,index,bytes,progress})}
}
