//! 📚️ Staged Source-native issuer history; descriptors stay retained until genuine terminal proof.
#[path="🌱️bootstrap.rs"]
mod bootstrap;
use super::{GuestRelayGuestPurpose,GuestRelayGuestSubloan,invalid};
use super::escrow::{GuestEscrowBook,IssuedOrigin};
use semio_framework_job::{OriginalNativeBorrowed,OriginalNativeRecipientIdentity,OriginalNativeRetirement,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value_paged_list::{PagedList,PagedListReleaseFailure,PagedListReleaseOutcome,PagedListReservationFailure,PagedListReservationOutcome};

/// 🪪️ The issuing driver alone may construct this proof after it reserves its exact producer loan.
struct PendingIssuedLoan{descriptor:GuestRelayGuestSubloan,producer:OriginalNativeRecipientIdentity,binding:OriginalSourceBinding,destination:usize,epoch_verified:bool}
/// 🪦️ The issuing ledger alone may construct this after every hold, claim and settlement is terminal.
pub(super) struct GuestHistoryTerminalWitness{binding:OriginalSourceBinding}

const ESCROW_WORD_BYTES:usize=48+32*23*8;
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum FrozenCaptureProgress{Pending,WordsCopied}
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum SreValidationProgress{Pending,SreValidated}
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum HeaderValidationProgress{Pending,HeaderValidated}
#[derive(Clone,Copy)]
struct PendingClaim{fields:[u64;23],delta:[[u64;3];5],origin:usize,slot:usize,ready:bool}
impl PendingClaim{const fn empty()->Self{Self{fields:[0;23],delta:[[0;3];5],origin:0,slot:0,ready:false}}}
#[derive(Clone,Copy)]
struct OriginDelta{used:bool,index:usize,axes:[[u64;3];5]}
impl OriginDelta{const fn empty()->Self{Self{used:false,index:0,axes:[[0;3];5]}}}
struct OriginAggregation{row:usize,scan:usize,existing:Option<usize>,empty:Option<usize>,slot:Option<usize>,axis:usize,phase:u8}
impl OriginAggregation{fn empty()->Self{Self{row:0,scan:0,existing:None,empty:None,slot:None,axis:0,phase:0}}}
struct OriginScopeCheck{slot:usize,axis:usize,replay_field:usize,current_seen:bool,phase:u8}
impl OriginScopeCheck{fn empty()->Self{Self{slot:0,axis:0,replay_field:0,current_seen:false,phase:0}}}
struct PurposeAggregation{slot:usize,axis:usize,complete:bool,has_delta:bool,totals:[[[u64;3];5];2]}
impl PurposeAggregation{fn empty()->Self{Self{slot:0,axis:0,complete:false,has_delta:false,totals:[[[0;3];5];2]}}}
struct JournalCommit{phase:u8,slot:usize,axis:usize,field:usize}
impl JournalCommit{fn empty()->Self{Self{phase:0,slot:0,axis:0,field:0}}}
struct ClaimDeltaDraft{axis:usize,values:[[u64;3];5]}
impl ClaimDeltaDraft{fn empty()->Self{Self{axis:0,values:[[0;3];5]}}}
struct ClaimSlotSearch{cursor:usize,existing:Option<usize>,available:Option<usize>}
impl ClaimSlotSearch{
 fn observe(&mut self,identity_match:Option<bool>,reserved:bool,reclaimable:bool)->Result<(),ValueError>{
  if identity_match==Some(true){
   if reserved{return Err(invalid("escrow claim slot appeared twice"))}
   if self.existing.is_some(){return Err(invalid("host escrow claim identity is ambiguous"))}
   self.existing=Some(self.cursor);
  }else if self.available.is_none()&&!reserved&&(identity_match.is_none()||reclaimable){
   self.available=Some(self.cursor);
  }
  self.cursor+=1;Ok(())
 }
 fn selected(&self,is_new:bool)->Result<usize,ValueError>{
  if let Some(index)=self.existing{return Ok(index)}
  if !is_new{return Err(invalid("escrow claim serial reappeared below its publication frontier"))}
  self.available.ok_or_else(||invalid("host escrow claim table is full"))
 }
}
struct ClaimDraft{active:bool,row:usize,field:usize,values:[u64;23]}
impl ClaimDraft{fn empty()->Self{Self{active:false,row:0,field:0,values:[0;23]}}}
struct ClaimOriginSearch{row:usize,epoch:u64,lookup:IssuedEpochLookup}
struct ReceiptSearch{descriptor:GuestRelayGuestSubloan,producer:OriginalNativeRecipientIdentity,header_cursor:usize,lookup:IssuedEpochLookup}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IssuedEpochLookup {
 start: usize,
 end: usize,
 found: Option<usize>,
}
impl IssuedEpochLookup {
 fn new(len:usize)->Self{Self{start:0,end:len,found:None}}
 fn next_index(&self)->Option<usize>{(self.found.is_none()&&self.start<self.end).then(||self.start+(self.end-self.start)/2)}
 fn record(&mut self,index:usize,order:std::cmp::Ordering){
  use std::cmp::Ordering::*;
  *self=match order{Less=>Self{start:index+1,..*self},Greater=>Self{end:index,..*self},Equal=>Self{found:Some(index),..*self}};
 }
 fn step(&mut self,epoch:u64,entries:&PagedList<IssuedOrigin,{usize::MAX}>,cx:&mut StepContext<'_>,missing:&'static str,verify:impl FnOnce(usize,&IssuedOrigin)->Result<(),ValueError>)->Result<Option<usize>,OriginalTurnFailure>{
  if let Some(index)=self.found{return Ok(Some(index))}
  let index=self.next_index().ok_or_else(||invalid(missing))?;
  let Some(origin)=read_issued_origin(entries,index,size_of::<Self>(),cx)? else{return Ok(None)};
  let order=origin.descriptor.budget().input.epoch.cmp(&epoch);
  if order.is_eq(){verify(index,origin)?;}
  self.record(index,order);
  Ok(self.found)
 }
}
struct EscrowWords{identity:Option<semio_plugin_host_guest_runtime::GuestFrozenEscrowIdentity>,producer:Option<OriginalNativeRecipientIdentity>,header:[u8;200],header_length:usize,header_cursor:usize,bytes:[u8;ESCROW_WORD_BYTES],length:usize,cursor:usize,header_validation:HeaderValidation,validation:EscrowValidation}
struct HeaderValidation{phase:u8,field:usize,body:[u64;6]}
impl HeaderValidation{fn empty()->Self{Self{phase:0,field:0,body:[0;6]}}}
struct EscrowValidation{phase:u8,count:usize,source:[u64;3],revision:u64,acknowledged:u64,row_index:usize,field:usize,check:usize,row:[u64;23],previous:[u64;4],has_previous:bool}
impl EscrowValidation{fn empty()->Self{Self{phase:0,count:0,source:[0;3],revision:0,acknowledged:0,row_index:0,field:0,check:0,row:[0;23],previous:[0;4],has_previous:false}}}
impl EscrowWords{fn empty()->Self{Self{identity:None,producer:None,header:[0;200],header_length:0,header_cursor:0,bytes:[0;ESCROW_WORD_BYTES],length:0,cursor:0,header_validation:HeaderValidation::empty(),validation:EscrowValidation::empty()}}fn terminal_is_empty(&self)->bool{self.identity.is_none()&&self.producer.is_none()&&self.header_length==0&&self.header_cursor==0&&self.length==0&&self.cursor==0&&self.header_validation.phase==0&&self.validation.phase==0}}
/// 🧊️ An ephemeral view exists only under both actual native guards and the committed issuer journal.
pub struct GuestJournaledReceipt<'a>{header:&'a[u8],identity:semio_plugin_host_guest_runtime::GuestFrozenEscrowIdentity}
fn actor_failure_header(header:&[u8])->bool{header.len()==184&&header.starts_with(b"SAF1")}
impl GuestJournaledReceipt<'_>{
 /// 🚦️ Selects the failure decoder for a committed header even when its size equals a job reply.
 pub fn is_actor_failure(&self)->bool{actor_failure_header(self.header)}
 /// ⚠️ Reads the exact authenticated failure-service frame before its original header handback.
 pub fn actor_failure_call(&self)->Result<semio_plugin_guest_contract::original_actor_context::ActorFailureCall,ValueError>{semio_plugin_guest_contract::original_actor_context::ActorFailureFixedReceipt::read(self.header).map(|(call,_)|call)}
 pub fn actor_call(&self)->Result<semio_plugin_guest_contract::original_actor_context::OriginalActorFixedCall,ValueError>{if self.header.len()==200{return semio_plugin_guest_contract::original_actor_context::OriginalActorBootstrapTransitionCall::read(self.header).map(|value|value.call)}semio_plugin_guest_contract::original_actor_context::OriginalActorFixedReceipt::read(self.header).map(|(call,_)|call)}
 pub fn job_call(&self)->Result<semio_plugin_guest_contract::original_actor_context::OriginalOwnedJobCall,ValueError>{semio_plugin_guest_contract::original_actor_context::OriginalOwnedJobFixedReceipt::read(self.header).map(|(call,_)|call)}
 pub fn identity(&self)->semio_plugin_host_guest_runtime::GuestFrozenEscrowIdentity{self.identity}
}
struct PendingHeaderAcceptance{identity:semio_plugin_host_guest_runtime::GuestFrozenEscrowIdentity,returned:semio_plugin_host_guest_runtime::GuestHeaderDeallocateReturned}
struct GuestCaptureState{words:EscrowWords,receipt_search:Option<ReceiptSearch>,claim_origin_search:Option<ClaimOriginSearch>,claim_origins:[Option<usize>;32],resolved_claims:usize,claim_draft:ClaimDraft,claim_slot_search:Option<ClaimSlotSearch>,claim_verify:Option<usize>,claim_delta:ClaimDeltaDraft,pending_claims:[PendingClaim;32],reserved_slots:[bool;32],prepared_claims:usize,pending_field:usize,claim_cleanup:u8,coverage_cursor:usize,coverage_complete:bool,retired_slots:u32,origin_deltas:[OriginDelta;32],aggregation:OriginAggregation,scope_check:OriginScopeCheck,purpose_aggregation:PurposeAggregation,ledger_applied:bool,bootstrap_transition_accepted:bool,journal:JournalCommit}
impl GuestCaptureState{fn empty()->Self{Self{words:EscrowWords::empty(),receipt_search:None,claim_origin_search:None,claim_origins:[None;32],resolved_claims:0,claim_draft:ClaimDraft::empty(),claim_slot_search:None,claim_verify:None,claim_delta:ClaimDeltaDraft::empty(),pending_claims:[PendingClaim::empty();32],reserved_slots:[false;32],prepared_claims:0,pending_field:0,claim_cleanup:0,coverage_cursor:0,coverage_complete:false,retired_slots:0,origin_deltas:[OriginDelta::empty();32],aggregation:OriginAggregation::empty(),scope_check:OriginScopeCheck::empty(),purpose_aggregation:PurposeAggregation::empty(),ledger_applied:false,bootstrap_transition_accepted:false,journal:JournalCommit::empty()}}}
pub struct GuestIssuedHistoryHome{bootstrap:bootstrap::BootstrapHistory,entries:ManuallyDrop<PagedList<IssuedOrigin,{usize::MAX}>>,book:GuestEscrowBook,binding:Option<OriginalSourceBinding>,reserved:bool,terminal:Option<GuestHistoryTerminalWitness>,faulted:bool,capture:GuestCaptureState,pending_acceptance:Option<PendingHeaderAcceptance>,capture_reset:bool,retiring:bool,terminal_scan:usize,pending_issued:Option<PendingIssuedLoan>}
impl GuestIssuedHistoryHome{
 pub fn empty()->Self{Self{bootstrap:bootstrap::BootstrapHistory::empty(),entries:ManuallyDrop::new(PagedList::with_page_items(1)),book:GuestEscrowBook::default(),binding:None,reserved:false,terminal:None,faulted:false,capture:GuestCaptureState::empty(),pending_acceptance:None,capture_reset:false,retiring:false,terminal_scan:0,pending_issued:None}}

