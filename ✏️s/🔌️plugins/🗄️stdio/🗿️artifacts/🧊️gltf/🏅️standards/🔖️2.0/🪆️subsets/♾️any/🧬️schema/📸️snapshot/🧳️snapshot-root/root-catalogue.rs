//! 🗂️ Bounded catalogue of original document JSON extension and extras roots.
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfCameraProjection,GltfDocument,GltfJson};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneRef,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum JsonRootOwner{Document,Asset,Scene,Node,Mesh,Primitive,Accessor,BufferView,Buffer,Material,Pbr,BaseColor,MetallicRoughness,Normal,Occlusion,Emissive,Texture,Image,Sampler,Skin,Animation,Channel,Target,AnimationSampler,Camera,Orthographic,Perspective}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Frame{kind:JsonRootOwner,a:usize,b:usize,phase:u8,index:usize}
impl Frame{fn new(kind:JsonRootOwner,a:usize,b:usize)->Self{Self{kind,a,b,phase:0,index:0}}}
/// 🪪️ One exact typed root location; repeated list entries have distinct indices.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct JsonRootLocation{frame:Frame,extra:bool}
impl JsonRootLocation{
 pub fn owner(self)->JsonRootOwner{self.frame.kind}
 pub fn outer_index(self)->usize{self.frame.a}
 pub fn inner_index(self)->usize{self.frame.b}
 pub fn is_extra(self)->bool{self.extra}
}
/// 🪙️ One paid catalogue transition or a present JSON root.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum JsonRootStep{Denied,Advanced,Root(JsonRootLocation),Complete}
impl JsonRootStep{pub fn progress(self)->RetainedCloneProgress{match self{Self::Advanced|Self::Root(_)=>RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<JsonRootCatalogue>(),..Default::default()},_=>Default::default()}}}
/// 🗂️ Walks fixed document structure in authored Pack order without owning JSON values.
pub struct JsonRootCatalogue{identity:Option<(u64,usize,usize,usize)>,frames:[Frame;4],len:usize,closed:bool}
const WORK:u64=32;
fn invalid()->ValueError{ValueError::invariant("JSON root catalogue source or location differs")}
fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<JsonRootCatalogue>(),depth:1,..Default::default()}}
impl Default for JsonRootCatalogue{
 fn default()->Self{Self{identity:None,frames:[Frame::new(JsonRootOwner::Document,0,0);4],len:1,closed:false}}
}
impl JsonRootCatalogue{
 /// 📏️ Quotes the fixed source check, frame transition and bounded typed lookup.
 pub fn next_demand(&self)->(RetirementDemand,u64){if self.closed||self.len==0{(RetirementDemand::default(),0)}else{(demand(),WORK)}}
 /// 📥️ Advances at most one owner or field, retaining only coordinates between turns.
 pub fn next(&mut self,source:RetainedCloneRef<'_,GltfDocument>,effect:&mut RetainedAllocationEffect<'_>)->Result<JsonRootStep,ValueError>{
  if self.closed||self.len==0{return Ok(JsonRootStep::Complete)}
  if self.identity.is_some_and(|id|id!=source.reference_identity()){return Err(invalid())}
  if effect.work_source_turn().is_none(){return Err(invalid())}
  if !retained_clone_grant_admits(effect.grant(),demand())||effect.remaining_work_units()?<WORK{return Ok(JsonRootStep::Denied)}
  if !effect.performed(WORK)?{return Err(invalid())}
  self.identity=Some(source.reference_identity());
  let mut frame=self.frames[self.len-1];
  let roots=child_count(frame.kind);
  if frame.phase<roots{
   let child=next_child(source.get(),&mut frame)?;
   self.frames[self.len-1]=frame;
   if let Some(child)=child{if self.len==self.frames.len(){return Err(invalid())}self.frames[self.len]=child;self.len+=1;}
   return Ok(JsonRootStep::Advanced)
  }
  if frame.phase<roots+2{
   let extra=frame.phase==roots+1;frame.phase+=1;self.frames[self.len-1]=frame;
   let location=JsonRootLocation{frame,extra};
   return Ok(if root(source.get(),location)?.is_some(){JsonRootStep::Root(location)}else{JsonRootStep::Advanced})
  }
  self.len-=1;Ok(JsonRootStep::Advanced)
 }
 /// 📏️ Quotes the fixed source check and typed root reborrow.
 pub fn view_demand()->(RetirementDemand,u64){(RetirementDemand{depth:1,..Default::default()},WORK)}
 /// 📏️ Quotes one fixed-state cancellation or close.
 pub fn close_demand(&self)->(RetirementDemand,u64){if self.closed{(RetirementDemand::default(),0)}else{(demand(),1)}}
 /// 📖️ Borrows a selected root only after the same original document and work are admitted.
 pub fn view<'a>(&self,source:RetainedCloneRef<'a,GltfDocument>,location:JsonRootLocation,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<&'a GltfJson>,ValueError>{
  if self.closed||self.identity!=Some(source.reference_identity())||effect.work_source_turn().is_none(){return Err(invalid())}
  if !retained_clone_grant_admits(effect.grant(),RetirementDemand{depth:1,..Default::default()})||effect.remaining_work_units()?<WORK{return Ok(None)}
  if !effect.performed(WORK)?{return Err(invalid())}
  root(source.get(),location)?.ok_or_else(invalid).map(Some)
 }
 /// 📏️ Quotes the original lease duplication and exact typed-root lookup without reading JSON.
 pub fn alias_demand(&self,source:RetainedCloneRef<'_,GltfDocument>,output:&semio_framework_value::retained_clone::RetainedOwnedProjectionAdmission<GltfJson>)->Result<(RetirementDemand,u64),ValueError>{
  if self.closed||self.identity!=Some(source.reference_identity())||!output.terminal_is_empty(){return Err(invalid())}
  let mut demand=source.binding_demand(&None)?.ok_or_else(invalid)?;
  demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<std::ptr::NonNull<GltfJson>>>()).ok_or_else(invalid)?;
  let work=source.binding_work_demand(&None)?.checked_add(WORK).ok_or_else(invalid)?;Ok((demand,work))
 }
 /// 🪢️ Admits one selected original JSON field into a separately retained lease-bound alias.
 pub fn alias_into<'r>(&self,source:RetainedCloneRef<'_,GltfDocument>,location:JsonRootLocation,output:&mut semio_framework_value::retained_clone::RetainedOwnedProjectionAdmission<GltfJson>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,semio_framework_value::RetainedCloneStep,ValueError>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,semio_framework_value::RetainedCloneStep,ValueError>,ValueError>{
  let(demand,work)=self.alias_demand(source,output)?;if effect.work_source_turn().is_none(){return Err(invalid())}
  if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(WORK)?{return Err(invalid())}
  let field=source.try_project(usize::from(location.extra),|document|root(document,location)?.ok_or_else(invalid))?;
  output.admit(field,effect,reply)
 }
 /// 🧹️ Retires the fixed catalogue state without owning or releasing the source document.
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.closed{return Ok(Some(Default::default()))}
  if !retained_clone_grant_admits(effect.grant(),demand())||effect.remaining_work_units()?<1{return Ok(None)}
  if !effect.performed(1)?{return Err(invalid())}self.closed=true;self.identity=None;self.len=0;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()}))
 }
}
fn child_count(kind:JsonRootOwner)->u8{match kind{JsonRootOwner::Document=>15,JsonRootOwner::Mesh|JsonRootOwner::Channel|JsonRootOwner::Camera=>1,JsonRootOwner::Material=>4,JsonRootOwner::Pbr|JsonRootOwner::Animation=>2,_=>0}}
fn next_child(doc:&GltfDocument,f:&mut Frame)->Result<Option<Frame>,ValueError>{
 macro_rules! list{($values:expr,$kind:ident,$a:expr)=>{{let values=$values;if f.index<values.len(){let a=$a;let index=f.index;f.index+=1;Some(Frame::new(JsonRootOwner::$kind,a,index))}else{f.index=0;f.phase+=1;None}}}}
 macro_rules! optional{($value:expr,$kind:ident)=>{{f.phase+=1;if $value.is_some(){Some(Frame::new(JsonRootOwner::$kind,f.a,f.b))}else{None}}}}
 let child=match (f.kind,f.phase){
  (JsonRootOwner::Document,0)=>{f.phase+=1;Some(Frame::new(JsonRootOwner::Asset,0,0))},
  (JsonRootOwner::Document,1)=>list!(&doc.scenes,Scene,f.index),(JsonRootOwner::Document,2)=>list!(&doc.nodes,Node,f.index),
  (JsonRootOwner::Document,3)=>list!(&doc.meshes,Mesh,f.index),(JsonRootOwner::Document,4)=>list!(&doc.accessors,Accessor,f.index),
  (JsonRootOwner::Document,5)=>list!(&doc.buffer_views,BufferView,f.index),(JsonRootOwner::Document,6)=>list!(&doc.buffers,Buffer,f.index),
  (JsonRootOwner::Document,7)=>list!(&doc.materials,Material,f.index),(JsonRootOwner::Document,8)=>list!(&doc.textures,Texture,f.index),
  (JsonRootOwner::Document,9)=>list!(&doc.images,Image,f.index),(JsonRootOwner::Document,10)=>list!(&doc.samplers,Sampler,f.index),
  (JsonRootOwner::Document,11)=>list!(&doc.skins,Skin,f.index),(JsonRootOwner::Document,12)=>list!(&doc.animations,Animation,f.index),
  (JsonRootOwner::Document,13)=>list!(&doc.cameras,Camera,f.index),(JsonRootOwner::Document,14)=>{f.phase+=1;None},
  (JsonRootOwner::Mesh,0)=>list!(&doc.meshes.get(f.a).ok_or_else(invalid)?.primitives,Primitive,f.a),
  (JsonRootOwner::Material,0)=>optional!(&doc.materials.get(f.a).ok_or_else(invalid)?.pbr_metallic_roughness,Pbr),
  (JsonRootOwner::Material,1)=>optional!(&doc.materials.get(f.a).ok_or_else(invalid)?.normal_texture,Normal),
  (JsonRootOwner::Material,2)=>optional!(&doc.materials.get(f.a).ok_or_else(invalid)?.occlusion_texture,Occlusion),
  (JsonRootOwner::Material,3)=>optional!(&doc.materials.get(f.a).ok_or_else(invalid)?.emissive_texture,Emissive),
  (JsonRootOwner::Pbr,0)=>optional!(&doc.materials.get(f.a).ok_or_else(invalid)?.pbr_metallic_roughness.as_ref().ok_or_else(invalid)?.base_color_texture,BaseColor),
  (JsonRootOwner::Pbr,1)=>optional!(&doc.materials.get(f.a).ok_or_else(invalid)?.pbr_metallic_roughness.as_ref().ok_or_else(invalid)?.metallic_roughness_texture,MetallicRoughness),
  (JsonRootOwner::Animation,0)=>list!(&doc.animations.get(f.a).ok_or_else(invalid)?.channels,Channel,f.a),
  (JsonRootOwner::Animation,1)=>list!(&doc.animations.get(f.a).ok_or_else(invalid)?.samplers,AnimationSampler,f.a),
  (JsonRootOwner::Channel,0)=>{f.phase+=1;Some(Frame::new(JsonRootOwner::Target,f.a,f.b))},
  (JsonRootOwner::Camera,0)=>{f.phase+=1;let camera=doc.cameras.get(f.a).ok_or_else(invalid)?;Some(Frame::new(match &camera.projection{GltfCameraProjection::Perspective(_)=>JsonRootOwner::Perspective,GltfCameraProjection::Orthographic(_)=>JsonRootOwner::Orthographic},f.a,0))},
  _=>return Err(invalid())
 };Ok(child)
}
fn root(doc:&GltfDocument,location:JsonRootLocation)->Result<Option<&GltfJson>,ValueError>{
 let f=location.frame;
 macro_rules! pair{($owner:expr)=>{{let owner=$owner;if location.extra{owner.extras.as_ref()}else{owner.extensions.as_ref()}}}}
 let value=match f.kind{
  JsonRootOwner::Document=>pair!(doc),JsonRootOwner::Asset=>pair!(&doc.asset),JsonRootOwner::Scene=>pair!(doc.scenes.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Node=>pair!(doc.nodes.get(f.a).ok_or_else(invalid)?),JsonRootOwner::Mesh=>pair!(doc.meshes.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Primitive=>pair!(doc.meshes.get(f.a).ok_or_else(invalid)?.primitives.get(f.b).ok_or_else(invalid)?),
  JsonRootOwner::Accessor=>pair!(doc.accessors.get(f.a).ok_or_else(invalid)?),JsonRootOwner::BufferView=>pair!(doc.buffer_views.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Buffer=>pair!(doc.buffers.get(f.a).ok_or_else(invalid)?),JsonRootOwner::Material=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Pbr=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?.pbr_metallic_roughness.as_ref().ok_or_else(invalid)?),
  JsonRootOwner::BaseColor=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?.pbr_metallic_roughness.as_ref().ok_or_else(invalid)?.base_color_texture.as_ref().ok_or_else(invalid)?),
  JsonRootOwner::MetallicRoughness=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?.pbr_metallic_roughness.as_ref().ok_or_else(invalid)?.metallic_roughness_texture.as_ref().ok_or_else(invalid)?),
  JsonRootOwner::Normal=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?.normal_texture.as_ref().ok_or_else(invalid)?),
  JsonRootOwner::Occlusion=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?.occlusion_texture.as_ref().ok_or_else(invalid)?),
  JsonRootOwner::Emissive=>pair!(doc.materials.get(f.a).ok_or_else(invalid)?.emissive_texture.as_ref().ok_or_else(invalid)?),
  JsonRootOwner::Texture=>pair!(doc.textures.get(f.a).ok_or_else(invalid)?),JsonRootOwner::Image=>pair!(doc.images.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Sampler=>pair!(doc.samplers.get(f.a).ok_or_else(invalid)?),JsonRootOwner::Skin=>pair!(doc.skins.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Animation=>pair!(doc.animations.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Channel=>pair!(doc.animations.get(f.a).ok_or_else(invalid)?.channels.get(f.b).ok_or_else(invalid)?),
  JsonRootOwner::Target=>pair!(&doc.animations.get(f.a).ok_or_else(invalid)?.channels.get(f.b).ok_or_else(invalid)?.target),
  JsonRootOwner::AnimationSampler=>pair!(doc.animations.get(f.a).ok_or_else(invalid)?.samplers.get(f.b).ok_or_else(invalid)?),
  JsonRootOwner::Camera=>pair!(doc.cameras.get(f.a).ok_or_else(invalid)?),
  JsonRootOwner::Perspective=>match &doc.cameras.get(f.a).ok_or_else(invalid)?.projection{GltfCameraProjection::Perspective(v)=>pair!(v),_=>return Err(invalid())},
  JsonRootOwner::Orthographic=>match &doc.cameras.get(f.a).ok_or_else(invalid)?.projection{GltfCameraProjection::Orthographic(v)=>pair!(v),_=>return Err(invalid())},
 };Ok(value)
}

#[cfg(test)]
#[path = "root-catalogue-tests.rs"]
mod tests;
