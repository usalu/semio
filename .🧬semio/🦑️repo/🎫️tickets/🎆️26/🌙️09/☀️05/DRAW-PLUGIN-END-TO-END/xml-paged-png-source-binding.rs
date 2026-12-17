//! 🪪️ Original source turn binds a borrowed paged PNG consumer across actions.
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use super::consumer::XmlPagedPngConsumer;
pub struct BoundXmlPagedPng<'a,const INPUT:usize,const OUTPUT:usize>{source:OriginalSourceTurnIdentity,consumer:XmlPagedPngConsumer<'a,INPUT,OUTPUT>}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"PNG attribute requires its same original source turn")}
impl<'a,const INPUT:usize,const OUTPUT:usize> BoundXmlPagedPng<'a,INPUT,OUTPUT>{
 pub fn admit(source:&'a PagedList<String,INPUT>,source_len:usize,start:usize,end:usize,limit:usize,output:&'a mut PagedBytes<OUTPUT>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let before=effect.performed_work();
  macro_rules! out{($r:expr)=>{return RetainedWorkOutcome{result:$r,work:effect.performed_work()-before}}}
  let Some(turn)=effect.work_source_turn()else{out!(Err(invalid()))};let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};
  let remaining=match effect.remaining_work_units(){Ok(value)=>value,Err(error)=>out!(Err(error))};if !retained_clone_grant_admits(effect.grant(),d)||remaining<1{out!(Ok(None))}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>out!(Err(invalid())),Err(error)=>out!(Err(error))}
  let consumer=match XmlPagedPngConsumer::new(source,source_len,start,end,limit,output){Ok(value)=>value,Err(error)=>out!(Err(error))};out!(Ok(Some((Self{source:turn,consumer},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))))
 }
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),ValueError>{if effect.work_source_turn()!=Some(self.source){return RetainedWorkOutcome{result:Err(invalid()),work:0}}self.consumer.step(effect)}
 pub fn progress(&self)->(usize,usize){self.consumer.progress()}
 pub fn completed(&self)->bool{self.consumer.is_complete()}
 pub(crate) fn matches_source(&self,effect:&RetainedAllocationEffect<'_>)->bool{effect.work_source_turn()==Some(self.source)}
 pub(crate) fn take_completed(&mut self)->Option<PagedBytes<OUTPUT>>{self.consumer.take_completed()}
 pub fn consumer(&self)->&XmlPagedPngConsumer<'a,INPUT,OUTPUT>{&self.consumer}
}