 /// 📮️ Retains the real Deallocate return before paid capture retirement; escrow holds remain in the journal.
 pub fn receive_header_return_step(mut history:OriginalNativeBorrowed<'_,Self>,returned:&mut Option<semio_plugin_host_guest_runtime::GuestHeaderDeallocateReturned>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  history.validate_context(cx)?;let home=history.value_mut();home.validate(cx)?;
  if home.capture_reset{let pending=home.pending_acceptance.as_ref().ok_or_else(||invalid("header capture retirement lost its physical return"))?;let identity=home.capture.words.identity.ok_or_else(||invalid("header capture retirement lost its actual identity"))?;if pending.identity!=identity||!pending.returned.proves(&identity,cx){return Err(invalid("header capture retirement changed its actual physical return").into())}if !validation_pay(cx,Self::frozen_retirement_minimum_bytes())?{return Ok(false)}home.capture=GuestCaptureState::empty();home.capture_reset=false;return Ok(true)}
  if home.pending_acceptance.is_some(){if returned.is_none()&&home.capture.words.identity.is_none(){return Ok(true)}return Err(invalid("previous physical header return still awaits actual Source acceptance").into())}
  let identity=home.capture.words.identity.ok_or_else(||invalid("physical header return requires its committed capture"))?;if home.capture.journal.phase!=5||!home.capture.ledger_applied||returned.as_ref().is_none_or(|proof|!proof.proves(&identity,cx)){return Err(invalid("physical header return lacks its exact committed Source header").into())}let bytes=size_of::<Option<PendingHeaderAcceptance>>()+semio_plugin_host_guest_runtime::GuestHeaderDeallocateReturned::retained_copy_bytes()+size_of::<bool>();if !validation_pay(cx,bytes)?{return Ok(false)}home.pending_acceptance=Some(PendingHeaderAcceptance{identity,returned:returned.take().unwrap()});home.capture_reset=true;Ok(false)
 }

 pub(super) fn retire_closed_step(&mut self,producer:OriginalNativeRecipientIdentity,witness:&semio_framework_job::OriginalNativeRetiredWitness,ledger:&mut super::GuestLedger,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if !witness.proves(producer,cx){return Err(invalid("issuer history requires its actual producer and all child Sources retired").into())}if self.terminal.is_some(){return Ok(true)}if self.pending_issued.as_ref().is_some_and(|pending|pending.producer!=producer){return Err(invalid("history retirement changes its staged producer").into())}if self.bootstrap.producer().is_some_and(|actual|actual!=producer)||self.book.producer().is_some_and(|actual|actual!=producer)||ledger.hold.is_some_and(|hold|hold.producer!=producer){return Err(invalid("history retirement changes its retained producer").into())}
  if !self.retiring{if !validation_pay(cx,size_of::<bool>())?{return Ok(false)}self.retiring=true;return Ok(false)}
  if self.terminal_scan<self.entries.len(){let depth=self.entries.next_get_depth_demand(self.terminal_scan).map_err(ValueError::from)?;if cx.retained_grant().maximum_depth<depth{if cx.original_total_retained_grant().maximum_depth<depth{return Err(invalid("history retirement cannot fund its actual entry depth").into())}return Ok(false)}if self.entries.get(self.terminal_scan).is_none_or(|entry|entry.producer!=producer){return Err(invalid("history retirement contains another live producer").into())}if !validation_pay(cx,size_of::<usize>())?{return Ok(false)}self.terminal_scan+=1;return Ok(false)}
  let mut forfeited=[super::GuestUsage::default();2];
  for purpose in [GuestRelayGuestPurpose::Semantic,GuestRelayGuestPurpose::Infrastructure]{
   let index=purpose.index();
   forfeited[index]=ledger.accounts[index].propose_escrow_forfeiture(self.book.pending(purpose)?)?;
  }
  if ledger.escrow_claims!=self.book.claim_count(){return Err(invalid("history retirement changed its actual held claim count").into())}if let Some(hold)=ledger.hold{let index=hold.descriptor.purpose.index();forfeited[index]=forfeited[index].add(super::GuestUsage::reservation(hold.descriptor.budget.retained_policy,hold.descriptor.budget.fuel))?;}
  forfeited[1]=forfeited[1].add(ledger.bootstrap_held)?;let(items,bytes,work)=Self::closed_retirement_minimum();let grant=cx.retained_grant();if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items<items||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||cx.fuel_remaining()<work{history_minimum(cx,bytes,work)?;return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(work);
  for(index,account)in ledger.accounts.iter_mut().enumerate(){account.forfeited=forfeited[index];account.escrow_held=super::GuestUsage::default();}ledger.hold=None;ledger.escrow_claims=0;ledger.bootstrap_held=super::GuestUsage::default();self.bootstrap=bootstrap::BootstrapHistory::empty();self.book=GuestEscrowBook::default();self.capture=GuestCaptureState::empty();self.pending_acceptance=None;self.capture_reset=false;self.reserved=false;self.pending_issued=None;self.terminal=Some(GuestHistoryTerminalWitness{binding:OriginalSourceBinding::borrow(cx)});Ok(true)
 }
 pub fn closed_retirement_minimum()->(usize,usize,u64){(14,size_of::<bootstrap::BootstrapHistory>()+size_of::<super::GuestUsage>()+4*size_of::<super::GuestUsage>()+size_of::<Option<super::GuestHold>>()+size_of::<usize>()+size_of::<GuestEscrowBook>()+size_of::<GuestCaptureState>()+size_of::<Option<PendingHeaderAcceptance>>()+2*size_of::<bool>()+size_of::<Option<GuestHistoryTerminalWitness>>()+size_of::<Option<PendingIssuedLoan>>(),14)}
 pub fn with_journaled_receipt_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>,receive:impl FnOnce(GuestJournaledReceipt<'_>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.journal.phase!=5||!home.capture.ledger_applied||home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen)){return Err(invalid("receipt continuation requires its actual committed frozen journal").into())}receive(GuestJournaledReceipt{header:&home.capture.words.header[..home.capture.words.header_length],identity:frozen.identity()},cx)?;Ok(true)}
 pub fn frozen_retirement_minimum_bytes()->usize{size_of::<GuestCaptureState>()+size_of::<bool>()}
 pub fn frozen_word_minimum_bytes()->usize{size_of::<usize>()+1}
 pub fn issued_loan_minimum_bytes()->usize{size_of::<Option<PendingIssuedLoan>>()}
 pub fn ledger_commit_minimum()->(usize,usize,u64){(8,4*size_of::<super::GuestUsage>()+size_of::<Option<super::GuestSettlement>>()+size_of::<Option<super::GuestHold>>()+size_of::<usize>()+size_of::<bool>(),96)}
 pub fn journal_claim_minimum_bytes()->usize{GuestEscrowBook::claim_slot_copy_bytes()+size_of::<usize>()}
 pub fn journal_snapshot_minimum_bytes()->usize{size_of::<Option<OriginalNativeRecipientIdentity>>()+size_of::<Option<(u64,u64,u64)>>() +size_of::<Option<u64>>()+size_of::<u64>()+size_of::<u8>()+size_of::<Option<PendingHeaderAcceptance>>()}
 pub fn header_handback_transfer_minimum_bytes()->usize{2*semio_plugin_host_guest_runtime::GuestHeaderDeallocateReturned::retained_copy_bytes()}
 pub fn frozen_identity_minimum_bytes()->usize{semio_plugin_host_guest_runtime::GuestFrozenEscrowIdentity::retained_copy_bytes()+size_of::<Option<OriginalNativeRecipientIdentity>>()+2*size_of::<usize>()}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(invalid("issuer history changed its actual Source").into())}Ok(())}

 /// 🛂️ Validates the history, the frozen header and the Source once so every step of one native entry may skip its own identical checks.
 pub fn admit_entry<'a>(history:OriginalNativeBorrowed<'a,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&StepContext<'_>)->Result<OriginalNativeBorrowed<'a,Self>,OriginalTurnFailure>{frozen.validate_context(cx)?;let mut history=history.checked(cx)?;history.value_mut().validate(cx)?;if history.value_mut().capture.words.identity.is_some_and(|identity|!identity.matches(frozen)){return Ok(history.unchecked())}Ok(history)}
 /// 📖️ Copies the next funded span of frozen header and escrow bytes into this preborn Source owner.
 pub fn capture_frozen_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<FrozenCaptureProgress,OriginalTurnFailure>{
  let history_recipient=history.recipient_identity();let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture_reset{return Err(invalid("frozen capture still owns its paid reset frontier").into())}let producer=frozen.recipient();if producer==history_recipient{return Err(invalid("escrow producer and receiving history must be distinct").into())}
  if let Some(identity)=home.capture.words.identity{if !identity.matches(&frozen)||home.capture.words.producer!=Some(producer){return Err(invalid("escrow capture changed its frozen Source header").into())}}else{let header=frozen.header_len();let length=frozen.escrow_len();if !matches!(header,144|152|184|200)||length<48||length>ESCROW_WORD_BYTES||(length-48)%184!=0{return Err(invalid("escrow capture has an invalid fixed extent").into())}if frozen_cancelled(cx){return Ok(FrozenCaptureProgress::Pending)}let bytes=Self::frozen_identity_minimum_bytes();let grant=cx.retained_grant();if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{history_minimum(cx,bytes,1)?;return Ok(FrozenCaptureProgress::Pending)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);home.capture.words.identity=Some(frozen.identity());home.capture.words.producer=Some(producer);home.capture.words.header_length=header;home.capture.words.length=length;return Ok(FrozenCaptureProgress::Pending)}
  copy_frozen_words_step(&mut home.capture.words,cx,|header,offset|if header{frozen.header_word(offset)}else{frozen.escrow_word(offset)})
 }

