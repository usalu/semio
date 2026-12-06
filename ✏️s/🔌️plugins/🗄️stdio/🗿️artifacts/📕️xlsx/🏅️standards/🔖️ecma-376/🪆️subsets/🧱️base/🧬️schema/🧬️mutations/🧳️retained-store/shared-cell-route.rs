//! 🧭 Paid source classification for routing a shared-string cell edit.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{StoreCellSource,StoreCellSourceStatus};
use std::mem::size_of;
type Id=(u64,usize,usize,usize);
/// 🚦 An original cell is shared, another shape, or needs another bounded turn.
pub enum SharedCellRouteStep{Progress(RetainedCloneProgress),NeedWork(RetainedCloneProgress,usize),Shared(RetainedCloneProgress),Other(RetainedCloneProgress),Stale(RetainedCloneProgress),UnsupportedDepth(RetainedCloneProgress)}
/// 🔐 Keeps the original locator until its paid classification or cancellation completes.
pub struct SharedCellRoute{snapshot:Id,address:Id,issuer:OriginalSourceTurnIssuerIdentity,source:Option<StoreCellSource>,result:Option<bool>}
impl SharedCellRoute{
 /// 📏 Quotes the fixed route owner and its original locator.
 pub fn receive_quote()->(RetirementDemand,u64){(fixed(size_of::<Option<Self>>()+StoreCellSource::receive_demand().copy_bytes),2)}
 /// 📥 Admits the exact original snapshot and address under one Source issuer.
 pub fn receive(snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{
  if out.is_some(){return Err(fault());}let issuer=effect.work_source_turn().ok_or_else(fault)?.issuer();let(d,w)=Self::receive_quote();if !funded(effect,d,w)?{return Ok(None);}
  if !effect.performed(1)?{return Err(fault());}let mut mark=progress(size_of::<Option<Self>>());mark.copied_items=0;let mut source=None;
  let step=StoreCellSource::receive(snapshot,address,&mut source,effect).map_err(|e|carry(e,mark))?;mark=mark.checked_add(step.progress())?;
  if source.is_none(){return Err(fault().with_retained_progress(mark));}*out=Some(Self{snapshot:snapshot.reference_identity(),address:address.reference_identity(),issuer,source,result:None});Ok(Some(mark))
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 fn check(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.snapshot!=snapshot.reference_identity()||self.address!=address.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(fault());}Ok(())}
 /// 📏 Quotes one bounded locator turn and its result marker.
 pub fn advance_quote(&self,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{if self.source.is_none()||self.result.is_some(){return Err(fault());}let budget=maximum.saturating_sub(3).min(128);if budget==0{return Ok((RetirementDemand::default(),0));}let mut d=StoreCellSource::advance_demand(budget)?;d.copy_bytes=d.copy_bytes.checked_add(size_of::<Option<bool>>()).ok_or_else(fault)?;Ok((d,(budget+3) as u64))}
 /// ⏭ Classifies only the same issued location; a shared result is still provisional.
 pub fn advance(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,address:RetainedCloneRef<'_,XlsxCellAddress>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<SharedCellRouteStep>{let before=effect.performed_work();let result=(||{
  self.check(snapshot,address,effect)?;let(d,w)=self.advance_quote(maximum)?;if w==0{return Ok(SharedCellRouteStep::NeedWork(Default::default(),4));}if !funded(effect,d,w)?{return Ok(SharedCellRouteStep::Progress(Default::default()));}if !effect.performed(1)?{return Err(fault());}let mut mark=progress(size_of::<Option<bool>>());mark.copied_items=0;
  let turn=self.source.as_mut().ok_or_else(fault)?.advance(snapshot,address,maximum-1,effect).result.map_err(|e|carry(e,mark))?;let p=mark.checked_add(turn.progress)?;
  Ok(match turn.status{StoreCellSourceStatus::Progress=>SharedCellRouteStep::Progress(p),StoreCellSourceStatus::NeedWork(n)=>SharedCellRouteStep::NeedWork(p,n.saturating_add(1)),StoreCellSourceStatus::UnsupportedSharedString=>{self.result=Some(true);SharedCellRouteStep::Shared(p)},StoreCellSourceStatus::Accepted=>{self.result=Some(false);SharedCellRouteStep::Other(p)},StoreCellSourceStatus::Stale=>{self.result=Some(false);SharedCellRouteStep::Stale(p)},StoreCellSourceStatus::UnsupportedDepth=>{self.result=Some(false);SharedCellRouteStep::UnsupportedDepth(p)}})
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📏 Quotes source-free owner retirement.
 pub fn close_quote(&self)->(RetirementDemand,u64){if self.source.is_some(){(StoreCellSource::receive_demand(),1)}else{(fixed(size_of::<Option<Self>>()),1)}}
 /// ♻ Returns the exact locator and then the owner under its issuing Source.
 pub fn close(out:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{let before=effect.performed_work();let result=(||{
  let Some(owner)=out.as_mut() else{return Ok(RetainedCloneStep::Complete(Default::default()));};if effect.work_source_turn().map(|t|t.issuer())!=Some(owner.issuer){return Err(fault());}let(d,w)=owner.close_quote();if !funded(effect,d,w)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
  if owner.source.is_some(){let step=StoreCellSource::retire(&mut owner.source,effect)?;return Ok(RetainedCloneStep::Progress(step.progress()));}if !effect.performed(1)?{return Err(fault());}*out=None;Ok(RetainedCloneStep::Complete(progress(d.copy_bytes)))
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(copy_bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()}}
fn funded(e:&RetainedAllocationEffect<'_>,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(e.grant(),d)&&e.remaining_work_units()?>=w)}
fn carry(e:ValueError,p:RetainedCloneProgress)->ValueError{let r=p.saturating_add(e.retained_progress());e.with_retained_progress(r)}
fn fault()->ValueError{ValueError::invariant("shared cell route changed its original source or custody")}
