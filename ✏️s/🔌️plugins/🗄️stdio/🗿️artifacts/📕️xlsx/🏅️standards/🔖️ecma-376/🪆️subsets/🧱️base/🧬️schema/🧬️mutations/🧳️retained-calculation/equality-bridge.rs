//! 🟰 Admits native equality only for the selected original and validated authored nodes.
use super::workbook_selection::StoreCalculationChildren;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_replacement_equality::StoreReplacementEquality;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity=(u64,usize,usize,usize);
/// 🪢 Retains the exact compared source pair with its native resumable equality owner.
pub struct CalculationEquality{left:Identity,right:Identity,issuer:OriginalSourceTurnIssuerIdentity,inner:StoreReplacementEquality}
impl CalculationEquality{
 /// 📏 Borrows the native owner for a non-escaping action quote.
 pub fn owner(&self)->&StoreReplacementEquality{&self.inner}
 /// 🔁 Lends the native owner for its quoted advance, exact recovery and ordered close.
 pub fn owner_mut(&mut self)->&mut StoreReplacementEquality{&mut self.inner}
 /// 📏 Quotes an observation of the paid equality result.
 pub fn result_quote()->RetirementDemand{StoreReplacementEquality::result_quote()}
 /// ✅ Reads the native result only for the exact originally compared pair and issuer.
 pub fn result(&self,left:RetainedCloneRef<'_,XmlNode>,right:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(bool,RetainedCloneProgress)>>{let before=effect.performed_work();let result=if self.left!=left.reference_identity()||self.right!=right.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){Err(fault())}else{self.inner.result(effect).result};RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ♻️ Returns the wrapper only after the native equality owner is completely retired.
 pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let Some(value)=output.as_ref()else{return Ok(None)};if !value.inner.terminal_is_empty()||effect.work_source_turn().map(|t|t.issuer())!=Some(value.issuer){return Err(fault())}let q=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}*output=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
/// 📏 Quotes authorization, both original projections and native equality admission.
pub fn calculation_equality_quote()->Result<(RetirementDemand,u64),ValueError>{let(a,wa)=StoreCalculationChildren::previous_quote()?;let(b,wb)=StoreReplacementEquality::receive_quote()?;Ok((RetirementDemand{copy_bytes:a.copy_bytes.checked_add(b.copy_bytes).and_then(|n|n.checked_add(size_of::<Option<CalculationEquality>>())).ok_or_else(fault)?,depth:a.depth.max(b.depth).max(1),..Default::default()},wa.checked_add(wb).and_then(|n|n.checked_add(1)).ok_or_else(fault)?))}
/// 📥 Projects the exact previous node and creates its resumable native equality owner.
pub fn receive_calculation_equality(owner:&StoreCalculationChildren,root:RetainedCloneRef<'_,XmlNode>,authored:RetainedCloneRef<'_,XmlNode>,output:&mut Option<CalculationEquality>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
 let before=effect.performed_work();let result=(||{if output.is_some()||!owner.authorizes_authored(root,authored,effect)?{return Err(fault())}let(q,w)=calculation_equality_quote()?;if !retained_clone_grant_admits(effect.grant(),q)||effect.remaining_work_units()?<w||!effect.performed(1)?{return Ok(None)}let mut mark=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<CalculationEquality>>(),..Default::default()};let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||fault().with_retained_progress(mark))?;let selected=owner.previous(root,effect).result.map_err(|e|e.with_retained_progress(mark))?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.saturating_add(selected.1);let mut inner=None;let birth=StoreReplacementEquality::receive(selected.0,authored,&mut inner,effect).result.map_err(|e|e.with_retained_progress(mark))?.ok_or_else(||fault().with_retained_progress(mark))?;let inner=inner.ok_or_else(||fault().with_retained_progress(mark.saturating_add(birth)))?;*output=Some(CalculationEquality{left:selected.0.reference_identity(),right:authored.reference_identity(),issuer,inner});Ok(Some(mark.saturating_add(birth)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
fn fault()->ValueError{ValueError::invariant("calculation equality changed its original or authored source")}