 /// 🧾️ Validates paid fixed-header words and tag checks while the actual resident header stays frozen.
 pub fn validate_header_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<HeaderValidationProgress,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&mut home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_cursor!=words.header_length||words.cursor!=words.length{return Err(invalid("header validation requires its complete actual frozen capture").into())}
  validate_fixed_words_step(words,cx)
 }
 /// 🧮️ Validates paid SRE1 fields and conservation checks against the retained actual bytes.
 pub fn validate_sre_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<SreValidationProgress,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&mut home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_cursor!=words.header_length||words.cursor!=words.length{return Err(invalid("SRE1 validation requires its complete actual frozen capture").into())}
  validate_sre_words_step(words,&home.book,home.pending_acceptance.as_ref(),frozen.recipient(),cx)
 }
 /// 👁️ Lends one validated SRE1 scalar only while the same actual header remains frozen.
 pub(super) fn with_validated_row_field(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,row:usize,field:usize,cx:&mut StepContext<'_>,receive:impl FnOnce(u64,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_validation.phase!=6||words.validation.phase!=5||row>=words.validation.count||field>=23{return Err(invalid("validated SRE1 field requires its exact frozen Source and completed validators").into())}if !validation_pay(cx,size_of::<u64>())?{return Ok(false)}let offset=48+row*184+field*8;let value=u64::from_le_bytes(words.bytes[offset..offset+8].try_into().unwrap());receive(value,cx)?;Ok(true)
 }
 /// 👁️ Lends one validated fixed-header scalar while the same actual header remains frozen.
 pub(super) fn with_validated_header_word(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,index:usize,cx:&mut StepContext<'_>,receive:impl FnOnce(u64,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_validation.phase!=6||words.validation.phase!=5||index>=16{return Err(invalid("validated header field requires its exact frozen Source and completed validators").into())}if !validation_pay(cx,size_of::<u64>())?{return Ok(false)}let base=if matches!(words.header_length,184|200){8}else{0};let offset=base+8+index*8;let value=u64::from_le_bytes(words.header[offset..offset+8].try_into().unwrap());receive(value,cx)?;Ok(true)
 }
 /// 🔎️ Searches one genuinely issued descriptor per Source turn while the exact receipt remains frozen.
 pub fn find_receipt_origin_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,descriptor:GuestRelayGuestSubloan,cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_validation.phase!=6||words.validation.phase!=5{return Err(invalid("receipt search requires the validated actual frozen header").into())}let producer=frozen.recipient();
  if let Some(search)=home.capture.receipt_search.as_ref(){if search.producer!=producer||search.descriptor.serial!=descriptor.serial||search.descriptor.purpose()!=descriptor.purpose()||search.descriptor.budget()!=descriptor.budget(){return Err(invalid("receipt search changed its actual issued descriptor").into())}}else{if !validation_pay(cx,size_of::<Option<ReceiptSearch>>())?{return Ok(None)}home.capture.receipt_search=Some(ReceiptSearch{descriptor,producer,header_cursor:0,lookup:IssuedEpochLookup::new(home.entries.len())});return Ok(None)}
  let search=home.capture.receipt_search.as_mut().unwrap();if search.header_cursor<16{if !validation_pay(cx,size_of::<usize>())?{return Ok(None)}let index=search.header_cursor;let base=if matches!(home.capture.words.header_length,184|200){8}else{0};let offset=base+8+index*8;let actual=u64::from_le_bytes(home.capture.words.header[offset..offset+8].try_into().unwrap());let budget=search.descriptor.budget();let input=budget.input;let grant=input.grant;let policy=budget.retained_policy;let expected=match index{0=>input.operation,1=>input.generation,2=>input.epoch,3=>input.work.clock_binding,4=>input.work.absolute_deadline_us,5=>input.work.fuel,6=>grant.maximum_items as u64,7=>grant.maximum_copy_bytes as u64,8=>grant.maximum_capacity_bytes as u64,9=>grant.maximum_release_bytes as u64,10=>grant.maximum_depth as u64,11=>policy.maximum_items as u64,12=>policy.maximum_copy_bytes as u64,13=>policy.maximum_capacity_bytes as u64,14=>policy.maximum_release_bytes as u64,15=>budget.fuel,_=>unreachable!()};if index<11&&actual!=expected{return Err(invalid("frozen receipt differs from its issued input or budget").into())}search.header_cursor+=1;return Ok(None)}
  search.lookup.step(descriptor.budget().input.epoch,&home.entries,cx,"frozen receipt lacks its actual issued descriptor",|_,origin|verify_receipt_origin(origin,descriptor,producer))
 }
 /// 🧭️ Resolves one validated claim to its unique actual issuer epoch without guessing its purpose.
 pub fn find_claim_origin_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,row:usize,cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_validation.phase!=6||words.validation.phase!=5||row>=words.validation.count{return Err(invalid("claim search requires a validated actual frozen row").into())}if row<home.capture.resolved_claims{return Ok(home.capture.claim_origins[row])}if row!=home.capture.resolved_claims{return Err(invalid("claim origins must be resolved in snapshot order").into())}let current=home.capture.receipt_search.as_ref().filter(|search|search.header_cursor==16).and_then(|search|search.lookup.found).ok_or_else(||invalid("claim search requires the actual receipt issuer"))?;let offset=48+row*184+6*8;let epoch=u64::from_le_bytes(words.bytes[offset..offset+8].try_into().unwrap());let producer=frozen.recipient();
  if let Some(search)=home.capture.claim_origin_search.as_ref(){if search.row!=row||search.epoch!=epoch{return Err(invalid("claim search changed its validated row").into())}}else{if !validation_pay(cx,size_of::<Option<ClaimOriginSearch>>())?{return Ok(None)}home.capture.claim_origin_search=Some(ClaimOriginSearch{row,epoch,lookup:IssuedEpochLookup::new(home.entries.len())});return Ok(None)}
  let search=home.capture.claim_origin_search.as_mut().unwrap();
  let Some(index)=search.lookup.step(epoch,&home.entries,cx,"claim origin epoch was not actually issued",|index,origin|verify_claim_origin(origin,producer,index==current))? else{return Ok(None)};
  if !validation_pay(cx,size_of::<Option<usize>>()+size_of::<usize>()+size_of::<Option<ClaimOriginSearch>>())?{return Ok(None)}
  home.capture.claim_origins[row]=Some(index);home.capture.resolved_claims+=1;home.capture.claim_origin_search=None;Ok(Some(index))
 }
 /// 📦️ Stages the next funded fields of one validated claim in the preborn transaction owner.
 pub fn stage_claim_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,row:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let words=&home.capture.words;if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.header_validation.phase!=6||words.validation.phase!=5||row>=home.capture.resolved_claims||row!=home.capture.prepared_claims||home.capture.claim_origins[row].is_none(){return Err(invalid("claim staging requires its resolved origin and exact frozen snapshot").into())}
  copy_claim_fields_step(words,&mut home.capture.claim_draft,row,cx)
 }
 /// 👁️ Lends the staged claim and its genuine origin only inside the same frozen Source callback.
 pub(super) fn with_staged_claim(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>,receive:impl FnOnce(&[u64;23],&IssuedOrigin,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if !history_lookup_depth(cx,&home.entries)?{return Ok(false)}let draft=&home.capture.claim_draft;if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||!draft.active||draft.field!=23{return Err(invalid("claim lending requires its exact frozen and complete draft").into())}let index=home.capture.claim_origins[draft.row].ok_or_else(||invalid("claim draft lost its issued origin"))?;let origin=home.entries.get(index).ok_or_else(||invalid("claim draft origin disappeared"))?;if !validation_pay(cx,size_of::<usize>())?{return Ok(false)}receive(&draft.values,origin,cx)?;Ok(true)
 }
 /// 🔍️ Searches one preborn ledger slot per paid turn without mutating claim custody.
 /// A fresh serial follows every old serial in the validated order, so only earlier reservations can retain an old slot.
 pub fn find_claim_slot_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let draft=&home.capture.claim_draft;
  let words=&home.capture.words;
  if words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||words.validation.phase!=5||!draft.active||draft.field!=23||draft.row!=home.capture.prepared_claims{return Err(invalid("claim slot search requires its complete frozen draft in publication order").into())}
  if home.capture.claim_slot_search.is_none(){if !validation_pay(cx,size_of::<Option<ClaimSlotSearch>>())?{return Ok(None)}home.capture.claim_slot_search=Some(ClaimSlotSearch{cursor:0,existing:None,available:None});return Ok(None)}
  let search=home.capture.claim_slot_search.as_mut().unwrap();
  let is_new=home.book.is_new_serial(draft.values[5]);
  if search.cursor==32{return Ok(Some(search.selected(is_new)?))}
  if !validation_pay(cx,size_of::<usize>()+2*size_of::<Option<usize>>())?{return Ok(None)}
  let index=search.cursor;
  let reclaimable=is_new&&home.book.slot_reclaimable(index,words.validation.acknowledged);
  search.observe(home.book.slot_matches(index,&draft.values),home.capture.reserved_slots[index],reclaimable)?;
  Ok(None)
 }
 /// 🧮️ Verifies one immutable claim or cumulative currency axis per paid Source turn.
 pub fn verify_claim_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if !history_lookup_depth(cx,&home.entries)?{return Ok(false)}let draft=&home.capture.claim_draft;if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||!draft.active||draft.field!=23{return Err(invalid("claim verification requires its exact frozen draft").into())}let search=home.capture.claim_slot_search.as_ref().filter(|search|search.cursor==32).ok_or_else(||invalid("claim verification requires its completed slot search"))?;search.selected(home.book.is_new_serial(draft.values[5]))?;let origin_index=home.capture.claim_origins[draft.row].ok_or_else(||invalid("claim verification lost its genuine origin"))?;let origin=home.entries.get(origin_index).ok_or_else(||invalid("claim verification origin disappeared"))?;let check=home.capture.claim_verify.unwrap_or(0);if check==6{return Ok(true)}if !validation_pay(cx,size_of::<Option<usize>>())?{return Ok(false)}if let Some(slot)=search.existing{home.book.verify_slot_field(slot,frozen.recipient(),origin.descriptor.purpose(),&draft.values,check)?;}home.capture.claim_verify=Some(check+1);Ok(check+1==6)
 }
 /// ➖️ Stages one checked cumulative hold/redemption/release delta without spending another origin.
 pub fn calculate_claim_delta_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}let draft=&home.capture.claim_draft;if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||!draft.active||draft.field!=23||home.capture.claim_verify!=Some(6){return Err(invalid("claim delta requires its verified actual frozen claim").into())}let search=home.capture.claim_slot_search.as_ref().filter(|search|search.cursor==32).ok_or_else(||invalid("claim delta lost its verified slot"))?;search.selected(home.book.is_new_serial(draft.values[5]))?;let axis=home.capture.claim_delta.axis;if axis==5{return Ok(true)}if !validation_pay(cx,3*size_of::<u64>()+size_of::<usize>())?{return Ok(false)}let values=home.book.claim_axis_delta(search.existing,&draft.values,axis)?;home.capture.claim_delta.values[axis]=values;home.capture.claim_delta.axis+=1;Ok(home.capture.claim_delta.axis==5)
 }
 /// 🗂️ Places one verified row word or delta axis into the preborn transaction journal.
 pub fn stage_verified_claim_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.prepared_claims>=home.capture.words.validation.count&&home.capture.claim_cleanup==0{return Err(invalid("claim journal requires the same frozen snapshot").into())}let row=home.capture.prepared_claims;
  if home.capture.claim_cleanup!=0{match home.capture.claim_cleanup{1=>{if !validation_pay(cx,size_of::<bool>()+size_of::<usize>()+size_of::<u8>())?{return Ok(false)}home.capture.claim_draft.active=false;home.capture.claim_draft.field=0;home.capture.claim_cleanup=2},2=>{if !validation_pay(cx,size_of::<Option<ClaimSlotSearch>>()+size_of::<u8>())?{return Ok(false)}home.capture.claim_slot_search=None;home.capture.claim_cleanup=3},3=>{if !validation_pay(cx,size_of::<Option<usize>>()+size_of::<u8>())?{return Ok(false)}home.capture.claim_verify=None;home.capture.claim_cleanup=4},4=>{if !validation_pay(cx,size_of::<usize>()+size_of::<u8>())?{return Ok(false)}home.capture.claim_delta.axis=0;home.capture.claim_cleanup=5},5=>{if !validation_pay(cx,size_of::<usize>()+size_of::<u8>())?{return Ok(false)}home.capture.pending_field=0;home.capture.claim_cleanup=0},_=>return Err(invalid("claim journal cleanup phase is invalid").into())}return Ok(home.capture.claim_cleanup==0)}
  if !home.capture.claim_draft.active||home.capture.claim_draft.row!=row||home.capture.claim_verify!=Some(6)||home.capture.claim_delta.axis!=5{return Err(invalid("claim journal requires its verified delta").into())}
  let field=home.capture.pending_field;if field<23{if !validation_pay(cx,size_of::<u64>()+size_of::<usize>())?{return Ok(false)}home.capture.pending_claims[row].fields[field]=home.capture.claim_draft.values[field];home.capture.pending_field+=1;return Ok(false)}if field<28{if !validation_pay(cx,3*size_of::<u64>()+size_of::<usize>())?{return Ok(false)}home.capture.pending_claims[row].delta[field-23]=home.capture.claim_delta.values[field-23];home.capture.pending_field+=1;return Ok(false)}
  let search=home.capture.claim_slot_search.as_ref().filter(|search|search.cursor==32).ok_or_else(||invalid("claim journal lost its slot search"))?;let slot=search.selected(home.book.is_new_serial(home.capture.claim_draft.values[5]))?;let origin=home.capture.claim_origins[row].ok_or_else(||invalid("claim journal lost its issuer"))?;if home.capture.reserved_slots[slot]||home.capture.pending_claims[row].ready{return Err(invalid("claim journal slot is already reserved").into())}if !validation_pay(cx,3*size_of::<usize>()+2*size_of::<bool>()+size_of::<u8>())?{return Ok(false)}home.capture.pending_claims[row].slot=slot;home.capture.pending_claims[row].origin=origin;home.capture.pending_claims[row].ready=true;home.capture.reserved_slots[slot]=true;home.capture.prepared_claims+=1;home.capture.claim_cleanup=1;Ok(false)
 }
 /// 🧷️ Refuses one missing retained claim per turn until actual Source acceptance permits removal.
 pub fn verify_snapshot_coverage_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.words.header_validation.phase!=6||home.capture.words.validation.phase!=5||home.capture.prepared_claims!=home.capture.words.validation.count||home.capture.resolved_claims!=home.capture.words.validation.count||home.capture.claim_cleanup!=0{return Err(invalid("snapshot coverage requires its complete frozen journal").into())}if home.capture.coverage_complete{return Ok(true)}let index=home.capture.coverage_cursor;if index>=32{return Err(invalid("snapshot coverage cursor is invalid").into())}let last=index==31;let omitted=home.book.slot_occupied(index)&&!home.capture.reserved_slots[index];
  let bytes=size_of::<usize>()+if last{size_of::<bool>()}else{0}+if omitted{size_of::<u32>()}else{0};
  if !validation_pay(cx,bytes)?{return Ok(false)}
  if omitted{
   if !home.book.slot_reclaimable(index,home.capture.words.validation.acknowledged){return Err(invalid("escrow claim disappeared without authenticated Source acceptance").into())}
   home.capture.retired_slots|=1<<index;
  }
  home.capture.coverage_cursor+=1;if last{home.capture.coverage_complete=true}Ok(home.capture.coverage_complete)
 }
 /// 🧮️ Aggregates one issued-origin lookup or one currency axis per actual Source turn.
 pub fn aggregate_origin_delta_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||!home.capture.coverage_complete{return Err(invalid("origin aggregation requires covered frozen claims").into())}let state=&mut home.capture.aggregation;if state.phase==4{return Ok(true)}if state.row>home.capture.prepared_claims{return Err(invalid("origin aggregation row is invalid").into())}if state.row==home.capture.prepared_claims{if !validation_pay(cx,size_of::<u8>())?{return Ok(false)}state.phase=4;return Ok(true)}let row=&home.capture.pending_claims[state.row];if !row.ready{return Err(invalid("origin aggregation found an unfinished claim").into())}
  match state.phase{0=>{if state.scan==32{let slot=state.existing.or(state.empty).ok_or_else(||invalid("escrow origin journal is full"))?;if !validation_pay(cx,size_of::<Option<usize>>()+size_of::<u8>())?{return Ok(false)}state.slot=Some(slot);state.phase=1;return Ok(false)}if !validation_pay(cx,size_of::<usize>()+2*size_of::<Option<usize>>())?{return Ok(false)}let index=state.scan;let entry=&home.capture.origin_deltas[index];if entry.used&&entry.index==row.origin{if state.existing.is_some(){return Err(invalid("escrow origin journal is ambiguous").into())}state.existing=Some(index)}else if !entry.used&&state.empty.is_none(){state.empty=Some(index)}state.scan+=1;},1=>{let index=state.slot.ok_or_else(||invalid("escrow origin slot is absent"))?;let entry=&mut home.capture.origin_deltas[index];if !validation_pay(cx,size_of::<bool>()+size_of::<usize>()+size_of::<u8>())?{return Ok(false)}if !entry.used{entry.used=true;entry.index=row.origin}else if entry.index!=row.origin{return Err(invalid("escrow origin slot changed").into())}state.phase=2;},2=>{let index=state.slot.ok_or_else(||invalid("escrow origin slot is absent"))?;let axis=state.axis;if axis>=5{return Err(invalid("escrow origin axis is invalid").into())}let entry=&mut home.capture.origin_deltas[index];if !validation_pay(cx,3*size_of::<u64>()+size_of::<usize>()+if axis==4{size_of::<u8>()}else{0})?{return Ok(false)}let old=entry.axes[axis];let delta=row.delta[axis];let next=[old[0].checked_add(delta[0]).ok_or_else(||invalid("escrow hold aggregation overflow"))?,old[1].checked_add(delta[1]).ok_or_else(||invalid("escrow redemption aggregation overflow"))?,old[2].checked_add(delta[2]).ok_or_else(||invalid("escrow release aggregation overflow"))?];entry.axes[axis]=next;state.axis+=1;if state.axis==5{state.phase=3}},3=>{if !validation_pay(cx,2*size_of::<Option<usize>>()+size_of::<u8>())?{return Ok(false)}state.existing=None;state.empty=None;state.phase=5},5=>{if !validation_pay(cx,3*size_of::<usize>()+size_of::<Option<usize>>()+size_of::<u8>())?{return Ok(false)}state.row+=1;state.scan=0;state.slot=None;state.axis=0;state.phase=0},_=>return Err(invalid("escrow origin aggregation phase is invalid").into())}Ok(false)
 }
 /// 🛂️ Checks one origin currency axis against its actually issued scope before any ledger commit.
 pub fn validate_origin_scope_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if !history_lookup_depth(cx,&home.entries)?{return Ok(false)}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.aggregation.phase!=4||!home.capture.purpose_aggregation.complete{return Err(invalid("origin scope check requires complete purpose aggregation").into())}let current=home.capture.receipt_search.as_ref().filter(|search|search.header_cursor==16).and_then(|search|search.lookup.found).ok_or_else(||invalid("origin scope check lacks its actual receipt issuer"))?;let state=&mut home.capture.scope_check;if state.phase==3{return Ok(true)}if state.phase==2{let origin=home.entries.get(current).ok_or_else(||invalid("receipt issuer disappeared"))?;let field=state.replay_field;if field>=5{return Err(invalid("receipt replay field is invalid").into())}let last=field==4;if !validation_pay(cx,size_of::<usize>()+if last{size_of::<u8>()}else{0})?{return Ok(false)}let aggregate=aggregate_receipt_word(&home.capture.words,field)?;if GuestEscrowBook::settled_aggregate_field(origin,field)?.is_some_and(|old|old!=aggregate){return Err(invalid("settled issuer aggregate receipt changed").into())}if origin.is_settled()&&home.capture.purpose_aggregation.has_delta{return Err(invalid("settled issuer replay changed escrow").into())}state.replay_field+=1;if last{state.phase=3}return Ok(state.phase==3)}if state.phase==0&&state.slot>32{return Err(invalid("origin scope slot is invalid").into())}if state.phase==0&&state.slot==32{if !validation_pay(cx,size_of::<u8>()+size_of::<usize>())?{return Ok(false)}state.phase=1;state.axis=0;return Ok(false)}
  if state.axis>=5{return Err(invalid("origin scope axis is invalid").into())}if state.phase==0&&!home.capture.origin_deltas[state.slot].used{if !validation_pay(cx,size_of::<usize>())?{return Ok(false)}state.slot+=1;return Ok(false)}let(index,delta)=if state.phase==0{let update=&home.capture.origin_deltas[state.slot];(update.index,update.axes[state.axis])}else{(current,[0;3])};if state.phase==1&&state.current_seen{if !validation_pay(cx,size_of::<u8>())?{return Ok(false)}state.phase=2;return Ok(false)}let origin=home.entries.get(index).ok_or_else(||invalid("origin scope issuer disappeared"))?;if origin.producer!=frozen.recipient(){return Err(invalid("origin scope changed producer").into())}let last=state.axis==4;let bytes=size_of::<usize>()+if last{size_of::<usize>()+size_of::<bool>()+size_of::<u8>()}else{0};if !validation_pay(cx,bytes)?{return Ok(false)}let fresh=if index==current&&!origin.is_settled(){fresh_receipt_word(&home.capture.words,&home.capture.purpose_aggregation,[0usize,1,4,3,2][state.axis])?}else{GuestEscrowBook::recorded_origin_fresh(origin,state.axis)?};GuestEscrowBook::check_origin_axis(origin,delta,fresh,state.axis)?;state.axis+=1;if last{if index==current{state.current_seen=true}state.axis=0;if state.phase==0{state.slot+=1}else{state.phase=2}}Ok(false)
 }
 /// 🪙️ Stages one axis under the purpose of its genuine recorded issuer.
 pub fn aggregate_purpose_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if !history_lookup_depth(cx,&home.entries)?{return Ok(false)}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.aggregation.phase!=4{return Err(invalid("purpose aggregation requires complete issuer deltas").into())}let state=&mut home.capture.purpose_aggregation;if state.complete{return Ok(true)}if state.slot>32{return Err(invalid("purpose aggregation slot is invalid").into())}if state.slot==32{if !validation_pay(cx,size_of::<bool>())?{return Ok(false)}state.complete=true;return Ok(true)}let origin=&home.capture.origin_deltas[state.slot];if !origin.used{if !validation_pay(cx,size_of::<usize>())?{return Ok(false)}state.slot+=1;return Ok(false)}let issued=home.entries.get(origin.index).ok_or_else(||invalid("purpose issuer disappeared"))?;let purpose=match issued.descriptor.purpose(){GuestRelayGuestPurpose::Semantic=>0,GuestRelayGuestPurpose::Infrastructure=>1};let axis=state.axis;if axis>=5{return Err(invalid("purpose aggregation axis is invalid").into())}let last=axis==4;let delta=origin.axes[axis];let new_delta=!state.has_delta&&delta!=[0;3];let bytes=3*size_of::<u64>()+size_of::<usize>()+if last{size_of::<usize>()}else{0}+if new_delta{size_of::<bool>()}else{0};if !validation_pay(cx,bytes)?{return Ok(false)}let old=state.totals[purpose][axis];let next=[old[0].checked_add(delta[0]).ok_or_else(||invalid("purpose hold overflow"))?,old[1].checked_add(delta[1]).ok_or_else(||invalid("purpose redemption overflow"))?,old[2].checked_add(delta[2]).ok_or_else(||invalid("purpose release overflow"))?];if new_delta{state.has_delta=true}state.totals[purpose][axis]=next;state.axis+=1;if last{state.axis=0;state.slot+=1}Ok(false)
 }
 /// 📬️ Lends one verified fresh receipt field only while the exact native header remains frozen.
 pub(super) fn with_verified_fresh_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,field:usize,cx:&mut StepContext<'_>,receive:impl FnOnce(u64,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.scope_check.phase!=3||!home.capture.purpose_aggregation.complete{return Err(invalid("fresh receipt lending requires checked frozen issuer scopes").into())}if !history_lookup_depth(cx,&home.entries)?||!validation_pay(cx,0)?{return Ok(false)}let current=home.capture.receipt_search.as_ref().and_then(|search|search.lookup.found).ok_or_else(||invalid("fresh receipt issuer disappeared"))?;let origin=home.entries.get(current).ok_or_else(||invalid("fresh receipt issuer disappeared"))?;let value=if let Some(saved)=GuestEscrowBook::settled_fresh_field(origin,field)?{saved}else{fresh_receipt_word(&home.capture.words,&home.capture.purpose_aggregation,field)?};receive(value,cx)?;Ok(true)
 }
 /// 🪙️ Lends one validated purpose and axis delta under the same frozen native Source.
 pub(super) fn with_verified_purpose_delta_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,purpose:GuestRelayGuestPurpose,axis:usize,kind:usize,cx:&mut StepContext<'_>,receive:impl FnOnce(u64,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.scope_check.phase!=3||!home.capture.purpose_aggregation.complete||axis>=5||kind>=3{return Err(invalid("purpose delta lending requires checked frozen issuer scopes").into())}if !validation_pay(cx,0)?{return Ok(false)}let index=match purpose{GuestRelayGuestPurpose::Semantic=>0,GuestRelayGuestPurpose::Infrastructure=>1};receive(home.capture.purpose_aggregation.totals[index][axis][kind],cx)?;Ok(true)
 }
 /// 🧾️ Applies the checked frozen receipt to the actual Driver ledger under the same Source callback.
 pub(super) fn apply_ledger_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,ledger:&mut super::GuestLedger,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||home.capture.scope_check.phase!=3||!home.capture.purpose_aggregation.complete{return Err(invalid("ledger commit requires checked actual frozen receipt").into())}if home.bootstrap.pending(){return Err(invalid("Source receipt still owes its actual bootstrap custody").into())}if home.capture.words.header_length==200&&!home.capture.bootstrap_transition_accepted{return Err(invalid("Source transition still owes its actual bootstrap handback settlement").into())}if home.capture.ledger_applied{return Ok(true)}let search=home.capture.receipt_search.as_ref().filter(|search|search.header_cursor==16&&search.lookup.found.is_some()).ok_or_else(||invalid("ledger commit lacks its actual issued receipt"))?;let descriptor=search.descriptor;let producer=search.producer;if producer!=frozen.recipient(){return Err(invalid("ledger commit changed its actual producer").into())}let held=ledger.hold.ok_or_else(||invalid("ledger commit lacks its held actual loan"))?;if held.producer!=producer||held.descriptor.serial!=descriptor.serial||held.descriptor.purpose!=descriptor.purpose||held.descriptor.budget!=descriptor.budget||held.descriptor.producer!=descriptor.producer{return Err(invalid("ledger commit changed its held actual loan").into())}
  let(items,bytes,work)=Self::ledger_commit_minimum();let grant=cx.retained_grant();if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items<items||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||cx.fuel_remaining()<work{history_minimum(cx,bytes,work)?;if cx.original_total_retained_grant().maximum_items<items{return Err(invalid("issuer ledger remaining budget cannot fund its commit").into())}return Ok(false)}cx.consume_fuel(work);
  let word=|field|fresh_receipt_word(&home.capture.words,&home.capture.purpose_aggregation,field);let convert=|v:u64|usize::try_from(v).map_err(|_|invalid("ledger receipt exceeds host extent"));let fresh=super::GuestUsage{items:convert(word(0)?)?,copy:convert(word(1)?)?,capacity:convert(word(2)?)?,release:convert(word(3)?)?,work:word(4)?};let budget=descriptor.budget();let progress=RetainedCloneProgress{copied_items:fresh.items,copied_bytes:fresh.copy,retained_capacity_bytes:fresh.capacity,released_bytes:fresh.release};if !progress.fits(budget.retained_policy)||!progress.fits(budget.input.grant)||fresh.work>budget.fuel||fresh.work>budget.input.work.fuel{return Err(invalid("fresh receipt exceeds its actual current loan").into())}
  let mut changes=[super::GuestEscrowChange::default();2];for purpose in 0..2{let totals=&home.capture.purpose_aggregation.totals[purpose];let value=|kind|Ok::<super::GuestUsage,ValueError>(super::GuestUsage{items:convert(totals[0][kind])?,copy:convert(totals[1][kind])?,capacity:convert(totals[4][kind])?,release:convert(totals[3][kind])?,work:totals[2][kind]});changes[purpose]=super::GuestEscrowChange{held:value(0)?,redeemed:value(1)?,released:value(2)?};}let proposal=ledger.propose_cross_loan(changes,descriptor.purpose,fresh)?;let claims=ledger.escrow_claims.checked_sub(home.book.claim_count()).and_then(|count|count.checked_add(home.capture.words.validation.count)).ok_or_else(||invalid("producer claim census changed or overflowed"))?;let aggregate=RetainedCloneProgress{copied_items:convert(aggregate_receipt_word(&home.capture.words,0)?)?,copied_bytes:convert(aggregate_receipt_word(&home.capture.words,1)?)?,retained_capacity_bytes:convert(aggregate_receipt_word(&home.capture.words,2)?)?,released_bytes:convert(aggregate_receipt_word(&home.capture.words,3)?)?};let aggregate_work=aggregate_receipt_word(&home.capture.words,4)?;cx.consume_retained(RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()})?;for index in 0..2{ledger.accounts[index].escrow_held=proposal[index].0;ledger.accounts[index].observed=proposal[index].1}ledger.last=Some(super::GuestSettlement{descriptor,input:budget.input,progress:aggregate,work:aggregate_work,fresh_work:fresh.work,producer});ledger.hold=None;ledger.escrow_claims=claims;home.capture.ledger_applied=true;Ok(true)
 }
 /// 📚️ Commits one prevalidated journal element after the same-Source ledger applied its receipt.
 pub fn commit_journal_step(mut history:OriginalNativeBorrowed<'_,Self>,frozen:&semio_plugin_host_guest_runtime::GuestFrozenEscrowBorrow<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let checked=history.is_checked();history.validate_context(cx)?;if !checked{frozen.validate_context(cx)?}let home=history.value_mut();if !checked{home.validate(cx)?}if home.capture.words.identity.is_none_or(|identity|!checked&&!identity.matches(frozen))||!home.capture.ledger_applied||home.capture.scope_check.phase!=3{return Err(invalid("escrow journal requires its applied frozen ledger").into())}if !history_lookup_depth(cx,&home.entries)?{return Ok(false)}
  match home.capture.journal.phase{
   0=>{
    if home.capture.retired_slots!=0{
     if !validation_pay(cx,GuestEscrowBook::claim_slot_copy_bytes()+size_of::<u32>())?{return Ok(false)}
     let slot=home.capture.retired_slots.trailing_zeros() as usize;
     home.book.retire_claim(slot,home.capture.words.validation.acknowledged)?;
     home.capture.retired_slots&=!(1<<slot);return Ok(false)
    }
    if home.capture.journal.slot==home.capture.prepared_claims{if !validation_pay(cx,size_of::<u8>()+size_of::<usize>())?{return Ok(false)}home.capture.journal.phase=1;home.capture.journal.slot=0;return Ok(false)}let pending=home.capture.pending_claims.get(home.capture.journal.slot).filter(|claim|claim.ready&&claim.slot<32).ok_or_else(||invalid("escrow journal claim disappeared"))?;let origin=home.entries.get(pending.origin).ok_or_else(||invalid("escrow journal claim issuer disappeared"))?;let purpose=origin.descriptor.purpose();if origin.producer!=frozen.recipient(){return Err(invalid("escrow journal claim changed producer").into())}let fields=pending.fields;let slot=pending.slot;if !validation_pay(cx,Self::journal_claim_minimum_bytes())?{return Ok(false)}home.book.apply_claim(slot,fields,frozen.recipient(),purpose)?;home.capture.journal.slot+=1;Ok(false)},
   1=>{if home.capture.journal.slot==32{if !validation_pay(cx,size_of::<u8>()+size_of::<usize>())?{return Ok(false)}home.capture.journal.phase=2;home.capture.journal.slot=0;return Ok(false)}let update=home.capture.origin_deltas[home.capture.journal.slot];if !update.used{if !validation_pay(cx,size_of::<usize>())?{return Ok(false)}home.capture.journal.slot+=1;return Ok(false)}let axis=home.capture.journal.axis;if axis>=5{return Err(invalid("escrow journal origin axis is invalid").into())}let last=axis==4;let bytes=2*size_of::<u64>()+size_of::<usize>()+if last{size_of::<usize>()}else{0};if !validation_pay(cx,bytes)?{return Ok(false)}let origin=home.entries.get_mut(update.index).ok_or_else(||invalid("escrow journal origin disappeared"))?;GuestEscrowBook::apply_origin_axis(origin,axis,update.axes[axis])?;if last{home.capture.journal.axis=0;home.capture.journal.slot+=1}else{home.capture.journal.axis+=1}Ok(false)},
   2=>{let field=home.capture.journal.field;if field==5{if !validation_pay(cx,size_of::<u8>())?{return Ok(false)}home.capture.journal.phase=3;return Ok(false)}let current=home.capture.receipt_search.as_ref().and_then(|search|search.lookup.found).ok_or_else(||invalid("escrow journal receipt issuer disappeared"))?;let aggregate=aggregate_receipt_word(&home.capture.words,field)?;let fresh=fresh_receipt_word(&home.capture.words,&home.capture.purpose_aggregation,field)?;if !validation_pay(cx,2*size_of::<u64>()+size_of::<usize>())?{return Ok(false)}let origin=home.entries.get_mut(current).ok_or_else(||invalid("escrow journal receipt issuer disappeared"))?;GuestEscrowBook::apply_receipt_field(origin,field,aggregate,fresh)?;home.capture.journal.field+=1;Ok(false)},
   3=>{let current=home.capture.receipt_search.as_ref().and_then(|search|search.lookup.found).ok_or_else(||invalid("escrow journal receipt issuer disappeared"))?;if !validation_pay(cx,size_of::<bool>()+size_of::<u8>())?{return Ok(false)}let origin=home.entries.get_mut(current).ok_or_else(||invalid("escrow journal receipt issuer disappeared"))?;GuestEscrowBook::finish_receipt(origin);home.capture.journal.phase=4;Ok(false)},
   4=>{let source=home.capture.words.validation.source;let revision=home.capture.words.validation.revision;home.book.validate_snapshot_owner(frozen.recipient(),source)?;if home.book.next_publication()?!=revision{return Err(invalid("escrow journal publication changed").into())}let bytes=Self::journal_snapshot_minimum_bytes();if !validation_pay(cx,bytes)?{return Ok(false)}home.book.finish_snapshot(frozen.recipient(),source,revision,home.capture.words.validation.previous[3])?;home.pending_acceptance.take();home.capture.journal.phase=5;Ok(true)},
   5=>Ok(true),
   _=>Err(invalid("escrow journal commit phase is invalid").into())
  }
 }
 /// 🪪️ Captures only the Driver's currently held loan for this actual native producer and Source.
 fn stage_issued_loan_step<T:OriginalNativeRetirement>(descriptor:GuestRelayGuestSubloan,producer:&OriginalNativeBorrowed<'_,T>,out:&mut Option<PendingIssuedLoan>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  producer.validate_context(cx)?;cx.original_source_parent()?.validate_borrowed_context(cx)?;let destination=out as *mut Option<PendingIssuedLoan> as usize;let actual=producer.recipient_identity();if descriptor.producer_identity()!=actual{return Err(invalid("issued loan belongs to another native producer").into())}if let Some(saved)=out.as_ref(){if saved.destination!=destination||saved.producer!=actual||!saved.binding.matches(cx)||saved.descriptor.serial!=descriptor.serial||saved.descriptor.purpose()!=descriptor.purpose()||saved.descriptor.budget()!=descriptor.budget(){return Err(invalid("pending issuer loan changed its actual custody").into())}return Ok(true)}if !validation_pay(cx,size_of::<Option<PendingIssuedLoan>>())?{return Ok(false)}*out=Some(PendingIssuedLoan{descriptor,producer:actual,binding:OriginalSourceBinding::borrow(cx),destination,epoch_verified:false});Ok(true)
 }
 /// 🌱️ Reserves one real capacity slot under Source authority before the issuer may create its next descriptor.
 pub fn reserve_step(mut history:OriginalNativeBorrowed<'_,Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  history.validate_context(cx)?;let home=history.value_mut();home.validate(cx)?;if home.capture.words.identity.is_some()||home.bootstrap.captured(){return Err(invalid("issuer history cannot change while its receipt is frozen").into())}if home.retiring||home.terminal.is_some()||home.faulted{return Err(invalid("retired or refused issuer history cannot reserve").into())}if home.reserved{return Ok(true)}
  if !home.entries.has_reserved_slot(){let grant=cx.retained_grant();let copy=home.entries.next_reserve_copy_byte_demand().map_err(ValueError::from)?;let capacity=home.entries.next_allocation_bytes().map_err(ValueError::from)?;let depth=home.entries.next_reserve_depth_demand().map_err(ValueError::from)?;let quote=copy.checked_add(size_of::<bool>()).ok_or_else(||invalid("issuer history page quote overflow"))?;if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<quote||grant.maximum_capacity_bytes<capacity||grant.maximum_depth<depth{history_minimum(cx,quote,1)?;let total=cx.original_total_retained_grant();if total.maximum_capacity_bytes<capacity||total.maximum_depth<depth{return Err(invalid("issuer history remaining budget cannot fund its next page").into())}return Ok(false)}
   let entries=&mut home.entries;let Some((outcome,_))=cx.with_original_effect(grant,|_,effect|entries.reserve_one(effect).result)?else{return Ok(false)};let step=match outcome{Ok(PagedListReservationOutcome::Ready(step))=>step,Ok(PagedListReservationOutcome::Denied)=>return Ok(false),Err(PagedListReservationFailure::Work(error))=>{home.faulted=true;return Err(OriginalTurnFailure::from(error))},Err(PagedListReservationFailure::Allocation{error,..})=>{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:if error.allocated_bytes==0{size_of::<bool>()}else{quote},retained_capacity_bytes:error.allocated_bytes,..Default::default()};let receipt=cx.consume_retained(progress);home.faulted=true;let mut failure=OriginalTurnFailure::from(ValueError::from(error.refusal()));failure.effects=progress;failure.receipt_refusal=receipt.err();return Err(failure)}};if !step.progressed{return Ok(false)}let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:step.allocated_bytes,released_bytes:step.released_allocation_bytes};let receipt=cx.consume_retained(progress);if let Err(error)=receipt{home.faulted=true;let mut failure=OriginalTurnFailure::from(error);failure.effects=progress;failure.effects.copied_bytes=failure.effects.copied_bytes.saturating_add(size_of::<bool>());return Err(failure)}return Ok(false)
  }
  let bytes=size_of::<bool>()+size_of::<Option<OriginalSourceBinding>>();if !validation_pay(cx,bytes)?{return Ok(false)}if home.binding.is_none(){home.binding=Some(OriginalSourceBinding::borrow(cx))}home.reserved=true;Ok(true)
 }
 /// 📥️ Commits the issuer-owned loan only in the same-bank borrow of its exact actual producer.
 pub fn commit_issued_step<T:OriginalNativeRetirement>(mut history:OriginalNativeBorrowed<'_,Self>,producer:&OriginalNativeBorrowed<'_,T>,descriptor:GuestRelayGuestSubloan,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  producer.validate_context(cx)?;history.validate_context(cx)?;let home=history.value_mut();home.validate(cx)?;if home.capture.words.identity.is_some()||home.bootstrap.captured(){return Err(invalid("issuer history cannot change while its receipt is frozen").into())}if !home.reserved||home.retiring||home.terminal.is_some()||home.faulted{return Err(invalid("issuer history has no live reserved slot").into())}if home.pending_issued.is_none(){Self::stage_issued_loan_step(descriptor,producer,&mut home.pending_issued,cx)?;return Ok(false)}let issued=&mut home.pending_issued;let destination=issued as *mut Option<PendingIssuedLoan> as usize;let loan=issued.as_mut().ok_or_else(||invalid("issuer history has no actual pending loan"))?;if destination!=loan.destination||producer.recipient_identity()!=loan.producer||!loan.binding.matches(cx){return Err(invalid("issuer history changed its actual Source, producer or pending slot").into())}if loan.descriptor.producer_identity()!=loan.producer||loan.descriptor.serial!=descriptor.serial||loan.descriptor.purpose()!=descriptor.purpose()||loan.descriptor.budget()!=descriptor.budget(){return Err(invalid("issued loan changed its sealed producer").into())}if cx.original_retirement_active()&&loan.descriptor.purpose()!=GuestRelayGuestPurpose::Infrastructure{return Err(invalid("cleanup history cannot admit semantic authority").into())}
  if !loan.epoch_verified{
   let previous=if let Some(index)=home.entries.len().checked_sub(1){
    let Some(origin)=read_issued_origin(&home.entries,index,size_of::<bool>(),cx)? else{return Ok(false)};
    Some(origin.descriptor.budget().input.epoch)
   }else{
    if !validation_pay(cx,size_of::<bool>())?{return Ok(false)}
    None
   };
   verify_issued_epoch(previous,loan.descriptor.budget().input.epoch)?;
   loan.epoch_verified=true;
   return Ok(false)
  }
  let bytes=size_of::<IssuedOrigin>()+size_of::<Option<PendingIssuedLoan>>()+2*size_of::<bool>();let grant=cx.retained_grant();let depth=home.entries.next_push_depth_demand().map_err(ValueError::from)?;if grant.maximum_depth<depth{if cx.original_total_retained_grant().maximum_depth<depth{return Err(invalid("issuer history remaining budget cannot fund placement depth").into())}return Ok(false)}if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{history_minimum(cx,bytes,1)?;return Ok(false)}let mut entry=Some(IssuedOrigin::new(loan.descriptor,loan.producer));let step=home.entries.place_reserved(&mut entry,grant.maximum_copy_bytes).map_err(ValueError::from)?;if !step.progressed{return Ok(false)}issued.take();home.reserved=false;let progress=RetainedCloneProgress{copied_items:1,copied_bytes:step.placed_bytes+size_of::<Option<PendingIssuedLoan>>()+size_of::<bool>(),..Default::default()};let receipt=cx.consume_retained(progress);cx.consume_fuel(step.work);if let Err(error)=receipt{home.faulted=true;let mut failure=OriginalTurnFailure::from(error);failure.effects=progress;failure.effects.copied_bytes=failure.effects.copied_bytes.saturating_add(size_of::<bool>());return Err(failure)}Ok(true)
 }
 pub(super) fn entries(&self)->&PagedList<IssuedOrigin,{usize::MAX}>{&self.entries}
}
impl OriginalNativeRetirement for GuestIssuedHistoryHome{
 fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.pending_issued.is_some()||self.pending_acceptance.is_some()||self.capture_reset{return Err(invalid("issuer history retains a physical return awaiting actual Source acceptance").into())}if !self.book.terminal_is_empty(){return Err(invalid("issuer history retains escrow claims or Source identity").into())}if !self.capture.words.terminal_is_empty()||self.capture.receipt_search.is_some()||self.capture.claim_origin_search.is_some()||self.capture.resolved_claims!=0||self.capture.claim_draft.active||self.capture.claim_slot_search.is_some()||self.capture.claim_verify.is_some()||self.capture.claim_delta.axis!=0||self.capture.prepared_claims!=0||self.capture.pending_field!=0||self.capture.claim_cleanup!=0||self.capture.coverage_cursor!=0||self.capture.coverage_complete||self.capture.aggregation.phase!=0||self.capture.aggregation.row!=0||self.capture.scope_check.phase!=0||self.capture.scope_check.slot!=0||self.capture.purpose_aggregation.slot!=0||self.capture.purpose_aggregation.axis!=0||self.capture.purpose_aggregation.has_delta||self.capture.purpose_aggregation.complete||self.capture.ledger_applied||self.capture.journal.phase!=0||self.capture.journal.slot!=0||self.capture.journal.axis!=0||self.capture.journal.field!=0{ return Err(invalid("issuer history retains an unfinished escrow capture").into())}if self.reserved||!self.entries.is_empty()&&self.terminal.as_ref().is_none_or(|proof|!proof.binding.matches(cx)){return Err(invalid("issuer history still owns unproved loans or escrow").into())}let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}if !self.entries.is_empty(){let depth=self.entries.next_pop_depth_demand().map_err(ValueError::from)?;if grant.maximum_depth<depth{if cx.original_total_retained_grant().maximum_depth<depth{return Err(invalid("issuer history remaining budget cannot fund its tail depth").into())}return Ok(false)}if grant.maximum_copy_bytes<size_of::<IssuedOrigin>(){history_minimum(cx,size_of::<IssuedOrigin>(),1)?;return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<IssuedOrigin>(),..Default::default()})?;cx.consume_fuel(1);self.entries.pop();return Ok(false)}if !self.entries.terminal_is_empty(){let release=self.entries.next_release_allocation_bytes().map_err(ValueError::from)?;let depth=self.entries.next_release_depth_demand().map_err(ValueError::from)?;if grant.maximum_release_bytes<release||grant.maximum_depth<depth{let total=cx.original_total_retained_grant();if total.maximum_release_bytes<release||total.maximum_depth<depth{return Err(invalid("issuer history remaining budget cannot fund page retirement").into())}return Ok(false)}let entries=&mut self.entries;let Some((outcome,_))=cx.with_original_effect(grant,|_,effect|entries.release_empty_page(effect).result)?else{return Ok(false)};let step=match outcome{Ok(PagedListReleaseOutcome::Ready(step))=>step,Ok(PagedListReleaseOutcome::Denied)=>return Ok(false),Err(PagedListReleaseFailure::Work(error))=>return Err(error.into()),Err(PagedListReleaseFailure::Release(error))=>return Err(ValueError::from(error).into())};if !step.progressed{return Ok(false)}let progress=RetainedCloneProgress{copied_items:1,released_bytes:step.released_allocation_bytes,..Default::default()};let receipt=cx.consume_retained(progress);if let Err(error)=receipt{let mut failure=OriginalTurnFailure::from(error);failure.effects=progress;return Err(failure)}return Ok(false)}if self.binding.is_some()||self.terminal.is_some()||self.faulted||self.retiring||self.terminal_scan!=0{let bytes=size_of::<Option<OriginalSourceBinding>>()+size_of::<Option<GuestHistoryTerminalWitness>>()+2*size_of::<bool>()+size_of::<usize>();if grant.maximum_copy_bytes<bytes{history_minimum(cx,bytes,1)?;return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);self.binding=None;self.terminal=None;self.faulted=false;self.retiring=false;self.terminal_scan=0;}Ok(true)}
 fn terminal_is_empty(&self)->bool{if self.bootstrap.pending(){return false}self.entries.terminal_is_empty()&&self.pending_issued.is_none()&&!self.retiring&&self.terminal_scan==0&&self.pending_acceptance.is_none()&&!self.capture_reset&&self.book.terminal_is_empty()&&self.capture.words.terminal_is_empty()&&self.capture.receipt_search.is_none()&&self.capture.claim_origin_search.is_none()&&self.capture.resolved_claims==0&&!self.capture.claim_draft.active&&self.capture.claim_slot_search.is_none()&&self.capture.claim_verify.is_none()&&self.capture.claim_delta.axis==0&&self.capture.prepared_claims==0&&self.capture.pending_field==0&&self.capture.claim_cleanup==0&&self.capture.coverage_cursor==0&&!self.capture.coverage_complete&&self.capture.aggregation.phase==0&&self.capture.aggregation.row==0&&self.capture.scope_check.phase==0&&self.capture.scope_check.slot==0&&self.capture.purpose_aggregation.slot==0&&self.capture.purpose_aggregation.axis==0&&!self.capture.purpose_aggregation.has_delta&&!self.capture.purpose_aggregation.complete&&!self.capture.ledger_applied&&self.capture.journal.phase==0&&self.capture.journal.slot==0&&self.capture.journal.axis==0&&self.capture.journal.field==0&&self.capture.origin_deltas.iter().all(|entry|!entry.used)&&self.capture.pending_claims.iter().all(|claim|!claim.ready)&&self.capture.reserved_slots.iter().all(|reserved|!*reserved)&&self.binding.is_none()&&!self.reserved&&self.terminal.is_none()&&!self.faulted}
}
impl Drop for GuestIssuedHistoryHome{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"issuer history requires original Source retirement");if self.entries.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.entries)}}}}

