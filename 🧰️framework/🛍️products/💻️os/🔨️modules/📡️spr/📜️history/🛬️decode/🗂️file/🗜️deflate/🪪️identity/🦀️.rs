//! 🪪️ Retained inline and dictionary identities over authenticated compressed History sources.
use super::semantic_id::{SemanticIdCursor,SemanticIdPlan};
use super::semantic_sources::HistorySemanticSources;
use protocol::{codec::{RetainedWireByteSource,RetainedWireFieldDecode},dictionary::RetainedSourceDictionary};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::ManuallyDrop;

/// ⏱️ One paid transition of the retained identity child.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum IdentityStep { Blocked,Progress,Ready,Closed }

/// 🧵️ Keeps the real source-bound text field until its receipt and physical retirement settle.
pub(super) struct CompressedIdentity { maximum:usize,cursor:SemanticIdCursor,plan:Option<SemanticIdPlan>,field:ManuallyDrop<Option<RetainedWireFieldDecode>>,receipt:Option<(RetainedCloneGrant,RetainedCloneProgress)>,closing:bool,closed:bool }
impl CompressedIdentity {
 pub(super) fn new<S:RetainedWireByteSource+?Sized>(sources:&HistorySemanticSources<'_,S>,range:(usize,usize),maximum:usize)->Option<Self>{Some(Self{maximum,cursor:SemanticIdCursor::new(sources,range)?,plan:None,field:ManuallyDrop::new(None),receipt:None,closing:false,closed:false})}
 fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"compressed History identity kind is not supported")}
 fn covers(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_depth>=d.depth&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}
 fn record(&mut self,g:RetainedCloneGrant,p:RetainedCloneProgress)->Result<(),ValueError>{self.receipt=Some((g,p));if !p.fits(g){return Err(ValueError::invariant("compressed identity receipt exceeds its grant").with_retained_progress(p))}Ok(())}
 pub(super) fn consumed_end(&self)->Option<usize>{self.cursor.consumed_end()}
 pub(super) fn take_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.receipt.take()}
 pub(super) fn is_ready(&self)->bool{!self.closing&&!self.closed&&self.receipt.is_none()&&self.field.as_ref().is_some_and(RetainedWireFieldDecode::is_ready)}
 pub(super) fn demands<S:RetainedWireByteSource+?Sized>(&self,sources:&HistorySemanticSources<'_,S>,maximum_copy_bytes:usize)->Result<RetirementDemand,ValueError>{
  self.cursor.validate_sources(sources)?;let(original,payload)=sources.sources().ok_or_else(||ValueError::invariant("compressed identity provenance changed"))?;
  if self.closed||self.receipt.is_some(){return Ok(Default::default())}
  if let Some(field)=self.field.as_ref(){let mut d=if self.closing{field.close_demands()}else{match self.plan{Some(SemanticIdPlan::Inline(_))=>field.demands(payload,maximum_copy_bytes)?,Some(SemanticIdPlan::Dictionary(_))=>field.demands(original,maximum_copy_bytes)?,_=>return Err(Self::fault())}};d.depth=d.depth.checked_add(1).ok_or_else(||ValueError::invariant("compressed identity depth overflow"))?;Ok(d)}else if self.closing{Ok(RetirementDemand{depth:1,..Default::default()})}else if self.plan.is_some(){Ok(RetirementDemand{depth:3,..Default::default()})}else{Ok(RetirementDemand{copy_bytes:1,depth:2,..Default::default()})}
 }
 /// 🎟️ Consumes one authenticated planner or native field turn and preserves its receipt.
 pub(super) fn step<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,dictionary:Option<&RetainedSourceDictionary>,effect:&mut RetainedAllocationEffect<'_>)->Result<IdentityStep,ValueError>{
  let g=effect.grant();if self.closed||self.closing||self.receipt.is_some(){return Ok(IdentityStep::Blocked)}let d=self.demands(sources,g.maximum_copy_bytes)?;if !Self::covers(g,d)||effect.remaining_work_units()?==0{return Ok(IdentityStep::Blocked)}
  if self.is_ready(){return Ok(IdentityStep::Ready)}
  let child=RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g};
  if self.plan.is_none(){if let Some((plan,p))=self.cursor.step(sources,&mut effect.nested(child))?{self.plan=plan;self.record(g,p)?;return Ok(IdentityStep::Progress)}return Ok(IdentityStep::Blocked)}
  if self.field.is_none(){if matches!(self.plan,Some(SemanticIdPlan::Dictionary(_)))&&!dictionary.ok_or_else(Self::fault)?.is_ready(){return Ok(IdentityStep::Blocked)}if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}let result=match self.plan.unwrap(){SemanticIdPlan::Inline(_)=>self.cursor.take_inline_field(sources,child)?,SemanticIdPlan::Dictionary(_)=>self.cursor.take_dictionary_field(sources,dictionary.ok_or_else(Self::fault)?,child)?,_=>return Err(Self::fault())};if let Some((field,p))=result{let too_large=field.output_bytes()>self.maximum;*self.field=Some(field);self.record(g,p)?;if too_large{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"compressed History identity exceeds declared text bound").with_retained_progress(p))}return Ok(IdentityStep::Progress)}return Ok(IdentityStep::Blocked)}
  let(original,payload)=sources.sources().ok_or_else(||ValueError::invariant("compressed identity provenance changed"))?;let field=self.field.as_mut().unwrap();let result=match self.plan.unwrap(){SemanticIdPlan::Inline(_)=>field.advance(payload,child),SemanticIdPlan::Dictionary(_)=>field.advance(original,child),_=>return Err(Self::fault())};let work=field.last_turn_work();let receipt=field.take_receipt().map(|(_,p)|p);let paid=if work==0{Ok(true)}else{effect.performed(work)};if let Some(p)=receipt{self.record(g,p)?}match paid{Ok(true)=>{},Ok(false)=>return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"compressed identity field exceeded its turn")),Err(e)=>return Err(e)}result?;Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})
 }
 /// 📤️ Transfers the validated native text and retains its final receipt.
 pub(super) fn take_ready_into<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,recipient:&mut Option<String>,g:RetainedCloneGrant)->Result<IdentityStep,ValueError>{if !self.is_ready()||recipient.is_some()||!Self::covers(g,self.demands(sources,g.maximum_copy_bytes)?){return Ok(IdentityStep::Blocked)}let field=self.field.as_mut().unwrap();let result=field.take_text_into(recipient,RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g});let p=field.take_receipt().map(|(_,p)|p);if let Some(p)=p{self.record(g,p)?;self.closing=true}result?;Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})}
 pub(super) fn cancel(&mut self){self.closing=true;if let Some(field)=self.field.as_mut(){field.cancel()}}
 /// ♻️ Releases the actual nested field and then the child metadata under separate grants.
 pub(super) fn close_step<S:RetainedWireByteSource+?Sized>(&mut self,sources:&HistorySemanticSources<'_,S>,effect:&mut RetainedAllocationEffect<'_>)->Result<IdentityStep,ValueError>{let g=effect.grant();if self.closed{return Ok(IdentityStep::Closed)}if !self.closing||self.receipt.is_some()||!Self::covers(g,self.demands(sources,g.maximum_copy_bytes)?)||effect.remaining_work_units()?==0{return Ok(IdentityStep::Blocked)}if self.field.as_ref().is_some_and(RetainedWireFieldDecode::terminal_is_empty){if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}drop(self.field.take());self.record(g,RetainedCloneProgress{copied_items:1,..Default::default()})?;return Ok(IdentityStep::Progress)}if let Some(field)=self.field.as_mut(){let result=field.close_step(&mut effect.nested(RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g}));let p=field.take_receipt().map(|(_,p)|p);if let Some(p)=p{self.record(g,p)?}result?;return Ok(if self.receipt.is_some(){IdentityStep::Progress}else{IdentityStep::Blocked})}if !effect.performed(1)?{return Ok(IdentityStep::Blocked)}self.closed=true;self.record(g,RetainedCloneProgress{copied_items:1,..Default::default()})?;Ok(IdentityStep::Closed)}
 pub(super) fn terminal_is_empty(&self)->bool{self.closed&&self.field.is_none()&&self.receipt.is_none()}
}
impl Drop for CompressedIdentity{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"compressed identity abandoned field custody");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.field)}}}}
