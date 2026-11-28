//! 🎟️ One genuine source holds only the previously issued currencies of a claimed Job return.
use crate::{StepContext,OriginalTurnFailure,OperationId,Generation};
use semio_framework_value_retained_clone::{RetainedCloneGrant,RetainedCloneProgress as P,ValueError,ValueRefusalKind};
use semio_framework_job_return_escrow_publication::{OriginalEscrowPublisher};
use semio_framework_job_payload::{OriginalReturnEscrowMessages as E,OriginalReturnEscrowAccounting as M,OriginalReturnStructure as K,require_return_structure as S};
use semio_framework_job_payload::{OriginalReturnEscrowTable,ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES};

fn refused(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
#[derive(Clone,Copy)]
pub struct OriginalReturnSourceInput{pub source:usize,turn:semio_framework_value_control_contract::OriginalSourceTurnIdentity,clock:u64,now:fn()->Option<u64>,deadline:u64,pub recipient:usize,operation:OperationId,generation:Generation,granted:RetainedCloneGrant,fuel:u64,spent:P,work:u128}
impl OriginalReturnSourceInput{
 pub fn capture(cx:&StepContext<'_>)->Result<Self,ValueError>{
  let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;let turn=cx.original_source_turn_identity().ok_or_else(||refused("original return source requires its actual Source turn"))?;let clock=cx.original_clock_binding().ok_or_else(||refused("original return source requires its genuine bound clock"))?;
  if let Some(origin)=cx.return_budget.as_ref().and_then(|budget|budget.get().origin()){if origin.clock!=clock||!std::ptr::fn_addr_eq(origin.now,cx.clock_source())||cx.original_absolute_deadline_us()!=origin.deadline{return Err(refused("original return source changed its initiating clock or deadline"))}let mut origin=origin;origin.turn=turn;return Ok(origin)}
  Ok(Self{source:parent.source_identity()?,turn,clock,now:cx.clock_source(),deadline:cx.original_absolute_deadline_us(),recipient:cx.return_budget.as_ref().map(|budget|budget.get()as*const OriginalReturnBudget as usize).ok_or_else(||refused("original return source lacks its preborn receiving budget"))?,operation:cx.operation(),generation:cx.generation(),granted:cx.original_total_retained,fuel:cx.original_total_fuel,spent:super::super::retained_delta(cx.retained_progress(),cx.original_total_retained_start),work:cx.work_units_spent.saturating_sub(cx.original_total_work_start)})
 }
}

impl semio_framework_job_return_budget::OriginalReturnOrigin for OriginalReturnSourceInput{
 fn same_origin(&self,other:&Self)->bool{self.source==other.source&&self.clock==other.clock&&std::ptr::fn_addr_eq(self.now,other.now)&&self.deadline==other.deadline&&self.recipient==other.recipient&&self.operation==other.operation&&self.generation==other.generation}
 fn recipient(&self)->usize{self.recipient}
 fn source_identity(&self)->usize{self.source}
 fn source_turn(&self)->Option<semio_framework_value_control_contract::OriginalSourceTurnIdentity>{Some(self.turn)}
 fn granted(&self)->RetainedCloneGrant{self.granted}
 fn fuel(&self)->u64{self.fuel}
 fn spent(&self)->P{self.spent}
 fn work(&self)->u128{self.work}
 fn succeeded(self,granted:RetainedCloneGrant,fuel:u64)->Self{Self{granted,fuel,spent:P::default(),work:0,..self}}
}
pub type OriginalReturnBudget=semio_framework_job_return_budget::OriginalReturnBudget<OriginalReturnSourceInput>;
pub type OriginalReturnBudgetReference<'a>=semio_framework_job_return_budget::OriginalReturnBudgetReference<'a,OriginalReturnSourceInput>;
use semio_framework_job_return_budget::OriginalReturnDelivery;
/// 🔒️ Only context can capture this origin or mint a genuine claimed return.
pub struct OriginalReturnSource{core:semio_framework_job_return_budget::OriginalReturnSource<OriginalReturnSourceInput>}
impl OriginalReturnSource{pub const fn empty(birth:u64)->Self{Self{core:semio_framework_job_return_budget::OriginalReturnSource::empty(birth)}}}
impl std::ops::Deref for OriginalReturnSource{type Target=semio_framework_job_return_budget::OriginalReturnSource<OriginalReturnSourceInput>;fn deref(&self)->&Self::Target{&self.core}}
impl std::ops::DerefMut for OriginalReturnSource{fn deref_mut(&mut self)->&mut Self::Target{&mut self.core}}
pub use semio_framework_job_return_budget::OriginalReturnPhase;
pub type OriginalReturnClaimCredit=semio_framework_job_return_budget::OriginalReturnClaimCredit<OriginalReturnSourceInput>;
pub fn original_return_claim_copy_bytes()->usize{semio_framework_job_return_budget::original_return_claim_copy_bytes::<OriginalReturnSourceInput>()}
pub struct OriginalReturnBodyIdentity{identity:super::super::OriginalRetainedLoanIdentity,clock:Option<u64>,deadline:u64}
impl OriginalReturnBodyIdentity{pub fn capture(cx:&StepContext<'_>)->Self{Self{identity:super::super::OriginalRetainedLoanIdentity::capture(cx),clock:cx.original_clock_binding(),deadline:cx.original_absolute_deadline_us()}}}
pub trait OriginalReturnCreditQualification{
 fn qualify(&self,cx:&StepContext<'_>,identity:&OriginalReturnBodyIdentity)->Result<(),OriginalTurnFailure>;
 fn qualify_source(&self,cx:&StepContext<'_>,binding:crate::OriginalSourceBinding)->Result<(),OriginalTurnFailure>;
 fn qualify_context(&self,cx:&StepContext<'_>,context:Option<ValueError>)->Result<(),OriginalTurnFailure>;
}
impl OriginalReturnCreditQualification for OriginalReturnClaimCredit{
 fn qualify(&self,cx:&StepContext<'_>,identity:&OriginalReturnBodyIdentity)->Result<(),OriginalTurnFailure>{
  let context=if !identity.identity.matches(cx)||identity.clock!=cx.original_clock_binding()||identity.deadline!=cx.original_absolute_deadline_us(){Some(refused("original return body changed its initiating context"))}else{None};self.qualify_context(cx,context)
 }
 fn qualify_source(&self,cx:&StepContext<'_>,binding:crate::OriginalSourceBinding)->Result<(),OriginalTurnFailure>{self.qualify_context(cx,(!binding.matches(cx)).then(||refused("original return place changed its initiating source")))}
 fn qualify_context(&self,cx:&StepContext<'_>,context:Option<ValueError>)->Result<(),OriginalTurnFailure>{
  let context=context.or_else(||cx.original_source_parent().and_then(|parent|parent.validate_borrowed_context(cx)).err());let budget=cx.return_budget.as_ref().map(|budget|budget.get());let source=match budget.and_then(|budget|budget.origin()){Some(origin)if self.live&&origin.source==self.source=>None,_=>Some(refused("original return body lost its claimed source"))};let receipt=budget.and_then(OriginalReturnBudget::refusal);match(context,source,receipt){(Some(error),source,receipt)=>{let mut failure=OriginalTurnFailure::from(error);failure.context_refusal=source;failure.receipt_refusal=receipt;Err(failure)},(None,Some(error),receipt)=>{let mut failure=OriginalTurnFailure::from(error);failure.receipt_refusal=receipt;Err(failure)},(None,None,Some(error))=>Err(error.into()),(None,None,None)=>Ok(())}
 }
}
pub fn qualify_original_return_credit(credit:&OriginalReturnClaimCredit,cx:&StepContext<'_>,identity:&OriginalReturnBodyIdentity)->Result<(),OriginalTurnFailure>{credit.qualify(cx,identity)}
pub fn qualify_original_return_source(credit:&OriginalReturnClaimCredit,cx:&StepContext<'_>,binding:crate::OriginalSourceBinding)->Result<(),OriginalTurnFailure>{credit.qualify_source(cx,binding)}
pub use semio_framework_job_return_budget::OriginalReturnBudgetSnapshot;
pub type OriginalReturnWitness=semio_framework_job_return_budget::OriginalReturnWitness<OriginalReturnSourceInput>;
/// 🌐️ See `README.md`.
pub fn admit_original_core_wire_delivery(cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if cx.original_source_epoch().is_none_or(|epoch|epoch==0){return Err(refused("core-wire delivery requires its actual actor epoch").into())}let budget=cx.return_budget.as_ref().ok_or_else(||refused("core-wire delivery has no original Source budget"))?.get();if budget.delivery==OriginalReturnDelivery::CoreWireSnapshot{return Ok(true)}if budget.serial!=0||budget.claims!=0{return Err(refused("core-wire delivery must precede every Source claim").into())}let grant=cx.retained_grant();let bytes=size_of::<OriginalReturnDelivery>();if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||cx.fuel_remaining()==0{return Ok(false)}cx.return_budget.as_mut().ok_or_else(||refused("core-wire Source budget disappeared"))?.get_mut().delivery=OriginalReturnDelivery::CoreWireSnapshot;let posted=cx.consume_retained(P{copied_items:1,copied_bytes:bytes,..Default::default()});cx.consume_fuel(1);posted?;Ok(true)}
/// 🌱️ See `README.md`.
/// 📦️ See `README.md`.
pub fn post_publisher(cx:&mut StepContext<'_>,progress:P,work:impl Into<u128>)->Result<(),OriginalTurnFailure>{let posted=cx.consume_retained(progress);cx.consume_work(work.into());if let Err(error)=posted{let b=cx.return_budget.as_mut().ok_or_else(||refused(E::PUBLISHER_LOST))?.get_mut();let source=b.refusal();b.publisher_fenced=true;let mut failure=OriginalTurnFailure::from(error);failure.context_refusal=source;return Err(failure)}if let Some(error)=cx.return_budget.as_ref().and_then(|b|b.get().refusal()){if let Some(b)=cx.return_budget.as_mut(){b.get_mut().publisher_fenced=true}return Err(error.into())}Ok(())}
pub fn admit_original_escrow_publisher(cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if let Some(budget)=cx.return_budget.as_mut(){budget.get_mut().publisher_requested=true}let budget=cx.return_budget.as_ref().ok_or_else(||refused(E::PUBLISHER_ABSENT))?.get();if budget.delivery!=OriginalReturnDelivery::CoreWireSnapshot{return Err(refused("escrow publisher requires Core-wire delivery").into())}if budget.publisher().is_some(){if let Some(error)=budget.refusal(){return Err(error.into())}if !budget.publisher_placed||budget.publisher_fenced{return Err(refused("publisher placement fenced").into())}return Ok(true)}if !admit_original_return_table(cx)?{return Ok(false)}let(copy,capacity,work)=OriginalEscrowPublisher::birth_demand();let copy=copy+size_of::<bool>();let budget=cx.return_budget.as_ref().ok_or_else(||refused(E::PUBLISHER_LOST))?.get();let(raw,fuel)=budget.raw_remaining()?;S(raw,fuel,1,copy,capacity,work,K::Publisher)?;Ok(false)}
/// 📤️ See `README.md`.
pub fn publish_original_escrow(cx:&mut StepContext<'_>,header:usize,expose:impl for<'loan> FnOnce(&'loan [u8])->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
 let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;let source_id=parent.source_identity()?;OriginalReturnSourceInput::capture(cx)?;if cx.original_source_epoch().is_none_or(|e|e==0){return Err(refused("Core epoch absent").into())}let grant=cx.retained_grant();let fuel=cx.fuel_remaining();let reserve=OriginalEscrowPublisher::core_wire_reserve(header)?;if grant.maximum_items<reserve.items||grant.maximum_copy_bytes<reserve.copy_bytes||grant.maximum_depth==0{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"Core wire reserve absent").into())}if fuel<reserve.work{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"Core wire work absent").into())}cx.retained_progress().checked_add(P{copied_items:reserve.items,copied_bytes:reserve.copy_bytes,..Default::default()})?;
 let publication={let b=cx.return_budget.as_mut().ok_or_else(||refused("Core Source absent"))?.get_mut();if b.delivery!=OriginalReturnDelivery::CoreWireSnapshot||!b.publisher_placed||b.publisher_fenced||b.publication.is_some(){return Err(refused("Core publication fenced").into())}let origin=b.origin().ok_or_else(||refused("Core Source unbound"))?;if origin.source!=source_id||origin.recipient!=b as *const _ as usize{return Err(refused("Core Source changed").into())}let birth=b.birth;let(table,publisher)=b.escrow_mut().ok_or_else(||refused("Core publisher absent"))?;let Some(publication)=publisher.publish_extent(origin.source as u64,birth,origin.recipient as u64,table,header,grant,fuel)? else{return Ok(false)};b.publication=Some(publication);publication};
 let d=publication.demand;post_publisher(cx,P{copied_items:d.items,copied_bytes:d.copy_bytes,..Default::default()},d.work)?;let result={let b=cx.return_budget.as_ref().ok_or_else(||refused("Core Source absent"))?.get();if b.publication.is_none(){return Err(refused("Core extent absent").into())}expose(b.publisher().and_then(|p|p.borrowed()).ok_or_else(||refused("Core bytes absent"))?)};result?;Ok(true)
}
pub fn admit_original_return_table(cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let parent=cx.original_source_parent()?;parent.validate_borrowed_context(cx)?;if let Some(budget)=cx.return_budget.as_mut(){budget.get_mut().birth_requested=true}if cx.return_budget.as_ref().is_some_and(|budget|budget.get().table().is_some()){return Ok(false)}let bound=cx.return_budget.as_ref().is_some_and(|budget|budget.get().is_bound());let(copy,capacity,work)=OriginalReturnEscrowTable::birth_demand();let total=if bound{cx.return_budget.as_ref().ok_or_else(||refused("original return budget disappeared"))?.get().remaining()?.0}else{cx.original_total_retained_grant()};S(total,cx.original_total_fuel_remaining(),1+usize::from(!bound),copy,capacity,work+u64::from(!bound),K::Table)?;Ok(false)}
thread_local!{static CLAIM_REASON:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};}
/// 🔬️ Temporary: why the last sized return claim answered `false`.
pub fn claim_reason()->&'static str{CLAIM_REASON.with(|reason|reason.get())}
fn claim_why(reason:&'static str)->Result<bool,OriginalTurnFailure>{CLAIM_REASON.with(|slot|slot.set(reason));zero_why(reason);Ok(false)}
thread_local!{static ZERO_REASON:std::cell::RefCell<String>=const{std::cell::RefCell::new(String::new())};}
/// 🔬️ Temporary: records a silent no-progress site.
pub fn zero_why(reason:&'static str){ZERO_REASON.with(|slot|{let mut slot=slot.borrow_mut();if slot.len()<900{if !slot.is_empty(){slot.push('|')}slot.push_str(reason)}})}
/// 🔬️ Temporary: reads and clears the last silent no-progress site.
pub fn take_zero_reason()->String{ZERO_REASON.with(|slot|std::mem::take(&mut *slot.borrow_mut()))}
pub fn claim_original_return(cx:&mut StepContext<'_>,output:&mut Option<OriginalReturnClaimCredit>)->Result<bool,OriginalTurnFailure>{let destination=output as *mut _ as usize;claim_original_sized_return(cx,output,destination,0,0)}
fn claim_stop_reason(cx:&StepContext<'_>)->Option<&'static str>{
 if cx.original_retirement_active(){if cx.retirement_should_yield(){return Some("retirement_should_yield")}}else{if cx.should_yield(){return Some("should_yield")}}
 if !cx.retained_recipient_is_admitted(){return Some("recipient_not_admitted")}
 if cx.retained_grant().maximum_items==0{return Some("items0")}
 if cx.retained_grant().maximum_depth==0{return Some("depth0")}
 None
}
pub fn claim_original_sized_return(cx:&mut StepContext<'_>,output:&mut Option<OriginalReturnClaimCredit>,destination:usize,copy_bytes:usize,metadata:usize)->Result<bool,OriginalTurnFailure>{
 cx.original_source_parent()?.validate_borrowed_context(cx)?;if let Some(credit)=output{let budget=cx.return_budget.as_ref().ok_or_else(||refused("cached original return claim lacks its genuine budget"))?.get();let origin=budget.origin().ok_or_else(||refused("cached original return claim source is unbound"))?;if !credit.live||budget.table().and_then(|table|table.row_at(credit.slot,credit.serial)).is_none_or(|row|row.identity.destination!=destination as u64||row.identity.extent!=copy_bytes as u64)||credit.source!=origin.source||credit.serial>budget.serial{return Err(refused("cached original return claim is foreign or already consumed").into())}return Ok(true)}if let Some(b)=cx.return_budget.as_ref().filter(|b|b.get().table().is_some()){let(raw,fuel)=b.get().raw_remaining()?;let extra=2*M::UPDATE+M::FINAL+if b.get().delivery==OriginalReturnDelivery::LocalWitness{M::LOCAL_ACK}else{0};let needed=copy_bytes.checked_add(extra).and_then(|n|n.checked_add(original_return_claim_copy_bytes())).and_then(|n|n.checked_add(metadata)).ok_or_else(||refused("return claim copy overflow"))?;if raw.maximum_items<3||raw.maximum_depth==0||raw.maximum_copy_bytes<needed{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,E::CLAIM_OWNERSHIP).into())}if fuel<3{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original return claim exceeds its remaining lifetime work currency").into())}}if let Some(reason)=claim_stop_reason(cx){return claim_why(reason)}if cx.return_budget.as_ref().is_none_or(|budget|budget.get().table().is_none()){admit_original_return_table(cx)?;return claim_why("table_absent_birth_requested")}if cx.return_budget.as_ref().is_some_and(|budget|budget.get().local_acknowledgement){if let Some(table)=cx.return_budget.as_mut().and_then(|budget|budget.get_mut().table_mut()){table.acknowledge_settled();}
  for _ in 0..32usize{
   let grant=cx.retained_grant();
   if grant.maximum_items==0||grant.maximum_copy_bytes<ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES||grant.maximum_depth==0||cx.fuel_remaining()==0{break}
   let freed=match cx.return_budget.as_mut().and_then(|budget|budget.get_mut().table_mut()){Some(table)=>table.reclaim_one()?,None=>false};
   if !freed{break}
   let posted=cx.consume_retained(P{copied_items:1,copied_bytes:ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES,..Default::default()});cx.consume_fuel(1);posted?;
  }
 }
 if let Some(reason)=claim_stop_reason(cx){return claim_why(reason)}
 let full=cx.return_budget.as_ref().and_then(|budget|budget.get().table()).is_some_and(|table|!table.has_capacity());if full{let reclaim=cx.return_budget.as_ref().and_then(|budget|budget.get().table()).is_some_and(|table|table.has_reclaimable());if !reclaim||cx.retained_grant().maximum_copy_bytes<ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES{return claim_why(if reclaim{"table_full_reclaim_copy"}else{"table_full_nothing_reclaimable"})}let table=cx.return_budget.as_mut().ok_or_else(||refused("original return budget disappeared"))?.get_mut().table_mut().ok_or_else(||refused("original return table disappeared"))?;if !table.reclaim_one()?{return claim_why("reclaim_one_false")}let posted=cx.consume_retained(P{copied_items:1,copied_bytes:ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES,..Default::default()});cx.consume_fuel(1);posted?;
  if let Some(reason)=claim_stop_reason(cx){return claim_why(reason)}
 }
 let row_copy=original_return_claim_copy_bytes().checked_add(metadata).ok_or_else(||refused("return metadata overflow"))?;let current_copy=cx.retained_grant().maximum_copy_bytes;let epoch=cx.original_source_epoch().unwrap_or(0);let budget=cx.return_budget.as_mut().ok_or_else(||refused("original return claim has no genuine source budget"))?;let(available,fuel)=budget.get().remaining()?;let extra=2*M::UPDATE+M::FINAL+if budget.get().delivery==OriginalReturnDelivery::LocalWitness{M::LOCAL_ACK}else{0};let needed=copy_bytes.checked_add(extra).and_then(|copy|copy.checked_add(row_copy)).ok_or_else(||refused("return claim copy overflow"))?;if available.maximum_items<3||available.maximum_copy_bytes<needed||fuel<3||current_copy<row_copy{return claim_why(if available.maximum_items<3{"stock_items_below_3"}else if available.maximum_copy_bytes<needed{"stock_copy_below_needed"}else if fuel<3{"stock_fuel_below_3"}else{"cx_copy_below_row_copy"})}let Some(credit)=budget.get_mut().claim(copy_bytes,destination,epoch)?else{return claim_why("table_reserve_none")};*output=Some(credit);let progress=P{copied_items:1,copied_bytes:row_copy,..Default::default()};let posted=cx.consume_retained(progress);cx.consume_fuel(1);posted?;Ok(true)
}
/// 🪑️ Reclaims acknowledged settled rows until `rows` are free, so a multi-claim admission never spends a turn on its first claim only to have the next turn settle it away; false means a paid reclaim step has to wait for another turn.
pub fn reserve_original_return_rows(cx:&mut StepContext<'_>,rows:usize)->Result<bool,OriginalTurnFailure>{
 cx.original_source_parent()?.validate_borrowed_context(cx)?;
 loop{
  if cx.return_budget.as_ref().is_none_or(|budget|budget.get().table().is_none()){return Ok(true)}
  if cx.return_budget.as_ref().is_some_and(|budget|budget.get().local_acknowledgement){if let Some(table)=cx.return_budget.as_mut().and_then(|budget|budget.get_mut().table_mut()){table.acknowledge_settled();}}
  let table=cx.return_budget.as_ref().and_then(|budget|budget.get().table()).ok_or_else(||refused("original return table disappeared"))?;
  if table.free_rows()>=rows{return Ok(true)}
  if !table.has_reclaimable()||claim_stop_reason(cx).is_some()||cx.retained_grant().maximum_copy_bytes<ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES||cx.fuel_remaining()==0{return Ok(false)}
  if !cx.return_budget.as_mut().ok_or_else(||refused("original return budget disappeared"))?.get_mut().table_mut().ok_or_else(||refused("original return table disappeared"))?.reclaim_one()?{return Ok(false)}
  let posted=cx.consume_retained(P{copied_items:1,copied_bytes:ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES,..Default::default()});cx.consume_fuel(1);posted?;
 }
}
/// 🛡️ Reserves the return row for a header guard and records a pending claim.
pub fn reserve_original_header_guard_row(cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if reserve_original_return_rows(cx,1)?{Ok(true)}else{claim_why("header_guard_row_unavailable")}
}
pub fn receive_original_return_witness(cx:&mut StepContext<'_>,credit:&mut OriginalReturnClaimCredit,input:&mut Option<OriginalReturnWitness>)->Result<bool,OriginalTurnFailure>{
 let Some(witness)=input.as_mut()else{return Ok(true)};cx.original_source_parent()?.validate_borrowed_context(cx)?;let budget=cx.return_budget.as_ref().ok_or_else(||refused("source-paid return has no genuine receiving source"))?;let origin=budget.get().origin().ok_or_else(||refused("source-paid return receiver source is unbound"))?;if origin.source!=witness.source||origin.recipient!=budget.get()as*const OriginalReturnBudget as usize||cx.original_clock_binding()!=Some(origin.clock)||!std::ptr::fn_addr_eq(cx.clock_source(),origin.now)||cx.original_absolute_deadline_us()!=origin.deadline{return Err(refused("source-paid return requires its unchanged original receiving source").into())}
 cx.preflight_original_reserved_return(witness.progress,witness.work)?;cx.return_budget.as_mut().ok_or_else(||ValueError::invariant("return_budget absent"))?.get_mut().redeem(credit,witness)?;cx.receive_original_reserved_return(witness.progress,witness.work)?;witness.mark_received()?;input.take();if credit.terminal_is_empty(){let budget=cx.return_budget.as_mut().ok_or_else(||refused("original return source budget disappeared"))?.get_mut();if budget.delivery==OriginalReturnDelivery::LocalWitness{let table=budget.table_mut().ok_or_else(||refused("original return table disappeared"))?;let identity=table.row_at(credit.slot,credit.serial).ok_or_else(||refused("original return claim row disappeared"))?.identity;table.mark_local_received(identity)?}}Ok(true)
}