fn aggregate_receipt_word(words:&EscrowWords,field:usize)->Result<u64,OriginalTurnFailure>{if field>=5{return Err(invalid("aggregate receipt field is invalid").into())}let base=if matches!(words.header_length,184|200){8}else{0};let offset=base+8+[11usize,12,13,14,15][field]*8;Ok(u64::from_le_bytes(words.header[offset..offset+8].try_into().unwrap()))}
fn fresh_receipt_word(words:&EscrowWords,purpose:&PurposeAggregation,field:usize)->Result<u64,OriginalTurnFailure>{if !purpose.complete{return Err(invalid("fresh receipt requires complete redemption aggregation").into())}let aggregate=aggregate_receipt_word(words,field)?;let axis=match field{0=>Some(0),1=>Some(1),2=>Some(4),3=>Some(3),4=>Some(2),_=>None};if let Some(axis)=axis{let redeemed=purpose.totals[0][axis][1].checked_add(purpose.totals[1][axis][1]).ok_or_else(||invalid("receipt redemption overflow"))?;aggregate.checked_sub(redeemed).ok_or_else(||invalid("receipt aggregate is smaller than authenticated redemption").into())}else{Ok(aggregate)}}
fn verify_issued_epoch(previous:Option<u64>,epoch:u64)->Result<(),ValueError>{
 if epoch==0||previous.is_some_and(|previous|previous>=epoch){return Err(invalid("issuer history requires a strictly increasing issued epoch"))}
 Ok(())
}
fn verify_receipt_origin(origin:&IssuedOrigin,descriptor:GuestRelayGuestSubloan,producer:OriginalNativeRecipientIdentity)->Result<(),ValueError>{
 if origin.producer!=producer||descriptor.producer_identity()!=producer||origin.descriptor.serial!=descriptor.serial||origin.descriptor.purpose()!=descriptor.purpose()||origin.descriptor.budget()!=descriptor.budget(){return Err(invalid("frozen receipt differs from its actual issued descriptor or producer"))}
 Ok(())
}
fn verify_claim_origin(origin:&IssuedOrigin,producer:OriginalNativeRecipientIdentity,current:bool)->Result<(),ValueError>{
 if origin.producer!=producer{return Err(invalid("claim origin changed its actual producer"))}
 if !current&&!origin.is_settled(){return Err(invalid("claim origin has no settled receipt"))}
 Ok(())
}
fn read_issued_origin<'a>(entries:&'a PagedList<IssuedOrigin,{usize::MAX}>,index:usize,bytes:usize,cx:&mut StepContext<'_>)->Result<Option<&'a IssuedOrigin>,OriginalTurnFailure>{
 if !history_lookup_depth(cx,entries)?{return Ok(None)}
 let quote=entries.get_source_work_demand(index).map_err(ValueError::from)?;
 let total_work=quote.checked_add(1).ok_or_else(||invalid("issuer lookup work exceeds its scope"))?;
 let grant=cx.retained_grant();
 if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||cx.fuel_remaining()<total_work{
  history_minimum(cx,bytes,total_work)?;
  return Ok(None)
 }
 let read=entries.get_source_step(index,quote);
 cx.consume_work(read.work);
 let origin=read.result.map_err(ValueError::from)?.ok_or_else(||invalid("funded issuer lookup has no occupied entry"))?;
 cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
 cx.consume_fuel(1);
 Ok(Some(origin))
}
fn history_lookup_depth(cx:&StepContext<'_>,entries:&PagedList<IssuedOrigin,{usize::MAX}>)->Result<bool,OriginalTurnFailure>{let depth=entries.next_get_depth_demand(0).map_err(ValueError::from)?;if cx.retained_grant().maximum_depth<depth{if cx.original_total_retained_grant().maximum_depth<depth{return Err(invalid("issuer history remaining budget cannot fund lookup depth").into())}return Ok(false)}Ok(true)}
fn history_minimum(cx:&StepContext<'_>,bytes:usize,fuel:u64)->Result<(),OriginalTurnFailure>{let total=cx.original_total_retained_grant();if total.maximum_items==0||total.maximum_copy_bytes<bytes||total.maximum_depth==0||cx.original_total_fuel_remaining()<fuel{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"escrow history remaining budget cannot fund its minimum phase").into())}Ok(())}
fn copy_frozen_words_step<'a>(words:&mut EscrowWords,cx:&mut StepContext<'_>,mut read:impl FnMut(bool,usize)->Option<&'a[u8]>)->Result<FrozenCaptureProgress,OriginalTurnFailure> {
  for index in 0..FROZEN_SCALARS_PER_TURN {
   if frozen_cancelled(cx) { return Ok(FrozenCaptureProgress::Pending); }
   if words.header_cursor == words.header_length && words.cursor == words.length { return Ok(FrozenCaptureProgress::WordsCopied); }
   let header = words.header_cursor < words.header_length;
   let offset = if header { words.header_cursor } else { words.cursor };
   let word = read(header,offset).ok_or_else(||invalid("actual frozen escrow word disappeared"))?;
   let grant = cx.retained_grant();
   let metadata = size_of::<usize>();
   let count = word.len().min(grant.maximum_copy_bytes.saturating_sub(metadata)).min(usize::try_from(cx.fuel_remaining().saturating_sub(1)).unwrap_or(usize::MAX));
   let yield_now = if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() };
   if frozen_cancelled(cx) { return Ok(FrozenCaptureProgress::Pending); }
   if yield_now || grant.maximum_items == 0 || grant.maximum_depth == 0 || count == 0 {
    if index == 0 { history_minimum(cx,metadata+1,2)?; }
    return Ok(FrozenCaptureProgress::Pending);
   }
   cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata+count, ..Default::default() })?;
   cx.consume_fuel(count as u64 + 1);
   if header { words.header[offset..offset+count].copy_from_slice(&word[..count]); words.header_cursor += count; }
   else { words.bytes[offset..offset+count].copy_from_slice(&word[..count]); words.cursor += count; }
  }
  Ok(if words.header_cursor==words.header_length && words.cursor==words.length { FrozenCaptureProgress::WordsCopied } else { FrozenCaptureProgress::Pending })
}

