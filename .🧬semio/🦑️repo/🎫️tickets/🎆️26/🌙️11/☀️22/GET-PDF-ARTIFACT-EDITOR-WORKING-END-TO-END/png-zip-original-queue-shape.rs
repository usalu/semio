#![allow(dead_code)]
extern crate self as semio_plugin;
mod __value {
 #[derive(Default)] pub struct RetirementDemand;
 pub enum ValueRefusalKind{InvariantViolated}
 pub struct ValueError;
 impl ValueError{pub fn literal(_:ValueRefusalKind,_:&'static str)->Self{unimplemented!()}}
 pub mod retirement{pub mod controlled{
  use crate::__value::{RetirementDemand,ValueError};
  pub struct ControlledRetirement<T>(T);
  impl<T> ControlledRetirement<T>{
   pub fn retain(_:T)->Self{unimplemented!()}
   pub fn original(&self)->Option<&T>{unimplemented!()}
   pub fn original_mut(&mut self)->Option<&mut T>{unimplemented!()}
   pub fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{unimplemented!()}
   pub fn terminal_is_empty(&self)->bool{unimplemented!()}
   pub fn step(&mut self,_:usize,_:&mut ()){unimplemented!()}
  }
 }}
}
mod __job {
 use crate::__value::{RetirementDemand,ValueError};
 #[derive(Clone,Copy)] pub struct OriginalSourceBinding;
 impl OriginalSourceBinding{pub fn matches(&self,_:&StepContext<'_>)->bool{unimplemented!()}pub fn borrow(_:&StepContext<'_>)->Self{unimplemented!()}}
 pub struct OriginalTurnFailure;
 impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{unimplemented!()}}
 #[derive(Default)] pub struct Progress;
 pub enum InteractiveJobCloseStep{Complete{progress:Progress}}
 pub struct Grant{pub maximum_copy_bytes:usize}
 pub struct StepContext<'a>(std::marker::PhantomData<&'a ()>);
 impl StepContext<'_>{
  pub fn original_source_parent(&mut self)->Result<(),OriginalTurnFailure>{unimplemented!()}
  pub fn is_cancelled(&self)->bool{unimplemented!()}
  pub fn charge_retained_item(&mut self,_:usize,_:usize,_:usize)->Result<bool,ValueError>{unimplemented!()}
  pub fn retained_grant(&self)->Grant{unimplemented!()}
  pub fn charge_retirement_retained_item(&mut self,_:usize,_:usize,_:usize)->Result<bool,ValueError>{unimplemented!()}
 }
 pub fn close_original_effect_step(_: &mut StepContext<'_>,_:RetirementDemand,_:impl FnOnce(&mut ()))->Result<InteractiveJobCloseStep,OriginalTurnFailure>{unimplemented!()}
}
mod app {
 use crate::__value::RetirementDemand;
 use crate::__job::{OriginalTurnFailure,StepContext};
 pub struct ArtifactDownloadOutput{pub notice:Option<String>,pub filename:String,pub mime_type:String,pub encoding:Option<String>,pub chunks:ArtifactOutputChunks,pub media_export_handle:Option<()>,pub media_export_metadata:Option<()>}
 pub struct ArtifactOutputChunks;
 impl ArtifactOutputChunks {
  pub const CHUNK_BYTES:usize=4096;
  pub fn is_sealed(&self)->bool{unimplemented!()}
  pub fn bytes(&self)->usize{unimplemented!()}
  pub fn maximum(&self)->usize{unimplemented!()}
  pub fn next_original_push_demands(&self)->Option<RetirementDemand>{unimplemented!()}
  pub fn push_original(&self,_:&mut Option<Vec<u8>>,_:Option<&()>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{unimplemented!()}
  pub fn seal_original(&self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{unimplemented!()}
 }
}
fn crc_update(_:u32,_:&[u8])->u32{unimplemented!()}
