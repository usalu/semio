//! 🪪️ One paid, original diagnostic slot authority.
use super::target::RetainedDiagnosticTarget;
use semio_framework_replication_retained_field::{field::{Done,Flight,Reply},conclude,retained_routed};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{RetainedCloneBinding,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,retained_clone_grant_admits}};
use std::mem::size_of;

#[derive(Clone,Copy)]
enum Identity{Original,Unsigned,Literal(semio_framework_value_paged_text::paged_text::TextReadIdentity),Text(semio_framework_value_paged_text::paged_text::TextReadIdentity),Number(u64)}
fn invalid()->ValueError{ValueError::invariant("diagnostic slot authority changed")}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn identity(target:RetainedDiagnosticTarget<'_>)->Identity{match target{RetainedDiagnosticTarget::Original(_)=>Identity::Original,RetainedDiagnosticTarget::Unsigned(_)=>Identity::Unsigned,RetainedDiagnosticTarget::Literal(text)=>Identity::Literal(semio_framework_value_paged_text::paged_text::TextReadView::from_str(text).identity()),RetainedDiagnosticTarget::Text(text)=>Identity::Text(text.identity()),RetainedDiagnosticTarget::Number(value)=>Identity::Number(value.to_bits())}}
fn same(a:Identity,b:Identity)->bool{match(a,b){(Identity::Original,Identity::Original)|(Identity::Unsigned,Identity::Unsigned)=>true,(Identity::Literal(a),Identity::Literal(b))|(Identity::Text(a),Identity::Text(b))=>a==b,(Identity::Number(a),Identity::Number(b))=>a==b,_=>false}}

/// 🪪️ Keeps one original binding or immutable value identity until paid retirement.
pub struct DiagnosticSlotAuthority{identity:Option<Identity>,binding:Option<RetainedCloneBinding>,flight:Flight,closing:bool}
impl DiagnosticSlotAuthority{
 /// 🌱️ Starts without an authority.
 pub fn new()->Self{Self{identity:None,binding:None,flight:Default::default(),closing:false}}
 /// ✅️ Reports that the complete slot identity owns any required alias.
 pub(crate) fn is_bound(&self)->bool{self.identity.is_some()}
 /// 📐️ Quotes one capture, including any issued original alias.
 pub fn capture_demand(&self,target:RetainedDiagnosticTarget<'_>)->Result<RetirementDemand,ValueError>{if self.closing||self.identity.is_some()||self.binding.is_some(){return Err(invalid())}let alias=match target{RetainedDiagnosticTarget::Original(s)=>s.binding_copy_bytes(),RetainedDiagnosticTarget::Unsigned(s)=>s.binding_copy_bytes(),_=>0};Ok(fixed(size_of::<Option<Identity>>().checked_add(alias).ok_or_else(invalid)?))}
 /// ⛽️ Quotes the capture and original alias work.
 pub fn capture_work_demand(&self,target:RetainedDiagnosticTarget<'_>)->Result<u64,ValueError>{self.capture_demand(target)?;let alias=match target{RetainedDiagnosticTarget::Original(s)=>s.binding_work_demand(&self.binding)?,RetainedDiagnosticTarget::Unsigned(s)=>s.binding_work_demand(&self.binding)?,_=>0};alias.checked_add(1).ok_or_else(invalid)}
 /// ▶️ Captures an admitted identity and, where needed, the issued source alias.
 pub fn capture(&mut self,target:RetainedDiagnosticTarget<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let demand=self.capture_demand(target)?;let work=self.capture_work_demand(target)?;let grant=effect.grant();if !retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<work{return Ok(None)}if !effect.performed(1)?{return Err(invalid())}let nested=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<Option<Identity>>(),..grant};let alias=match target{RetainedDiagnosticTarget::Original(s)=>Some(s.bind(&mut self.binding,&mut effect.nested(nested)).result?),RetainedDiagnosticTarget::Unsigned(s)=>Some(s.bind(&mut self.binding,&mut effect.nested(nested)).result?),_=>None};let mut progress=match alias{Some(Some(p))=>p,Some(None)=>return Err(invalid()),None=>RetainedCloneProgress{copied_items:1,..Default::default()}};if alias.is_some()&&self.binding.is_none(){return Ok(Some(progress))}self.identity=Some(identity(target));progress.copied_items=progress.copied_items.max(1);progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Option<Identity>>()).ok_or_else(invalid)?;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🧭️ Checks which original is being quoted before the paid operation begins.
 pub(crate) fn verify(&self,target:RetainedDiagnosticTarget<'_>)->Result<(),ValueError>{
  if self.closing||!same(self.identity.ok_or_else(invalid)?,identity(target)){return Err(invalid())}
  let matches=match target{
   RetainedDiagnosticTarget::Original(source)=>source.check_binding(&self.binding)?,
   RetainedDiagnosticTarget::Unsigned(source)=>source.check_binding(&self.binding)?,
   _=>true,
  };
  if matches{Ok(())}else{Err(invalid())}
 }
 /// 📐️ Quotes one source check without creating an alias.
 pub fn check_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing||self.identity.is_none(){return Err(invalid())}Ok(fixed(0))}
 /// ⛽️ Quotes the identity and original projected-path checks.
 pub fn check_work_demand(&self)->Result<u64,ValueError>{self.check_demand()?;Ok(1+if self.binding.is_some(){RetainedCloneRef::<String>::check_binding_work(&self.binding)}else{0})}
 /// 🔍️ Checks the source identity and original projection under the supplied work.
 pub fn check(&self,target:RetainedDiagnosticTarget<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<bool>>{let before=effect.performed_work();let result=(||{let demand=self.check_demand()?;let work=self.check_work_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}if !effect.performed(1)?{return Err(invalid())}if !same(self.identity.ok_or_else(invalid)?,identity(target)){return Err(invalid())}match target{RetainedDiagnosticTarget::Original(s)=>s.check_binding_paid(&self.binding,effect).result,RetainedDiagnosticTarget::Unsigned(s)=>s.check_binding_paid(&self.binding,effect).result,_=>Ok(Some(true))}})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🛑️ Starts irreversible paid retirement.
 pub fn begin_close(&mut self){self.closing=true}
 /// 📐️ Quotes the next binding or identity retirement step.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid())}if self.binding.is_some(){RetainedCloneBinding::close_demand(&self.binding,body)}else if self.identity.is_some(){Ok(fixed(size_of::<Option<Identity>>()))}else{Ok(Default::default())}}
 /// ⛽️ Quotes the next retirement work.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;if self.binding.is_some(){RetainedCloneBinding::close_work_demand(&self.binding,body)}else{Ok(u64::from(self.identity.is_some()))}}
 /// 🧹️ Retires one paid step.
 pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(None,body,effect,reply,false)}
 /// 🔁️ Recovers an interrupted binding retirement.
 pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(None,body,effect,reply,true)}
 /// 🪪️ Retires using the original controller.
 pub fn close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(Some(original),body,effect,reply,false)}
 /// 🔁️ Recovers original-controller retirement.
 pub fn recover_close_original_into<'r>(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError>{self.close(Some(original),body,effect,reply,true)}
 fn close<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let base=effect.performed_work();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{if !self.closing{return Err(invalid().into())}if self.binding.is_some(){let route=if recover{self.flight.route().ok_or_else(invalid)?}else if self.requires_original_control(){2}else{1};let loan=if route==2{original.as_deref_mut()}else{None};let step=retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r|match route{1=>RetainedCloneBinding::close_into(&mut self.binding,body,effect,r),2=>RetainedCloneBinding::close_original_into(&mut self.binding,original.as_deref_mut().ok_or_else(invalid)?,body,effect,r),_=>Err(invalid())},match route{1=>RetainedCloneBinding::recover_close_into(&mut self.binding,body,effect,r),2=>RetainedCloneBinding::recover_close_original_into(&mut self.binding,original.as_deref_mut().ok_or_else(invalid)?,body,effect,r),_=>Err(invalid())})?;return Ok(RetainedCloneStep::Progress(step.progress()))}if recover{return Err(invalid().into())}if self.identity.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()))}let demand=self.close_demand(body)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(RetainedCloneStep::Progress(Default::default()))}self.identity=None;work=1;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();conclude(effect,base,result,work,|step|step.progress(),reply)}
 /// 👶️ Reports whether binding retirement needs original birth.
 pub fn requires_original_birth(&self)->bool{RetainedCloneBinding::requires_original_birth(&self.binding)}
 /// 🪪️ Reports whether binding retirement needs the original controller.
 pub fn requires_original_control(&self)->bool{self.flight.loaned().unwrap_or_else(||RetainedCloneBinding::requires_original_control(&self.binding))}
 /// 👶️ Continues the original retirement birth.
 pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{RetainedCloneBinding::close_original_birth_step(&mut self.binding,original,grant)}
 /// 🔗️ Reports that the original alias has completed retirement.
 pub(super) fn alias_is_released(&self)->bool{self.binding.is_none()&&self.flight.idle()}
 /// 🫙️ Reports that no authority remains.
 pub fn terminal_is_empty(&self)->bool{self.identity.is_none()&&self.alias_is_released()}
}
impl Drop for DiagnosticSlotAuthority{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"diagnostic slot authority requires paid retirement")}}
