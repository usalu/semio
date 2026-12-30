//! 🎯️ Incremental election of the destination buffer for composite binary data.
use super::GltfSnapshot;
/// 🧭️ Result of inspecting at most one declared buffer.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BinaryDestinationStep { Pending, Existing { index:usize, length:usize }, Create, Unavailable }
/// 🔎️ Keeps the first fully resident declared buffer in authored order.
#[derive(Default)]
pub struct BinaryDestination { index:usize, result:Option<BinaryDestinationStep> }
impl BinaryDestination {
 /// ⏭️ Inspects one row or settles the empty/unavailable case.
 pub fn step(&mut self, snapshot:&GltfSnapshot)->BinaryDestinationStep {
  if let Some(result)=self.result{return result}
  let result=if let Some(buffer)=snapshot.document.buffers.get(self.index){
   let index=self.index;self.index+=1;
   if snapshot.buffers.get(index).is_some_and(|bytes|bytes.len()==buffer.byte_length){BinaryDestinationStep::Existing{index,length:buffer.byte_length}}else{BinaryDestinationStep::Pending}
  }else if snapshot.document.buffers.is_empty()&&snapshot.buffers.is_empty(){BinaryDestinationStep::Create}else{BinaryDestinationStep::Unavailable};
  if result!=BinaryDestinationStep::Pending{self.result=Some(result)}result
 }
}

/// 📐️ A four-byte aligned view and the resulting staged binary length.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BinaryPlacement { pub padding:usize,pub offset:usize,pub staged_length:usize }
/// 📏️ Applies the same data-size admission and alignment as the live composite writer.
pub fn binary_placement(start:usize,staged:usize,length:usize,maximum:usize)->Option<BinaryPlacement>{
 if length==0||length>maximum-staged.min(maximum){return None}let at=start.checked_add(staged)?;let padding=(4-at%4)%4;let offset=at.checked_add(padding)?;let staged_length=staged.checked_add(padding)?.checked_add(length)?;Some(BinaryPlacement{padding,offset,staged_length})
}
