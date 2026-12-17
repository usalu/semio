//! 🏷️ Retains one accepted image href while the paged PNG consumer advances.
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits};
use semio_framework_value_control_contract::OriginalSourceTurnIdentity;
use super::{XmlTagItem,gate::ResolvedAttribute,bound::BoundXmlPagedPng};
fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,reason)}
pub struct ImageTagHandoff<'a,const INPUT:usize,const OUTPUT:usize>{source:OriginalSourceTurnIdentity,pages:&'a PagedList<String,INPUT>,source_len:usize,start:usize,end:usize,limit:usize,output:Option<&'a mut PagedBytes<OUTPUT>>,consumer:Option<BoundXmlPagedPng<'a,INPUT,OUTPUT>>}
impl<'a,const I:usize,const O:usize> ImageTagHandoff<'a,I,O>{
 pub fn start(item:XmlTagItem,resolved:ResolvedAttribute,pages:&'a PagedList<String,I>,source_len:usize,limit:usize,output:&'a mut PagedBytes<O>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let before=effect.performed_work();
  macro_rules! out{($r:expr)=>{return RetainedWorkOutcome{result:$r,work:effect.performed_work()-before}}}
  if !matches!(resolved,ResolvedAttribute::UnqualifiedHref|ResolvedAttribute::XlinkHref){out!(Err(invalid("image href lacks its resolved namespace")))}
  let XmlTagItem::Attribute{value_start,value_end,..}=item else{out!(Err(invalid("image href is not an attribute")))};if value_start>value_end||value_end>source_len||!output.is_empty(){out!(Err(invalid("image href range or output refused")))}
  let Some(source)=effect.work_source_turn()else{out!(Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"image tag requires its original source")))};let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};
  let remaining=match effect.remaining_work_units(){Ok(value)=>value,Err(error)=>out!(Err(error))};if !retained_clone_grant_admits(effect.grant(),d)||remaining<1{out!(Ok(None))}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>out!(Err(invalid("image tag work refused"))),Err(error)=>out!(Err(error))}
  out!(Ok(Some((Self{source,pages,source_len,start:value_start,end:value_end,limit,output:Some(output),consumer:None},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))))
 }
 pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),ValueError>{
  if effect.work_source_turn()!=Some(self.source){return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"image tag changed source")),work:0}}
  if let Some(consumer)=self.consumer.as_mut(){return consumer.step(effect)}
  let before=effect.performed_work();let d=RetirementDemand{copy_bytes:std::mem::size_of::<BoundXmlPagedPng<'a,I,O>>(),depth:1,..Default::default()};
  let remaining=match effect.remaining_work_units(){Ok(value)=>value,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};if !retained_clone_grant_admits(effect.grant(),d)||remaining==0{return RetainedWorkOutcome{result:Ok((false,Default::default())),work:0}}
  let Some(output)=self.output.take()else{return RetainedWorkOutcome{result:Err(invalid("image tag output disappeared")),work:0}};
  let turn=BoundXmlPagedPng::admit(self.pages,self.source_len,self.start,self.end,self.limit,output,effect);
  let result=turn.result.and_then(|born|match born{Some((consumer,receipt))=>{self.consumer=Some(consumer);Ok((false,receipt))},None=>Err(invalid("preflighted image consumer was not admitted"))});
  RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn take_consumer(&mut self,output:&mut Option<BoundXmlPagedPng<'a,I,O>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{if effect.work_source_turn()!=Some(self.source){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"image tag changed source"))}if output.is_some()||!self.consumer.as_ref().is_some_and(BoundXmlPagedPng::completed){return Err(invalid("image tag consumer is not complete"))}let d=RetirementDemand{copy_bytes:std::mem::size_of::<Option<BoundXmlPagedPng<'a,I,O>>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid("image consumer handoff refused"))}*output=self.consumer.take();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
