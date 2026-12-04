//! 🎯 Bounded comparison against the exact normalized workbook relationship target.
use super::{draft_source::CalculationMutationSource,workbook_source::StoreWorkbookSource};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::mem::size_of;
type Identity=(u64,usize,usize,usize);
/// 🪪 Keeps the exact authored path comparison against the original normalized target.
pub struct CalculationTargetCheck{mutation:Identity,snapshot:Identity,issuer:OriginalSourceTurnIssuerIdentity,offset:usize,ready:bool}
impl CalculationTargetCheck{
 /// 📏 Quotes fixed owner admission or retirement.
 pub fn custody_demand()->RetirementDemand{fixed(size_of::<Option<Self>>())}
 /// 📥 Admits the exact original mutation and normalized workbook source.
 pub fn receive<M:CalculationMutationSource>(mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,workbook:&StoreWorkbookSource,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if output.is_some()||!workbook.normalization_complete(){return Err(fault())}workbook.normalized_path(snapshot,effect)?;if mutation.get().calculation_fields().is_none(){return Err(fault())}let q=Self::custody_demand();if !funded(effect,q,1)?||!effect.performed(1)?{return Ok(None)}let mark=progress(q);let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||fault().with_retained_progress(mark))?;*output=Some(Self{mutation:mutation.reference_identity(),snapshot:snapshot.reference_identity(),issuer,offset:0,ready:false});Ok(Some(mark))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ✅ Reports completion of the exact byte-for-byte target comparison.
 pub fn ready(&self)->bool{self.ready}
 /// 📏 Quotes one bounded authored-path comparison without reading workbook storage.
 pub fn quote<M:CalculationMutationSource>(&self,mutation:RetainedCloneRef<'_,M>,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{if self.mutation!=mutation.reference_identity(){return Err(fault())}if self.ready||maximum==0{return Ok((Default::default(),0))}let path=mutation.get().calculation_fields().ok_or_else(fault)?.path;let count=path.len().checked_sub(self.offset).ok_or_else(fault)?.min(maximum).min(64);Ok((fixed(size_of::<Self>()),count.max(1) as u64))}
 /// ⏭ Pays and compares a bounded prefix against the original normalized target.
 pub fn advance<M:CalculationMutationSource>(&mut self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,workbook:&StoreWorkbookSource,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.mutation!=mutation.reference_identity()||self.snapshot!=snapshot.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(fault())}let target=workbook.normalized_path(snapshot,effect)?;let path=mutation.get().calculation_fields().ok_or_else(fault)?.path.as_bytes();if self.ready{return Ok(Some(Default::default()))}let(q,w)=self.quote(mutation,maximum)?;if w==0||!funded(effect,q,w)?||!effect.performed(w)?{return Ok(None)}let mark=progress(q);let end=self.offset.saturating_add(w as usize).min(path.len());if path.len()!=target.len()||path[self.offset..end]!=target[self.offset..end]{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"calculation properties require the workbook part").with_retained_progress(mark))}self.offset=end;self.ready=self.offset==path.len();Ok(Some(mark))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ♻️ Returns the comparison owner under its original issuer without borrowing sources.
 pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let Some(owner)=output.as_ref()else{return Ok(None)};if effect.work_source_turn().map(|t|t.issuer())!=Some(owner.issuer){return Err(fault())}let q=Self::custody_demand();if !funded(effect,q,1)?||!effect.performed(1)?{return Ok(None)}*output=None;Ok(Some(progress(q)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn funded(effect:&RetainedAllocationEffect<'_>,q:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),q)&&effect.remaining_work_units()?>=w)}
fn progress(q:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,..Default::default()}}
fn fault()->ValueError{ValueError::invariant("calculation target check changed its original source")}
