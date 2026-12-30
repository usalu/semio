//! 📐 Cooperative geometry readiness for a retained beam resize draft.
use super::beam_affine::{AffineBounds,AffineError,AffineQuery,AffineWork};
use super::beam_resize::{BeamResizeAdmission,ResizeRectangularBeam};
use super::beam_resize_body::draft_values;
use super::beam_resize_stage_input::BeamResizeStageInput;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits,RetainedCloneProgress};
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
use semio_ui_locale::Locale;
use std::mem::size_of;

#[derive(Clone,Copy)]
pub(super) enum PreviewOutcome{Unchanged,Invalid,Verified(AffineBounds)}
semio_framework_value::artifact_retire_leaf!(PreviewOutcome);
#[derive(Default,semio_framework_value::RetireOwned)]
pub(super) struct BeamResizePreview{work:Option<AffineWork>,outcome:Option<PreviewOutcome>}
impl BeamResizePreview{
 pub(super) fn outcome(&self)->Option<PreviewOutcome>{self.outcome}
 pub(super) fn demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<AffineWork>()+size_of::<PreviewOutcome>(),depth:1,..Default::default()}}
 pub(super) fn advance(&mut self,source:&IfcSnapshot,input:&BeamResizeStageInput<'_>,geometry:BeamResizeAdmission,locale:Locale,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"beam.preview-cancelled").into())}if self.outcome.is_some(){return Ok(true)}let demand=self.demands();if cx.should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(cx.retained_grant(),demand){return Ok(false)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
  let q=input.query;if self.work.is_none(){let current=[geometry.length,geometry.width,geometry.height];let values=draft_values(&std::array::from_fn(|i|(input.fields[i],current[i])),locale)?;let [Some(length),Some(width),Some(height)]=values else{self.outcome=Some(PreviewOutcome::Unchanged);return Ok(true)};if [length,width,height]==current{self.outcome=Some(PreviewOutcome::Unchanged);return Ok(true)}
   let command=ResizeRectangularBeam{entity_id:q.entity_id,expected_revision:q.expected_revision,instance_id:q.instance_id,length,width,height};if let Err(error)=geometry.mutations(source,command,q.expected_revision,q.instance_id,false){if error=="beam.stale"{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"beam.preview-stale").into())}self.outcome=Some(PreviewOutcome::Invalid);return Ok(true)}
   let(body,solid,profile)=geometry.affine_ids();let query=AffineQuery{beam:q.entity_id,body,solid,profile,revision:q.expected_revision,instance:q.instance_id,length,width,height};match AffineWork::new(source,query).and_then(|work|work.with_sorted(source,geometry.sorted_roster())){Ok(work)=>self.work=Some(work),Err(AffineError::Stale)=>return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"beam.preview-stale").into()),Err(AffineError::Cancelled)=>return Err(ValueError::literal(ValueRefusalKind::Canceled,"beam.preview-cancelled").into()),Err(_)=>{self.outcome=Some(PreviewOutcome::Invalid);return Ok(true)}}return Ok(false)
  }
  match self.work.as_mut().expect("preview work").step(source,q.expected_revision,q.instance_id,false){Ok(Some(bounds))=>{self.outcome=Some(PreviewOutcome::Verified(bounds));Ok(true)},Ok(None)=>Ok(false),Err(AffineError::Stale)=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"beam.preview-stale").into()),Err(AffineError::Cancelled)=>Err(ValueError::literal(ValueRefusalKind::Canceled,"beam.preview-cancelled").into()),Err(_)=>{self.outcome=Some(PreviewOutcome::Invalid);Ok(true)}}
 }
}
#[cfg(test)]
#[path="ifc-native-beam-resize-preview-tests.rs"]
mod tests;