fn validate_fixed_words_step(words:&mut EscrowWords,cx:&mut StepContext<'_>)->Result<HeaderValidationProgress,OriginalTurnFailure> {
 let state=&mut words.header_validation;let job=words.header_length==184;let transition=words.header_length==200;let base=if job||transition{8}else{0};
  for index in 0..FROZEN_SCALARS_PER_TURN {
   match state.phase{
   0=>{if !frozen_validation_pay(index, cx,size_of::<u8>())?{return Ok(HeaderValidationProgress::Pending)}semio_plugin_guest_contract::original_actor_context::validate_original_source_header_prefix(&words.header[..words.header_length])?;state.phase=1;},
   1=>{let last=state.field==15;let metadata=size_of::<usize>()+if last{size_of::<u8>()}else{0};if !frozen_validation_pay(index, cx,metadata)?{return Ok(HeaderValidationProgress::Pending)}let offset=base+8+state.field*8;let value=u64::from_le_bytes(words.header[offset..offset+8].try_into().unwrap());if (6..=14).contains(&state.field)&&usize::try_from(value).is_err(){return Err(invalid("fixed receipt currency exceeds host extent").into())}state.field+=1;if last{state.phase=2;}},
   2=>{if !frozen_validation_pay(index, cx,size_of::<u8>()+size_of::<usize>())?{return Ok(HeaderValidationProgress::Pending)}let p=u32::from_le_bytes(words.header[base+136..base+140].try_into().unwrap());let len=u32::from_le_bytes(words.header[base+140..base+144].try_into().unwrap())as usize;if p==0||len!=words.length{return Err(invalid("fixed receipt lacks its actual escrow extent").into())}state.field=0;state.phase=if job||transition{3}else if words.header_length==152{5}else{6};},
   3=>{let last=state.field==if transition{5}else{3};let metadata=size_of::<u64>()+size_of::<usize>()+if last{size_of::<u8>()}else{0};if !frozen_validation_pay(index, cx,metadata)?{return Ok(HeaderValidationProgress::Pending)}let offset=152+state.field*8;state.body[state.field]=u64::from_le_bytes(words.header[offset..offset+8].try_into().unwrap());state.field+=1;if last{state.phase=4;}},
   4=>{if !frozen_validation_pay(index, cx,size_of::<u8>())?{return Ok(HeaderValidationProgress::Pending)}semio_plugin_guest_contract::original_actor_context::validate_original_source_header_body(&words.header[..words.header_length])?;state.phase=6;},
   5=>{if !frozen_validation_pay(index, cx,size_of::<u8>())?{return Ok(HeaderValidationProgress::Pending)}let pointer=u32::from_le_bytes(words.header[144..148].try_into().unwrap());let length=u32::from_le_bytes(words.header[148..152].try_into().unwrap());let ready=words.header[5]&1!=0;if ready&&(pointer==0||length==0)||!ready&&(pointer!=0||length!=0){return Err(invalid("actor output extent contradicts readiness").into())}state.phase=6;},
   6=>return Ok(HeaderValidationProgress::HeaderValidated),
   _=>return Err(invalid("fixed header validator changed phase").into())
  }
   if state.phase == 6 { return Ok(HeaderValidationProgress::HeaderValidated); }
  }
  Ok(HeaderValidationProgress::Pending)
}

