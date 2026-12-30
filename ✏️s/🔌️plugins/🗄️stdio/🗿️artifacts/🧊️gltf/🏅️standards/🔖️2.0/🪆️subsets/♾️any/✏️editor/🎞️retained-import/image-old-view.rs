//! 🔎️ Bounded old-view deletion proof for image replacement.
use super::ImageEditStage;
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::{GltfDocument,GltfJson},snapshot_root::GltfSnapshot};
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::{self as kinds,GltfMutation,delete_buffer_view::GltfDeleteBufferViewPayload};
use std::mem::size_of;

#[derive(Default)]
struct ViewReferences{phase:u8,index:usize,mesh:usize,primitive:usize,outer:usize,inner:usize,result:Option<bool>}
impl ViewReferences{
 fn step(&mut self,doc:&GltfDocument,image:usize,view:usize)->Option<bool>{
  if let Some(result)=self.result{return Some(result)}
  if view>=doc.buffer_views.len(){self.result=Some(false);return self.result}
  match self.phase{
   0=>{if let Some(accessor)=doc.accessors.get(self.index){self.index+=1;if accessor.buffer_view==Some(view)||accessor.sparse.as_ref().is_some_and(|s|s.indices.buffer_view==view||s.values.buffer_view==view){self.result=Some(false)}}else{self.phase=1;self.index=0}},
   1=>{if let Some(other)=doc.images.get(self.index){let current=self.index;self.index+=1;if current!=image&&other.buffer_view==Some(view){self.result=Some(false)}}else{self.phase=2}},
   _=>{let Some(mesh)=doc.meshes.get(self.mesh) else{self.result=Some(true);return self.result};let Some(primitive)=mesh.primitives.get(self.primitive) else{self.mesh+=1;self.primitive=0;self.outer=0;self.inner=0;return None};
    let Some(GltfJson::Object(extensions))=primitive.extensions.as_ref() else{self.next_primitive();return None};
    if self.phase==2{let Some((name,value))=extensions.get(self.outer) else{self.next_primitive();return None};if name=="KHR_draco_mesh_compression"{if matches!(value,GltfJson::Object(_)){self.phase=3}else{self.next_primitive()}}else{self.outer+=1}}else{let GltfJson::Object(members)=&extensions[self.outer].1 else{unreachable!()};let Some((name,value))=members.get(self.inner) else{self.next_primitive();return None};if name=="bufferView"{if matches!(value,GltfJson::Number(n) if *n>=0.0&&n.fract()==0.0&&*n<=u32::MAX as f64&&*n as usize==view){self.result=Some(false)}self.next_primitive()}else{self.inner+=1}}
   }
  }self.result
 }
 fn next_primitive(&mut self){self.primitive+=1;self.outer=0;self.inner=0;self.phase=2}
}

/// 🧾️ Proves whether the prior view is unused and prepares its ordered deletion.
#[derive(Default)]
pub(in super::super) struct ImageOldViewStage{cursor:ViewReferences,binding:Option<OriginalSourceBinding>,donor:usize,snapshot:usize,accessors:usize,images:usize,meshes:usize,counts:(usize,usize,usize,usize),image:usize,view:Option<usize>,done:bool,event:Option<GltfMutation>,handed:bool,closed:bool}
impl ImageOldViewStage{
 pub(in super::super) fn quote()->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}}
 pub(in super::super) fn advance(&mut self,edit:&ImageEditStage,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;let d=&snapshot.document;let counts=(d.accessors.len(),d.images.len(),d.meshes.len(),d.buffer_views.len());if self.closed||self.binding.is_some_and(|b|!b.matches(cx)||self.donor!=edit as *const _ as usize||self.snapshot!=snapshot as *const _ as usize||self.accessors!=d.accessors.as_ptr() as usize||self.images!=d.images.as_ptr() as usize||self.meshes!=d.meshes.as_ptr() as usize||self.counts!=counts){return Err(ValueError::invariant("image old view source changed").into())}if cx.is_cancelled(){return Ok(false)}if self.done{return Ok(true)}let(input,_)=edit.output(snapshot,cx).ok_or_else(||ValueError::invariant("image edit is not settled"))?;if self.binding.is_some()&&(input.binary.image!=self.image||input.binary.old_view!=self.view){return Err(ValueError::invariant("image old view target changed").into())}
  let p=Self::quote();if cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(p)?;if self.binding.is_none(){self.binding=Some(OriginalSourceBinding::borrow(cx));self.donor=edit as *const _ as usize;self.snapshot=snapshot as *const _ as usize;self.accessors=d.accessors.as_ptr() as usize;self.images=d.images.as_ptr() as usize;self.meshes=d.meshes.as_ptr() as usize;self.counts=counts;self.image=input.binary.image;self.view=input.binary.old_view}
  match self.view{None=>self.done=true,Some(view)=>if let Some(free)=self.cursor.step(d,self.image,view){if free{self.event=Some(kinds::delete_buffer_view::mutation(GltfDeleteBufferViewPayload{index:view}))}self.done=true}}Ok(self.done)
 }
 pub(in super::super) fn output<'a>(&'a self,edit:&ImageEditStage,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->Option<Option<&'a GltfMutation>>{let d=&snapshot.document;if self.closed||self.handed||!self.done||cx.is_cancelled()||self.binding.is_none_or(|b|!b.matches(cx))||self.donor!=edit as *const _ as usize||self.snapshot!=snapshot as *const _ as usize||self.accessors!=d.accessors.as_ptr() as usize||self.images!=d.images.as_ptr() as usize||self.meshes!=d.meshes.as_ptr() as usize||self.counts!=(d.accessors.len(),d.images.len(),d.meshes.len(),d.buffer_views.len())||edit.output(snapshot,cx).is_none(){return None}Some(self.event.as_ref())}
 pub(in super::super) fn take_quote()->usize{2*size_of::<Option<GltfMutation>>()+size_of::<bool>()}
 /// 🫴️ Moves the settled optional deletion into a private ordered batch slot once.
 pub(in super::super) fn take(&mut self,edit:&ImageEditStage,snapshot:&GltfSnapshot,output:&mut Option<Option<GltfMutation>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if cx.is_cancelled(){return Ok(false)}if output.is_some()||self.output(edit,snapshot,cx).is_none(){return Err(ValueError::invariant("image old view claim changed").into())}let p=RetainedCloneProgress{copied_items:1,copied_bytes:Self::take_quote(),..Default::default()};if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(p)?;*output=Some(self.event.take());self.handed=true;Ok(true)
 }
 pub(in super::super) fn empty(&self)->bool{self.binding.is_none()||self.closed}
 pub(in super::super) fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 pub(in super::super) fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.binding.is_some_and(|b|!b.matches(cx)){return Err(ValueError::invariant("image old view retirement source changed").into())}if self.empty(){return Ok(true)}let p=Self::quote();if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(p)?;self.event=None;self.closed=true;Ok(true)}
}
#[path="image-old-view-tests.rs"]
mod tests;
