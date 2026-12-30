#![allow(dead_code)]
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_os_infinite_world_model;
extern crate self as semio_ui_prepared;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone,Copy,Debug,Default)] pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
#[derive(Clone,Copy,Default)] pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize }
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant { pub maximum_copy_bytes: usize }
#[derive(Debug)] pub struct ValueError;
impl ValueError { pub fn invariant(_: &str)->Self { Self } }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure { fn from(_:ValueError)->Self { Self } }
pub enum RetainedCloneStep { Progress(RetainedCloneProgress) }
pub struct Effect { pub work_left:u64, pub items_left:usize }
impl Effect {
 pub fn funds(&self,_:RetirementDemand, work:u64)->Result<bool,ValueError>{Ok(self.items_left>0&&self.work_left>=work)}
 pub fn performed(&mut self, work:u64)->Result<bool,ValueError>{if self.work_left<work{return Ok(false)}self.work_left-=work;Ok(true)}
}
pub struct StepContext<'a>{ pub work:u64, pub items:usize, pub marker:std::marker::PhantomData<&'a ()> }
impl StepContext<'_>{pub fn retained_grant(&self)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:4096}}}
pub fn close_original_retained_effect_step<F>(ctx:&mut StepContext<'_>,_:RetirementDemand,f:F)->Result<(),OriginalTurnFailure>
where F:FnOnce(&mut Effect)->Result<RetainedCloneStep,ValueError>{let mut e=Effect{work_left:ctx.work,items_left:ctx.items};let _=f(&mut e)?;Ok(())}
pub mod retirement {use super::*;pub fn prepared_close_turn<F>(_:&mut StepContext<'_>,_:RetainedCloneGrant,f:F)->Result<(),OriginalTurnFailure> where F:FnOnce(&mut Effect)->Result<(),ValueError>{let mut e=Effect{work_left:1000,items_left:1};f(&mut e)?;Ok(())}}

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct PreparedMeshPreviewPatch {pub vertex:u32,pub position:[f32;3],pub normal:[f32;3]}
#[derive(Clone,Debug,PartialEq)] pub struct PreparedMeshPreviewPage(Vec<PreparedMeshPreviewPatch>);
impl PreparedMeshPreviewPage {pub const CAPACITY:usize=64;pub fn new()->Self{Self(Vec::new())}pub fn try_push(&mut self,p:PreparedMeshPreviewPatch)->Result<(),PreparedMeshPreviewPatch>{if self.0.len()==64||self.0.last().is_some_and(|x|x.vertex>=p.vertex){return Err(p)}self.0.push(p);Ok(())} pub fn as_slice(&self)->&[PreparedMeshPreviewPatch]{&self.0}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct PreparedMeshPreviewIdentity { version:u64 }
impl PreparedMeshPreviewIdentity{pub fn version(&self)->u64{self.version}}
#[derive(Clone,Copy,Debug,PartialEq)] pub enum PreparedMeshPreviewStatus{Pending{next_page:u64},Sealed{next_page:u64},Invalid{next_page:u64}}
pub struct PreparedMeshPreviewReceipt{identity:Option<PreparedMeshPreviewIdentity>,state:Rc<Cell<PreparedMeshPreviewStatus>>}
#[derive(Clone)] pub struct PreparedMeshPreviewAcknowledger(Rc<Cell<PreparedMeshPreviewStatus>>);
impl PreparedMeshPreviewAcknowledger { pub fn ack(&self,page:u64,final_page:bool){self.0.set(if final_page{PreparedMeshPreviewStatus::Sealed{next_page:page+1}}else{PreparedMeshPreviewStatus::Pending{next_page:page+1}})} }
impl PreparedMeshPreviewReceipt {
 pub fn admission_demand()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand::default(),1))}
 pub fn new_funded(identity:PreparedMeshPreviewIdentity,_:fn(),effect:&mut Effect)->Result<Option<(Self,PreparedMeshPreviewAcknowledger,RetainedCloneProgress)>,ValueError>{if !effect.funds(RetirementDemand::default(),1)?{return Ok(None)}effect.performed(1)?;let s=Rc::new(Cell::new(PreparedMeshPreviewStatus::Pending{next_page:0}));Ok(Some((Self{identity:Some(identity),state:s.clone()},PreparedMeshPreviewAcknowledger(s),RetainedCloneProgress{copied_items:1,copied_bytes:0})))}
 pub fn status(&self)->PreparedMeshPreviewStatus{self.state.get()} pub fn identity(&self)->Option<PreparedMeshPreviewIdentity>{self.identity}
 pub fn cancel(&self){let n=match self.state.get(){PreparedMeshPreviewStatus::Pending{next_page}|PreparedMeshPreviewStatus::Sealed{next_page}|PreparedMeshPreviewStatus::Invalid{next_page}=>next_page};self.state.set(PreparedMeshPreviewStatus::Invalid{next_page:n})}
 pub fn fork_demand(&self)->RetirementDemand{RetirementDemand::default()} pub fn frame_observer_demand(&self)->RetirementDemand{RetirementDemand::default()} pub fn close_demand(&self)->RetirementDemand{RetirementDemand::default()}
 pub fn fork_funded(&self,e:&mut Effect)->Result<Option<(PreparedMeshPreviewAcknowledger,RetainedCloneProgress)>,ValueError>{if !e.funds(RetirementDemand::default(),1)?{return Ok(None)}e.performed(1)?;Ok(Some((PreparedMeshPreviewAcknowledger(self.state.clone()),RetainedCloneProgress{copied_items:1,copied_bytes:0})))}
 pub fn close_step(&mut self,_:&mut Effect)->Result<Option<RetainedCloneProgress>,ValueError>{self.identity=None;Ok(Some(RetainedCloneProgress::default()))}
}
pub struct PreparedMeshPreviewFrameMarker(Option<PreparedMeshPreviewIdentity>);
impl PreparedMeshPreviewFrameMarker {pub fn new_funded(r:&PreparedMeshPreviewReceipt,_:&mut Effect)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{Ok(Some((Self(r.identity()),RetainedCloneProgress::default())))} pub fn identity(&self)->Option<PreparedMeshPreviewIdentity>{self.0} pub fn close_demand(&self)->RetirementDemand{RetirementDemand::default()} pub fn close_step(&mut self,_:&mut Effect)->Result<Option<RetainedCloneProgress>,ValueError>{self.0=None;Ok(Some(RetainedCloneProgress::default()))}}
pub enum PreparedRenderUpload{MeshPreview{identity:PreparedMeshPreviewIdentity,page_index:u32,final_page:bool,patches:PreparedMeshPreviewPage,acknowledger:Option<PreparedMeshPreviewAcknowledger>}}
impl PreparedRenderUpload {pub fn next_close_demands(&self,_:usize)->Result<RetainedCloneGrant,ValueError>{Ok(RetainedCloneGrant::default())}pub fn close_granted(&mut self,_:&mut Effect)->Result<(),ValueError>{Ok(())}pub fn terminal_is_empty(&self)->bool{true}}
pub struct World3dBuildContext { pub items:Vec<PreparedRenderUpload>, pub limit:usize }
impl World3dBuildContext {pub fn try_push_mesh_preview(&mut self,item:PreparedRenderUpload)->Result<(),PreparedRenderUpload>{if self.items.len()>=self.limit{Err(item)}else{self.items.push(item);Ok(())}} pub fn try_use_mesh_preview(&mut self,marker:PreparedMeshPreviewFrameMarker)->Result<(),PreparedMeshPreviewFrameMarker>{Ok(())}}
pub struct WorldComponentPreviewMesh { revision:u64, patches:Vec<PreparedMeshPreviewPatch> }
impl WorldComponentPreviewMesh {pub fn ready_revision(&self)->Option<u64>{Some(self.revision)} pub fn bounds(&self)->Option<([f32;3],[f32;3])>{Some(([0.0;3],[1.0;3]))} pub fn patch_count(&self)->Option<usize>{Some(self.patches.len())} pub fn patch(&self,i:usize)->Option<PreparedMeshPreviewPatch>{self.patches.get(i).copied()}}
#[path="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/🧭️selection-owner/📤️mesh-pages.rs"] mod mesh_pages;
fn ctx(work:u64)->StepContext<'static>{StepContext{work,items:1,marker:std::marker::PhantomData}}
fn main(){
 let mut mesh=WorldComponentPreviewMesh{revision:7,patches:(0..130).map(|i|PreparedMeshPreviewPatch{vertex:i,position:[i as f32,0.0,0.0],normal:[0.0,0.0,1.0]}).collect()};
 let id=PreparedMeshPreviewIdentity{version:7};
 assert!(mesh_pages::SampleUpload::admit(id,&mesh,&mut ctx(1)).unwrap().is_none());
 let mut sample=mesh_pages::SampleUpload::admit(id,&mesh,&mut ctx(100)).unwrap().unwrap();
 let mut denied=World3dBuildContext{items:Vec::new(),limit:0};sample.submit(&mut denied);assert!(denied.items.is_empty());
 let mut accepted=World3dBuildContext{items:Vec::new(),limit:1};sample.submit(&mut accepted);
 let PreparedRenderUpload::MeshPreview{page_index,ref patches,ref acknowledger,..}=accepted.items[0];assert_eq!(page_index,0);assert_eq!(patches.as_slice().len(),64);assert_eq!(patches.as_slice()[63].vertex,63);acknowledger.as_ref().unwrap().ack(0,false);
 sample.prepare_page(&mesh,&mut ctx(1)).unwrap();let mut later=World3dBuildContext{items:Vec::new(),limit:1};sample.submit(&mut later);assert!(later.items.is_empty());
 sample.prepare_page(&mesh,&mut ctx(100)).unwrap();sample.submit(&mut later);let PreparedRenderUpload::MeshPreview{page_index,ref patches,ref acknowledger,..}=later.items[0];assert_eq!(page_index,1);assert_eq!(patches.as_slice()[0].vertex,64);acknowledger.as_ref().unwrap().ack(1,false);
 mesh.revision=8;sample.prepare_page(&mesh,&mut ctx(100)).unwrap();assert_eq!(sample.status(),PreparedMeshPreviewStatus::Invalid{next_page:2});
 assert!(sample.close_step(&mut ctx(100)).unwrap());
 println!("PASS: denied work, one-item admission, page retry, ordered continuation, changed revision cancellation, bounded close");
}