fn validate_sre_words_step(words:&mut EscrowWords,book:&GuestEscrowBook,pending_acceptance:Option<&PendingHeaderAcceptance>,recipient:OriginalNativeRecipientIdentity,cx:&mut StepContext<'_>)->Result<SreValidationProgress,OriginalTurnFailure> {
 let state=&mut words.validation;
  for index in 0..FROZEN_SCALARS_PER_TURN {
   match state.phase{
   0=>{if !frozen_validation_pay(index, cx,size_of::<usize>()+size_of::<u8>())?{return Ok(SreValidationProgress::Pending)}if &words.bytes[..4]!=b"SRE1"{return Err(invalid("SRE1 magic changed").into())}let count=u32::from_le_bytes(words.bytes[4..8].try_into().unwrap())as usize;if count>32||words.length!=48+count*184{return Err(invalid("SRE1 row count differs from its actual extent").into())}state.count=count;state.phase=1;},
   1=>{if !frozen_validation_pay(index, cx,size_of::<u64>()+size_of::<usize>()+size_of::<u8>())?{return Ok(SreValidationProgress::Pending)}let offset=8+state.field*8;let value=u64::from_le_bytes(words.bytes[offset..offset+8].try_into().unwrap());match state.field{0|1|2=>{if value==0{return Err(invalid("SRE1 source identity is absent").into())}state.source[state.field]=value},3=>{if value!=book.next_publication()?{return Err(invalid("SRE1 publication serial is not contiguous").into())}state.revision=value},4=>{if value>state.revision{return Err(invalid("SRE1 acknowledgment exceeds its publication").into())}match pending_acceptance{Some(pending)=>{if value!=pending.identity.publication_revision()||!pending.returned.proves(&pending.identity,cx){return Err(invalid("SRE1 acknowledgment lacks its exact prior physical return").into())}},None=>{if value!=0{return Err(invalid("SRE1 acknowledgment lacks an actual accepted handback").into())}}}book.validate_snapshot_owner(recipient,state.source)?;state.acknowledged=value},_=>return Err(invalid("SRE1 header field changed").into())}state.field+=1;if state.field==5{state.field=0;state.phase=if state.count==0{5}else{2};}},
   2=>{let last=state.field==22;let metadata=size_of::<u64>()+size_of::<usize>()+if last{size_of::<u8>()}else{0};if !frozen_validation_pay(index, cx,metadata)?{return Ok(SreValidationProgress::Pending)}let offset=48+state.row_index*184+state.field*8;state.row[state.field]=u64::from_le_bytes(words.bytes[offset..offset+8].try_into().unwrap());state.field+=1;if last{state.phase=3;}},
   3=>{let last=state.check==6;let metadata=size_of::<usize>()+if last{size_of::<u8>()+size_of::<usize>()}else{0};if !frozen_validation_pay(index, cx,metadata)?{return Ok(SreValidationProgress::Pending)}let r=&state.row;let valid=match state.check{0=>[r[0],r[1],r[2]]==state.source&&r[3]!=0&&r[5]!=0&&r[6]!=0,1=>matches!(r[7],1|2)&&(!state.has_previous||(r[0],r[1],r[2])==(state.previous[0],state.previous[1],state.previous[2])&&(r[0],r[1],r[2],r[5])>(state.previous[0],state.previous[1],state.previous[2],state.previous[3])),2|3|4|5|6=>{let axis=state.check-2;r[13+axis].checked_add(r[18+axis]).is_some_and(|used|used<=r[8+axis]&&(r[7]!=2||used==r[8+axis]))},_=>false};if !valid{return Err(invalid("SRE1 row violates Source identity, ordering or conservation").into())}state.check+=1;if last{state.phase=4;state.field=0;}},
   4=>{let last=state.field==3;let metadata=size_of::<u64>()+size_of::<usize>()+if last{size_of::<bool>()+2*size_of::<usize>()+size_of::<u8>()}else{0};if !frozen_validation_pay(index, cx,metadata)?{return Ok(SreValidationProgress::Pending)}let index=[0,1,2,5][state.field];state.previous[state.field]=state.row[index];state.field+=1;if last{state.has_previous=true;state.row_index+=1;state.field=0;state.check=0;state.phase=if state.row_index==state.count{5}else{2};}},
   5=>return Ok(SreValidationProgress::SreValidated),
   _=>return Err(invalid("SRE1 validator changed phase").into())
  }
   if state.phase == 5 { return Ok(SreValidationProgress::SreValidated); }
  }
  Ok(SreValidationProgress::Pending)
}

