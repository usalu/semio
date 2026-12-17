//! 🔗️ One bounded original worker walking one authenticated blob chain.
use super::{archive_blob_page_read::ArchiveBlobPageRead};
use semio_os_kernel as protocol;
use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalSourceBinding,OriginalTurnFailure,StepContext,admit_original_construction_settled};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll,ValueError,retirement::controlled::ControlledRetirement};
use crate::{Host,requests::ActivationLease};
use protocol::channel::archive_ingress::blob_page::{BlobPageLoan,session::VerifiedOwnedBlobPage};

/// 🔗️ Retains one page, its request and original Source until the chain is authenticated.
pub struct ArchiveBlobRootRead {
 activation:ActivationLease,source:OriginalSourceBinding,root:[u8;32],size:u64,pages:u32,index:u32,digest:[u8;32],next:Option<[u8;32]>,
 hash:Option<String>,hash_close:Option<ControlledRetirement<String>>,birth:OriginalConstructionAdmission,read:Option<ArchiveBlobPageRead>,page:Option<VerifiedOwnedBlobPage>,page_delivered:bool,page_close:Option<ControlledRetirement<VerifiedOwnedBlobPage>>,done:bool,cancelled:bool,
}
impl ArchiveBlobRootRead {
 /// 🌱️ Binds a caller-funded root worker to its resident and actual original Source.
 pub fn new(root:[u8;32],size:u64,pages:u32,activation:ActivationLease,cx:&StepContext<'_>)->Result<Self,ValueError>{cx.original_source_parent()?;if !activation.matches(&activation)||size>268435456||u64::from(pages)!=size.div_ceil(65480).max(1){return Err(ValueError::invariant("invalid archive blob root"))}Ok(Self{activation,source:OriginalSourceBinding::borrow(cx),root,size,pages,index:0,digest:root,next:None,hash:None,hash_close:None,birth:Default::default(),read:None,page:None,page_delivered:false,page_close:None,done:false,cancelled:false})}
 fn validate(&self,activation:&ActivationLease,cx:&StepContext<'_>,live:bool)->Result<(),ValueError>{cx.original_source_parent()?;if !self.source.matches(cx)||if live{!self.activation.matches(activation)}else{!self.activation.same_owner(activation)}{return Err(ValueError::invariant("blob root source or activation mismatch"))}Ok(())}
 /// ▶️ Advances one bounded request, verification, page retirement, or chain handoff.
 pub fn step(&mut self,host:&Host,instance:u32,activation:&ActivationLease,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.step_with(host,instance,activation,cx,|_,_|Ok(true))}
 /// 🤝️ Holds each verified page until the original consumer confirms bounded handoff.
 pub fn step_with(&mut self,host:&Host,instance:u32,activation:&ActivationLease,cx:&mut StepContext<'_>,mut accept:impl FnMut(&VerifiedOwnedBlobPage,&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  self.validate(activation,cx,true)?;if self.cancelled{return Err(ValueError::invariant("cancelled blob root").into())}if self.done{return Ok(true)}let grant=cx.retained_grant();
  if let Some(owner)=self.page_close.as_mut(){if owner.terminal_is_empty(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.page_close),..Default::default()};if cx.should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.page_close=None;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}let Some((poll,work))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};cx.consume_work(work);if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result?.progress())?}return Ok(false)}
  if self.page.is_some()&&!self.page_delivered{if !accept(self.page.as_ref().expect("page checked"),cx)?{return Ok(false)}let p=RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()};if cx.should_yield()||!p.fits(cx.retained_grant())||cx.fuel_remaining()==0{return Ok(false)}self.page_delivered=true;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  if self.page.is_some(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.page)+std::mem::size_of_val(&self.page_close)+std::mem::size_of_val(&self.next),..Default::default()};if cx.should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}let page=self.page.take().expect("page checked");self.next=Some(page.next());self.page_close=Some(ControlledRetirement::retain(page));cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  if let Some(read)=self.read.as_mut(){if self.next.is_none(){self.page=read.step(host,activation,cx)?;return Ok(false)}if !read.close(host,activation,cx)?{return Ok(false)}let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.read)+std::mem::size_of::<u32>()+std::mem::size_of::<[u8;32]>()+1,..Default::default()};if cx.should_yield()||!p.fits(cx.retained_grant())||cx.fuel_remaining()==0{return Ok(false)}self.read=None;let next=self.next.take().expect("verified next");self.index+=1;self.page_delivered=false;if self.index==self.pages{if next!=[0;32]{return Err(ValueError::invariant("nonterminal final blob page").into())}self.done=true}else{if next==[0;32]{return Err(ValueError::invariant("early terminal blob page").into())}self.digest=next}cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(self.done)}
  if self.hash.is_none(){let digest=self.digest;let demand=OriginalConstructionDemand{items:1,copy_bytes:64+std::mem::size_of::<String>(),capacity_bytes:64,release_bytes:0,depth:1};admit_original_construction_settled(cx,&mut self.birth,&mut self.hash,demand,1,|_,reported|{let result=(||{let mut text=String::new();text.try_reserve_exact(64).map_err(|_|ValueError::invariant("blob address allocation failed"))?;const HEX:&[u8;16]=b"0123456789abcdef";for b in digest{text.push(HEX[(b>>4)as usize]as char);text.push(HEX[(b&15)as usize]as char)}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:64+std::mem::size_of::<String>(),retained_capacity_bytes:text.capacity(),..Default::default()};*reported=Some(text.capacity());Ok((text,progress))})();RetainedWorkOutcome{result,work:1}})?;return Ok(false)}
  if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(false)}
  let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.hash)+std::mem::size_of_val(&self.read),..Default::default()};if cx.should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}let loan=BlobPageLoan{root:self.root,digest:self.digest,size:self.size,pages:self.pages,index:self.index};let hash=self.hash.take().expect("hash checked");match ArchiveBlobPageRead::new(instance,loan,hash,activation.clone(),cx){Ok(read)=>self.read=Some(read),Err((error,hash))=>{self.hash=Some(hash);return Err(error.into())}}cx.consume_retained(p)?;cx.consume_fuel(1);Ok(false)
 }
 /// 🏁️ Every page and its response have passed authenticated retirement.
 pub fn is_done(&self)->bool { self.done }
 /// 🛑️ Cancels and retires every private page, request, address and original constructor.
 /// 📏️ Quotes the next authenticated-chain retirement action.
 pub fn close_demand(&self,host:&Host,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
  use semio_framework_value::RetirementDemand;let fixed=|copy_bytes|RetirementDemand{copy_bytes,depth:1,..Default::default()};
  if !self.cancelled{return Ok(fixed(1))}
  if let Some(owner)=self.page_close.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of_val(&self.page_close)))}return owner.selected_demand(body)}
  if self.page.is_some(){return Ok(fixed(std::mem::size_of_val(&self.page)+std::mem::size_of_val(&self.page_close)))}
  if let Some(read)=self.read.as_ref(){let demand=read.close_demand(host,body)?;return Ok(if demand.depth==0{fixed(std::mem::size_of_val(&self.read))}else{demand})}
  if !self.birth.terminal_is_empty(){return Ok(self.birth.close_demand())}
  if let Some(owner)=self.hash_close.as_ref(){if owner.terminal_is_empty(){return Ok(fixed(std::mem::size_of_val(&self.hash_close)))}return owner.selected_demand(body)}
  if self.hash.is_some(){return Ok(fixed(std::mem::size_of_val(&self.hash)+std::mem::size_of_val(&self.hash_close)))}
  Ok(Default::default())
 }
 pub fn close(&mut self,host:&Host,activation:&ActivationLease,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(activation,cx,false)?;let grant=cx.retained_grant();
  if !self.cancelled{let p=RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.cancelled=true;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  if let Some(owner)=self.page_close.as_mut(){if owner.terminal_is_empty(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.page_close),..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.page_close=None;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}let Some((poll,work))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};cx.consume_work(work);if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result?.progress())?}return Ok(false)}
  if self.page.is_some(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.page)+std::mem::size_of_val(&self.page_close),..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.page_close=Some(ControlledRetirement::retain(self.page.take().expect("page checked")));cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  if let Some(read)=self.read.as_mut(){if !read.close(host,activation,cx)?{return Ok(false)}let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.read),..Default::default()};if cx.retirement_should_yield()||!p.fits(cx.retained_grant())||cx.fuel_remaining()==0{return Ok(false)}self.read=None;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(false)}
  if let Some(owner)=self.hash_close.as_mut(){if owner.terminal_is_empty(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.hash_close),..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.hash_close=None;cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}let Some((poll,work))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};cx.consume_work(work);if let RetainedWorkPoll::Complete(turn)=poll{cx.consume_retained(turn.result?.progress())?}return Ok(false)}
  if self.hash.is_some(){let p=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&self.hash)+std::mem::size_of_val(&self.hash_close),..Default::default()};if cx.retirement_should_yield()||!p.fits(grant)||cx.fuel_remaining()==0{return Ok(false)}self.hash_close=Some(ControlledRetirement::retain(self.hash.take().expect("hash checked")));cx.consume_retained(p)?;cx.consume_fuel(1);return Ok(false)}
  Ok(true)
 }

}
