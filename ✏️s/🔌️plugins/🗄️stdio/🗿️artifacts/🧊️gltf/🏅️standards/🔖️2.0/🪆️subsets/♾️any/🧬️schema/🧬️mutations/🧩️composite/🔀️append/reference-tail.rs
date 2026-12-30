//! 🔎️ Bounded fixed-width tail of Add source reference validation.
use super::GltfDocument;
/// 🧭️ Result after checking at most one optional index.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReferenceStep { Pending, Invalid(&'static str), Done }
/// 📋️ Traverses texture, image, accessor, skin and animation references in authored order.
#[derive(Default)]
pub struct ReferenceTail { phase:u8, index:usize, inner:usize, field:u8, result:Option<ReferenceStep> }
impl ReferenceTail {
 /// ⏭️ Checks one reference or makes one bounded phase transition.
 pub fn step(&mut self,source:&GltfDocument)->ReferenceStep {
  if let Some(result)=self.result{return result}
  let (value,limit,pointer)=match self.phase {
   0=>if let Some(row)=source.textures.get(self.index){let v=if self.field==0{row.source}else{row.sampler};let limit=if self.field==0{source.images.len()}else{source.samplers.len()};self.field+=1;if self.field==2{self.field=0;self.index+=1}(v,limit,"/textures")}else{self.next();return ReferenceStep::Pending},
   1=>if let Some(row)=source.images.get(self.index){self.index+=1;(row.buffer_view,source.buffer_views.len(),"/images")}else{self.next();return ReferenceStep::Pending},
   2=>if let Some(row)=source.accessors.get(self.index){let v=match self.field{0=>row.buffer_view,1=>row.sparse.as_ref().map(|s|s.indices.buffer_view),_=>row.sparse.as_ref().map(|s|s.values.buffer_view)};self.field+=1;if self.field==3{self.field=0;self.index+=1}(v,source.buffer_views.len(),"/accessors")}else{self.next();return ReferenceStep::Pending},
   3=>if let Some(row)=source.skins.get(self.index){self.index+=1;(row.inverse_bind_matrices,source.accessors.len(),"/skins")}else{self.next();return ReferenceStep::Pending},
   4=>if let Some(row)=source.animations.get(self.index){if let Some(sampler)=row.samplers.get(self.inner){let v=if self.field==0{sampler.input}else{sampler.output};self.field+=1;if self.field==2{self.field=0;self.inner+=1}(Some(v),source.accessors.len(),"/animations")}else{self.phase=5;self.inner=0;return ReferenceStep::Pending}}else{self.result=Some(ReferenceStep::Done);return ReferenceStep::Done},
   5=>if let Some(row)=source.animations.get(self.index){if let Some(channel)=row.channels.get(self.inner){self.inner+=1;(Some(channel.sampler),row.samplers.len(),"/animations")}else{self.index+=1;self.inner=0;self.phase=4;return ReferenceStep::Pending}}else{self.result=Some(ReferenceStep::Done);return ReferenceStep::Done},
   _=>unreachable!(),
  };
  if value.is_some_and(|index|index>=limit){let result=ReferenceStep::Invalid(pointer);self.result=Some(result);result}else{ReferenceStep::Pending}
 }
 fn next(&mut self){self.phase+=1;self.index=0;self.inner=0;self.field=0}
}