fn copy_claim_fields_step(words:&EscrowWords,draft:&mut ClaimDraft,row:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if frozen_cancelled(cx) { return Ok(false); }
  if !draft.active{if !validation_pay(cx,size_of::<bool>()+2*size_of::<usize>())?{return Ok(false)}draft.active=true;draft.row=row;draft.field=0;return Ok(false)}if draft.row!=row{return Err(invalid("claim staging changed its row before reconciliation").into())}for index in 0..23 {
   if draft.field==23 { return Ok(true); }
   if !frozen_validation_pay(index,cx,size_of::<u64>()+size_of::<usize>())? { return Ok(false); }
   let offset=48+row*184+draft.field*8;
   draft.values[draft.field]=u64::from_le_bytes(words.bytes[offset..offset+8].try_into().unwrap());
   draft.field+=1;
  }
  Ok(draft.field==23)
 }

fn frozen_cancelled(cx:&StepContext<'_>)->bool{!cx.original_retirement_active()&&cx.is_cancelled()}
const FROZEN_SCALARS_PER_TURN: usize = 32;

fn frozen_validation_pay(index:usize,cx:&mut StepContext<'_>,bytes:usize)->Result<bool,OriginalTurnFailure>{
 if frozen_cancelled(cx) {return Ok(false);}
 if index != 0 {
  let grant=cx.retained_grant();
  if grant.maximum_items==0 || grant.maximum_copy_bytes<bytes || grant.maximum_depth==0 || cx.fuel_remaining()==0 {return Ok(false);}
 }
 validation_pay(cx,bytes)
}
fn validation_pay(cx:&mut StepContext<'_>,bytes:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if (if cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{history_minimum(cx,bytes,1)?;return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)}

#[cfg(test)]
#[path="🧪️tests/capture-batch.rs"]
mod capture_batch_tests;

#[cfg(test)]
#[path="🧪️tests/issued-origin.rs"]
mod issued_origin_tests;

#[cfg(test)]
#[path="🧪️tests/recorded-actor-failure.rs"]
mod recorded_actor_failure_tests;

#[cfg(test)]
mod fresh_receipt_tests{use super::*;#[test]fn prior_purpose_redemption_is_not_new_loan_spend(){let mut words=EscrowWords::empty();words.header_length=144;words.header[104..112].copy_from_slice(&50u64.to_le_bytes());let mut purpose=PurposeAggregation::empty();purpose.complete=true;purpose.totals[0][1][1]=48;assert_eq!(fresh_receipt_word(&words,&purpose,1).unwrap(),2);purpose.totals[1][1][1]=3;assert!(fresh_receipt_word(&words,&purpose,1).is_err());}}

#[cfg(test)]
mod slot_reclamation_tests{
 use super::*;

 #[test]
 fn full_escrow_book_respects_publication_reclamation_law(){
  let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/history-reclamation.json")).unwrap();
  for case in cases.as_array().unwrap(){
   let number=|name:&str|case[name].as_u64().unwrap();
   let flag=|name:&str|case[name].as_bool().unwrap();
   let mut search=ClaimSlotSearch{cursor:0,existing:None,available:None};
   for _ in 0..31{search.observe(Some(false),false,false).unwrap();}
   let status=number("status");
   let acknowledged=number("acknowledged");
   let reclaimable=status==2&&acknowledged!=0&&acknowledged==number("prior");
   let relation=(status!=0).then(||flag("matches"));
   let selected=match search.observe(relation,flag("reserved"),reclaimable){
    Err(_)=>"duplicate",
    Ok(())=>match search.selected(number("incoming")>number("highWater")){
     Ok(slot)=>{assert_eq!(slot,31);if search.existing==Some(slot){"existing"}else{"available"}},
     Err(_)=>"unavailable",
    },
   };
   assert_eq!(selected,case["expected"].as_str().unwrap(),"{}",case["name"]);
  }
 }
}
